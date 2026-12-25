
extern "C" {
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn fcntl(__fd: ::core::ffi::c_int, __cmd: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
}
pub type __off_t = ::core::ffi::c_long;
pub type __pid_t = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flock {
    pub l_type: ::core::ffi::c_short,
    pub l_whence: ::core::ffi::c_short,
    pub l_start: __off_t,
    pub l_len: __off_t,
    pub l_pid: __pid_t,
}
pub const F_SETLK64: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const F_SETLKW64: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const F_SETLK: ::core::ffi::c_int = F_SETLK64;
pub const F_SETLKW: ::core::ffi::c_int = F_SETLKW64;
pub const F_RDLCK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const F_WRLCK: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const F_UNLCK: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LOCK_SH: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const LOCK_EX: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const LOCK_UN: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const LOCK_NB: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn php_flock(
    mut fd: ::core::ffi::c_int,
    mut operation: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut flck: flock = flock {
        l_type: 0,
        l_whence: 0,
        l_start: 0,
        l_len: 0,
        l_pid: 0,
    };
    let mut ret: ::core::ffi::c_int = 0;
    flck.l_len = 0 as __off_t;
    flck.l_start = flck.l_len;
    flck.l_whence = SEEK_SET as ::core::ffi::c_short;
    if php_zend_type_core::flags_any_set(operation, LOCK_SH) {
        flck.l_type = F_RDLCK as ::core::ffi::c_short;
    } else if php_zend_type_core::flags_any_set(operation, LOCK_EX) {
        flck.l_type = F_WRLCK as ::core::ffi::c_short;
    } else if php_zend_type_core::flags_any_set(operation, LOCK_UN) {
        flck.l_type = F_UNLCK as ::core::ffi::c_short;
    } else {
        *__errno_location() = EINVAL;
        return -(1 as ::core::ffi::c_int);
    }
    ret = fcntl(
        fd,
        if php_zend_type_core::flags_any_set(operation, LOCK_NB) {
            F_SETLK
        } else {
            F_SETLKW
        },
        &raw mut flck,
    );
    if php_zend_type_core::flags_any_set(operation, LOCK_NB)
        && ret == -(1 as ::core::ffi::c_int)
        && (*__errno_location() == EACCES || *__errno_location() == EAGAIN)
    {
        *__errno_location() = EWOULDBLOCK;
    }
    if ret != -(1 as ::core::ffi::c_int) {
        ret = 0 as ::core::ffi::c_int;
    }
    return ret;
}
pub const EWOULDBLOCK: ::core::ffi::c_int = EAGAIN;
pub const EAGAIN: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const EACCES: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
