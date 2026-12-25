extern "C" {
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn shmctl(
        __shmid: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        __buf: *mut shmid_ds,
    ) -> ::core::ffi::c_int;
    fn shmget(__key: key_t, __size: size_t, __shmflg: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn shmat(
        __shmid: ::core::ffi::c_int,
        __shmaddr: *const ::core::ffi::c_void,
        __shmflg: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn shmdt(__shmaddr: *const ::core::ffi::c_void) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __mode_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __key_t = ::core::ffi::c_int;
pub type __syscall_ulong_t = ::core::ffi::c_ulong;
pub type key_t = __key_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_shared_segment {
    pub size: size_t,
    pub end: size_t,
    pub pos: size_t,
    pub p: *mut ::core::ffi::c_void,
}
pub type zend_shared_segment = _zend_shared_segment;
pub type create_segments_t = Option<
    unsafe extern "C" fn(
        size_t,
        *mut *mut *mut zend_shared_segment,
        *mut ::core::ffi::c_int,
        *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type detach_segment_t =
    Option<unsafe extern "C" fn(*mut zend_shared_segment) -> ::core::ffi::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_shared_memory_handlers {
    pub create_segments: create_segments_t,
    pub detach_segment: detach_segment_t,
    pub segment_type_size: Option<unsafe extern "C" fn() -> size_t>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_shared_segment_shm {
    pub common: zend_shared_segment,
    pub shm_id: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct shmid_ds {
    pub shm_perm: ipc_perm,
    pub shm_segsz: size_t,
    pub shm_atime: __time_t,
    pub shm_dtime: __time_t,
    pub shm_ctime: __time_t,
    pub shm_cpid: __pid_t,
    pub shm_lpid: __pid_t,
    pub shm_nattch: shmatt_t,
    pub __glibc_reserved5: __syscall_ulong_t,
    pub __glibc_reserved6: __syscall_ulong_t,
}
pub type shmatt_t = __syscall_ulong_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ipc_perm {
    pub __key: __key_t,
    pub uid: __uid_t,
    pub gid: __gid_t,
    pub cuid: __uid_t,
    pub cgid: __gid_t,
    pub mode: __mode_t,
    pub __seq: ::core::ffi::c_ushort,
    pub __pad2: ::core::ffi::c_ushort,
    pub __glibc_reserved1: __syscall_ulong_t,
    pub __glibc_reserved2: __syscall_ulong_t,
}
pub const ALLOC_FAILURE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ALLOC_SUCCESS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SHM_R: ::core::ffi::c_int = 0o400 as ::core::ffi::c_int;
pub const SHM_W: ::core::ffi::c_int = 0o200 as ::core::ffi::c_int;
pub const SEG_ALLOC_SIZE_MIN: ::core::ffi::c_int =
    2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
unsafe extern "C" fn create_segments(
    mut requested_size: size_t,
    mut shared_segments_p: *mut *mut *mut zend_shared_segment_shm,
    mut shared_segments_count: *mut ::core::ffi::c_int,
    mut error_in: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut allocate_size: size_t = 0 as size_t;
    let mut remaining_bytes: size_t = 0;
    let mut seg_allocate_size: size_t = 0;
    let mut first_segment_id: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut first_segment_key: key_t = -(1 as key_t);
    let mut sds: shmid_ds = shmid_ds {
        shm_perm: ipc_perm {
            __key: 0,
            uid: 0,
            gid: 0,
            cuid: 0,
            cgid: 0,
            mode: 0,
            __seq: 0,
            __pad2: 0,
            __glibc_reserved1: 0,
            __glibc_reserved2: 0,
        },
        shm_segsz: 0,
        shm_atime: 0,
        shm_dtime: 0,
        shm_ctime: 0,
        shm_cpid: 0,
        shm_lpid: 0,
        shm_nattch: 0,
        __glibc_reserved5: 0,
        __glibc_reserved6: 0,
    };
    let mut shmget_flags: ::core::ffi::c_int = 0;
    let mut shared_segments: *mut zend_shared_segment_shm =
        ::core::ptr::null_mut::<zend_shared_segment_shm>();
    shmget_flags = IPC_CREAT | SHM_R | SHM_W | IPC_EXCL;
    seg_allocate_size = requested_size;
    first_segment_id = shmget(first_segment_key, seg_allocate_size, shmget_flags);
    if (first_segment_id == -(1 as ::core::ffi::c_int)) as ::core::ffi::c_int as ::core::ffi::c_long
        != 0
    {
        seg_allocate_size = SEG_ALLOC_SIZE_MIN as size_t;
        while seg_allocate_size < requested_size.wrapping_div(2 as size_t) {
            seg_allocate_size = seg_allocate_size.wrapping_mul(2 as size_t);
        }
        while seg_allocate_size >= SEG_ALLOC_SIZE_MIN as size_t {
            first_segment_id = shmget(first_segment_key, seg_allocate_size, shmget_flags);
            if first_segment_id != -(1 as ::core::ffi::c_int) {
                break;
            }
            seg_allocate_size >>= 1 as ::core::ffi::c_int;
        }
        if first_segment_id == -(1 as ::core::ffi::c_int) {
            *error_in = b"shmget\0" as *const u8 as *const ::core::ffi::c_char;
            return ALLOC_FAILURE;
        }
    }
    *shared_segments_count = requested_size
        .wrapping_sub(1 as size_t)
        .wrapping_div(seg_allocate_size)
        .wrapping_add(1 as size_t) as ::core::ffi::c_int;
    *shared_segments_p = calloc(
        1 as size_t,
        (*shared_segments_count as size_t)
            .wrapping_mul(::core::mem::size_of::<zend_shared_segment_shm>() as size_t)
            .wrapping_add(
                (::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t)
                    .wrapping_mul(*shared_segments_count as size_t),
            ),
    ) as *mut *mut zend_shared_segment_shm;
    if php_zend_type_core::ptr_is_absent((*shared_segments_p).is_null()) {
        *error_in = b"calloc\0" as *const u8 as *const ::core::ffi::c_char;
        return ALLOC_FAILURE;
    }
    shared_segments = (*shared_segments_p as *mut ::core::ffi::c_char).offset(
        (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
            .wrapping_mul(*shared_segments_count as usize) as isize,
    ) as *mut zend_shared_segment_shm;
    i = 0 as ::core::ffi::c_int;
    while i < *shared_segments_count {
        let ref mut fresh0 = *(*shared_segments_p).offset(i as isize);
        *fresh0 = shared_segments.offset(i as isize);
        i += 1;
    }
    remaining_bytes = requested_size;
    i = 0 as ::core::ffi::c_int;
    while i < *shared_segments_count {
        allocate_size = if remaining_bytes < seg_allocate_size {
            remaining_bytes
        } else {
            seg_allocate_size
        };
        if i != 0 as ::core::ffi::c_int {
            (*shared_segments.offset(i as isize)).shm_id =
                shmget(IPC_PRIVATE, allocate_size, shmget_flags);
        } else {
            (*shared_segments.offset(i as isize)).shm_id = first_segment_id;
        }
        if (*shared_segments.offset(i as isize)).shm_id == -(1 as ::core::ffi::c_int) {
            return ALLOC_FAILURE;
        }
        let ref mut fresh1 = (*shared_segments.offset(i as isize)).common.p;
        *fresh1 = shmat(
            (*shared_segments.offset(i as isize)).shm_id,
            ::core::ptr::null::<::core::ffi::c_void>(),
            0 as ::core::ffi::c_int,
        );
        if (*shared_segments.offset(i as isize)).common.p
            == -(1 as ::core::ffi::c_int) as *mut ::core::ffi::c_void
        {
            *error_in = b"shmat\0" as *const u8 as *const ::core::ffi::c_char;
            shmctl(
                (*shared_segments.offset(i as isize)).shm_id,
                IPC_RMID,
                &raw mut sds,
            );
            return ALLOC_FAILURE;
        }
        shmctl(
            (*shared_segments.offset(i as isize)).shm_id,
            IPC_RMID,
            &raw mut sds,
        );
        (*shared_segments.offset(i as isize)).common.pos = 0 as size_t;
        (*shared_segments.offset(i as isize)).common.size = allocate_size;
        remaining_bytes = remaining_bytes.wrapping_sub(allocate_size);
        i += 1;
    }
    return ALLOC_SUCCESS;
}
unsafe extern "C" fn detach_segment(
    mut shared_segment: *mut zend_shared_segment_shm,
) -> ::core::ffi::c_int {
    shmdt((*shared_segment).common.p);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn segment_type_size() -> size_t {
    return ::core::mem::size_of::<zend_shared_segment_shm>() as size_t;
}
#[no_mangle]
pub static mut zend_alloc_shm_handlers: zend_shared_memory_handlers = unsafe {
    zend_shared_memory_handlers {
        create_segments: ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    size_t,
                    *mut *mut *mut zend_shared_segment_shm,
                    *mut ::core::ffi::c_int,
                    *mut *const ::core::ffi::c_char,
                ) -> ::core::ffi::c_int,
            >,
            create_segments_t,
        >(Some(
            create_segments
                as unsafe extern "C" fn(
                    size_t,
                    *mut *mut *mut zend_shared_segment_shm,
                    *mut ::core::ffi::c_int,
                    *mut *const ::core::ffi::c_char,
                ) -> ::core::ffi::c_int,
        )),
        detach_segment: ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_shared_segment_shm) -> ::core::ffi::c_int>,
            detach_segment_t,
        >(Some(
            detach_segment
                as unsafe extern "C" fn(*mut zend_shared_segment_shm) -> ::core::ffi::c_int,
        )),
        segment_type_size: Some(segment_type_size as unsafe extern "C" fn() -> size_t),
    }
};
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const IPC_CREAT: ::core::ffi::c_int = 0o1000 as ::core::ffi::c_int;
pub const IPC_EXCL: ::core::ffi::c_int = 0o2000 as ::core::ffi::c_int;
pub const IPC_RMID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IPC_PRIVATE: __key_t = 0 as ::core::ffi::c_int;
