extern "C" {
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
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
}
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_obj_t {
    pub list: *mut uint8_t,
    pub size: size_t,
    pub length: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_plog_entry_t {
    pub data: *const lxb_char_t,
    pub context: *mut ::core::ffi::c_void,
    pub id: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_plog_t {
    pub list: lexbor_array_obj_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn lexbor_array_obj_length(
    mut array: *mut lexbor_array_obj_t,
) -> size_t {
    return (*array).length;
}
#[inline]
unsafe extern "C" fn lexbor_plog_create() -> *mut lexbor_plog_t {
    return lexbor_calloc(1 as size_t, ::core::mem::size_of::<lexbor_plog_t>() as size_t)
        as *mut lexbor_plog_t;
}
#[inline]
unsafe extern "C" fn lexbor_plog_clean(mut plog: *mut lexbor_plog_t) {
    lexbor_array_obj_clean(&raw mut (*plog).list);
}
#[inline]
unsafe extern "C" fn lexbor_plog_push(
    mut plog: *mut lexbor_plog_t,
    mut data: *const lxb_char_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut id: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_void {
    let mut entry: *mut lexbor_plog_entry_t = ::core::ptr::null_mut::<
        lexbor_plog_entry_t,
    >();
    if php_zend_type_core::ptr_is_absent(plog.is_null()) {
        return NULL;
    }
    entry = lexbor_array_obj_push(&raw mut (*plog).list) as *mut lexbor_plog_entry_t;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return NULL;
    }
    (*entry).data = data;
    (*entry).context = ctx;
    (*entry).id = id;
    return entry as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn lexbor_plog_length(mut plog: *mut lexbor_plog_t) -> size_t {
    return lexbor_array_obj_length(&raw mut (*plog).list);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_plog_init(
    mut plog: *mut lexbor_plog_t,
    mut init_size: size_t,
    mut struct_size: size_t,
) -> lxb_status_t {
    let mut status: lxb_status_t = 0;
    if php_zend_type_core::ptr_is_absent(plog.is_null()) {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    if struct_size < ::core::mem::size_of::<lexbor_plog_entry_t>() as usize {
        struct_size = ::core::mem::size_of::<lexbor_plog_entry_t>() as usize as size_t;
    }
    status = lexbor_array_obj_init(&raw mut (*plog).list, init_size, struct_size);
    if status != LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t {
        return status;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_plog_destroy(
    mut plog: *mut lexbor_plog_t,
    mut self_destroy: bool,
) -> *mut lexbor_plog_t {
    if php_zend_type_core::ptr_is_absent(plog.is_null()) {
        return ::core::ptr::null_mut::<lexbor_plog_t>();
    }
    lexbor_array_obj_destroy(&raw mut (*plog).list, false_0 != 0);
    if self_destroy {
        return lexbor_free(plog as *mut ::core::ffi::c_void) as *mut lexbor_plog_t;
    }
    return plog;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_plog_create_noi() -> *mut lexbor_plog_t {
    return lexbor_plog_create();
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_plog_clean_noi(mut plog: *mut lexbor_plog_t) {
    lexbor_plog_clean(plog);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_plog_push_noi(
    mut plog: *mut lexbor_plog_t,
    mut data: *const lxb_char_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut id: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_void {
    return lexbor_plog_push(plog, data, ctx, id);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_plog_length_noi(mut plog: *mut lexbor_plog_t) -> size_t {
    return lexbor_plog_length(plog);
}
