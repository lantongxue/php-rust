#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_malloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    // Match the Rust VaList ABI used by the definitions in the ext crate.
    fn lexbor_vprintf_size(
        format: *const ::core::ffi::c_char,
        va: ::core::ffi::VaList<'_>,
    ) -> size_t;
    fn lexbor_vsprintf(
        dst: *mut lxb_char_t,
        size: size_t,
        format: *const ::core::ffi::c_char,
        va: ::core::ffi::VaList<'_>,
    ) -> size_t;
    fn lexbor_serialize_length_cb(
        data: *const lxb_char_t,
        length: size_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_serialize_copy_cb(
        data: *const lxb_char_t,
        length: size_t,
        ctx: *mut ::core::ffi::c_void,
    ) -> lxb_status_t;
    fn lexbor_mraw_create() -> *mut lexbor_mraw_t;
    fn lexbor_mraw_init(mraw: *mut lexbor_mraw_t, chunk_size: size_t) -> lxb_status_t;
    fn lexbor_mraw_clean(mraw: *mut lexbor_mraw_t);
    fn lexbor_mraw_destroy(
        mraw: *mut lexbor_mraw_t,
        destroy_self: bool,
    ) -> *mut lexbor_mraw_t;
    fn lexbor_str_init(
        str: *mut lexbor_str_t,
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut lxb_char_t;
    fn lexbor_array_obj_init(
        array: *mut lexbor_array_obj_t,
        size: size_t,
        struct_size: size_t,
    ) -> lxb_status_t;
    fn lexbor_array_obj_clean(array: *mut lexbor_array_obj_t);
    fn lexbor_array_obj_destroy(
        array: *mut lexbor_array_obj_t,
        self_destroy: bool,
    ) -> *mut lexbor_array_obj_t;
    fn lexbor_array_obj_push(array: *mut lexbor_array_obj_t) -> *mut ::core::ffi::c_void;
    fn lexbor_array_obj_pop(array: *mut lexbor_array_obj_t) -> *mut ::core::ffi::c_void;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type va_list = __builtin_va_list;
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: C2RustUnnamed = 20;
pub const LXB_STATUS_STOP: C2RustUnnamed = 19;
pub const LXB_STATUS_NEXT: C2RustUnnamed = 18;
pub const LXB_STATUS_STOPPED: C2RustUnnamed = 17;
pub const LXB_STATUS_ABORTED: C2RustUnnamed = 16;
pub const LXB_STATUS_SMALL_BUFFER: C2RustUnnamed = 15;
pub const LXB_STATUS_CONTINUE: C2RustUnnamed = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: C2RustUnnamed = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: C2RustUnnamed = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: C2RustUnnamed = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: C2RustUnnamed = 10;
pub const LXB_STATUS_ERROR_WRONG_ARGS: C2RustUnnamed = 9;
pub const LXB_STATUS_ERROR_NOT_EXISTS: C2RustUnnamed = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: C2RustUnnamed = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: C2RustUnnamed = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: C2RustUnnamed = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: C2RustUnnamed = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed = 1;
pub const LXB_STATUS_OK: C2RustUnnamed = 0;
pub type lexbor_serialize_cb_f = Option<
    unsafe extern "C" fn(
        *const lxb_char_t,
        size_t,
        *mut ::core::ffi::c_void,
    ) -> lxb_status_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem_chunk {
    pub data: *mut uint8_t,
    pub length: size_t,
    pub size: size_t,
    pub next: *mut lexbor_mem_chunk_t,
    pub prev: *mut lexbor_mem_chunk_t,
}
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem {
    pub chunk: *mut lexbor_mem_chunk_t,
    pub chunk_first: *mut lexbor_mem_chunk_t,
    pub chunk_min_size: size_t,
    pub chunk_length: size_t,
}
pub type lexbor_mem_t = lexbor_mem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_t {
    pub list: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_dobject_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_array_t,
    pub allocated: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst_entry {
    pub value: *mut ::core::ffi::c_void,
    pub right: *mut lexbor_bst_entry_t,
    pub left: *mut lexbor_bst_entry_t,
    pub next: *mut lexbor_bst_entry_t,
    pub parent: *mut lexbor_bst_entry_t,
    pub size: size_t,
}
pub type lexbor_bst_entry_t = lexbor_bst_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst {
    pub dobject: *mut lexbor_dobject_t,
    pub root: *mut lexbor_bst_entry_t,
    pub tree_length: size_t,
}
pub type lexbor_bst_t = lexbor_bst;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mraw_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_bst_t,
    pub ref_count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
pub type lxb_css_log_type_t = ::core::ffi::c_uint;
pub const LXB_CSS_LOG_SYNTAX_ERROR: lxb_css_log_type_t = 3;
pub const LXB_CSS_LOG_ERROR: lxb_css_log_type_t = 2;
pub const LXB_CSS_LOG_WARNING: lxb_css_log_type_t = 1;
pub const LXB_CSS_LOG_INFO: lxb_css_log_type_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_log_message_t {
    pub text: lexbor_str_t,
    pub type_0: lxb_css_log_type_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_log_t {
    pub messages: lexbor_array_obj_t,
    pub mraw: *mut lexbor_mraw_t,
    pub self_mraw: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_css_log_type_str_t {
    pub msg: *const ::core::ffi::c_char,
    pub length: size_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LXB_PRINT_ERROR: size_t = -(1 as ::core::ffi::c_int) as size_t;
#[inline]
unsafe extern "C" fn lexbor_array_obj_get(
    mut array: *const lexbor_array_obj_t,
    mut idx: size_t,
) -> *mut ::core::ffi::c_void {
    if idx >= (*array).length {
        return NULL;
    }
    return (*array).list.offset(idx.wrapping_mul((*array).struct_size) as isize)
        as *mut ::core::ffi::c_void;
}
static mut lxb_css_log_types_map: [lxb_css_log_type_str_t; 4] = [
    lxb_css_log_type_str_t {
        msg: b"Info\0" as *const u8 as *const ::core::ffi::c_char,
        length: 4 as size_t,
    },
    lxb_css_log_type_str_t {
        msg: b"Warning\0" as *const u8 as *const ::core::ffi::c_char,
        length: 7 as size_t,
    },
    lxb_css_log_type_str_t {
        msg: b"Error\0" as *const u8 as *const ::core::ffi::c_char,
        length: 5 as size_t,
    },
    lxb_css_log_type_str_t {
        msg: b"Syntax error\0" as *const u8 as *const ::core::ffi::c_char,
        length: 12 as size_t,
    },
];
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_create() -> *mut lxb_css_log_t {
    return lexbor_calloc(1 as size_t, ::core::mem::size_of::<lxb_css_log_t>() as size_t)
        as *mut lxb_css_log_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_init(
    mut log: *mut lxb_css_log_t,
    mut mraw: *mut lexbor_mraw_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent(log.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    status = lexbor_array_obj_init(
        &raw mut (*log).messages,
        64 as size_t,
        ::core::mem::size_of::<lxb_css_log_message_t>() as size_t,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    if php_zend_type_core::ptr_is_present(mraw.is_null()) {
        (*log).mraw = mraw;
        (*log).self_mraw = false_0 != 0;
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    (*log).self_mraw = true_0 != 0;
    (*log).mraw = lexbor_mraw_create();
    return lexbor_mraw_init((*log).mraw, 4096 as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_clean(mut log: *mut lxb_css_log_t) {
    if php_zend_type_core::ptr_is_present(log.is_null()) {
        lexbor_array_obj_clean(&raw mut (*log).messages);
        if (*log).self_mraw {
            lexbor_mraw_clean((*log).mraw);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_destroy(
    mut log: *mut lxb_css_log_t,
    mut self_destroy: bool,
) -> *mut lxb_css_log_t {
    if php_zend_type_core::ptr_is_absent(log.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_log_t>();
    }
    lexbor_array_obj_destroy(&raw mut (*log).messages, false_0 != 0);
    if (*log).self_mraw {
        lexbor_mraw_destroy((*log).mraw, true_0 != 0);
    }
    if self_destroy {
        log = lexbor_free(log as *mut ::core::ffi::c_void) as *mut lxb_css_log_t;
    }
    return log;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_append(
    mut log: *mut lxb_css_log_t,
    mut type_0: lxb_css_log_type_t,
    mut str: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_css_log_message_t {
    let mut msg: *mut lxb_css_log_message_t = ::core::ptr::null_mut::<
        lxb_css_log_message_t,
    >();
    msg = lexbor_array_obj_push(&raw mut (*log).messages) as *mut lxb_css_log_message_t;
    if php_zend_type_core::ptr_is_absent(msg.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_log_message_t>();
    }
    if lexbor_str_init(&raw mut (*msg).text, (*log).mraw, length).is_null() {
        lexbor_array_obj_pop(&raw mut (*log).messages);
        return ::core::ptr::null_mut::<lxb_css_log_message_t>();
    }
    memcpy(
        (*msg).text.data as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        length,
    );
    (*msg).text.length = length;
    *(*msg).text.data.offset(length as isize) = '\0' as i32 as lxb_char_t;
    (*msg).type_0 = type_0;
    return msg;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_push(
    mut log: *mut lxb_css_log_t,
    mut type_0: lxb_css_log_type_t,
    mut length: size_t,
) -> *mut lxb_css_log_message_t {
    let mut msg: *mut lxb_css_log_message_t = ::core::ptr::null_mut::<
        lxb_css_log_message_t,
    >();
    msg = lexbor_array_obj_push(&raw mut (*log).messages) as *mut lxb_css_log_message_t;
    if php_zend_type_core::ptr_is_absent(msg.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_log_message_t>();
    }
    if lexbor_str_init(&raw mut (*msg).text, (*log).mraw, length).is_null() {
        lexbor_array_obj_pop(&raw mut (*log).messages);
        return ::core::ptr::null_mut::<lxb_css_log_message_t>();
    }
    (*msg).type_0 = type_0;
    return msg;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_format(
    mut log: *mut lxb_css_log_t,
    mut type_0: lxb_css_log_type_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut lxb_css_log_message_t {
    let mut psize: size_t = 0;
    let mut msg: *mut lxb_css_log_message_t = ::core::ptr::null_mut::<
        lxb_css_log_message_t,
    >();
    let mut va: ::core::ffi::VaList<'_>;
    va = args.clone();
    psize = lexbor_vprintf_size(format, va);
    if psize == LXB_PRINT_ERROR {
        return ::core::ptr::null_mut::<lxb_css_log_message_t>();
    }
    msg = lxb_css_log_push(log, type_0, psize);
    if php_zend_type_core::ptr_is_absent(msg.is_null()) {
        return ::core::ptr::null_mut::<lxb_css_log_message_t>();
    }
    va = args.clone();
    lexbor_vsprintf((*msg).text.data, psize, format, va);
    (*msg).text.length = psize;
    return msg;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_not_supported(
    mut log: *mut lxb_css_log_t,
    mut module_name: *const ::core::ffi::c_char,
    mut description: *const ::core::ffi::c_char,
) -> *mut lxb_css_log_message_t {
    static mut unexpected: [::core::ffi::c_char; 22] = unsafe {
        ::core::mem::transmute::<
            [u8; 22],
            [::core::ffi::c_char; 22],
        >(*b"%s. Not supported: %s\0")
    };
    return lxb_css_log_format(
        log,
        LXB_CSS_LOG_SYNTAX_ERROR,
        &raw const unexpected as *const ::core::ffi::c_char,
        module_name,
        description,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_type_by_id(
    mut type_0: lxb_css_log_type_t,
    mut out_length: *mut size_t,
) -> *const lxb_char_t {
    if php_zend_type_core::ptr_is_present(out_length.is_null()) {
        *out_length = lxb_css_log_types_map[type_0 as usize].length;
    }
    return lxb_css_log_types_map[type_0 as usize].msg as *const lxb_char_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_serialize(
    mut log: *mut lxb_css_log_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
    mut indent: *const lxb_char_t,
    mut indent_length: size_t,
) -> lxb_status_t {
    let mut i: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut msg: *mut lxb_css_log_message_t = ::core::ptr::null_mut::<
        lxb_css_log_message_t,
    >();
    if php_zend_type_core::value_is_zero((*log).messages.length) {
        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
    i = 0 as size_t;
    loop {
        msg = lexbor_array_obj_get(&raw mut (*log).messages, i)
            as *mut lxb_css_log_message_t;
        if php_zend_type_core::ptr_is_present(indent.is_null()) {
            status = cb
                .expect(
                    "non-null function pointer",
                )(indent as *mut lxb_char_t, indent_length, ctx);
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                return status;
            }
        }
        status = lxb_css_log_message_serialize(msg, cb, ctx);
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
        i = i.wrapping_add(1);
        if i == (*log).messages.length {
            break;
        }
        status = cb
            .expect(
                "non-null function pointer",
            )(
            b"\n\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
            1 as size_t,
            ctx,
        );
        if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
            return status;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_serialize_char(
    mut log: *mut lxb_css_log_t,
    mut out_length: *mut size_t,
    mut indent: *const lxb_char_t,
    mut indent_length: size_t,
) -> *mut lxb_char_t {
    let mut length: size_t = 0 as size_t;
    let mut status: lxb_status_t = 0;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    status = lxb_css_log_serialize(
        log,
        Some(
            lexbor_serialize_length_cb
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    size_t,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        &raw mut length as *mut ::core::ffi::c_void,
        indent,
        indent_length,
    );
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        str.data = lexbor_malloc(length.wrapping_add(1 as size_t)) as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_present(str.data.is_null()) {
            str.length = 0 as size_t;
            status = lxb_css_log_serialize(
                log,
                Some(
                    lexbor_serialize_copy_cb
                        as unsafe extern "C" fn(
                            *const lxb_char_t,
                            size_t,
                            *mut ::core::ffi::c_void,
                        ) -> lxb_status_t,
                ),
                &raw mut str as *mut ::core::ffi::c_void,
                indent,
                indent_length,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                lexbor_free(str.data as *mut ::core::ffi::c_void);
            } else {
                *str.data.offset(str.length as isize) = '\0' as i32 as lxb_char_t;
                if php_zend_type_core::ptr_is_present(out_length.is_null()) {
                    *out_length = str.length;
                }
                return str.data;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(out_length.is_null()) {
        *out_length = 0 as size_t;
    }
    return ::core::ptr::null_mut::<lxb_char_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_message_serialize(
    mut msg: *mut lxb_css_log_message_t,
    mut cb: lexbor_serialize_cb_f,
    mut ctx: *mut ::core::ffi::c_void,
) -> lxb_status_t {
    let mut length: size_t = 0;
    let mut status: lxb_status_t = 0;
    let mut type_name: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    type_name = lxb_css_log_type_by_id((*msg).type_0, &raw mut length);
    status = cb
        .expect("non-null function pointer")(type_name as *mut lxb_char_t, length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb
        .expect(
            "non-null function pointer",
        )(
        b". \0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        2 as size_t,
        ctx,
    );
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    status = cb
        .expect("non-null function pointer")((*msg).text.data, (*msg).text.length, ctx);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_css_log_message_serialize_char(
    mut msg: *mut lxb_css_log_message_t,
    mut out_length: *mut size_t,
) -> *mut lxb_char_t {
    let mut length: size_t = 0 as size_t;
    let mut status: lxb_status_t = 0;
    let mut str: lexbor_str_t = lexbor_str_t {
        data: ::core::ptr::null_mut::<lxb_char_t>(),
        length: 0,
    };
    status = lxb_css_log_message_serialize(
        msg,
        Some(
            lexbor_serialize_length_cb
                as unsafe extern "C" fn(
                    *const lxb_char_t,
                    size_t,
                    *mut ::core::ffi::c_void,
                ) -> lxb_status_t,
        ),
        &raw mut length as *mut ::core::ffi::c_void,
    );
    if !(status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t) {
        str.data = lexbor_malloc(length.wrapping_add(1 as size_t)) as *mut lxb_char_t;
        if php_zend_type_core::ptr_is_present(str.data.is_null()) {
            str.length = 0 as size_t;
            status = lxb_css_log_message_serialize(
                msg,
                Some(
                    lexbor_serialize_copy_cb
                        as unsafe extern "C" fn(
                            *const lxb_char_t,
                            size_t,
                            *mut ::core::ffi::c_void,
                        ) -> lxb_status_t,
                ),
                &raw mut str as *mut ::core::ffi::c_void,
            );
            if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
                lexbor_free(str.data as *mut ::core::ffi::c_void);
            } else {
                *str.data.offset(str.length as isize) = '\0' as i32 as lxb_char_t;
                if php_zend_type_core::ptr_is_present(out_length.is_null()) {
                    *out_length = str.length;
                }
                return str.data;
            }
        }
    }
    if php_zend_type_core::ptr_is_present(out_length.is_null()) {
        *out_length = 0 as size_t;
    }
    return ::core::ptr::null_mut::<lxb_char_t>();
}
