extern "C" {
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn zend_error_noreturn(
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    ) -> !;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn shmctl(
        __shmid: ::core::ffi::c_int,
        __cmd: ::core::ffi::c_int,
        __buf: *mut shmid_ds,
    ) -> ::core::ffi::c_int;
    fn shmget(
        __key: key_t,
        __size: size_t,
        __shmflg: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn shmat(
        __shmid: ::core::ffi::c_int,
        __shmaddr: *const ::core::ffi::c_void,
        __shmflg: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn shmdt(__shmaddr: *const ::core::ffi::c_void) -> ::core::ffi::c_int;
}
pub type __int64_t = i64;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __mode_t = ::core::ffi::c_uint;
pub type __pid_t = ::core::ffi::c_int;
pub type __time_t = ::core::ffi::c_long;
pub type __key_t = ::core::ffi::c_int;
pub type __syscall_ulong_t = ::core::ffi::c_ulong;
pub type key_t = __key_t;
pub type size_t = usize;
pub type int64_t = __int64_t;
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
pub type zend_long = int64_t;
pub const SHM_R: ::core::ffi::c_int = 0o400 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub const E_CORE_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_long;
pub const IPC_CREAT: ::core::ffi::c_int = 0o1000 as ::core::ffi::c_int;
pub const IPC_RMID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const IPC_PRIVATE: __key_t = 0 as ::core::ffi::c_int;
pub const SHM_A: ::core::ffi::c_int = 0o222 as ::core::ffi::c_int;
unsafe extern "C" fn apc_shm_create(mut size: size_t) -> ::core::ffi::c_int {
    let mut shmid: ::core::ffi::c_int = 0;
    let mut oflag: ::core::ffi::c_int = 0;
    let mut key: key_t = IPC_PRIVATE;
    oflag = IPC_CREAT | SHM_R | SHM_A;
    shmid = shmget(key, size, oflag);
    if shmid < 0 as ::core::ffi::c_int {
        zend_error_noreturn(
            E_CORE_ERROR,
            b"apc_shm_create: shmget(%ld, %zu, %d) failed: %s. It is possible that the chosen SHM segment size is higher than the operation system allows. Linux has usually a default limit of 32MB per segment.\0"
                as *const u8 as *const ::core::ffi::c_char,
            key as ::core::ffi::c_long,
            size,
            oflag,
            strerror(*__errno_location()),
        );
    }
    return shmid;
}
unsafe extern "C" fn apc_shm_destroy(mut shmid: ::core::ffi::c_int) {
    shmctl(shmid, IPC_RMID, ::core::ptr::null_mut::<shmid_ds>());
}
#[no_mangle]
pub unsafe extern "C" fn apc_shm_attach(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut shmaddr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    let mut shmid: ::core::ffi::c_int = apc_shm_create(size);
    shmaddr = shmat(
        shmid,
        ::core::ptr::null::<::core::ffi::c_void>(),
        0 as ::core::ffi::c_int,
    );
    if shmaddr as zend_long == -(1 as ::core::ffi::c_int) as zend_long {
        zend_error_noreturn(
            E_CORE_ERROR,
            b"apc_shm_attach: shmat failed:\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    apc_shm_destroy(shmid);
    return shmaddr;
}
#[no_mangle]
pub unsafe extern "C" fn apc_shm_detach(mut shmaddr: *mut ::core::ffi::c_void) {
    if shmdt(shmaddr) < 0 as ::core::ffi::c_int {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"apc_shm_detach: shmdt failed:\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
