use php_zend_helpers::sys::{calloc, free, malloc, realloc};

pub type size_t = usize;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type lexbor_memory_malloc_f = php_zend_layout::LexborMemoryMallocF;
pub type lexbor_memory_realloc_f = php_zend_layout::LexborMemoryReallocF;
pub type lexbor_memory_calloc_f = php_zend_layout::LexborMemoryCallocF;
pub type lexbor_memory_free_f = php_zend_layout::LexborMemoryFreeF;
pub const LXB_STATUS_OK: C2RustUnnamed = 0;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed = 3;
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
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed = 1;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
static lexbor_memory_malloc: php_zend_helpers::SyncCell<lexbor_memory_malloc_f> = php_zend_helpers::SyncCell::new({
    Some(php_zend_helpers::transmute_const(malloc as *const ()))
});
static lexbor_memory_realloc: php_zend_helpers::SyncCell<lexbor_memory_realloc_f> = php_zend_helpers::SyncCell::new({
    Some(
        php_zend_helpers::transmute_const(realloc as *const ())
           ,
    )
});
static lexbor_memory_calloc: php_zend_helpers::SyncCell<lexbor_memory_calloc_f> = php_zend_helpers::SyncCell::new({
    Some(php_zend_helpers::transmute_const(calloc as *const ()))
});
static lexbor_memory_free: php_zend_helpers::SyncCell<lexbor_memory_free_f> = php_zend_helpers::SyncCell::new({
    Some(php_zend_helpers::transmute_const(free as *const ()))
});
#[no_mangle]
pub fn lexbor_malloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    return php_zend_helpers::ptr_ref(lexbor_memory_malloc.as_ptr()).expect("non-null function pointer")(size);
    }
#[no_mangle]
pub extern "C" fn lexbor_realloc(
    mut dst: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return php_zend_helpers::ptr_ref(lexbor_memory_realloc.as_ptr()).expect("non-null function pointer")(dst, size);
    }
#[no_mangle]
pub extern "C" fn lexbor_calloc(
    mut num: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return php_zend_helpers::ptr_ref(lexbor_memory_calloc.as_ptr()).expect("non-null function pointer")(num, size);
    }
#[no_mangle]
pub extern "C" fn lexbor_free(
    mut dst: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    php_zend_helpers::ptr_mut(lexbor_memory_free.as_ptr()).expect("non-null function pointer")(dst);
    return NULL;
    }
pub fn lexbor_memory_setup(
    mut new_malloc: lexbor_memory_malloc_f,
    mut new_realloc: lexbor_memory_realloc_f,
    mut new_calloc: lexbor_memory_calloc_f,
    mut new_free: lexbor_memory_free_f,
) -> lxb_status_t {
    if new_malloc.is_none() || new_realloc.is_none() || new_calloc.is_none()
        || new_free.is_none()
    {
        return LXB_STATUS_ERROR_OBJECT_IS_NULL as ::core::ffi::c_int as lxb_status_t;
    }
    lexbor_memory_malloc.set(new_malloc);
    lexbor_memory_realloc.set(new_realloc);
    lexbor_memory_calloc.set(new_calloc);
    lexbor_memory_free.set(new_free);
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
