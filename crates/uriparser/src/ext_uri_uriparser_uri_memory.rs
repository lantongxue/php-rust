use php_zend_helpers::sys::{calloc, free, malloc, memcpy, memset, realloc};
use php_zend_helpers::sys::{__errno_location};

pub type size_t = usize;
pub type UriBool = ::core::ffi::c_int;
pub type UriMemoryManagerStruct = php_zend_layout::NominalUriMemoryManager;
pub type UriFuncFree = php_zend_layout::UriFuncFree<UriMemoryManagerStruct>;
pub type UriFuncReallocarray = php_zend_layout::UriFuncReallocarray<UriMemoryManagerStruct>;
pub type UriFuncRealloc = php_zend_layout::UriFuncRealloc<UriMemoryManagerStruct>;
pub type UriFuncCalloc = php_zend_layout::UriFuncCalloc<UriMemoryManagerStruct>;
pub type UriFuncMalloc = php_zend_layout::UriFuncMalloc<UriMemoryManagerStruct>;
pub type UriMemoryManager = UriMemoryManagerStruct;
pub const ENOMEM: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const URI_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;

fn uriDefaultMalloc(
    mut unused_memory: *mut UriMemoryManager,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    {
    return php_zend_helpers::c_malloc(size);
    }
}
fn uriDefaultCalloc(
    mut unused_memory: *mut UriMemoryManager,
    mut nmemb: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    {
    return php_zend_helpers::c_calloc(nmemb, size);
    }
}
fn uriDefaultRealloc(
    mut unused_memory: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    {
    return php_zend_helpers::c_realloc(ptr, size);
    }
}
fn uriDefaultReallocarray(
    mut unused_memory: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
    mut nmemb: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let total_size: size_t = nmemb.wrapping_mul(size);
    if php_zend_type_core::value_is_nonzero(nmemb) && total_size.wrapping_div(nmemb) != size {
        *__errno_location() = ENOMEM;
        return NULL;
    }
    return realloc(ptr, total_size);
    }
}
fn uriDefaultFree(
    mut unused_memory: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
) {
    {
    php_zend_helpers::c_free(ptr);
    }
}
pub fn uriMemoryManagerIsComplete(
    mut memory: *const UriMemoryManager,
) -> UriBool {
    return if php_zend_type_core::ptr_is_present(memory.is_null()) && php_zend_helpers::ptr_ref(memory).malloc.is_some()
        && php_zend_helpers::ptr_ref(memory).calloc.is_some() && php_zend_helpers::ptr_ref(memory).realloc.is_some()
        && php_zend_helpers::ptr_ref(memory).reallocarray.is_some() && php_zend_helpers::ptr_ref(memory).free.is_some()
    {
        URI_TRUE
    } else {
        URI_FALSE
    };
    }








pub static defaultMemoryManager: php_zend_helpers::SyncCell<UriMemoryManager> = php_zend_helpers::SyncCell::new({
    UriMemoryManagerStruct {
        malloc: Some(
            uriDefaultMalloc
               ,
        ),
        calloc: Some(
            uriDefaultCalloc
               ,
        ),
        realloc: Some(
            uriDefaultRealloc
               ,
        ),
        reallocarray: Some(
            uriDefaultReallocarray
               ,
        ),
        free: Some(
            uriDefaultFree
               ,
        ),
        userData: NULL,
    }
});
