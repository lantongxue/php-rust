extern "C" {
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type UriBool = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriMemoryManagerStruct {
    pub malloc: UriFuncMalloc,
    pub calloc: UriFuncCalloc,
    pub realloc: UriFuncRealloc,
    pub reallocarray: UriFuncReallocarray,
    pub free: UriFuncFree,
    pub userData: *mut ::core::ffi::c_void,
}
pub type UriFuncFree = Option<
    unsafe extern "C" fn(*mut UriMemoryManagerStruct, *mut ::core::ffi::c_void) -> (),
>;
pub type UriFuncReallocarray = Option<
    unsafe extern "C" fn(
        *mut UriMemoryManagerStruct,
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type UriFuncRealloc = Option<
    unsafe extern "C" fn(
        *mut UriMemoryManagerStruct,
        *mut ::core::ffi::c_void,
        size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type UriFuncCalloc = Option<
    unsafe extern "C" fn(
        *mut UriMemoryManagerStruct,
        size_t,
        size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type UriFuncMalloc = Option<
    unsafe extern "C" fn(*mut UriMemoryManagerStruct, size_t) -> *mut ::core::ffi::c_void,
>;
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
pub const URI_ERROR_MEMORY_MANAGER_FAULTY: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
unsafe extern "C" fn uriDefaultMalloc(
    mut unused_memory: *mut UriMemoryManager,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return malloc(size);
}
unsafe extern "C" fn uriDefaultCalloc(
    mut unused_memory: *mut UriMemoryManager,
    mut nmemb: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return calloc(nmemb, size);
}
unsafe extern "C" fn uriDefaultRealloc(
    mut unused_memory: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    return realloc(ptr, size);
}
unsafe extern "C" fn uriDefaultReallocarray(
    mut unused_memory: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
    mut nmemb: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let total_size: size_t = nmemb.wrapping_mul(size);
    if php_zend_type_core::value_is_nonzero(nmemb) && total_size.wrapping_div(nmemb) != size {
        *__errno_location() = ENOMEM;
        return NULL;
    }
    return realloc(ptr, total_size);
}
unsafe extern "C" fn uriDefaultFree(
    mut unused_memory: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
) {
    free(ptr);
}
#[no_mangle]
pub unsafe extern "C" fn uriMemoryManagerIsComplete(
    mut memory: *const UriMemoryManager,
) -> UriBool {
    return if php_zend_type_core::ptr_is_present(memory.is_null()) && (*memory).malloc.is_some()
        && (*memory).calloc.is_some() && (*memory).realloc.is_some()
        && (*memory).reallocarray.is_some() && (*memory).free.is_some()
    {
        URI_TRUE
    } else {
        URI_FALSE
    };
}
#[no_mangle]
pub unsafe extern "C" fn uriEmulateCalloc(
    mut memory: *mut UriMemoryManager,
    mut nmemb: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut buffer: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let total_size: size_t = nmemb.wrapping_mul(size);
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        *__errno_location() = EINVAL;
        return NULL;
    }
    if php_zend_type_core::value_is_nonzero(nmemb) && total_size.wrapping_div(nmemb) != size {
        *__errno_location() = ENOMEM;
        return NULL;
    }
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, total_size);
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return NULL;
    }
    memset(buffer, 0 as ::core::ffi::c_int, total_size);
    return buffer;
}
#[no_mangle]
pub unsafe extern "C" fn uriEmulateReallocarray(
    mut memory: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
    mut nmemb: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let total_size: size_t = nmemb.wrapping_mul(size);
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        *__errno_location() = EINVAL;
        return NULL;
    }
    if php_zend_type_core::value_is_nonzero(nmemb) && total_size.wrapping_div(nmemb) != size {
        *__errno_location() = ENOMEM;
        return NULL;
    }
    return (*memory)
        .realloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, ptr, total_size);
}
unsafe extern "C" fn uriDecorateMalloc(
    mut memory: *mut UriMemoryManager,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut backend: *mut UriMemoryManager = ::core::ptr::null_mut::<UriMemoryManager>();
    let extraBytes: size_t = (::core::mem::size_of::<size_t>() as size_t)
        .wrapping_add(
            (if (2 as usize).wrapping_mul(::core::mem::size_of::<size_t>() as usize)
                > ::core::mem::size_of::<u128>() as usize
            {
                (2 as size_t).wrapping_mul(::core::mem::size_of::<size_t>() as size_t)
            } else {
                ::core::mem::size_of::<u128>() as size_t
            })
                .wrapping_sub(::core::mem::size_of::<size_t>() as size_t),
        );
    let mut buffer: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        *__errno_location() = EINVAL;
        return NULL;
    }
    if size > (-(1 as ::core::ffi::c_int) as size_t).wrapping_sub(extraBytes) {
        *__errno_location() = ENOMEM;
        return NULL;
    }
    backend = (*memory).userData as *mut UriMemoryManager;
    if php_zend_type_core::ptr_is_absent(backend.is_null()) {
        *__errno_location() = EINVAL;
        return NULL;
    }
    buffer = (*backend)
        .malloc
        .expect(
            "non-null function pointer",
        )(backend as *mut UriMemoryManagerStruct, extraBytes.wrapping_add(size));
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return NULL;
    }
    *(buffer as *mut size_t) = size;
    return (buffer as *mut ::core::ffi::c_char).offset(extraBytes as isize)
        as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn uriDecorateRealloc(
    mut memory: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut newBuffer: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut prevSize: size_t = 0;
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        *__errno_location() = EINVAL;
        return NULL;
    }
    if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
        return (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(memory as *mut UriMemoryManagerStruct, size);
    }
    if php_zend_type_core::value_is_zero(size) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(memory as *mut UriMemoryManagerStruct, ptr);
        return NULL;
    }
    prevSize = *((ptr as *mut ::core::ffi::c_char)
        .offset(-(::core::mem::size_of::<size_t>() as usize as isize))
        .offset(
            -((if (2 as usize).wrapping_mul(::core::mem::size_of::<size_t>() as usize)
                > ::core::mem::size_of::<u128>() as usize
            {
                (2 as usize).wrapping_mul(::core::mem::size_of::<size_t>() as usize)
            } else {
                ::core::mem::size_of::<u128>() as usize
            })
                .wrapping_sub(::core::mem::size_of::<size_t>() as usize) as isize),
        ) as *mut size_t);
    if size <= prevSize {
        return ptr;
    }
    newBuffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, size);
    if php_zend_type_core::ptr_is_absent(newBuffer.is_null()) {
        return NULL;
    }
    memcpy(newBuffer, ptr, prevSize);
    (*memory)
        .free
        .expect("non-null function pointer")(memory as *mut UriMemoryManagerStruct, ptr);
    return newBuffer;
}
unsafe extern "C" fn uriDecorateFree(
    mut memory: *mut UriMemoryManager,
    mut ptr: *mut ::core::ffi::c_void,
) {
    let mut backend: *mut UriMemoryManager = ::core::ptr::null_mut::<UriMemoryManager>();
    if php_zend_type_core::ptr_is_absent(ptr.is_null()) || php_zend_type_core::ptr_is_absent(memory.is_null()) {
        return;
    }
    backend = (*memory).userData as *mut UriMemoryManager;
    if php_zend_type_core::ptr_is_absent(backend.is_null()) {
        return;
    }
    (*backend)
        .free
        .expect(
            "non-null function pointer",
        )(
        backend as *mut UriMemoryManagerStruct,
        (ptr as *mut ::core::ffi::c_char)
            .offset(-(::core::mem::size_of::<size_t>() as usize as isize))
            .offset(
                -((if (2 as usize)
                    .wrapping_mul(::core::mem::size_of::<size_t>() as usize)
                    > ::core::mem::size_of::<u128>() as usize
                {
                    (2 as usize).wrapping_mul(::core::mem::size_of::<size_t>() as usize)
                } else {
                    ::core::mem::size_of::<u128>() as usize
                })
                    .wrapping_sub(::core::mem::size_of::<size_t>() as usize) as isize),
            ) as *mut ::core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriCompleteMemoryManager(
    mut memory: *mut UriMemoryManager,
    mut backend: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(memory.is_null()) || php_zend_type_core::ptr_is_absent(backend.is_null()) {
        return URI_ERROR_NULL;
    }
    if (*backend).malloc.is_none() || (*backend).free.is_none() {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE;
    }
    (*memory).calloc = Some(
        uriEmulateCalloc
            as unsafe extern "C" fn(
                *mut UriMemoryManager,
                size_t,
                size_t,
            ) -> *mut ::core::ffi::c_void,
    ) as UriFuncCalloc;
    (*memory).reallocarray = Some(
        uriEmulateReallocarray
            as unsafe extern "C" fn(
                *mut UriMemoryManager,
                *mut ::core::ffi::c_void,
                size_t,
                size_t,
            ) -> *mut ::core::ffi::c_void,
    ) as UriFuncReallocarray;
    (*memory).malloc = Some(
        uriDecorateMalloc
            as unsafe extern "C" fn(
                *mut UriMemoryManager,
                size_t,
            ) -> *mut ::core::ffi::c_void,
    ) as UriFuncMalloc;
    (*memory).realloc = Some(
        uriDecorateRealloc
            as unsafe extern "C" fn(
                *mut UriMemoryManager,
                *mut ::core::ffi::c_void,
                size_t,
            ) -> *mut ::core::ffi::c_void,
    ) as UriFuncRealloc;
    (*memory).free = Some(
        uriDecorateFree
            as unsafe extern "C" fn(
                *mut UriMemoryManager,
                *mut ::core::ffi::c_void,
            ) -> (),
    ) as UriFuncFree;
    (*memory).userData = backend as *mut ::core::ffi::c_void;
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriTestMemoryManagerEx(
    mut memory: *mut UriMemoryManager,
    mut challengeAlignment: UriBool,
) -> ::core::ffi::c_int {
    let mallocSize: size_t = 7 as size_t;
    let callocNmemb: size_t = 3 as size_t;
    let callocSize: size_t = 5 as size_t;
    let callocTotalSize: size_t = callocNmemb.wrapping_mul(callocSize);
    let reallocSize: size_t = 11 as size_t;
    let reallocarrayNmemb: size_t = 5 as size_t;
    let reallocarraySize: size_t = 7 as size_t;
    let reallocarrayTotal: size_t = reallocarrayNmemb.wrapping_mul(reallocarraySize);
    let mut index: size_t = 0;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        return URI_ERROR_NULL;
    }
    if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE;
    }
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, mallocSize) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    *buffer.offset(mallocSize.wrapping_sub(1 as size_t) as isize) = -15i32
        as ::core::ffi::c_char;
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
    buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    buffer = (*memory)
        .calloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, callocNmemb, callocSize)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    index = 0 as size_t;
    while index < callocTotalSize {
        if *buffer.offset(index as isize) as ::core::ffi::c_int != '\0' as i32 {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                buffer as *mut ::core::ffi::c_void,
            );
            return URI_ERROR_MEMORY_MANAGER_FAULTY;
        }
        index = index.wrapping_add(1);
    }
    *buffer.offset(callocTotalSize.wrapping_sub(1 as size_t) as isize) = -14i32
        as ::core::ffi::c_char;
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
    buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, mallocSize) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    index = 0 as size_t;
    while index < mallocSize {
        *buffer.offset(index as isize) = -13i32 as ::core::ffi::c_char;
        index = index.wrapping_add(1);
    }
    let reallocBuffer: *mut ::core::ffi::c_void = (*memory)
        .realloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        buffer as *mut ::core::ffi::c_void,
        reallocSize,
    ) as *mut ::core::ffi::c_void;
    if php_zend_type_core::ptr_is_absent(reallocBuffer.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    buffer = reallocBuffer as *mut ::core::ffi::c_char;
    index = 0 as size_t;
    while index < mallocSize {
        if *buffer.offset(index as isize) as ::core::ffi::c_int != -13i32 {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                buffer as *mut ::core::ffi::c_void,
            );
            return URI_ERROR_MEMORY_MANAGER_FAULTY;
        }
        index = index.wrapping_add(1);
    }
    *buffer.offset(reallocSize.wrapping_sub(1 as size_t) as isize) = -12i32
        as ::core::ffi::c_char;
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
    buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, mallocSize) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    *buffer.offset(mallocSize.wrapping_sub(1 as size_t) as isize) = -11i32
        as ::core::ffi::c_char;
    (*memory)
        .realloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        buffer as *mut ::core::ffi::c_void,
        0 as size_t,
    );
    buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    buffer = (*memory)
        .realloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, NULL, mallocSize)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    *buffer.offset(mallocSize.wrapping_sub(1 as size_t) as isize) = -10i32
        as ::core::ffi::c_char;
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
    buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    buffer = (*memory)
        .realloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, NULL, 0 as size_t)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(buffer.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
        buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, mallocSize) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    index = 0 as size_t;
    while index < mallocSize {
        *buffer.offset(index as isize) = -9i32 as ::core::ffi::c_char;
        index = index.wrapping_add(1);
    }
    let reallocarrayBuffer: *mut ::core::ffi::c_void = (*memory)
        .reallocarray
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        buffer as *mut ::core::ffi::c_void,
        reallocarrayNmemb,
        reallocarraySize,
    ) as *mut ::core::ffi::c_void;
    if php_zend_type_core::ptr_is_absent(reallocarrayBuffer.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    buffer = reallocarrayBuffer as *mut ::core::ffi::c_char;
    index = 0 as size_t;
    while index < mallocSize {
        if *buffer.offset(index as isize) as ::core::ffi::c_int != -9i32 {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                buffer as *mut ::core::ffi::c_void,
            );
            return URI_ERROR_MEMORY_MANAGER_FAULTY;
        }
        index = index.wrapping_add(1);
    }
    *buffer.offset(reallocarrayTotal.wrapping_sub(1 as size_t) as isize) = -8i32
        as ::core::ffi::c_char;
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
    buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, mallocSize) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    *buffer.offset(mallocSize.wrapping_sub(1 as size_t) as isize) = -7i32
        as ::core::ffi::c_char;
    (*memory)
        .reallocarray
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        buffer as *mut ::core::ffi::c_void,
        0 as size_t,
        reallocarraySize,
    );
    buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, mallocSize) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    *buffer.offset(mallocSize.wrapping_sub(1 as size_t) as isize) = -6i32
        as ::core::ffi::c_char;
    (*memory)
        .reallocarray
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        buffer as *mut ::core::ffi::c_void,
        reallocarrayNmemb,
        0 as size_t,
    );
    buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, mallocSize) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    *buffer.offset(mallocSize.wrapping_sub(1 as size_t) as isize) = -5i32
        as ::core::ffi::c_char;
    (*memory)
        .reallocarray
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        buffer as *mut ::core::ffi::c_void,
        0 as size_t,
        0 as size_t,
    );
    buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    buffer = (*memory)
        .reallocarray
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, NULL, callocNmemb, callocSize)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_ERROR_MEMORY_MANAGER_FAULTY;
    }
    *buffer.offset(callocTotalSize.wrapping_sub(1 as size_t) as isize) = -4i32
        as ::core::ffi::c_char;
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
    buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    buffer = (*memory)
        .reallocarray
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, NULL, 0 as size_t, callocSize)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(buffer.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
        buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    buffer = (*memory)
        .reallocarray
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, NULL, callocNmemb, 0 as size_t)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(buffer.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
        buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    buffer = (*memory)
        .reallocarray
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, NULL, 0 as size_t, 0 as size_t)
        as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_present(buffer.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(memory as *mut UriMemoryManagerStruct, buffer as *mut ::core::ffi::c_void);
        buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if challengeAlignment == URI_TRUE {
        let mut ptr: *mut u128 = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (4 as size_t).wrapping_mul(::core::mem::size_of::<u128>() as size_t),
        ) as *mut u128;
        if php_zend_type_core::ptr_is_present(ptr.is_null()) {
            *ptr.offset(0 as ::core::ffi::c_int as isize) = (0.0 as u128);
            *ptr.offset(1 as ::core::ffi::c_int as isize) = (1.1 as u128);
            *ptr.offset(2 as ::core::ffi::c_int as isize) = (2.2 as u128);
            *ptr.offset(3 as ::core::ffi::c_int as isize) = (3.3 as u128);
            let ptrNew: *mut u128 = (*memory)
                .realloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ptr as *mut ::core::ffi::c_void,
                (8 as size_t)
                    .wrapping_mul(::core::mem::size_of::<u128>() as size_t),
            ) as *mut u128;
            if php_zend_type_core::ptr_is_present(ptrNew.is_null()) {
                ptr = ptrNew;
                *ptr.offset(4 as ::core::ffi::c_int as isize) = (4.4 as u128);
                *ptr.offset(5 as ::core::ffi::c_int as isize) = (5.5 as u128);
                *ptr.offset(6 as ::core::ffi::c_int as isize) = (6.6 as u128);
                *ptr.offset(7 as ::core::ffi::c_int as isize) = (7.7 as u128);
            }
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ptr as *mut ::core::ffi::c_void,
            );
        }
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriTestMemoryManager(
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    return uriTestMemoryManagerEx(memory, URI_FALSE);
}
#[no_mangle]
pub static mut defaultMemoryManager: UriMemoryManager = unsafe {
    UriMemoryManagerStruct {
        malloc: Some(
            uriDefaultMalloc
                as unsafe extern "C" fn(
                    *mut UriMemoryManager,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        calloc: Some(
            uriDefaultCalloc
                as unsafe extern "C" fn(
                    *mut UriMemoryManager,
                    size_t,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        realloc: Some(
            uriDefaultRealloc
                as unsafe extern "C" fn(
                    *mut UriMemoryManager,
                    *mut ::core::ffi::c_void,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        reallocarray: Some(
            uriDefaultReallocarray
                as unsafe extern "C" fn(
                    *mut UriMemoryManager,
                    *mut ::core::ffi::c_void,
                    size_t,
                    size_t,
                ) -> *mut ::core::ffi::c_void,
        ),
        free: Some(
            uriDefaultFree
                as unsafe extern "C" fn(
                    *mut UriMemoryManager,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        userData: NULL,
    }
};
