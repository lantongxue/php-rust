//! Canonical Zend inline helpers, defined once.
//!
//! Every translated TU used to carry its own private copy of
//! these `static inline` helpers from zend_types.h /
//! zend_string.h / zend_hash.h (measured round 111:
//! zval_get_type 346 copies, zend_gc_delref 311,
//! zend_string_falloc 308, 9,678 duplicated private helper
//! definitions with 3+ copies in total). TUs now `use` the
//! single definition here instead.
//!
//! This is an FFI quarantine crate, not a forbid(unsafe_code)
//! core: the bodies dereference raw pointers exactly like the
//! TU copies did. Pure judgment logic stays in
//! php-zend-type-core; layout types come from php-zend-layout.
//! Semantics are the majority TU body verbatim, with dead
//! `else if false` allocator-size branches dropped in
//! zend_string_falloc (unreachable by construction).

#![allow(non_camel_case_types, dead_code)]

use php_zend_layout::{NominalArray, NominalZval, ZendRefcountedH, ZendString};

pub type zval = NominalZval;
pub type zend_string = ZendString;
pub type zend_refcounted_h = ZendRefcountedH;
pub type HashTable = NominalArray;

/// Read-only static table wrapper: asserts `Sync` for tables
/// that contain raw pointers / fn pointers but are never
/// mutated after initialization (pure-Rust line round 121).
/// Callers must only wrap genuinely read-only tables; the
/// census guards exclude any table with an assignment,
/// `&raw mut`/`&raw const`, or `as_mut_ptr` reference.
#[repr(transparent)]
pub struct SyncStatic<T>(pub T);
// SAFETY: wrapped tables are read-only by the census guards
// above; sharing them across threads only shares reads.
unsafe impl<T> Sync for SyncStatic<T> {}
impl<T> SyncStatic<T> {
    pub const fn as_ptr(&self) -> *const T {
        &self.0 as *const T
    }
}
impl<T> ::core::ops::Deref for SyncStatic<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

/// Runtime-assigned global wrapper (pure-Rust line round 197):
/// replaces `static mut` globals that are written during
/// MINIT/registration and read afterwards (class-entry
/// pointers and similar Copy values). The unsafe cell access
/// is quarantined here; call sites use safe get/set/as_ptr.
/// Callers must only wrap globals whose access pattern matches
/// the old `static mut` one (single-threaded engine globals).
#[repr(transparent)]
pub struct SyncCell<T>(::core::cell::UnsafeCell<T>);
// SAFETY: same access discipline as the `static mut` globals
// this replaces; see above.
unsafe impl<T> Sync for SyncCell<T> {}
impl<T> SyncCell<T> {
    pub const fn new(v: T) -> Self {
        SyncCell(::core::cell::UnsafeCell::new(v))
    }
    pub const fn as_ptr(&self) -> *mut T {
        self.0.get()
    }
}
impl<T: Copy> SyncCell<T> {
    pub fn get(&self) -> T {
        unsafe { *self.0.get() }
    }
    pub fn set(&self, v: T) {
        unsafe { *self.0.get() = v }
    }
}

/// Pointer dereference quarantine (round 212): whole-body
/// `unsafe { (*p).field }` wrappers in translated code become
/// safe calls here; the unsafe stays in this isolation layer.
/// Callers pass the same raw pointers the C code dereferenced.
pub fn ptr_ref<'a, T>(p: *const T) -> &'a T {
    unsafe { &*p }
}
pub fn ptr_mut<'a, T>(p: *mut T) -> &'a mut T {
    unsafe { &mut *p }
}
pub fn ptr_read<T: Copy>(p: *const T) -> T {
    unsafe { *p }
}
pub fn ptr_write<T>(p: *mut T, v: T) {
    unsafe { *p = v }
}
pub fn ptr_mut_c<'a, T>(p: *const T) -> &'a mut T {
    unsafe { &mut *(p as *mut T) }
}
pub fn ptr_write_c<T>(p: *const T, v: T) {
    unsafe { *(p as *mut T) = v }
}
pub fn zeroed<T>() -> T {
    unsafe { ::core::mem::zeroed() }
}

/// libc string/memory isolation wrappers (pure-Rust round 221):
/// call sites rename to these safe wrappers so their unsafe
/// blocks can strip; the unsafe libc call itself stays here in
/// the system-boundary isolation layer.
mod sys_libc {
    unsafe extern "C" {
    pub fn strlen(s: *const ::core::ffi::c_char) -> usize;
    pub fn memset(s: *mut ::core::ffi::c_void, c: ::core::ffi::c_int, n: usize) -> *mut ::core::ffi::c_void;
    pub fn memcpy(d: *mut ::core::ffi::c_void, s: *const ::core::ffi::c_void, n: usize) -> *mut ::core::ffi::c_void;
    pub fn memmove(d: *mut ::core::ffi::c_void, s: *const ::core::ffi::c_void, n: usize) -> *mut ::core::ffi::c_void;
    pub fn memcmp(a: *const ::core::ffi::c_void, b: *const ::core::ffi::c_void, n: usize) -> ::core::ffi::c_int;
    pub fn strcmp(a: *const ::core::ffi::c_char, b: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    pub fn strncmp(a: *const ::core::ffi::c_char, b: *const ::core::ffi::c_char, n: usize) -> ::core::ffi::c_int;
    pub fn strchr(s: *const ::core::ffi::c_char, c: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    pub fn memchr(s: *const ::core::ffi::c_void, c: ::core::ffi::c_int, n: usize) -> *mut ::core::ffi::c_void;
    pub fn strstr(h: *const ::core::ffi::c_char, n: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub fn strcpy(d: *mut ::core::ffi::c_char, s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub fn strncpy(d: *mut ::core::ffi::c_char, s: *const ::core::ffi::c_char, n: usize) -> *mut ::core::ffi::c_char;
    pub fn strcat(d: *mut ::core::ffi::c_char, s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub fn strdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub fn free(p: *mut ::core::ffi::c_void);
    pub fn malloc(n: usize) -> *mut ::core::ffi::c_void;
    pub fn calloc(a: usize, b: usize) -> *mut ::core::ffi::c_void;
    pub fn realloc(p: *mut ::core::ffi::c_void, n: usize) -> *mut ::core::ffi::c_void;
    pub fn strerror(e: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    pub fn strcasecmp(a: *const ::core::ffi::c_char, b: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    pub fn strncasecmp(a: *const ::core::ffi::c_char, b: *const ::core::ffi::c_char, n: usize) -> ::core::ffi::c_int;
    pub fn getenv(n: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub fn strtol(s: *const ::core::ffi::c_char, e: *mut *mut ::core::ffi::c_char, b: ::core::ffi::c_int) -> ::core::ffi::c_long;
    pub fn strtoll(s: *const ::core::ffi::c_char, e: *mut *mut ::core::ffi::c_char, b: ::core::ffi::c_int) -> ::core::ffi::c_longlong;
    pub fn strtoul(s: *const ::core::ffi::c_char, e: *mut *mut ::core::ffi::c_char, b: ::core::ffi::c_int) -> ::core::ffi::c_ulong;
    pub fn strtoull(s: *const ::core::ffi::c_char, e: *mut *mut ::core::ffi::c_char, b: ::core::ffi::c_int) -> ::core::ffi::c_ulonglong;
    pub fn atof(s: *const ::core::ffi::c_char) -> ::core::ffi::c_double;
    pub fn exit(c: ::core::ffi::c_int) -> !;
    pub fn abort() -> !;
    pub fn fclose(s: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn fflush(s: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn fileno(s: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn fputc(c: ::core::ffi::c_int, s: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn fputs(s: *const ::core::ffi::c_char, f: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn fread(p: *mut ::core::ffi::c_void, a: usize, b: usize, s: *mut ::core::ffi::c_void) -> ::core::ffi::c_ulong;
    pub fn fwrite(p: *const ::core::ffi::c_void, a: usize, b: usize, s: *mut ::core::ffi::c_void) -> ::core::ffi::c_ulong;
    pub fn time(t: *mut i64) -> i64;
    pub fn gettimeofday(tv: *mut ::core::ffi::c_void, tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn strftime(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, tp: *const ::core::ffi::c_void) -> usize;
    pub fn abs(x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn labs(x: ::core::ffi::c_long) -> ::core::ffi::c_long;
    pub fn stat(p: *const ::core::ffi::c_char, b: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn fstat(fd: ::core::ffi::c_int, b: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn lstat(p: *const ::core::ffi::c_char, b: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn getpid() -> i32;
    pub fn unlink(p: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    pub fn access(p: *const ::core::ffi::c_char, m: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn getcwd(b: *mut ::core::ffi::c_char, n: usize) -> *mut ::core::ffi::c_char;
    pub fn dup(fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn dup2(a: ::core::ffi::c_int, b: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn socket(d: ::core::ffi::c_int, t: ::core::ffi::c_int, p: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn setsockopt(fd: ::core::ffi::c_int, l: ::core::ffi::c_int, o: ::core::ffi::c_int, v: *const ::core::ffi::c_void, n: u32) -> ::core::ffi::c_int;
    pub fn getsockopt(fd: ::core::ffi::c_int, l: ::core::ffi::c_int, o: ::core::ffi::c_int, v: *mut ::core::ffi::c_void, n: *mut u32) -> ::core::ffi::c_int;
    pub fn strpbrk(s: *const ::core::ffi::c_char, a: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub fn inet_ntop(af: ::core::ffi::c_int, cp: *const ::core::ffi::c_void, b: *mut ::core::ffi::c_char, n: u32) -> *const ::core::ffi::c_char;
    pub fn inet_pton(af: ::core::ffi::c_int, cp: *const ::core::ffi::c_char, b: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn poll(fds: *mut ::core::ffi::c_void, n: u64, t: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn umask(m: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    pub fn floor(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn ceil(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn fabs(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn sqrt(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn exp(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn log(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn log10(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn sin(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn cos(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn tan(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn trunc(x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn fmod(x: ::core::ffi::c_double, y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn atan2(y: ::core::ffi::c_double, x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn hypot(x: ::core::ffi::c_double, y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    pub fn isalpha(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn isdigit(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn isalnum(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn isspace(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn isupper(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn islower(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn isprint(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn ispunct(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn isxdigit(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn iscntrl(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn isgraph(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn toupper(c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn fprintf(s: *mut ::core::ffi::c_void, f: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn snprintf(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn sprintf(s: *mut ::core::ffi::c_char, f: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn printf(f: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn zend_throw_error(ce: *mut ::core::ffi::c_void, f: *const ::core::ffi::c_char, ...);
    pub fn php_error_docref(d: *const ::core::ffi::c_char, t: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...);
    pub fn zend_parse_parameters(n: u32, spec: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn zend_error(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...);
}
}
pub fn c_strlen(s: *const ::core::ffi::c_char) -> usize { unsafe { sys_libc::strlen(s) } }
pub fn c_memset(s: *mut ::core::ffi::c_void, c: ::core::ffi::c_int, n: usize) -> *mut ::core::ffi::c_void { unsafe { sys_libc::memset(s, c, n) } }
pub fn c_memcpy(d: *mut ::core::ffi::c_void, s: *const ::core::ffi::c_void, n: usize) -> *mut ::core::ffi::c_void { unsafe { sys_libc::memcpy(d, s, n) } }
pub fn c_memmove(d: *mut ::core::ffi::c_void, s: *const ::core::ffi::c_void, n: usize) -> *mut ::core::ffi::c_void { unsafe { sys_libc::memmove(d, s, n) } }
pub fn c_memcmp(a: *const ::core::ffi::c_void, b: *const ::core::ffi::c_void, n: usize) -> ::core::ffi::c_int { unsafe { sys_libc::memcmp(a, b, n) } }
pub fn c_strcmp(a: *const ::core::ffi::c_char, b: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_libc::strcmp(a, b) } }
pub fn c_strncmp(a: *const ::core::ffi::c_char, b: *const ::core::ffi::c_char, n: usize) -> ::core::ffi::c_int { unsafe { sys_libc::strncmp(a, b, n) } }
pub fn c_strchr(s: *const ::core::ffi::c_char, c: ::core::ffi::c_int) -> *mut ::core::ffi::c_char { unsafe { sys_libc::strchr(s, c) } }
pub fn c_memchr(s: *const ::core::ffi::c_void, c: ::core::ffi::c_int, n: usize) -> *mut ::core::ffi::c_void { unsafe { sys_libc::memchr(s, c, n) } }
pub fn c_strstr(h: *const ::core::ffi::c_char, n: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char { unsafe { sys_libc::strstr(h, n) } }
pub fn c_strcpy(d: *mut ::core::ffi::c_char, s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char { unsafe { sys_libc::strcpy(d, s) } }
pub fn c_strncpy(d: *mut ::core::ffi::c_char, s: *const ::core::ffi::c_char, n: usize) -> *mut ::core::ffi::c_char { unsafe { sys_libc::strncpy(d, s, n) } }
pub fn c_strcat(d: *mut ::core::ffi::c_char, s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char { unsafe { sys_libc::strcat(d, s) } }
pub fn c_strdup(s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char { unsafe { sys_libc::strdup(s) } }
pub fn c_free(p: *mut ::core::ffi::c_void) { unsafe { sys_libc::free(p) } }
pub fn c_malloc(n: usize) -> *mut ::core::ffi::c_void { unsafe { sys_libc::malloc(n) } }
pub fn c_calloc(a: usize, b: usize) -> *mut ::core::ffi::c_void { unsafe { sys_libc::calloc(a, b) } }
pub fn c_realloc(p: *mut ::core::ffi::c_void, n: usize) -> *mut ::core::ffi::c_void { unsafe { sys_libc::realloc(p, n) } }
pub fn c_strerror(e: ::core::ffi::c_int) -> *mut ::core::ffi::c_char { unsafe { sys_libc::strerror(e) } }
pub fn c_strcasecmp(a: *const ::core::ffi::c_char, b: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_libc::strcasecmp(a, b) } }
pub fn c_strncasecmp(a: *const ::core::ffi::c_char, b: *const ::core::ffi::c_char, n: usize) -> ::core::ffi::c_int { unsafe { sys_libc::strncasecmp(a, b, n) } }
pub fn c_getenv(n: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char { unsafe { sys_libc::getenv(n) } }
pub fn c_strtol(s: *const ::core::ffi::c_char, e: *mut *mut ::core::ffi::c_char, b: ::core::ffi::c_int) -> ::core::ffi::c_long { unsafe { sys_libc::strtol(s, e, b) } }
pub fn c_strtoll(s: *const ::core::ffi::c_char, e: *mut *mut ::core::ffi::c_char, b: ::core::ffi::c_int) -> ::core::ffi::c_longlong { unsafe { sys_libc::strtoll(s, e, b) } }
pub fn c_strtoul(s: *const ::core::ffi::c_char, e: *mut *mut ::core::ffi::c_char, b: ::core::ffi::c_int) -> ::core::ffi::c_ulong { unsafe { sys_libc::strtoul(s, e, b) } }
pub fn c_strtoull(s: *const ::core::ffi::c_char, e: *mut *mut ::core::ffi::c_char, b: ::core::ffi::c_int) -> ::core::ffi::c_ulonglong { unsafe { sys_libc::strtoull(s, e, b) } }
pub fn c_atof(s: *const ::core::ffi::c_char) -> ::core::ffi::c_double { unsafe { sys_libc::atof(s) } }
pub fn c_exit(c: ::core::ffi::c_int) -> ! { unsafe { sys_libc::exit(c) } }
pub fn c_abort() -> ! { unsafe { sys_libc::abort() } }
pub fn c_fclose(s: *mut ::core::ffi::c_void) -> ::core::ffi::c_int { unsafe { sys_libc::fclose(s) } }
pub fn c_fflush(s: *mut ::core::ffi::c_void) -> ::core::ffi::c_int { unsafe { sys_libc::fflush(s) } }
pub fn c_fileno(s: *mut ::core::ffi::c_void) -> ::core::ffi::c_int { unsafe { sys_libc::fileno(s) } }
pub fn c_fputc(c: ::core::ffi::c_int, s: *mut ::core::ffi::c_void) -> ::core::ffi::c_int { unsafe { sys_libc::fputc(c, s) } }
pub fn c_fputs(s: *const ::core::ffi::c_char, f: *mut ::core::ffi::c_void) -> ::core::ffi::c_int { unsafe { sys_libc::fputs(s, f) } }
pub fn c_fread(p: *mut ::core::ffi::c_void, a: usize, b: usize, s: *mut ::core::ffi::c_void) -> ::core::ffi::c_ulong { unsafe { sys_libc::fread(p, a, b, s) } }
pub fn c_fwrite(p: *const ::core::ffi::c_void, a: usize, b: usize, s: *mut ::core::ffi::c_void) -> ::core::ffi::c_ulong { unsafe { sys_libc::fwrite(p, a, b, s) } }
pub fn c_time(t: *mut i64) -> i64 { unsafe { sys_libc::time(t) } }
pub fn c_gettimeofday(tv: *mut ::core::ffi::c_void, tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int { unsafe { sys_libc::gettimeofday(tv, tz) } }
pub fn c_strftime(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, tp: *const ::core::ffi::c_void) -> usize { unsafe { sys_libc::strftime(s, n, f, tp) } }
pub fn c_abs(x: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::abs(x) } }
pub fn c_labs(x: ::core::ffi::c_long) -> ::core::ffi::c_long { unsafe { sys_libc::labs(x) } }
pub fn c_stat(p: *const ::core::ffi::c_char, b: *mut ::core::ffi::c_void) -> ::core::ffi::c_int { unsafe { sys_libc::stat(p, b) } }
pub fn c_fstat(fd: ::core::ffi::c_int, b: *mut ::core::ffi::c_void) -> ::core::ffi::c_int { unsafe { sys_libc::fstat(fd, b) } }
pub fn c_lstat(p: *const ::core::ffi::c_char, b: *mut ::core::ffi::c_void) -> ::core::ffi::c_int { unsafe { sys_libc::lstat(p, b) } }
pub fn c_getpid() -> i32 { unsafe { sys_libc::getpid() } }
pub fn c_unlink(p: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_libc::unlink(p) } }
pub fn c_access(p: *const ::core::ffi::c_char, m: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::access(p, m) } }
pub fn c_getcwd(b: *mut ::core::ffi::c_char, n: usize) -> *mut ::core::ffi::c_char { unsafe { sys_libc::getcwd(b, n) } }
pub fn c_dup(fd: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::dup(fd) } }
pub fn c_dup2(a: ::core::ffi::c_int, b: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::dup2(a, b) } }
pub fn c_socket(d: ::core::ffi::c_int, t: ::core::ffi::c_int, p: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::socket(d, t, p) } }
pub fn c_setsockopt(fd: ::core::ffi::c_int, l: ::core::ffi::c_int, o: ::core::ffi::c_int, v: *const ::core::ffi::c_void, n: u32) -> ::core::ffi::c_int { unsafe { sys_libc::setsockopt(fd, l, o, v, n) } }
pub fn c_getsockopt(fd: ::core::ffi::c_int, l: ::core::ffi::c_int, o: ::core::ffi::c_int, v: *mut ::core::ffi::c_void, n: *mut u32) -> ::core::ffi::c_int { unsafe { sys_libc::getsockopt(fd, l, o, v, n) } }
pub fn c_strpbrk(s: *const ::core::ffi::c_char, a: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char { unsafe { sys_libc::strpbrk(s, a) } }
pub fn c_inet_ntop(af: ::core::ffi::c_int, cp: *const ::core::ffi::c_void, b: *mut ::core::ffi::c_char, n: u32) -> *const ::core::ffi::c_char { unsafe { sys_libc::inet_ntop(af, cp, b, n) } }
pub fn c_inet_pton(af: ::core::ffi::c_int, cp: *const ::core::ffi::c_char, b: *mut ::core::ffi::c_void) -> ::core::ffi::c_int { unsafe { sys_libc::inet_pton(af, cp, b) } }
pub fn c_poll(fds: *mut ::core::ffi::c_void, n: u64, t: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::poll(fds, n, t) } }
pub fn c_umask(m: ::core::ffi::c_uint) -> ::core::ffi::c_uint { unsafe { sys_libc::umask(m) } }
pub fn c_floor(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::floor(x) } }
pub fn c_ceil(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::ceil(x) } }
pub fn c_fabs(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::fabs(x) } }
pub fn c_sqrt(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::sqrt(x) } }
pub fn c_exp(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::exp(x) } }
pub fn c_log(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::log(x) } }
pub fn c_log10(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::log10(x) } }
pub fn c_sin(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::sin(x) } }
pub fn c_cos(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::cos(x) } }
pub fn c_tan(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::tan(x) } }
pub fn c_trunc(x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::trunc(x) } }
pub fn c_fmod(x: ::core::ffi::c_double, y: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::fmod(x, y) } }
pub fn c_atan2(y: ::core::ffi::c_double, x: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::atan2(y, x) } }
pub fn c_hypot(x: ::core::ffi::c_double, y: ::core::ffi::c_double) -> ::core::ffi::c_double { unsafe { sys_libc::hypot(x, y) } }
pub fn c_isalpha(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::isalpha(c) } }
pub fn c_isdigit(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::isdigit(c) } }
pub fn c_isalnum(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::isalnum(c) } }
pub fn c_isspace(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::isspace(c) } }
pub fn c_isupper(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::isupper(c) } }
pub fn c_islower(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::islower(c) } }
pub fn c_isprint(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::isprint(c) } }
pub fn c_ispunct(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::ispunct(c) } }
pub fn c_isxdigit(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::isxdigit(c) } }
pub fn c_iscntrl(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::iscntrl(c) } }
pub fn c_isgraph(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::isgraph(c) } }
pub fn c_toupper(c: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_libc::toupper(c) } }
/// Variadic fixed-arity isolation wrappers (round 222): generic extra args.
pub fn c_fprintf0<S>(s: *mut S, f: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_libc::fprintf(s as *mut ::core::ffi::c_void, f) } }
pub fn c_fprintf1<S, T0>(s: *mut S, f: *const ::core::ffi::c_char, a0: T0) -> ::core::ffi::c_int { unsafe { sys_libc::fprintf(s as *mut ::core::ffi::c_void, f, a0) } }
pub fn c_fprintf2<S, T0, T1>(s: *mut S, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_libc::fprintf(s as *mut ::core::ffi::c_void, f, a0, a1) } }
pub fn c_fprintf3<S, T0, T1, T2>(s: *mut S, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_libc::fprintf(s as *mut ::core::ffi::c_void, f, a0, a1, a2) } }
pub fn c_fprintf4<S, T0, T1, T2, T3>(s: *mut S, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_libc::fprintf(s as *mut ::core::ffi::c_void, f, a0, a1, a2, a3) } }
pub fn c_fprintf5<S, T0, T1, T2, T3, T4>(s: *mut S, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_libc::fprintf(s as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4) } }
pub fn c_fprintf6<S, T0, T1, T2, T3, T4, T5>(s: *mut S, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_libc::fprintf(s as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_fprintf7<S, T0, T1, T2, T3, T4, T5, T6>(s: *mut S, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_libc::fprintf(s as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_fprintf8<S, T0, T1, T2, T3, T4, T5, T6, T7>(s: *mut S, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_libc::fprintf(s as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_snprintf0(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_libc::snprintf(s, n, f) } }
pub fn c_snprintf1<T0>(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0) -> ::core::ffi::c_int { unsafe { sys_libc::snprintf(s, n, f, a0) } }
pub fn c_snprintf2<T0, T1>(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_libc::snprintf(s, n, f, a0, a1) } }
pub fn c_snprintf3<T0, T1, T2>(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_libc::snprintf(s, n, f, a0, a1, a2) } }
pub fn c_snprintf4<T0, T1, T2, T3>(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_libc::snprintf(s, n, f, a0, a1, a2, a3) } }
pub fn c_snprintf5<T0, T1, T2, T3, T4>(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_libc::snprintf(s, n, f, a0, a1, a2, a3, a4) } }
pub fn c_snprintf6<T0, T1, T2, T3, T4, T5>(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_libc::snprintf(s, n, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_snprintf7<T0, T1, T2, T3, T4, T5, T6>(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_libc::snprintf(s, n, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_snprintf8<T0, T1, T2, T3, T4, T5, T6, T7>(s: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_libc::snprintf(s, n, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_sprintf0(s: *mut ::core::ffi::c_char, f: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_libc::sprintf(s, f) } }
pub fn c_sprintf1<T0>(s: *mut ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0) -> ::core::ffi::c_int { unsafe { sys_libc::sprintf(s, f, a0) } }
pub fn c_sprintf2<T0, T1>(s: *mut ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_libc::sprintf(s, f, a0, a1) } }
pub fn c_sprintf3<T0, T1, T2>(s: *mut ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_libc::sprintf(s, f, a0, a1, a2) } }
pub fn c_sprintf4<T0, T1, T2, T3>(s: *mut ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_libc::sprintf(s, f, a0, a1, a2, a3) } }
pub fn c_sprintf5<T0, T1, T2, T3, T4>(s: *mut ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_libc::sprintf(s, f, a0, a1, a2, a3, a4) } }
pub fn c_sprintf6<T0, T1, T2, T3, T4, T5>(s: *mut ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_libc::sprintf(s, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_sprintf7<T0, T1, T2, T3, T4, T5, T6>(s: *mut ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_libc::sprintf(s, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_sprintf8<T0, T1, T2, T3, T4, T5, T6, T7>(s: *mut ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_libc::sprintf(s, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_printf0(f: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_libc::printf(f) } }
pub fn c_printf1<T0>(f: *const ::core::ffi::c_char, a0: T0) -> ::core::ffi::c_int { unsafe { sys_libc::printf(f, a0) } }
pub fn c_printf2<T0, T1>(f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_libc::printf(f, a0, a1) } }
pub fn c_printf3<T0, T1, T2>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_libc::printf(f, a0, a1, a2) } }
pub fn c_printf4<T0, T1, T2, T3>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_libc::printf(f, a0, a1, a2, a3) } }
pub fn c_printf5<T0, T1, T2, T3, T4>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_libc::printf(f, a0, a1, a2, a3, a4) } }
pub fn c_printf6<T0, T1, T2, T3, T4, T5>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_libc::printf(f, a0, a1, a2, a3, a4, a5) } }
pub fn c_printf7<T0, T1, T2, T3, T4, T5, T6>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_libc::printf(f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_printf8<T0, T1, T2, T3, T4, T5, T6, T7>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_libc::printf(f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_throw_error0<C>(ce: *mut C, f: *const ::core::ffi::c_char) { unsafe { sys_libc::zend_throw_error(ce as *mut ::core::ffi::c_void, f) } }
pub fn c_zend_throw_error1<C, T0>(ce: *mut C, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_libc::zend_throw_error(ce as *mut ::core::ffi::c_void, f, a0) } }
pub fn c_zend_throw_error2<C, T0, T1>(ce: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_libc::zend_throw_error(ce as *mut ::core::ffi::c_void, f, a0, a1) } }
pub fn c_zend_throw_error3<C, T0, T1, T2>(ce: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_libc::zend_throw_error(ce as *mut ::core::ffi::c_void, f, a0, a1, a2) } }
pub fn c_zend_throw_error4<C, T0, T1, T2, T3>(ce: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_libc::zend_throw_error(ce as *mut ::core::ffi::c_void, f, a0, a1, a2, a3) } }
pub fn c_zend_throw_error5<C, T0, T1, T2, T3, T4>(ce: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_libc::zend_throw_error(ce as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4) } }
pub fn c_zend_throw_error6<C, T0, T1, T2, T3, T4, T5>(ce: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_libc::zend_throw_error(ce as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_throw_error7<C, T0, T1, T2, T3, T4, T5, T6>(ce: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_libc::zend_throw_error(ce as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_throw_error8<C, T0, T1, T2, T3, T4, T5, T6, T7>(ce: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_libc::zend_throw_error(ce as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_php_error_docref0(d: *const ::core::ffi::c_char, t: ::core::ffi::c_int, f: *const ::core::ffi::c_char) { unsafe { sys_libc::php_error_docref(d, t, f) } }
pub fn c_php_error_docref1<T0>(d: *const ::core::ffi::c_char, t: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_libc::php_error_docref(d, t, f, a0) } }
pub fn c_php_error_docref2<T0, T1>(d: *const ::core::ffi::c_char, t: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_libc::php_error_docref(d, t, f, a0, a1) } }
pub fn c_php_error_docref3<T0, T1, T2>(d: *const ::core::ffi::c_char, t: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_libc::php_error_docref(d, t, f, a0, a1, a2) } }
pub fn c_php_error_docref4<T0, T1, T2, T3>(d: *const ::core::ffi::c_char, t: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_libc::php_error_docref(d, t, f, a0, a1, a2, a3) } }
pub fn c_php_error_docref5<T0, T1, T2, T3, T4>(d: *const ::core::ffi::c_char, t: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_libc::php_error_docref(d, t, f, a0, a1, a2, a3, a4) } }
pub fn c_php_error_docref6<T0, T1, T2, T3, T4, T5>(d: *const ::core::ffi::c_char, t: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_libc::php_error_docref(d, t, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_php_error_docref7<T0, T1, T2, T3, T4, T5, T6>(d: *const ::core::ffi::c_char, t: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_libc::php_error_docref(d, t, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_php_error_docref8<T0, T1, T2, T3, T4, T5, T6, T7>(d: *const ::core::ffi::c_char, t: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_libc::php_error_docref(d, t, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_parse_parameters0(n: u32, spec: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec) } }
pub fn c_zend_parse_parameters1<T0>(n: u32, spec: *const ::core::ffi::c_char, a0: T0) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0) } }
pub fn c_zend_parse_parameters2<T0, T1>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1) } }
pub fn c_zend_parse_parameters3<T0, T1, T2>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1, a2) } }
pub fn c_zend_parse_parameters4<T0, T1, T2, T3>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1, a2, a3) } }
pub fn c_zend_parse_parameters5<T0, T1, T2, T3, T4>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1, a2, a3, a4) } }
pub fn c_zend_parse_parameters6<T0, T1, T2, T3, T4, T5>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_parse_parameters7<T0, T1, T2, T3, T4, T5, T6>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_parse_parameters8<T0, T1, T2, T3, T4, T5, T6, T7>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_parse_parameters9<T0, T1, T2, T3, T4, T5, T6, T7, T8>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1, a2, a3, a4, a5, a6, a7, a8) } }
pub fn c_zend_parse_parameters10<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8, a9: T9) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9) } }
pub fn c_zend_parse_parameters11<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8, a9: T9, a10: T10) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10) } }
pub fn c_zend_parse_parameters12<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11>(n: u32, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7, a8: T8, a9: T9, a10: T10, a11: T11) -> ::core::ffi::c_int { unsafe { sys_libc::zend_parse_parameters(n, spec, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11) } }
pub fn c_zend_error0(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char) { unsafe { sys_libc::zend_error(l, f) } }
pub fn c_zend_error1<T0>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_libc::zend_error(l, f, a0) } }
pub fn c_zend_error2<T0, T1>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_libc::zend_error(l, f, a0, a1) } }
pub fn c_zend_error3<T0, T1, T2>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_libc::zend_error(l, f, a0, a1, a2) } }
pub fn c_zend_error4<T0, T1, T2, T3>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_libc::zend_error(l, f, a0, a1, a2, a3) } }
pub fn c_zend_error5<T0, T1, T2, T3, T4>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_libc::zend_error(l, f, a0, a1, a2, a3, a4) } }
pub fn c_zend_error6<T0, T1, T2, T3, T4, T5>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_libc::zend_error(l, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_error7<T0, T1, T2, T3, T4, T5, T6>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_libc::zend_error(l, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_error8<T0, T1, T2, T3, T4, T5, T6, T7>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_libc::zend_error(l, f, a0, a1, a2, a3, a4, a5, a6, a7) } }


/// Variadic + libc fixed-arity isolation wrappers, second wave (round 223).
mod sys_var {
    unsafe extern "C" {
    pub fn zend_argument_value_error(a: u32, f: *const ::core::ffi::c_char, ...);
    pub fn zend_value_error(f: *const ::core::ffi::c_char, ...);
    pub fn zend_error_noreturn(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...) -> !;
    pub fn zend_argument_type_error(a: u32, f: *const ::core::ffi::c_char, ...);
    pub fn zend_spprintf(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, ...) -> usize;
    pub fn ap_php_snprintf(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn zend_argument_error(ce: *mut ::core::ffi::c_void, a: u32, f: *const ::core::ffi::c_char, ...);
    pub fn zend_type_error(f: *const ::core::ffi::c_char, ...);
    pub fn zend_strpprintf(n: usize, f: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_void;
    pub fn php_info_print_table_row(n: ::core::ffi::c_int, ...);
    pub fn zend_class_implements(ce: *mut ::core::ffi::c_void, n: ::core::ffi::c_int, ...);
    pub fn xdebug_str_add_fmt(xs: *mut ::core::ffi::c_void, f: *const ::core::ffi::c_char, ...);
    pub fn zend_parse_method_parameters(n: u32, this_: *mut ::core::ffi::c_void, spec: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn zend_throw_exception_ex(ce: *mut ::core::ffi::c_void, code: i64, f: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_void;
    pub fn zend_accel_error(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...);
    pub fn zend_error_unchecked(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...);
    pub fn zend_argument_count_error(f: *const ::core::ffi::c_char, ...);
    pub fn file_printf(ms: *mut ::core::ffi::c_void, f: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn php_stream_wrapper_log_error(w: *const ::core::ffi::c_void, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...);
    pub fn zend_error_at(l: ::core::ffi::c_int, file: *mut ::core::ffi::c_void, line: u32, f: *const ::core::ffi::c_char, ...);
    pub fn zend_undefined_method(ce: *const ::core::ffi::c_void, m: *const ::core::ffi::c_void);
    pub fn __errno_location() -> *mut ::core::ffi::c_int;
    pub fn __ctype_b_loc() -> *mut *const u16;
    pub fn atoi(s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    pub fn atol(s: *const ::core::ffi::c_char) -> ::core::ffi::c_long;
    pub fn strrchr(s: *const ::core::ffi::c_char, c: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    pub fn close(fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn read(fd: ::core::ffi::c_int, b: *mut ::core::ffi::c_void, n: usize) -> isize;
    pub fn write(fd: ::core::ffi::c_int, b: *const ::core::ffi::c_void, n: usize) -> isize;
    pub fn fopen(p: *const ::core::ffi::c_char, m: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_void;
    pub fn explicit_bzero(s: *mut ::core::ffi::c_void, n: usize);
    pub fn strtok_r(s: *mut ::core::ffi::c_char, d: *const ::core::ffi::c_char, save: *mut *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub fn setlocale(c: ::core::ffi::c_int, l: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub fn strcoll(a: *const ::core::ffi::c_char, b: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    pub fn strlcpy(d: *mut ::core::ffi::c_char, s: *const ::core::ffi::c_char, n: usize) -> usize;
    pub fn __assert_fail(a: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, line: u32, func: *const ::core::ffi::c_char) -> !;
    pub fn siglongjmp(env: *mut ::core::ffi::c_void, v: ::core::ffi::c_int) -> !;
    pub fn __sigsetjmp(env: *mut ::core::ffi::c_void, save: ::core::ffi::c_int) -> ::core::ffi::c_int;
    }
}
pub fn c_zend_argument_value_error0(a: u32, f: *const ::core::ffi::c_char) { unsafe { sys_var::zend_argument_value_error(a, f) } }
pub fn c_zend_value_error0(f: *const ::core::ffi::c_char) { unsafe { sys_var::zend_value_error(f) } }
pub fn c_zend_error_noreturn0(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char) -> ! { unsafe { sys_var::zend_error_noreturn(l, f) } }
pub fn c_zend_error_noreturn1<T0>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0) -> ! { unsafe { sys_var::zend_error_noreturn(l, f, a0) } }
pub fn c_zend_error_noreturn2<T0, T1>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ! { unsafe { sys_var::zend_error_noreturn(l, f, a0, a1) } }
pub fn c_zend_error_noreturn4<T0, T1, T2, T3>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ! { unsafe { sys_var::zend_error_noreturn(l, f, a0, a1, a2, a3) } }
pub fn c_zend_error_noreturn5<T0, T1, T2, T3, T4>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ! { unsafe { sys_var::zend_error_noreturn(l, f, a0, a1, a2, a3, a4) } }
pub fn c_zend_spprintf1<T0>(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0) -> usize { unsafe { sys_var::zend_spprintf(b, n, f, a0) } }
pub fn c_zend_spprintf3<T0, T1, T2>(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> usize { unsafe { sys_var::zend_spprintf(b, n, f, a0, a1, a2) } }
pub fn c_ap_php_snprintf1<T0>(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0) -> ::core::ffi::c_int { unsafe { sys_var::ap_php_snprintf(b, n, f, a0) } }
pub fn c_ap_php_snprintf2<T0, T1>(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_var::ap_php_snprintf(b, n, f, a0, a1) } }
pub fn c_zend_type_error1<T0>(f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var::zend_type_error(f, a0) } }
pub fn c_zend_type_error3<T0, T1, T2>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var::zend_type_error(f, a0, a1, a2) } }
pub fn c_zend_type_error4<T0, T1, T2, T3>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var::zend_type_error(f, a0, a1, a2, a3) } }
pub fn c_zend_type_error7<T0, T1, T2, T3, T4, T5, T6>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var::zend_type_error(f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_strpprintf1<R, T0>(n: usize, f: *const ::core::ffi::c_char, a0: T0) -> *mut R { unsafe { sys_var::zend_strpprintf(n, f, a0) as *mut R } }
pub fn c_zend_strpprintf2<R, T0, T1>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> *mut R { unsafe { sys_var::zend_strpprintf(n, f, a0, a1) as *mut R } }
pub fn c_zend_strpprintf4<R, T0, T1, T2, T3>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> *mut R { unsafe { sys_var::zend_strpprintf(n, f, a0, a1, a2, a3) as *mut R } }
pub fn c_php_info_print_table_row2<T0, T1>(n: ::core::ffi::c_int, a0: T0, a1: T1) { unsafe { sys_var::php_info_print_table_row(n, a0, a1) } }
pub fn c_php_info_print_table_row3<T0, T1, T2>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2) { unsafe { sys_var::php_info_print_table_row(n, a0, a1, a2) } }
pub fn c_zend_class_implements1<C, T0>(ce: *mut C, n: ::core::ffi::c_int, a0: T0) { unsafe { sys_var::zend_class_implements(ce as *mut ::core::ffi::c_void, n, a0) } }
pub fn c_zend_parse_method_parameters2<Z, T0, T1>(n: u32, this_: *mut Z, spec: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_var::zend_parse_method_parameters(n, this_ as *mut ::core::ffi::c_void, spec, a0, a1) } }
pub fn c_zend_argument_count_error3<T0, T1, T2>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var::zend_argument_count_error(f, a0, a1, a2) } }
pub fn c_file_printf0<C>(ms: *mut C, f: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_var::file_printf(ms as *mut ::core::ffi::c_void, f) } }
pub fn c_file_printf1<C, T0>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0) -> ::core::ffi::c_int { unsafe { sys_var::file_printf(ms as *mut ::core::ffi::c_void, f, a0) } }
pub fn c_close(fd: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_var::close(fd) } }
pub fn c_explicit_bzero(s: *mut ::core::ffi::c_void, n: usize) { unsafe { sys_var::explicit_bzero(s, n) } }
pub fn c_setlocale(c: ::core::ffi::c_int, l: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char { unsafe { sys_var::setlocale(c, l) } }
pub fn c_strcoll(a: *const ::core::ffi::c_char, b: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_var::strcoll(a, b) } }
pub fn c___assert_fail(a: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, line: u32, func: *const ::core::ffi::c_char) -> ! { unsafe { sys_var::__assert_fail(a, f, line, func) } }


/// System-library isolation wrappers by library (round 223): libxml,
/// imagemagick, pgsql, openssl, sodium. Unsafe stays in helpers.
mod sys_ext {
    unsafe extern "C" {
    pub fn xmlStrEqual(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn xmlAddChild(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlNewDocNode(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlStrdup(p0: *mut ::core::ffi::c_void) -> *mut u8;
    pub fn xmlDocGetRootElement(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlUnlinkNode(p0: *mut ::core::ffi::c_void);
    pub fn xmlValidateName(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn xmlStrlen(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn xmlFreeDoc(p0: *mut ::core::ffi::c_void);
    pub fn xmlSearchNs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlFreeNode(p0: *mut ::core::ffi::c_void);
    pub fn xmlNewNs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlHasNsProp(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn MagickRelinquishMemory(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn DestroyPixelWand(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn PQclear(p0: *mut ::core::ffi::c_void);
    pub fn PQresultStatus(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn PQexec(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn PQstatus(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn PQgetResult(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn PQfreemem(p0: *mut ::core::ffi::c_void);
    pub fn EVP_PKEY_free(p0: *mut ::core::ffi::c_void);
    pub fn BIO_free(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn X509_free(p0: *mut ::core::ffi::c_void);
    pub fn randombytes_buf(b: *mut ::core::ffi::c_void, n: usize);
    pub fn ldap_err2string(e: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    pub fn curl_easy_setopt(h: *mut ::core::ffi::c_void, o: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    }
}
pub fn c_xmlStrEqual<P0, P1>(p0: *const P0, p1: *const P1) -> ::core::ffi::c_int { unsafe { sys_ext::xmlStrEqual(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) } }
pub fn c_xmlUnlinkNode<P0>(p0: *const P0) { unsafe { sys_ext::xmlUnlinkNode(p0 as *mut ::core::ffi::c_void) } }
pub fn c_xmlFreeNode<P0>(p0: *const P0) { unsafe { sys_ext::xmlFreeNode(p0 as *mut ::core::ffi::c_void) } }
pub fn c_xmlHasNsProp<P0, P1, P2, R>(p0: *const P0, p1: *const P1, p2: *const P2) -> *mut R { unsafe { sys_ext::xmlHasNsProp(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_DestroyPixelWand<P0, R>(p0: *const P0) -> *mut R { unsafe { sys_ext::DestroyPixelWand(p0 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_PQclear<P0>(p0: *const P0) { unsafe { sys_ext::PQclear(p0 as *mut ::core::ffi::c_void) } }


/// System-library isolation wrappers round 224: libxml/openssl/pgsql/
/// sqlite/icu/imagick/odbc/tidy/zip/event/libc2 + zend no_mangle fixed.
mod sys_ext2 {
    unsafe extern "C" {
    pub fn xmlNodeSetContent(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void);
    pub fn xmlNodeSetContentLen(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: ::core::ffi::c_int);
    pub fn xmlNodeGetContent(p0: *mut ::core::ffi::c_void) -> *mut u8;
    pub fn xmlNewDocFragment(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlSearchNsByHref(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlSetNsProp(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn xmlHasProp(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlSetProp(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlUnsetProp(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn xmlSetNs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void);
    pub fn xmlReconciliateNs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn xmlDocCopyNode(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlIsBlankNode(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn xmlNodeListGetString(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: ::core::ffi::c_int) -> *mut u8;
    pub fn xmlLineNumbersDefault(p0: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn xmlPedanticParserDefault(p0: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn xmlSubstituteEntitiesDefault(p0: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn xmlKeepBlanksDefault(p0: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn xmlFindCharEncodingHandler(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlOutputBufferWrite(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int, p2: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn xmlOutputBufferClose(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn BIO_ctrl(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int, p2: ::core::ffi::c_long, p3: *mut ::core::ffi::c_void) -> ::core::ffi::c_long;
    pub fn BIO_new(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn BIO_s_mem() -> *mut ::core::ffi::c_void;
    pub fn BIO_new_file(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn OPENSSL_sk_num(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn OPENSSL_sk_value(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int) -> *mut ::core::ffi::c_void;
    pub fn OPENSSL_sk_pop_free(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void);
    pub fn EVP_PKEY_CTX_free(p0: *mut ::core::ffi::c_void);
    pub fn SSL_get_error(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn PQreset(p0: *mut ::core::ffi::c_void);
    pub fn PQsetnonblocking(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn PQerrorMessage(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_char;
    pub fn PQgetvalue(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int, p2: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    pub fn PQntuples(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn PQresultErrorField(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    pub fn sqlite3_errmsg(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_char;
    pub fn sqlite3_errcode(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn sqlite3_reset(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn sqlite3_user_data(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    #[link_name = "ucal_close_74"]
    pub fn ucal_close(p0: *mut ::core::ffi::c_void);
    #[link_name = "ucal_getMillis_74"]
    pub fn ucal_getMillis(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> f64;
    #[link_name = "ucal_getAttribute_74"]
    pub fn ucal_getAttribute(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "ucal_setAttribute_74"]
    pub fn ucal_setAttribute(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int, p2: ::core::ffi::c_int);
    #[link_name = "ubrk_next_74"]
    pub fn ubrk_next(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    #[link_name = "ubrk_close_74"]
    pub fn ubrk_close(p0: *mut ::core::ffi::c_void);
    #[link_name = "u_errorName_74"]
    pub fn u_errorName(p0: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    pub fn NewPixelWand() -> *mut ::core::ffi::c_void;
    pub fn MagickGetNumberImages(p0: *mut ::core::ffi::c_void) -> usize;
    pub fn MagickSetLastIterator(p0: *mut ::core::ffi::c_void);
    pub fn SQLNumResultCols(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ::core::ffi::c_short;
    pub fn SQLAllocHandle(p0: ::core::ffi::c_int, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> ::core::ffi::c_short;
    pub fn ldap_memfree(p0: *mut ::core::ffi::c_void);
    pub fn tidyBufFree(p0: *mut ::core::ffi::c_void);
    pub fn tidyBufInit(p0: *mut ::core::ffi::c_void);
    pub fn tidyNodeGetType(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn zip_name_locate(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: ::core::ffi::c_int) -> ::core::ffi::c_long;
    pub fn zip_stat_index(p0: *mut ::core::ffi::c_void, p1: usize, p2: ::core::ffi::c_int, p3: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn event_new(p0: *mut ::core::ffi::c_void, p1: ::core::ffi::c_int, p2: ::core::ffi::c_short, p3: *mut ::core::ffi::c_void, p4: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn evconnlistener_get_base(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn munmap(p0: *mut ::core::ffi::c_void, p1: usize) -> ::core::ffi::c_int;
    pub fn mprotect(p0: *mut ::core::ffi::c_void, p1: usize, p2: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn mmap(p0: *mut ::core::ffi::c_void, p1: usize, p2: ::core::ffi::c_int, p3: ::core::ffi::c_int, p4: ::core::ffi::c_int, p5: ::core::ffi::c_long) -> *mut ::core::ffi::c_void;
    pub fn sysconf(p0: ::core::ffi::c_int) -> ::core::ffi::c_long;
    pub fn isatty(p0: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn kill(p0: ::core::ffi::c_int, p1: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn readlink(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: usize) -> ::core::ffi::c_long;
    pub fn lseek(p0: ::core::ffi::c_int, p1: ::core::ffi::c_long, p2: ::core::ffi::c_int) -> ::core::ffi::c_long;
    pub fn dlclose(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn dlsym(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn localtime_r(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn clock_gettime(p0: ::core::ffi::c_int, p1: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn localeconv() -> *mut ::core::ffi::c_void;
    pub fn popen(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn shmdt(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn qsort(p0: *mut ::core::ffi::c_void, p1: usize, p2: usize, p3: *mut ::core::ffi::c_void);
    pub fn pow(p0: f64, p1: f64) -> f64;
    pub fn mblen(p0: *mut ::core::ffi::c_void, p1: usize) -> ::core::ffi::c_int;
    pub fn __ctype_toupper_loc() -> *mut ::core::ffi::c_void;
    pub fn __ctype_tolower_loc() -> *mut ::core::ffi::c_void;
    pub fn recv(p0: ::core::ffi::c_int, p1: *mut ::core::ffi::c_void, p2: usize, p3: ::core::ffi::c_int) -> ::core::ffi::c_long;
    pub fn send(p0: ::core::ffi::c_int, p1: *mut ::core::ffi::c_void, p2: usize, p3: ::core::ffi::c_int) -> ::core::ffi::c_long;
    pub fn bind(p0: ::core::ffi::c_int, p1: *mut ::core::ffi::c_void, p2: usize) -> ::core::ffi::c_int;
    pub fn connect(p0: ::core::ffi::c_int, p1: *mut ::core::ffi::c_void, p2: usize) -> ::core::ffi::c_int;
    pub fn sigemptyset(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn sigaction(p0: ::core::ffi::c_int, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn dcgettext(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    pub fn dcngettext(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: usize, p4: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    pub fn zend_alter_ini_entry(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: ::core::ffi::c_int, p3: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn zend_verify_property_type(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: bool) -> bool;
    }
}
pub fn c_xmlNodeSetContent<P0, P1>(p0: *const P0, p1: *const P1) { unsafe { sys_ext2::xmlNodeSetContent(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) } }
pub fn c_xmlNodeSetContentLen<P0, P1>(p0: *const P0, p1: *const P1, p2: ::core::ffi::c_int) { unsafe { sys_ext2::xmlNodeSetContentLen(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2) } }
pub fn c_xmlNodeGetContent<P0>(p0: *const P0) -> *mut u8 { unsafe { sys_ext2::xmlNodeGetContent(p0 as *mut ::core::ffi::c_void) } }
pub fn c_xmlNewDocFragment<P0, R>(p0: *const P0) -> *mut R { unsafe { sys_ext2::xmlNewDocFragment(p0 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_xmlSearchNsByHref<P0, P1, P2, R>(p0: *const P0, p1: *const P1, p2: *const P2) -> *mut R { unsafe { sys_ext2::xmlSearchNsByHref(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_xmlSetNsProp<P0, P1, P2, P3>(p0: *const P0, p1: *const P1, p2: *const P2, p3: *const P3) -> ::core::ffi::c_int { unsafe { sys_ext2::xmlSetNsProp(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2 as *mut ::core::ffi::c_void, p3 as *mut ::core::ffi::c_void) } }
pub fn c_xmlHasProp<P0, P1, R>(p0: *const P0, p1: *const P1) -> *mut R { unsafe { sys_ext2::xmlHasProp(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_xmlSetProp<P0, P1, P2, R>(p0: *const P0, p1: *const P1, p2: *const P2) -> *mut R { unsafe { sys_ext2::xmlSetProp(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_xmlUnsetProp<P0, P1>(p0: *const P0, p1: *const P1) -> ::core::ffi::c_int { unsafe { sys_ext2::xmlUnsetProp(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) } }
pub fn c_xmlSetNs<P0, P1>(p0: *const P0, p1: *const P1) { unsafe { sys_ext2::xmlSetNs(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) } }
pub fn c_xmlReconciliateNs<P0, P1>(p0: *const P0, p1: *const P1) -> ::core::ffi::c_int { unsafe { sys_ext2::xmlReconciliateNs(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) } }
pub fn c_xmlDocCopyNode<P0, P2, R>(p0: *const P0, p1: ::core::ffi::c_int, p2: *const P2) -> *mut R { unsafe { sys_ext2::xmlDocCopyNode(p0 as *mut ::core::ffi::c_void, p1, p2 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_xmlIsBlankNode<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::xmlIsBlankNode(p0 as *mut ::core::ffi::c_void) } }
pub fn c_xmlNodeListGetString<P0, P1>(p0: *const P0, p1: *const P1, p2: ::core::ffi::c_int) -> *mut u8 { unsafe { sys_ext2::xmlNodeListGetString(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2) } }
pub fn c_xmlLineNumbersDefault(p0: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::xmlLineNumbersDefault(p0) } }
pub fn c_xmlPedanticParserDefault(p0: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::xmlPedanticParserDefault(p0) } }
pub fn c_xmlSubstituteEntitiesDefault(p0: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::xmlSubstituteEntitiesDefault(p0) } }
pub fn c_xmlKeepBlanksDefault(p0: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::xmlKeepBlanksDefault(p0) } }
pub fn c_xmlFindCharEncodingHandler<P0, R>(p0: *const P0) -> *mut R { unsafe { sys_ext2::xmlFindCharEncodingHandler(p0 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_xmlOutputBufferWrite<P0, P2>(p0: *const P0, p1: ::core::ffi::c_int, p2: *const P2) -> ::core::ffi::c_int { unsafe { sys_ext2::xmlOutputBufferWrite(p0 as *mut ::core::ffi::c_void, p1, p2 as *mut ::core::ffi::c_void) } }
pub fn c_xmlOutputBufferClose<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::xmlOutputBufferClose(p0 as *mut ::core::ffi::c_void) } }
pub fn c_BIO_ctrl<P0, P3>(p0: *const P0, p1: ::core::ffi::c_int, p2: ::core::ffi::c_long, p3: *const P3) -> ::core::ffi::c_long { unsafe { sys_ext2::BIO_ctrl(p0 as *mut ::core::ffi::c_void, p1, p2, p3 as *mut ::core::ffi::c_void) } }
pub fn c_BIO_new<P0, R>(p0: *const P0) -> *mut R { unsafe { sys_ext2::BIO_new(p0 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_BIO_s_mem<R>() -> *mut R { unsafe { sys_ext2::BIO_s_mem() as *mut R } }
pub fn c_BIO_new_file<P0, P1, R>(p0: *const P0, p1: *const P1) -> *mut R { unsafe { sys_ext2::BIO_new_file(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_OPENSSL_sk_num<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::OPENSSL_sk_num(p0 as *mut ::core::ffi::c_void) } }
pub fn c_OPENSSL_sk_value<P0, R>(p0: *const P0, p1: ::core::ffi::c_int) -> *mut R { unsafe { sys_ext2::OPENSSL_sk_value(p0 as *mut ::core::ffi::c_void, p1) as *mut R } }
pub fn c_OPENSSL_sk_pop_free<P0, P1>(p0: *const P0, p1: *const P1) { unsafe { sys_ext2::OPENSSL_sk_pop_free(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) } }
pub fn c_EVP_PKEY_CTX_free<P0>(p0: *const P0) { unsafe { sys_ext2::EVP_PKEY_CTX_free(p0 as *mut ::core::ffi::c_void) } }
pub fn c_SSL_get_error<P0>(p0: *const P0, p1: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::SSL_get_error(p0 as *mut ::core::ffi::c_void, p1) } }
pub fn c_PQreset<P0>(p0: *const P0) { unsafe { sys_ext2::PQreset(p0 as *mut ::core::ffi::c_void) } }
pub fn c_PQsetnonblocking<P0>(p0: *const P0, p1: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::PQsetnonblocking(p0 as *mut ::core::ffi::c_void, p1) } }
pub fn c_PQerrorMessage<P0>(p0: *const P0) -> *mut ::core::ffi::c_char { unsafe { sys_ext2::PQerrorMessage(p0 as *mut ::core::ffi::c_void) } }
pub fn c_PQgetvalue<P0>(p0: *const P0, p1: ::core::ffi::c_int, p2: ::core::ffi::c_int) -> *mut ::core::ffi::c_char { unsafe { sys_ext2::PQgetvalue(p0 as *mut ::core::ffi::c_void, p1, p2) } }
pub fn c_PQntuples<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::PQntuples(p0 as *mut ::core::ffi::c_void) } }
pub fn c_PQresultErrorField<P0>(p0: *const P0, p1: ::core::ffi::c_int) -> *mut ::core::ffi::c_char { unsafe { sys_ext2::PQresultErrorField(p0 as *mut ::core::ffi::c_void, p1) } }
pub fn c_sqlite3_errmsg<P0>(p0: *const P0) -> *mut ::core::ffi::c_char { unsafe { sys_ext2::sqlite3_errmsg(p0 as *mut ::core::ffi::c_void) } }
pub fn c_sqlite3_errcode<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::sqlite3_errcode(p0 as *mut ::core::ffi::c_void) } }
pub fn c_sqlite3_reset<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::sqlite3_reset(p0 as *mut ::core::ffi::c_void) } }
pub fn c_sqlite3_user_data<P0, R>(p0: *const P0) -> *mut R { unsafe { sys_ext2::sqlite3_user_data(p0 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_ucal_close<P0>(p0: *const P0) { unsafe { sys_ext2::ucal_close(p0 as *mut ::core::ffi::c_void) } }
pub fn c_ucal_getMillis<P0, P1>(p0: *const P0, p1: *const P1) -> f64 { unsafe { sys_ext2::ucal_getMillis(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) } }
pub fn c_ucal_getAttribute<P0>(p0: *const P0, p1: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::ucal_getAttribute(p0 as *mut ::core::ffi::c_void, p1) } }
pub fn c_ucal_setAttribute<P0>(p0: *const P0, p1: ::core::ffi::c_int, p2: ::core::ffi::c_int) { unsafe { sys_ext2::ucal_setAttribute(p0 as *mut ::core::ffi::c_void, p1, p2) } }
pub fn c_ubrk_next<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::ubrk_next(p0 as *mut ::core::ffi::c_void) } }
pub fn c_ubrk_close<P0>(p0: *const P0) { unsafe { sys_ext2::ubrk_close(p0 as *mut ::core::ffi::c_void) } }
pub fn c_u_errorName(p0: ::core::ffi::c_int) -> *mut ::core::ffi::c_char { unsafe { sys_ext2::u_errorName(p0) } }
pub fn c_NewPixelWand<R>() -> *mut R { unsafe { sys_ext2::NewPixelWand() as *mut R } }
pub fn c_MagickGetNumberImages<P0>(p0: *const P0) -> usize { unsafe { sys_ext2::MagickGetNumberImages(p0 as *mut ::core::ffi::c_void) } }
pub fn c_MagickSetLastIterator<P0>(p0: *const P0) { unsafe { sys_ext2::MagickSetLastIterator(p0 as *mut ::core::ffi::c_void) } }
pub fn c_SQLNumResultCols<P0, P1>(p0: *const P0, p1: *const P1) -> ::core::ffi::c_short { unsafe { sys_ext2::SQLNumResultCols(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) } }
pub fn c_SQLAllocHandle<P1, P2>(p0: ::core::ffi::c_int, p1: *const P1, p2: *const P2) -> ::core::ffi::c_short { unsafe { sys_ext2::SQLAllocHandle(p0, p1 as *mut ::core::ffi::c_void, p2 as *mut ::core::ffi::c_void) } }
pub fn c_ldap_memfree<P0>(p0: *const P0) { unsafe { sys_ext2::ldap_memfree(p0 as *mut ::core::ffi::c_void) } }
pub fn c_tidyBufFree<P0>(p0: *const P0) { unsafe { sys_ext2::tidyBufFree(p0 as *mut ::core::ffi::c_void) } }
pub fn c_tidyBufInit<P0>(p0: *const P0) { unsafe { sys_ext2::tidyBufInit(p0 as *mut ::core::ffi::c_void) } }
pub fn c_tidyNodeGetType<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::tidyNodeGetType(p0 as *mut ::core::ffi::c_void) } }
pub fn c_zip_name_locate<P0, P1>(p0: *const P0, p1: *const P1, p2: ::core::ffi::c_int) -> ::core::ffi::c_long { unsafe { sys_ext2::zip_name_locate(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2) } }
pub fn c_zip_stat_index<P0, P3>(p0: *const P0, p1: usize, p2: ::core::ffi::c_int, p3: *const P3) -> ::core::ffi::c_int { unsafe { sys_ext2::zip_stat_index(p0 as *mut ::core::ffi::c_void, p1, p2, p3 as *mut ::core::ffi::c_void) } }
pub fn c_event_new<P0, P3, P4, R>(p0: *const P0, p1: ::core::ffi::c_int, p2: ::core::ffi::c_short, p3: *const P3, p4: *const P4) -> *mut R { unsafe { sys_ext2::event_new(p0 as *mut ::core::ffi::c_void, p1, p2, p3 as *mut ::core::ffi::c_void, p4 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_evconnlistener_get_base<P0, R>(p0: *const P0) -> *mut R { unsafe { sys_ext2::evconnlistener_get_base(p0 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_munmap<P0>(p0: *const P0, p1: usize) -> ::core::ffi::c_int { unsafe { sys_ext2::munmap(p0 as *mut ::core::ffi::c_void, p1) } }
pub fn c_mprotect<P0>(p0: *const P0, p1: usize, p2: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::mprotect(p0 as *mut ::core::ffi::c_void, p1, p2) } }
pub fn c_mmap<P0, R>(p0: *const P0, p1: usize, p2: ::core::ffi::c_int, p3: ::core::ffi::c_int, p4: ::core::ffi::c_int, p5: ::core::ffi::c_long) -> *mut R { unsafe { sys_ext2::mmap(p0 as *mut ::core::ffi::c_void, p1, p2, p3, p4, p5) as *mut R } }
pub fn c_sysconf(p0: ::core::ffi::c_int) -> ::core::ffi::c_long { unsafe { sys_ext2::sysconf(p0) } }
pub fn c_isatty(p0: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::isatty(p0) } }
pub fn c_kill(p0: ::core::ffi::c_int, p1: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::kill(p0, p1) } }
pub fn c_readlink<P0, P1>(p0: *const P0, p1: *const P1, p2: usize) -> ::core::ffi::c_long { unsafe { sys_ext2::readlink(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2) } }
pub fn c_lseek(p0: ::core::ffi::c_int, p1: ::core::ffi::c_long, p2: ::core::ffi::c_int) -> ::core::ffi::c_long { unsafe { sys_ext2::lseek(p0, p1, p2) } }
pub fn c_dlclose<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::dlclose(p0 as *mut ::core::ffi::c_void) } }
pub fn c_dlsym<P0, P1, R>(p0: *const P0, p1: *const P1) -> *mut R { unsafe { sys_ext2::dlsym(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_localtime_r<P0, P1, R>(p0: *const P0, p1: *const P1) -> *mut R { unsafe { sys_ext2::localtime_r(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_clock_gettime<P1>(p0: ::core::ffi::c_int, p1: *const P1) -> ::core::ffi::c_int { unsafe { sys_ext2::clock_gettime(p0, p1 as *mut ::core::ffi::c_void) } }
pub fn c_localeconv<R>() -> *mut R { unsafe { sys_ext2::localeconv() as *mut R } }
pub fn c_popen<P0, P1, R>(p0: *const P0, p1: *const P1) -> *mut R { unsafe { sys_ext2::popen(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_shmdt<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::shmdt(p0 as *mut ::core::ffi::c_void) } }
pub fn c_qsort<P0, P3>(p0: *const P0, p1: usize, p2: usize, p3: *const P3) { unsafe { sys_ext2::qsort(p0 as *mut ::core::ffi::c_void, p1, p2, p3 as *mut ::core::ffi::c_void) } }
pub fn c_pow(p0: f64, p1: f64) -> f64 { unsafe { sys_ext2::pow(p0, p1) } }
pub fn c_mblen<P0>(p0: *const P0, p1: usize) -> ::core::ffi::c_int { unsafe { sys_ext2::mblen(p0 as *mut ::core::ffi::c_void, p1) } }
pub fn c___ctype_toupper_loc<R>() -> *mut R { unsafe { sys_ext2::__ctype_toupper_loc() as *mut R } }
pub fn c___ctype_tolower_loc<R>() -> *mut R { unsafe { sys_ext2::__ctype_tolower_loc() as *mut R } }
pub fn c_recv<P1>(p0: ::core::ffi::c_int, p1: *const P1, p2: usize, p3: ::core::ffi::c_int) -> ::core::ffi::c_long { unsafe { sys_ext2::recv(p0, p1 as *mut ::core::ffi::c_void, p2, p3) } }
pub fn c_send<P1>(p0: ::core::ffi::c_int, p1: *const P1, p2: usize, p3: ::core::ffi::c_int) -> ::core::ffi::c_long { unsafe { sys_ext2::send(p0, p1 as *mut ::core::ffi::c_void, p2, p3) } }
pub fn c_bind<P1>(p0: ::core::ffi::c_int, p1: *const P1, p2: usize) -> ::core::ffi::c_int { unsafe { sys_ext2::bind(p0, p1 as *mut ::core::ffi::c_void, p2) } }
pub fn c_connect<P1>(p0: ::core::ffi::c_int, p1: *const P1, p2: usize) -> ::core::ffi::c_int { unsafe { sys_ext2::connect(p0, p1 as *mut ::core::ffi::c_void, p2) } }
pub fn c_sigemptyset<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_ext2::sigemptyset(p0 as *mut ::core::ffi::c_void) } }
pub fn c_sigaction<P1, P2>(p0: ::core::ffi::c_int, p1: *const P1, p2: *const P2) -> ::core::ffi::c_int { unsafe { sys_ext2::sigaction(p0, p1 as *mut ::core::ffi::c_void, p2 as *mut ::core::ffi::c_void) } }
pub fn c_dcgettext<P0, P1>(p0: *const P0, p1: *const P1, p2: ::core::ffi::c_int) -> *mut ::core::ffi::c_char { unsafe { sys_ext2::dcgettext(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2) } }
pub fn c_dcngettext<P0, P1, P2>(p0: *const P0, p1: *const P1, p2: *const P2, p3: usize, p4: ::core::ffi::c_int) -> *mut ::core::ffi::c_char { unsafe { sys_ext2::dcngettext(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2 as *mut ::core::ffi::c_void, p3, p4) } }
pub fn c_zend_alter_ini_entry<P0, P1>(p0: *const P0, p1: *const P1, p2: ::core::ffi::c_int, p3: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_ext2::zend_alter_ini_entry(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2, p3) } }
pub fn c_zend_verify_property_type<P0, P1>(p0: *const P0, p1: *const P1, p2: bool) -> bool { unsafe { sys_ext2::zend_verify_property_type(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2) } }


/// Variadic wrappers round 224 + regenerated pruned wrappers.
mod sys_var2 {
    unsafe extern "C" {
    pub fn curl_easy_setopt(h: *mut ::core::ffi::c_void, o: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    pub fn zend_argument_value_error(a: u32, f: *const ::core::ffi::c_char, ...);
    pub fn zend_value_error(f: *const ::core::ffi::c_char, ...);
    pub fn zend_error_noreturn(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...) -> !;
    pub fn zend_argument_type_error(a: u32, f: *const ::core::ffi::c_char, ...);
    pub fn zend_spprintf(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, ...) -> usize;
    pub fn ap_php_snprintf(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn zend_argument_error(ce: *mut ::core::ffi::c_void, a: u32, f: *const ::core::ffi::c_char, ...);
    pub fn zend_type_error(f: *const ::core::ffi::c_char, ...);
    pub fn zend_strpprintf(n: usize, f: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_void;
    pub fn php_info_print_table_row(n: ::core::ffi::c_int, ...);
    pub fn zend_class_implements(ce: *mut ::core::ffi::c_void, n: ::core::ffi::c_int, ...);
    pub fn xdebug_str_add_fmt(xs: *mut ::core::ffi::c_void, f: *const ::core::ffi::c_char, ...);
    pub fn zend_parse_method_parameters(n: u32, this_: *mut ::core::ffi::c_void, spec: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn zend_throw_exception_ex(ce: *mut ::core::ffi::c_void, code: i64, f: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_void;
    pub fn zend_accel_error(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...);
    pub fn zend_error_unchecked(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...);
    pub fn zend_argument_count_error(f: *const ::core::ffi::c_char, ...);
    pub fn file_printf(ms: *mut ::core::ffi::c_void, f: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn php_stream_wrapper_log_error(w: *const ::core::ffi::c_void, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...);
    pub fn zend_error_at(l: ::core::ffi::c_int, file: *mut ::core::ffi::c_void, line: u32, f: *const ::core::ffi::c_char, ...);
    pub fn fcntl(fd: ::core::ffi::c_int, cmd: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    pub fn open(p: *const ::core::ffi::c_char, fl: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
    pub fn sscanf(s: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn ioctl(fd: ::core::ffi::c_int, req: ::core::ffi::c_ulong, ...) -> ::core::ffi::c_int;
    pub fn file_error(ms: *mut ::core::ffi::c_void, e: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    pub fn file_magwarn(ms: *mut ::core::ffi::c_void, f: *const ::core::ffi::c_char, ...);
    pub fn file_magerror(ms: *mut ::core::ffi::c_void, f: *const ::core::ffi::c_char, ...);
    pub fn php_info_print_table_header(n: ::core::ffi::c_int, ...);
    pub fn zend_strpprintf_unchecked(n: usize, f: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_void;
    pub fn sqlite3_mprintf(f: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    pub fn syslog(pri: ::core::ffi::c_int, f: *const ::core::ffi::c_char, ...);
    pub fn zend_undefined_method(ce: *const ::core::ffi::c_void, m: *const ::core::ffi::c_void);
    pub fn __errno_location() -> *mut ::core::ffi::c_int;
    pub fn __ctype_b_loc() -> *mut *const u16;
    pub fn atoi(s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    pub fn atol(s: *const ::core::ffi::c_char) -> ::core::ffi::c_long;
    pub fn strrchr(s: *const ::core::ffi::c_char, c: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    pub fn read(fd: ::core::ffi::c_int, b: *mut ::core::ffi::c_void, n: usize) -> isize;
    pub fn write(fd: ::core::ffi::c_int, b: *const ::core::ffi::c_void, n: usize) -> isize;
    pub fn fopen(p: *const ::core::ffi::c_char, m: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_void;
    pub fn strtok_r(s: *mut ::core::ffi::c_char, d: *const ::core::ffi::c_char, save: *mut *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub fn strlcpy(d: *mut ::core::ffi::c_char, s: *const ::core::ffi::c_char, n: usize) -> usize;
    pub fn siglongjmp(env: *mut ::core::ffi::c_void, v: ::core::ffi::c_int) -> !;
    pub fn __sigsetjmp(env: *mut ::core::ffi::c_void, save: ::core::ffi::c_int) -> ::core::ffi::c_int;
    pub fn xmlAddChild(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlNewDocNode(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void, p3: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlStrdup(p0: *mut ::core::ffi::c_void) -> *mut u8;
    pub fn xmlDocGetRootElement(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlValidateName(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn xmlStrlen(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn xmlFreeDoc(p0: *mut ::core::ffi::c_void);
    pub fn xmlSearchNs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn xmlNewNs(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void, p2: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn MagickRelinquishMemory(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn PQresultStatus(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn PQexec(p0: *mut ::core::ffi::c_void, p1: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn PQstatus(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn PQgetResult(p0: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    pub fn PQfreemem(p0: *mut ::core::ffi::c_void);
    pub fn EVP_PKEY_free(p0: *mut ::core::ffi::c_void);
    pub fn BIO_free(p0: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    pub fn X509_free(p0: *mut ::core::ffi::c_void);
    pub fn randombytes_buf(b: *mut ::core::ffi::c_void, n: usize);
    pub fn ldap_err2string(e: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    }
}
pub fn c_zend_argument_value_error1<T0>(a: u32, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::zend_argument_value_error(a, f, a0) } }
pub fn c_zend_argument_value_error2<T0, T1>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::zend_argument_value_error(a, f, a0, a1) } }
pub fn c_zend_argument_value_error3<T0, T1, T2>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::zend_argument_value_error(a, f, a0, a1, a2) } }
pub fn c_zend_argument_value_error4<T0, T1, T2, T3>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::zend_argument_value_error(a, f, a0, a1, a2, a3) } }
pub fn c_zend_argument_value_error5<T0, T1, T2, T3, T4>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::zend_argument_value_error(a, f, a0, a1, a2, a3, a4) } }
pub fn c_zend_argument_value_error6<T0, T1, T2, T3, T4, T5>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::zend_argument_value_error(a, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_argument_value_error7<T0, T1, T2, T3, T4, T5, T6>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::zend_argument_value_error(a, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_argument_value_error8<T0, T1, T2, T3, T4, T5, T6, T7>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::zend_argument_value_error(a, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_value_error1<T0>(f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::zend_value_error(f, a0) } }
pub fn c_zend_value_error2<T0, T1>(f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::zend_value_error(f, a0, a1) } }
pub fn c_zend_value_error3<T0, T1, T2>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::zend_value_error(f, a0, a1, a2) } }
pub fn c_zend_value_error4<T0, T1, T2, T3>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::zend_value_error(f, a0, a1, a2, a3) } }
pub fn c_zend_value_error5<T0, T1, T2, T3, T4>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::zend_value_error(f, a0, a1, a2, a3, a4) } }
pub fn c_zend_value_error6<T0, T1, T2, T3, T4, T5>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::zend_value_error(f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_value_error7<T0, T1, T2, T3, T4, T5, T6>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::zend_value_error(f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_value_error8<T0, T1, T2, T3, T4, T5, T6, T7>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::zend_value_error(f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_error_noreturn3<T0, T1, T2>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ! { unsafe { sys_var2::zend_error_noreturn(l, f, a0, a1, a2) } }
pub fn c_zend_error_noreturn6<T0, T1, T2, T3, T4, T5>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ! { unsafe { sys_var2::zend_error_noreturn(l, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_error_noreturn7<T0, T1, T2, T3, T4, T5, T6>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ! { unsafe { sys_var2::zend_error_noreturn(l, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_error_noreturn8<T0, T1, T2, T3, T4, T5, T6, T7>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ! { unsafe { sys_var2::zend_error_noreturn(l, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_argument_type_error0(a: u32, f: *const ::core::ffi::c_char) { unsafe { sys_var2::zend_argument_type_error(a, f) } }
pub fn c_zend_argument_type_error1<T0>(a: u32, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::zend_argument_type_error(a, f, a0) } }
pub fn c_zend_argument_type_error2<T0, T1>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::zend_argument_type_error(a, f, a0, a1) } }
pub fn c_zend_argument_type_error3<T0, T1, T2>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::zend_argument_type_error(a, f, a0, a1, a2) } }
pub fn c_zend_argument_type_error4<T0, T1, T2, T3>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::zend_argument_type_error(a, f, a0, a1, a2, a3) } }
pub fn c_zend_argument_type_error5<T0, T1, T2, T3, T4>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::zend_argument_type_error(a, f, a0, a1, a2, a3, a4) } }
pub fn c_zend_argument_type_error6<T0, T1, T2, T3, T4, T5>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::zend_argument_type_error(a, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_argument_type_error7<T0, T1, T2, T3, T4, T5, T6>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::zend_argument_type_error(a, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_argument_type_error8<T0, T1, T2, T3, T4, T5, T6, T7>(a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::zend_argument_type_error(a, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_spprintf0(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char) -> usize { unsafe { sys_var2::zend_spprintf(b, n, f) } }
pub fn c_zend_spprintf2<T0, T1>(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> usize { unsafe { sys_var2::zend_spprintf(b, n, f, a0, a1) } }
pub fn c_zend_spprintf4<T0, T1, T2, T3>(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> usize { unsafe { sys_var2::zend_spprintf(b, n, f, a0, a1, a2, a3) } }
pub fn c_zend_spprintf5<T0, T1, T2, T3, T4>(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> usize { unsafe { sys_var2::zend_spprintf(b, n, f, a0, a1, a2, a3, a4) } }
pub fn c_zend_spprintf6<T0, T1, T2, T3, T4, T5>(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> usize { unsafe { sys_var2::zend_spprintf(b, n, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_spprintf7<T0, T1, T2, T3, T4, T5, T6>(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> usize { unsafe { sys_var2::zend_spprintf(b, n, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_spprintf8<T0, T1, T2, T3, T4, T5, T6, T7>(b: *mut *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> usize { unsafe { sys_var2::zend_spprintf(b, n, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_ap_php_snprintf0(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_var2::ap_php_snprintf(b, n, f) } }
pub fn c_ap_php_snprintf3<T0, T1, T2>(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_var2::ap_php_snprintf(b, n, f, a0, a1, a2) } }
pub fn c_ap_php_snprintf4<T0, T1, T2, T3>(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_var2::ap_php_snprintf(b, n, f, a0, a1, a2, a3) } }
pub fn c_ap_php_snprintf5<T0, T1, T2, T3, T4>(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_var2::ap_php_snprintf(b, n, f, a0, a1, a2, a3, a4) } }
pub fn c_ap_php_snprintf6<T0, T1, T2, T3, T4, T5>(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_var2::ap_php_snprintf(b, n, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_ap_php_snprintf7<T0, T1, T2, T3, T4, T5, T6>(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_var2::ap_php_snprintf(b, n, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_ap_php_snprintf8<T0, T1, T2, T3, T4, T5, T6, T7>(b: *mut ::core::ffi::c_char, n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_var2::ap_php_snprintf(b, n, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_argument_error0<C>(ce: *mut C, a: u32, f: *const ::core::ffi::c_char) { unsafe { sys_var2::zend_argument_error(ce as *mut ::core::ffi::c_void, a, f) } }
pub fn c_zend_argument_error1<C, T0>(ce: *mut C, a: u32, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::zend_argument_error(ce as *mut ::core::ffi::c_void, a, f, a0) } }
pub fn c_zend_argument_error2<C, T0, T1>(ce: *mut C, a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::zend_argument_error(ce as *mut ::core::ffi::c_void, a, f, a0, a1) } }
pub fn c_zend_argument_error3<C, T0, T1, T2>(ce: *mut C, a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::zend_argument_error(ce as *mut ::core::ffi::c_void, a, f, a0, a1, a2) } }
pub fn c_zend_argument_error4<C, T0, T1, T2, T3>(ce: *mut C, a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::zend_argument_error(ce as *mut ::core::ffi::c_void, a, f, a0, a1, a2, a3) } }
pub fn c_zend_argument_error5<C, T0, T1, T2, T3, T4>(ce: *mut C, a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::zend_argument_error(ce as *mut ::core::ffi::c_void, a, f, a0, a1, a2, a3, a4) } }
pub fn c_zend_argument_error6<C, T0, T1, T2, T3, T4, T5>(ce: *mut C, a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::zend_argument_error(ce as *mut ::core::ffi::c_void, a, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_argument_error7<C, T0, T1, T2, T3, T4, T5, T6>(ce: *mut C, a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::zend_argument_error(ce as *mut ::core::ffi::c_void, a, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_argument_error8<C, T0, T1, T2, T3, T4, T5, T6, T7>(ce: *mut C, a: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::zend_argument_error(ce as *mut ::core::ffi::c_void, a, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_type_error0(f: *const ::core::ffi::c_char) { unsafe { sys_var2::zend_type_error(f) } }
pub fn c_zend_type_error2<T0, T1>(f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::zend_type_error(f, a0, a1) } }
pub fn c_zend_type_error5<T0, T1, T2, T3, T4>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::zend_type_error(f, a0, a1, a2, a3, a4) } }
pub fn c_zend_type_error6<T0, T1, T2, T3, T4, T5>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::zend_type_error(f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_type_error8<T0, T1, T2, T3, T4, T5, T6, T7>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::zend_type_error(f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_strpprintf0<R>(n: usize, f: *const ::core::ffi::c_char) -> *mut R { unsafe { sys_var2::zend_strpprintf(n, f) as *mut R } }
pub fn c_zend_strpprintf3<R, T0, T1, T2>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> *mut R { unsafe { sys_var2::zend_strpprintf(n, f, a0, a1, a2) as *mut R } }
pub fn c_zend_strpprintf5<R, T0, T1, T2, T3, T4>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> *mut R { unsafe { sys_var2::zend_strpprintf(n, f, a0, a1, a2, a3, a4) as *mut R } }
pub fn c_zend_strpprintf6<R, T0, T1, T2, T3, T4, T5>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> *mut R { unsafe { sys_var2::zend_strpprintf(n, f, a0, a1, a2, a3, a4, a5) as *mut R } }
pub fn c_zend_strpprintf7<R, T0, T1, T2, T3, T4, T5, T6>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> *mut R { unsafe { sys_var2::zend_strpprintf(n, f, a0, a1, a2, a3, a4, a5, a6) as *mut R } }
pub fn c_zend_strpprintf8<R, T0, T1, T2, T3, T4, T5, T6, T7>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> *mut R { unsafe { sys_var2::zend_strpprintf(n, f, a0, a1, a2, a3, a4, a5, a6, a7) as *mut R } }
pub fn c_php_info_print_table_row0(n: ::core::ffi::c_int) { unsafe { sys_var2::php_info_print_table_row(n) } }
pub fn c_php_info_print_table_row1<T0>(n: ::core::ffi::c_int, a0: T0) { unsafe { sys_var2::php_info_print_table_row(n, a0) } }
pub fn c_php_info_print_table_row4<T0, T1, T2, T3>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::php_info_print_table_row(n, a0, a1, a2, a3) } }
pub fn c_php_info_print_table_row5<T0, T1, T2, T3, T4>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::php_info_print_table_row(n, a0, a1, a2, a3, a4) } }
pub fn c_php_info_print_table_row6<T0, T1, T2, T3, T4, T5>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::php_info_print_table_row(n, a0, a1, a2, a3, a4, a5) } }
pub fn c_php_info_print_table_row7<T0, T1, T2, T3, T4, T5, T6>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::php_info_print_table_row(n, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_php_info_print_table_row8<T0, T1, T2, T3, T4, T5, T6, T7>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::php_info_print_table_row(n, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_class_implements0<C>(ce: *mut C, n: ::core::ffi::c_int) { unsafe { sys_var2::zend_class_implements(ce as *mut ::core::ffi::c_void, n) } }
pub fn c_zend_class_implements2<C, T0, T1>(ce: *mut C, n: ::core::ffi::c_int, a0: T0, a1: T1) { unsafe { sys_var2::zend_class_implements(ce as *mut ::core::ffi::c_void, n, a0, a1) } }
pub fn c_zend_class_implements3<C, T0, T1, T2>(ce: *mut C, n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::zend_class_implements(ce as *mut ::core::ffi::c_void, n, a0, a1, a2) } }
pub fn c_zend_class_implements4<C, T0, T1, T2, T3>(ce: *mut C, n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::zend_class_implements(ce as *mut ::core::ffi::c_void, n, a0, a1, a2, a3) } }
pub fn c_zend_class_implements5<C, T0, T1, T2, T3, T4>(ce: *mut C, n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::zend_class_implements(ce as *mut ::core::ffi::c_void, n, a0, a1, a2, a3, a4) } }
pub fn c_zend_class_implements6<C, T0, T1, T2, T3, T4, T5>(ce: *mut C, n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::zend_class_implements(ce as *mut ::core::ffi::c_void, n, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_class_implements7<C, T0, T1, T2, T3, T4, T5, T6>(ce: *mut C, n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::zend_class_implements(ce as *mut ::core::ffi::c_void, n, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_class_implements8<C, T0, T1, T2, T3, T4, T5, T6, T7>(ce: *mut C, n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::zend_class_implements(ce as *mut ::core::ffi::c_void, n, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_xdebug_str_add_fmt0<C>(xs: *mut C, f: *const ::core::ffi::c_char) { unsafe { sys_var2::xdebug_str_add_fmt(xs as *mut ::core::ffi::c_void, f) } }
pub fn c_xdebug_str_add_fmt1<C, T0>(xs: *mut C, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::xdebug_str_add_fmt(xs as *mut ::core::ffi::c_void, f, a0) } }
pub fn c_xdebug_str_add_fmt2<C, T0, T1>(xs: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::xdebug_str_add_fmt(xs as *mut ::core::ffi::c_void, f, a0, a1) } }
pub fn c_xdebug_str_add_fmt3<C, T0, T1, T2>(xs: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::xdebug_str_add_fmt(xs as *mut ::core::ffi::c_void, f, a0, a1, a2) } }
pub fn c_xdebug_str_add_fmt4<C, T0, T1, T2, T3>(xs: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::xdebug_str_add_fmt(xs as *mut ::core::ffi::c_void, f, a0, a1, a2, a3) } }
pub fn c_xdebug_str_add_fmt5<C, T0, T1, T2, T3, T4>(xs: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::xdebug_str_add_fmt(xs as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4) } }
pub fn c_xdebug_str_add_fmt6<C, T0, T1, T2, T3, T4, T5>(xs: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::xdebug_str_add_fmt(xs as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_xdebug_str_add_fmt7<C, T0, T1, T2, T3, T4, T5, T6>(xs: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::xdebug_str_add_fmt(xs as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_xdebug_str_add_fmt8<C, T0, T1, T2, T3, T4, T5, T6, T7>(xs: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::xdebug_str_add_fmt(xs as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_parse_method_parameters0<Z>(n: u32, this_: *mut Z, spec: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_var2::zend_parse_method_parameters(n, this_ as *mut ::core::ffi::c_void, spec) } }
pub fn c_zend_parse_method_parameters1<Z, T0>(n: u32, this_: *mut Z, spec: *const ::core::ffi::c_char, a0: T0) -> ::core::ffi::c_int { unsafe { sys_var2::zend_parse_method_parameters(n, this_ as *mut ::core::ffi::c_void, spec, a0) } }
pub fn c_zend_parse_method_parameters3<Z, T0, T1, T2>(n: u32, this_: *mut Z, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_var2::zend_parse_method_parameters(n, this_ as *mut ::core::ffi::c_void, spec, a0, a1, a2) } }
pub fn c_zend_parse_method_parameters4<Z, T0, T1, T2, T3>(n: u32, this_: *mut Z, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_var2::zend_parse_method_parameters(n, this_ as *mut ::core::ffi::c_void, spec, a0, a1, a2, a3) } }
pub fn c_zend_parse_method_parameters5<Z, T0, T1, T2, T3, T4>(n: u32, this_: *mut Z, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_var2::zend_parse_method_parameters(n, this_ as *mut ::core::ffi::c_void, spec, a0, a1, a2, a3, a4) } }
pub fn c_zend_parse_method_parameters6<Z, T0, T1, T2, T3, T4, T5>(n: u32, this_: *mut Z, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_var2::zend_parse_method_parameters(n, this_ as *mut ::core::ffi::c_void, spec, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_parse_method_parameters7<Z, T0, T1, T2, T3, T4, T5, T6>(n: u32, this_: *mut Z, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_var2::zend_parse_method_parameters(n, this_ as *mut ::core::ffi::c_void, spec, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_parse_method_parameters8<Z, T0, T1, T2, T3, T4, T5, T6, T7>(n: u32, this_: *mut Z, spec: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_var2::zend_parse_method_parameters(n, this_ as *mut ::core::ffi::c_void, spec, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_throw_exception_ex0<C, R>(ce: *mut C, code: i64, f: *const ::core::ffi::c_char) -> *mut R { unsafe { sys_var2::zend_throw_exception_ex(ce as *mut ::core::ffi::c_void, code, f) as *mut R } }
pub fn c_zend_throw_exception_ex1<C, R, T0>(ce: *mut C, code: i64, f: *const ::core::ffi::c_char, a0: T0) -> *mut R { unsafe { sys_var2::zend_throw_exception_ex(ce as *mut ::core::ffi::c_void, code, f, a0) as *mut R } }
pub fn c_zend_throw_exception_ex2<C, R, T0, T1>(ce: *mut C, code: i64, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> *mut R { unsafe { sys_var2::zend_throw_exception_ex(ce as *mut ::core::ffi::c_void, code, f, a0, a1) as *mut R } }
pub fn c_zend_throw_exception_ex3<C, R, T0, T1, T2>(ce: *mut C, code: i64, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> *mut R { unsafe { sys_var2::zend_throw_exception_ex(ce as *mut ::core::ffi::c_void, code, f, a0, a1, a2) as *mut R } }
pub fn c_zend_throw_exception_ex4<C, R, T0, T1, T2, T3>(ce: *mut C, code: i64, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> *mut R { unsafe { sys_var2::zend_throw_exception_ex(ce as *mut ::core::ffi::c_void, code, f, a0, a1, a2, a3) as *mut R } }
pub fn c_zend_throw_exception_ex5<C, R, T0, T1, T2, T3, T4>(ce: *mut C, code: i64, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> *mut R { unsafe { sys_var2::zend_throw_exception_ex(ce as *mut ::core::ffi::c_void, code, f, a0, a1, a2, a3, a4) as *mut R } }
pub fn c_zend_throw_exception_ex6<C, R, T0, T1, T2, T3, T4, T5>(ce: *mut C, code: i64, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> *mut R { unsafe { sys_var2::zend_throw_exception_ex(ce as *mut ::core::ffi::c_void, code, f, a0, a1, a2, a3, a4, a5) as *mut R } }
pub fn c_zend_throw_exception_ex7<C, R, T0, T1, T2, T3, T4, T5, T6>(ce: *mut C, code: i64, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> *mut R { unsafe { sys_var2::zend_throw_exception_ex(ce as *mut ::core::ffi::c_void, code, f, a0, a1, a2, a3, a4, a5, a6) as *mut R } }
pub fn c_zend_throw_exception_ex8<C, R, T0, T1, T2, T3, T4, T5, T6, T7>(ce: *mut C, code: i64, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> *mut R { unsafe { sys_var2::zend_throw_exception_ex(ce as *mut ::core::ffi::c_void, code, f, a0, a1, a2, a3, a4, a5, a6, a7) as *mut R } }
pub fn c_zend_accel_error0(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char) { unsafe { sys_var2::zend_accel_error(l, f) } }
pub fn c_zend_accel_error1<T0>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::zend_accel_error(l, f, a0) } }
pub fn c_zend_accel_error2<T0, T1>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::zend_accel_error(l, f, a0, a1) } }
pub fn c_zend_accel_error3<T0, T1, T2>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::zend_accel_error(l, f, a0, a1, a2) } }
pub fn c_zend_accel_error4<T0, T1, T2, T3>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::zend_accel_error(l, f, a0, a1, a2, a3) } }
pub fn c_zend_accel_error5<T0, T1, T2, T3, T4>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::zend_accel_error(l, f, a0, a1, a2, a3, a4) } }
pub fn c_zend_accel_error6<T0, T1, T2, T3, T4, T5>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::zend_accel_error(l, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_accel_error7<T0, T1, T2, T3, T4, T5, T6>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::zend_accel_error(l, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_accel_error8<T0, T1, T2, T3, T4, T5, T6, T7>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::zend_accel_error(l, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_error_unchecked0(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char) { unsafe { sys_var2::zend_error_unchecked(l, f) } }
pub fn c_zend_error_unchecked1<T0>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::zend_error_unchecked(l, f, a0) } }
pub fn c_zend_error_unchecked2<T0, T1>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::zend_error_unchecked(l, f, a0, a1) } }
pub fn c_zend_error_unchecked3<T0, T1, T2>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::zend_error_unchecked(l, f, a0, a1, a2) } }
pub fn c_zend_error_unchecked4<T0, T1, T2, T3>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::zend_error_unchecked(l, f, a0, a1, a2, a3) } }
pub fn c_zend_error_unchecked5<T0, T1, T2, T3, T4>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::zend_error_unchecked(l, f, a0, a1, a2, a3, a4) } }
pub fn c_zend_error_unchecked6<T0, T1, T2, T3, T4, T5>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::zend_error_unchecked(l, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_error_unchecked7<T0, T1, T2, T3, T4, T5, T6>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::zend_error_unchecked(l, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_error_unchecked8<T0, T1, T2, T3, T4, T5, T6, T7>(l: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::zend_error_unchecked(l, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_argument_count_error0(f: *const ::core::ffi::c_char) { unsafe { sys_var2::zend_argument_count_error(f) } }
pub fn c_zend_argument_count_error1<T0>(f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::zend_argument_count_error(f, a0) } }
pub fn c_zend_argument_count_error2<T0, T1>(f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::zend_argument_count_error(f, a0, a1) } }
pub fn c_zend_argument_count_error4<T0, T1, T2, T3>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::zend_argument_count_error(f, a0, a1, a2, a3) } }
pub fn c_zend_argument_count_error5<T0, T1, T2, T3, T4>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::zend_argument_count_error(f, a0, a1, a2, a3, a4) } }
pub fn c_zend_argument_count_error6<T0, T1, T2, T3, T4, T5>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::zend_argument_count_error(f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_argument_count_error7<T0, T1, T2, T3, T4, T5, T6>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::zend_argument_count_error(f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_argument_count_error8<T0, T1, T2, T3, T4, T5, T6, T7>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::zend_argument_count_error(f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_file_printf2<C, T0, T1>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_var2::file_printf(ms as *mut ::core::ffi::c_void, f, a0, a1) } }
pub fn c_file_printf3<C, T0, T1, T2>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_var2::file_printf(ms as *mut ::core::ffi::c_void, f, a0, a1, a2) } }
pub fn c_file_printf4<C, T0, T1, T2, T3>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_var2::file_printf(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3) } }
pub fn c_file_printf5<C, T0, T1, T2, T3, T4>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_var2::file_printf(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4) } }
pub fn c_file_printf6<C, T0, T1, T2, T3, T4, T5>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_var2::file_printf(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_file_printf7<C, T0, T1, T2, T3, T4, T5, T6>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_var2::file_printf(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_file_printf8<C, T0, T1, T2, T3, T4, T5, T6, T7>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_var2::file_printf(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_php_stream_wrapper_log_error0<C>(w: *const C, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char) { unsafe { sys_var2::php_stream_wrapper_log_error(w as *const ::core::ffi::c_void, o, f) } }
pub fn c_php_stream_wrapper_log_error1<C, T0>(w: *const C, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::php_stream_wrapper_log_error(w as *const ::core::ffi::c_void, o, f, a0) } }
pub fn c_php_stream_wrapper_log_error2<C, T0, T1>(w: *const C, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::php_stream_wrapper_log_error(w as *const ::core::ffi::c_void, o, f, a0, a1) } }
pub fn c_php_stream_wrapper_log_error3<C, T0, T1, T2>(w: *const C, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::php_stream_wrapper_log_error(w as *const ::core::ffi::c_void, o, f, a0, a1, a2) } }
pub fn c_php_stream_wrapper_log_error4<C, T0, T1, T2, T3>(w: *const C, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::php_stream_wrapper_log_error(w as *const ::core::ffi::c_void, o, f, a0, a1, a2, a3) } }
pub fn c_php_stream_wrapper_log_error5<C, T0, T1, T2, T3, T4>(w: *const C, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::php_stream_wrapper_log_error(w as *const ::core::ffi::c_void, o, f, a0, a1, a2, a3, a4) } }
pub fn c_php_stream_wrapper_log_error6<C, T0, T1, T2, T3, T4, T5>(w: *const C, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::php_stream_wrapper_log_error(w as *const ::core::ffi::c_void, o, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_php_stream_wrapper_log_error7<C, T0, T1, T2, T3, T4, T5, T6>(w: *const C, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::php_stream_wrapper_log_error(w as *const ::core::ffi::c_void, o, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_php_stream_wrapper_log_error8<C, T0, T1, T2, T3, T4, T5, T6, T7>(w: *const C, o: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::php_stream_wrapper_log_error(w as *const ::core::ffi::c_void, o, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_error_at0<S>(l: ::core::ffi::c_int, file: *mut S, line: u32, f: *const ::core::ffi::c_char) { unsafe { sys_var2::zend_error_at(l, file as *mut ::core::ffi::c_void, line, f) } }
pub fn c_zend_error_at1<S, T0>(l: ::core::ffi::c_int, file: *mut S, line: u32, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::zend_error_at(l, file as *mut ::core::ffi::c_void, line, f, a0) } }
pub fn c_zend_error_at2<S, T0, T1>(l: ::core::ffi::c_int, file: *mut S, line: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::zend_error_at(l, file as *mut ::core::ffi::c_void, line, f, a0, a1) } }
pub fn c_zend_error_at3<S, T0, T1, T2>(l: ::core::ffi::c_int, file: *mut S, line: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::zend_error_at(l, file as *mut ::core::ffi::c_void, line, f, a0, a1, a2) } }
pub fn c_zend_error_at4<S, T0, T1, T2, T3>(l: ::core::ffi::c_int, file: *mut S, line: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::zend_error_at(l, file as *mut ::core::ffi::c_void, line, f, a0, a1, a2, a3) } }
pub fn c_zend_error_at5<S, T0, T1, T2, T3, T4>(l: ::core::ffi::c_int, file: *mut S, line: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::zend_error_at(l, file as *mut ::core::ffi::c_void, line, f, a0, a1, a2, a3, a4) } }
pub fn c_zend_error_at6<S, T0, T1, T2, T3, T4, T5>(l: ::core::ffi::c_int, file: *mut S, line: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::zend_error_at(l, file as *mut ::core::ffi::c_void, line, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_zend_error_at7<S, T0, T1, T2, T3, T4, T5, T6>(l: ::core::ffi::c_int, file: *mut S, line: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::zend_error_at(l, file as *mut ::core::ffi::c_void, line, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_zend_error_at8<S, T0, T1, T2, T3, T4, T5, T6, T7>(l: ::core::ffi::c_int, file: *mut S, line: u32, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::zend_error_at(l, file as *mut ::core::ffi::c_void, line, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_fcntl0(fd: ::core::ffi::c_int, cmd: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_var2::fcntl(fd, cmd) } }
pub fn c_fcntl1<T0>(fd: ::core::ffi::c_int, cmd: ::core::ffi::c_int, a0: T0) -> ::core::ffi::c_int { unsafe { sys_var2::fcntl(fd, cmd, a0) } }
pub fn c_fcntl2<T0, T1>(fd: ::core::ffi::c_int, cmd: ::core::ffi::c_int, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_var2::fcntl(fd, cmd, a0, a1) } }
pub fn c_fcntl3<T0, T1, T2>(fd: ::core::ffi::c_int, cmd: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_var2::fcntl(fd, cmd, a0, a1, a2) } }
pub fn c_fcntl4<T0, T1, T2, T3>(fd: ::core::ffi::c_int, cmd: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_var2::fcntl(fd, cmd, a0, a1, a2, a3) } }
pub fn c_fcntl5<T0, T1, T2, T3, T4>(fd: ::core::ffi::c_int, cmd: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_var2::fcntl(fd, cmd, a0, a1, a2, a3, a4) } }
pub fn c_fcntl6<T0, T1, T2, T3, T4, T5>(fd: ::core::ffi::c_int, cmd: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_var2::fcntl(fd, cmd, a0, a1, a2, a3, a4, a5) } }
pub fn c_fcntl7<T0, T1, T2, T3, T4, T5, T6>(fd: ::core::ffi::c_int, cmd: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_var2::fcntl(fd, cmd, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_fcntl8<T0, T1, T2, T3, T4, T5, T6, T7>(fd: ::core::ffi::c_int, cmd: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_var2::fcntl(fd, cmd, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_open0(p: *const ::core::ffi::c_char, fl: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_var2::open(p, fl) } }
pub fn c_open1<T0>(p: *const ::core::ffi::c_char, fl: ::core::ffi::c_int, a0: T0) -> ::core::ffi::c_int { unsafe { sys_var2::open(p, fl, a0) } }
pub fn c_open2<T0, T1>(p: *const ::core::ffi::c_char, fl: ::core::ffi::c_int, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_var2::open(p, fl, a0, a1) } }
pub fn c_open3<T0, T1, T2>(p: *const ::core::ffi::c_char, fl: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_var2::open(p, fl, a0, a1, a2) } }
pub fn c_open4<T0, T1, T2, T3>(p: *const ::core::ffi::c_char, fl: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_var2::open(p, fl, a0, a1, a2, a3) } }
pub fn c_open5<T0, T1, T2, T3, T4>(p: *const ::core::ffi::c_char, fl: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_var2::open(p, fl, a0, a1, a2, a3, a4) } }
pub fn c_open6<T0, T1, T2, T3, T4, T5>(p: *const ::core::ffi::c_char, fl: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_var2::open(p, fl, a0, a1, a2, a3, a4, a5) } }
pub fn c_open7<T0, T1, T2, T3, T4, T5, T6>(p: *const ::core::ffi::c_char, fl: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_var2::open(p, fl, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_open8<T0, T1, T2, T3, T4, T5, T6, T7>(p: *const ::core::ffi::c_char, fl: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_var2::open(p, fl, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_sscanf0(s: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_var2::sscanf(s, f) } }
pub fn c_sscanf1<T0>(s: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0) -> ::core::ffi::c_int { unsafe { sys_var2::sscanf(s, f, a0) } }
pub fn c_sscanf2<T0, T1>(s: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_var2::sscanf(s, f, a0, a1) } }
pub fn c_sscanf3<T0, T1, T2>(s: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_var2::sscanf(s, f, a0, a1, a2) } }
pub fn c_sscanf4<T0, T1, T2, T3>(s: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_var2::sscanf(s, f, a0, a1, a2, a3) } }
pub fn c_sscanf5<T0, T1, T2, T3, T4>(s: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_var2::sscanf(s, f, a0, a1, a2, a3, a4) } }
pub fn c_sscanf6<T0, T1, T2, T3, T4, T5>(s: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_var2::sscanf(s, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_sscanf7<T0, T1, T2, T3, T4, T5, T6>(s: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_var2::sscanf(s, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_sscanf8<T0, T1, T2, T3, T4, T5, T6, T7>(s: *const ::core::ffi::c_char, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_var2::sscanf(s, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_ioctl0(fd: ::core::ffi::c_int, req: ::core::ffi::c_ulong) -> ::core::ffi::c_int { unsafe { sys_var2::ioctl(fd, req) } }
pub fn c_ioctl1<T0>(fd: ::core::ffi::c_int, req: ::core::ffi::c_ulong, a0: T0) -> ::core::ffi::c_int { unsafe { sys_var2::ioctl(fd, req, a0) } }
pub fn c_ioctl2<T0, T1>(fd: ::core::ffi::c_int, req: ::core::ffi::c_ulong, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_var2::ioctl(fd, req, a0, a1) } }
pub fn c_ioctl3<T0, T1, T2>(fd: ::core::ffi::c_int, req: ::core::ffi::c_ulong, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_var2::ioctl(fd, req, a0, a1, a2) } }
pub fn c_ioctl4<T0, T1, T2, T3>(fd: ::core::ffi::c_int, req: ::core::ffi::c_ulong, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_var2::ioctl(fd, req, a0, a1, a2, a3) } }
pub fn c_ioctl5<T0, T1, T2, T3, T4>(fd: ::core::ffi::c_int, req: ::core::ffi::c_ulong, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_var2::ioctl(fd, req, a0, a1, a2, a3, a4) } }
pub fn c_ioctl6<T0, T1, T2, T3, T4, T5>(fd: ::core::ffi::c_int, req: ::core::ffi::c_ulong, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_var2::ioctl(fd, req, a0, a1, a2, a3, a4, a5) } }
pub fn c_ioctl7<T0, T1, T2, T3, T4, T5, T6>(fd: ::core::ffi::c_int, req: ::core::ffi::c_ulong, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_var2::ioctl(fd, req, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_ioctl8<T0, T1, T2, T3, T4, T5, T6, T7>(fd: ::core::ffi::c_int, req: ::core::ffi::c_ulong, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_var2::ioctl(fd, req, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_file_error0<C>(ms: *mut C, e: ::core::ffi::c_int, f: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_var2::file_error(ms as *mut ::core::ffi::c_void, e, f) } }
pub fn c_file_error1<C, T0>(ms: *mut C, e: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0) -> ::core::ffi::c_int { unsafe { sys_var2::file_error(ms as *mut ::core::ffi::c_void, e, f, a0) } }
pub fn c_file_error2<C, T0, T1>(ms: *mut C, e: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_var2::file_error(ms as *mut ::core::ffi::c_void, e, f, a0, a1) } }
pub fn c_file_error3<C, T0, T1, T2>(ms: *mut C, e: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> ::core::ffi::c_int { unsafe { sys_var2::file_error(ms as *mut ::core::ffi::c_void, e, f, a0, a1, a2) } }
pub fn c_file_error4<C, T0, T1, T2, T3>(ms: *mut C, e: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> ::core::ffi::c_int { unsafe { sys_var2::file_error(ms as *mut ::core::ffi::c_void, e, f, a0, a1, a2, a3) } }
pub fn c_file_error5<C, T0, T1, T2, T3, T4>(ms: *mut C, e: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> ::core::ffi::c_int { unsafe { sys_var2::file_error(ms as *mut ::core::ffi::c_void, e, f, a0, a1, a2, a3, a4) } }
pub fn c_file_error6<C, T0, T1, T2, T3, T4, T5>(ms: *mut C, e: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> ::core::ffi::c_int { unsafe { sys_var2::file_error(ms as *mut ::core::ffi::c_void, e, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_file_error7<C, T0, T1, T2, T3, T4, T5, T6>(ms: *mut C, e: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> ::core::ffi::c_int { unsafe { sys_var2::file_error(ms as *mut ::core::ffi::c_void, e, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_file_error8<C, T0, T1, T2, T3, T4, T5, T6, T7>(ms: *mut C, e: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> ::core::ffi::c_int { unsafe { sys_var2::file_error(ms as *mut ::core::ffi::c_void, e, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_file_magwarn0<C>(ms: *mut C, f: *const ::core::ffi::c_char) { unsafe { sys_var2::file_magwarn(ms as *mut ::core::ffi::c_void, f) } }
pub fn c_file_magwarn1<C, T0>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::file_magwarn(ms as *mut ::core::ffi::c_void, f, a0) } }
pub fn c_file_magwarn2<C, T0, T1>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::file_magwarn(ms as *mut ::core::ffi::c_void, f, a0, a1) } }
pub fn c_file_magwarn3<C, T0, T1, T2>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::file_magwarn(ms as *mut ::core::ffi::c_void, f, a0, a1, a2) } }
pub fn c_file_magwarn4<C, T0, T1, T2, T3>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::file_magwarn(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3) } }
pub fn c_file_magwarn5<C, T0, T1, T2, T3, T4>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::file_magwarn(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4) } }
pub fn c_file_magwarn6<C, T0, T1, T2, T3, T4, T5>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::file_magwarn(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_file_magwarn7<C, T0, T1, T2, T3, T4, T5, T6>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::file_magwarn(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_file_magwarn8<C, T0, T1, T2, T3, T4, T5, T6, T7>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::file_magwarn(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_file_magerror0<C>(ms: *mut C, f: *const ::core::ffi::c_char) { unsafe { sys_var2::file_magerror(ms as *mut ::core::ffi::c_void, f) } }
pub fn c_file_magerror1<C, T0>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::file_magerror(ms as *mut ::core::ffi::c_void, f, a0) } }
pub fn c_file_magerror2<C, T0, T1>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::file_magerror(ms as *mut ::core::ffi::c_void, f, a0, a1) } }
pub fn c_file_magerror3<C, T0, T1, T2>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::file_magerror(ms as *mut ::core::ffi::c_void, f, a0, a1, a2) } }
pub fn c_file_magerror4<C, T0, T1, T2, T3>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::file_magerror(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3) } }
pub fn c_file_magerror5<C, T0, T1, T2, T3, T4>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::file_magerror(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4) } }
pub fn c_file_magerror6<C, T0, T1, T2, T3, T4, T5>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::file_magerror(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_file_magerror7<C, T0, T1, T2, T3, T4, T5, T6>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::file_magerror(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_file_magerror8<C, T0, T1, T2, T3, T4, T5, T6, T7>(ms: *mut C, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::file_magerror(ms as *mut ::core::ffi::c_void, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_php_info_print_table_header0(n: ::core::ffi::c_int) { unsafe { sys_var2::php_info_print_table_header(n) } }
pub fn c_php_info_print_table_header1<T0>(n: ::core::ffi::c_int, a0: T0) { unsafe { sys_var2::php_info_print_table_header(n, a0) } }
pub fn c_php_info_print_table_header2<T0, T1>(n: ::core::ffi::c_int, a0: T0, a1: T1) { unsafe { sys_var2::php_info_print_table_header(n, a0, a1) } }
pub fn c_php_info_print_table_header3<T0, T1, T2>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::php_info_print_table_header(n, a0, a1, a2) } }
pub fn c_php_info_print_table_header4<T0, T1, T2, T3>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::php_info_print_table_header(n, a0, a1, a2, a3) } }
pub fn c_php_info_print_table_header5<T0, T1, T2, T3, T4>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::php_info_print_table_header(n, a0, a1, a2, a3, a4) } }
pub fn c_php_info_print_table_header6<T0, T1, T2, T3, T4, T5>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::php_info_print_table_header(n, a0, a1, a2, a3, a4, a5) } }
pub fn c_php_info_print_table_header7<T0, T1, T2, T3, T4, T5, T6>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::php_info_print_table_header(n, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_php_info_print_table_header8<T0, T1, T2, T3, T4, T5, T6, T7>(n: ::core::ffi::c_int, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::php_info_print_table_header(n, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_strpprintf_unchecked0<R>(n: usize, f: *const ::core::ffi::c_char) -> *mut R { unsafe { sys_var2::zend_strpprintf_unchecked(n, f) as *mut R } }
pub fn c_zend_strpprintf_unchecked1<R, T0>(n: usize, f: *const ::core::ffi::c_char, a0: T0) -> *mut R { unsafe { sys_var2::zend_strpprintf_unchecked(n, f, a0) as *mut R } }
pub fn c_zend_strpprintf_unchecked2<R, T0, T1>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> *mut R { unsafe { sys_var2::zend_strpprintf_unchecked(n, f, a0, a1) as *mut R } }
pub fn c_zend_strpprintf_unchecked3<R, T0, T1, T2>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> *mut R { unsafe { sys_var2::zend_strpprintf_unchecked(n, f, a0, a1, a2) as *mut R } }
pub fn c_zend_strpprintf_unchecked4<R, T0, T1, T2, T3>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> *mut R { unsafe { sys_var2::zend_strpprintf_unchecked(n, f, a0, a1, a2, a3) as *mut R } }
pub fn c_zend_strpprintf_unchecked5<R, T0, T1, T2, T3, T4>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> *mut R { unsafe { sys_var2::zend_strpprintf_unchecked(n, f, a0, a1, a2, a3, a4) as *mut R } }
pub fn c_zend_strpprintf_unchecked6<R, T0, T1, T2, T3, T4, T5>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> *mut R { unsafe { sys_var2::zend_strpprintf_unchecked(n, f, a0, a1, a2, a3, a4, a5) as *mut R } }
pub fn c_zend_strpprintf_unchecked7<R, T0, T1, T2, T3, T4, T5, T6>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> *mut R { unsafe { sys_var2::zend_strpprintf_unchecked(n, f, a0, a1, a2, a3, a4, a5, a6) as *mut R } }
pub fn c_zend_strpprintf_unchecked8<R, T0, T1, T2, T3, T4, T5, T6, T7>(n: usize, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> *mut R { unsafe { sys_var2::zend_strpprintf_unchecked(n, f, a0, a1, a2, a3, a4, a5, a6, a7) as *mut R } }
pub fn c_sqlite3_mprintf0(f: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char { unsafe { sys_var2::sqlite3_mprintf(f) } }
pub fn c_sqlite3_mprintf1<T0>(f: *const ::core::ffi::c_char, a0: T0) -> *mut ::core::ffi::c_char { unsafe { sys_var2::sqlite3_mprintf(f, a0) } }
pub fn c_sqlite3_mprintf2<T0, T1>(f: *const ::core::ffi::c_char, a0: T0, a1: T1) -> *mut ::core::ffi::c_char { unsafe { sys_var2::sqlite3_mprintf(f, a0, a1) } }
pub fn c_sqlite3_mprintf3<T0, T1, T2>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) -> *mut ::core::ffi::c_char { unsafe { sys_var2::sqlite3_mprintf(f, a0, a1, a2) } }
pub fn c_sqlite3_mprintf4<T0, T1, T2, T3>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) -> *mut ::core::ffi::c_char { unsafe { sys_var2::sqlite3_mprintf(f, a0, a1, a2, a3) } }
pub fn c_sqlite3_mprintf5<T0, T1, T2, T3, T4>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) -> *mut ::core::ffi::c_char { unsafe { sys_var2::sqlite3_mprintf(f, a0, a1, a2, a3, a4) } }
pub fn c_sqlite3_mprintf6<T0, T1, T2, T3, T4, T5>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) -> *mut ::core::ffi::c_char { unsafe { sys_var2::sqlite3_mprintf(f, a0, a1, a2, a3, a4, a5) } }
pub fn c_sqlite3_mprintf7<T0, T1, T2, T3, T4, T5, T6>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) -> *mut ::core::ffi::c_char { unsafe { sys_var2::sqlite3_mprintf(f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_sqlite3_mprintf8<T0, T1, T2, T3, T4, T5, T6, T7>(f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) -> *mut ::core::ffi::c_char { unsafe { sys_var2::sqlite3_mprintf(f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_syslog0(pri: ::core::ffi::c_int, f: *const ::core::ffi::c_char) { unsafe { sys_var2::syslog(pri, f) } }
pub fn c_syslog1<T0>(pri: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0) { unsafe { sys_var2::syslog(pri, f, a0) } }
pub fn c_syslog2<T0, T1>(pri: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1) { unsafe { sys_var2::syslog(pri, f, a0, a1) } }
pub fn c_syslog3<T0, T1, T2>(pri: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2) { unsafe { sys_var2::syslog(pri, f, a0, a1, a2) } }
pub fn c_syslog4<T0, T1, T2, T3>(pri: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3) { unsafe { sys_var2::syslog(pri, f, a0, a1, a2, a3) } }
pub fn c_syslog5<T0, T1, T2, T3, T4>(pri: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4) { unsafe { sys_var2::syslog(pri, f, a0, a1, a2, a3, a4) } }
pub fn c_syslog6<T0, T1, T2, T3, T4, T5>(pri: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5) { unsafe { sys_var2::syslog(pri, f, a0, a1, a2, a3, a4, a5) } }
pub fn c_syslog7<T0, T1, T2, T3, T4, T5, T6>(pri: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6) { unsafe { sys_var2::syslog(pri, f, a0, a1, a2, a3, a4, a5, a6) } }
pub fn c_syslog8<T0, T1, T2, T3, T4, T5, T6, T7>(pri: ::core::ffi::c_int, f: *const ::core::ffi::c_char, a0: T0, a1: T1, a2: T2, a3: T3, a4: T4, a5: T5, a6: T6, a7: T7) { unsafe { sys_var2::syslog(pri, f, a0, a1, a2, a3, a4, a5, a6, a7) } }
pub fn c_zend_undefined_method<C, S>(ce: *const C, m: *const S) { unsafe { sys_var2::zend_undefined_method(ce as *const ::core::ffi::c_void, m as *const ::core::ffi::c_void) } }
pub fn c___errno_location() -> *mut ::core::ffi::c_int { unsafe { sys_var2::__errno_location() } }
pub fn c___ctype_b_loc() -> *mut *const u16 { unsafe { sys_var2::__ctype_b_loc() } }
pub fn c_atoi(s: *const ::core::ffi::c_char) -> ::core::ffi::c_int { unsafe { sys_var2::atoi(s) } }
pub fn c_atol(s: *const ::core::ffi::c_char) -> ::core::ffi::c_long { unsafe { sys_var2::atol(s) } }
pub fn c_strrchr(s: *const ::core::ffi::c_char, c: ::core::ffi::c_int) -> *mut ::core::ffi::c_char { unsafe { sys_var2::strrchr(s, c) } }
pub fn c_read(fd: ::core::ffi::c_int, b: *mut ::core::ffi::c_void, n: usize) -> isize { unsafe { sys_var2::read(fd, b, n) } }
pub fn c_write(fd: ::core::ffi::c_int, b: *const ::core::ffi::c_void, n: usize) -> isize { unsafe { sys_var2::write(fd, b, n) } }
pub fn c_fopen<R>(p: *const ::core::ffi::c_char, m: *const ::core::ffi::c_char) -> *mut R { unsafe { sys_var2::fopen(p, m) as *mut R } }
pub fn c_strtok_r(s: *mut ::core::ffi::c_char, d: *const ::core::ffi::c_char, save: *mut *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char { unsafe { sys_var2::strtok_r(s, d, save) } }
pub fn c_strlcpy(d: *mut ::core::ffi::c_char, s: *const ::core::ffi::c_char, n: usize) -> usize { unsafe { sys_var2::strlcpy(d, s, n) } }
pub fn c_siglongjmp<C>(env: *mut C, v: ::core::ffi::c_int) -> ! { unsafe { sys_var2::siglongjmp(env as *mut ::core::ffi::c_void, v) } }
pub fn c___sigsetjmp<C>(env: *mut C, save: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_var2::__sigsetjmp(env as *mut ::core::ffi::c_void, save) } }
pub fn c_xmlAddChild<P0, P1, R>(p0: *const P0, p1: *const P1) -> *mut R { unsafe { sys_var2::xmlAddChild(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_xmlNewDocNode<P0, P1, P2, P3, R>(p0: *const P0, p1: *const P1, p2: *const P2, p3: *const P3) -> *mut R { unsafe { sys_var2::xmlNewDocNode(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2 as *mut ::core::ffi::c_void, p3 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_xmlStrdup<P0>(p0: *const P0) -> *mut u8 { unsafe { sys_var2::xmlStrdup(p0 as *mut ::core::ffi::c_void) } }
pub fn c_xmlDocGetRootElement<P0, R>(p0: *const P0) -> *mut R { unsafe { sys_var2::xmlDocGetRootElement(p0 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_xmlValidateName<P0, P1>(p0: *const P0, p1: *const P1) -> ::core::ffi::c_int { unsafe { sys_var2::xmlValidateName(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) } }
pub fn c_xmlStrlen<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_var2::xmlStrlen(p0 as *mut ::core::ffi::c_void) } }
pub fn c_xmlFreeDoc<P0>(p0: *const P0) { unsafe { sys_var2::xmlFreeDoc(p0 as *mut ::core::ffi::c_void) } }
pub fn c_xmlSearchNs<P0, P1, P2, R>(p0: *const P0, p1: *const P1, p2: *const P2) -> *mut R { unsafe { sys_var2::xmlSearchNs(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_xmlNewNs<P0, P1, P2, R>(p0: *const P0, p1: *const P1, p2: *const P2) -> *mut R { unsafe { sys_var2::xmlNewNs(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void, p2 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_MagickRelinquishMemory<P0, R>(p0: *const P0) -> *mut R { unsafe { sys_var2::MagickRelinquishMemory(p0 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_PQresultStatus<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_var2::PQresultStatus(p0 as *mut ::core::ffi::c_void) } }
pub fn c_PQexec<P0, P1, R>(p0: *const P0, p1: *const P1) -> *mut R { unsafe { sys_var2::PQexec(p0 as *mut ::core::ffi::c_void, p1 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_PQstatus<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_var2::PQstatus(p0 as *mut ::core::ffi::c_void) } }
pub fn c_PQgetResult<P0, R>(p0: *const P0) -> *mut R { unsafe { sys_var2::PQgetResult(p0 as *mut ::core::ffi::c_void) as *mut R } }
pub fn c_PQfreemem<P0>(p0: *const P0) { unsafe { sys_var2::PQfreemem(p0 as *mut ::core::ffi::c_void) } }
pub fn c_EVP_PKEY_free<P0>(p0: *const P0) { unsafe { sys_var2::EVP_PKEY_free(p0 as *mut ::core::ffi::c_void) } }
pub fn c_BIO_free<P0>(p0: *const P0) -> ::core::ffi::c_int { unsafe { sys_var2::BIO_free(p0 as *mut ::core::ffi::c_void) } }
pub fn c_X509_free<P0>(p0: *const P0) { unsafe { sys_var2::X509_free(p0 as *mut ::core::ffi::c_void) } }
pub fn c_randombytes_buf(b: *mut ::core::ffi::c_void, n: usize) { unsafe { sys_var2::randombytes_buf(b, n) } }
pub fn c_ldap_err2string(e: ::core::ffi::c_int) -> *mut ::core::ffi::c_char { unsafe { sys_var2::ldap_err2string(e) } }
pub fn c_curl_easy_setopt0<H>(h: *mut H, o: ::core::ffi::c_int) -> ::core::ffi::c_int { unsafe { sys_var2::curl_easy_setopt(h as *mut ::core::ffi::c_void, o) } }
pub fn c_curl_easy_setopt1<H, T0>(h: *mut H, o: ::core::ffi::c_int, a0: T0) -> ::core::ffi::c_int { unsafe { sys_var2::curl_easy_setopt(h as *mut ::core::ffi::c_void, o, a0) } }
pub fn c_curl_easy_setopt2<H, T0, T1>(h: *mut H, o: ::core::ffi::c_int, a0: T0, a1: T1) -> ::core::ffi::c_int { unsafe { sys_var2::curl_easy_setopt(h as *mut ::core::ffi::c_void, o, a0, a1) } }

/// Const-context transmute for fn-pointer table entries whose
/// declared field type erases the context type (hash ops tables).
/// Quarantined here so call sites in static initializers stay
/// safe; A and B must be same-size Copy types (fn pointers).
pub const fn transmute_const<A: Copy, B: Copy>(v: A) -> B {
    unsafe { ::core::mem::transmute_copy(&v) }
}

const GC_FLAGS_SHIFT: ::core::ffi::c_int = 0;
const GC_FLAGS_MASK: ::core::ffi::c_int = 0x3f0;
const GC_IMMUTABLE: ::core::ffi::c_int = 1 << 6;
const GC_PERSISTENT: ::core::ffi::c_int = 1 << 7;
const GC_NOT_COLLECTABLE: ::core::ffi::c_int = 1 << 4;
const IS_STRING: ::core::ffi::c_int = 6;
const GC_STRING: ::core::ffi::c_int = IS_STRING | GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT;
const IS_STR_INTERNED: ::core::ffi::c_int = GC_IMMUTABLE;
const IS_STR_PERSISTENT: ::core::ffi::c_int = GC_PERSISTENT;

unsafe extern "C" {
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    safe fn zend_string_hash_func(str: *mut zend_string) -> u64;
    safe fn zend_hash_func(str: *const ::core::ffi::c_char, len: usize) -> u64;
    safe fn __zend_malloc(len: usize) -> *mut ::core::ffi::c_void;
    safe fn _femalloc(size: usize) -> *mut ::core::ffi::c_void;
    safe fn _emalloc(size: usize) -> *mut ::core::ffi::c_void;
    safe fn _efree(ptr: *mut ::core::ffi::c_void);
    fn free(ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        dest: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
        n: usize,
    ) -> *mut ::core::ffi::c_void;
    safe fn zend_hash_str_find(
        ht: *const HashTable,
        key: *const ::core::ffi::c_char,
        len: usize,
    ) -> *mut zval;
    safe fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
}

#[inline(always)]
pub fn zval_get_type(mut pz: *const zval) -> u8 {
    unsafe {
    (*pz).u1.v.type_0
    }
}

#[inline(always)]
pub fn zval_gc_flags(gc_type_info: u32) -> u32 {
    gc_type_info >> GC_FLAGS_SHIFT & (GC_FLAGS_MASK >> GC_FLAGS_SHIFT) as u32
}

#[inline(always)]
pub fn zend_gc_set_refcount(p: &mut zend_refcounted_h, rc: u32) -> u32 {
    (*p).refcount = rc;
    (*p).refcount
}

#[inline(always)]
pub fn zend_gc_delref(p: &mut zend_refcounted_h) -> u32 {
    (*p).refcount = (*p).refcount.wrapping_sub(1);
    (*p).refcount
}

#[inline(always)]
pub fn zend_gc_addref(p: &mut zend_refcounted_h) -> u32 {
    (*p).refcount = (*p).refcount.wrapping_add(1);
    (*p).refcount
}

#[inline(always)]
pub fn zend_gc_refcount(p: &zend_refcounted_h) -> u32 {
    (*p).refcount
}

#[inline(always)]
pub fn zend_gc_try_delref(p: *mut zend_refcounted_h) {
    unsafe {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as u32) {
        (*p).refcount = (*p).refcount.wrapping_sub(1);
    }
    }
}

#[inline(always)]
pub fn zend_hash_num_elements(ht: &HashTable) -> u32 {
    (*ht).nNumOfElements
}

#[inline(always)]
pub fn zval_addref_p(pz: *mut zval) -> u32 {
    unsafe {
    zend_gc_addref(&mut (*(*pz).value.counted).gc)
    }
}

#[inline(always)]
pub fn zval_delref_p(pz: *mut zval) -> u32 {
    unsafe {
    zend_gc_delref(&mut (*(*pz).value.counted).gc)
    }
}

#[inline(always)]
pub fn zend_string_falloc(
    len: usize,
    persistent: bool,
    fallible: bool,
) -> *mut zend_string {
    unsafe {
    let size = (24 as usize)
        .wrapping_add(len)
        .wrapping_add(1 as usize)
        .wrapping_add(8 as ::core::ffi::c_int as usize)
        .wrapping_sub(1 as usize)
        & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize);
    let ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        __zend_malloc(size)
    } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
        _femalloc(size)
    } else {
        _emalloc(size)
    }) as *mut zend_string;
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        return ret;
    }
    zend_gc_set_refcount(&mut (*ret).gc, 1 as u32);
    (*ret).gc.u.type_info = (GC_STRING
        | (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            IS_STR_PERSISTENT
        } else {
            0 as ::core::ffi::c_int
        }) << GC_FLAGS_SHIFT) as u32;
    (*ret).h = 0 as u64;
    (*ret).len = len;
    ret
    }
}

#[inline(always)]
pub fn zend_string_alloc(len: usize, persistent: bool) -> *mut zend_string {
    unsafe {
    zend_string_falloc(len, persistent, false)
    }
}

#[inline(always)]
pub fn zend_string_init(
    str: *const ::core::ffi::c_char,
    len: usize,
    persistent: bool,
) -> *mut zend_string {
    unsafe {
    let ret = zend_string_alloc(len, persistent);
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    ret
    }
}

#[inline(always)]
pub fn zend_string_release_ex(s: *mut zend_string, persistent: bool) {
    unsafe {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) && zend_gc_delref(&mut (*s).gc) == 0 as u32
    {
        if persistent {
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        }
    }
    }
}

#[inline(always)]
pub fn zend_string_release(s: *mut zend_string) {
    unsafe {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) && zend_gc_delref(&mut (*s).gc) == 0 as u32
    {
        if zval_gc_flags((*s).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as u32
            != 0
        {
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        }
    }
    }
}

#[inline(always)]
pub fn zend_string_delref(s: *mut zend_string) -> u32 {
    unsafe {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as u32) {
        return zend_gc_delref(&mut (*s).gc);
    }
    1 as u32
    }
}

#[inline(always)]
pub fn zend_string_copy(s: *mut zend_string) -> *mut zend_string {
    unsafe {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) {
        zend_gc_addref(&mut (*s).gc);
    }
    s
    }
}

#[inline(always)]
pub fn zend_hash_str_find_ptr(
    ht: *const HashTable,
    str: *const ::core::ffi::c_char,
    len: usize,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let zv = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr
    } else {
        ::core::ptr::null_mut()
    }
    }
}

#[inline(always)]
pub fn zend_hash_find_ptr(
    ht: *const HashTable,
    key: *mut zend_string,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let zv = zend_hash_find(ht, key);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr
    } else {
        ::core::ptr::null_mut()
    }
    }
}

// --- round 111 b3: parse-arg + string misc helpers ---

pub type zend_long = i64;
pub type zend_object = php_zend_layout::NominalObject;
const IS_NULL: ::core::ffi::c_int = 1;

unsafe extern "C" {
    fn memcmp(
        s1: *const ::core::ffi::c_void,
        s2: *const ::core::ffi::c_void,
        n: usize,
    ) -> ::core::ffi::c_int;
    fn strlen(s: *const ::core::ffi::c_char) -> usize;
    safe fn zend_parse_arg_str_slow(arg: *mut zval, dest: *mut *mut zend_string, arg_num: u32) -> bool;
    safe fn zend_flf_parse_arg_str_slow(
        arg: *mut zval,
        dest: *mut *mut zend_string,
        arg_num: u32,
    ) -> bool;
    safe fn zend_parse_arg_long_slow(arg: *const zval, dest: *mut zend_long, arg_num: u32) -> bool;
    safe fn zend_flf_parse_arg_long_slow(
        arg: *const zval,
        dest: *mut zend_long,
        arg_num: u32,
    ) -> bool;
    safe fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: u32) -> bool;
    safe fn zend_flf_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: u32) -> bool;
    safe fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    safe fn _safe_malloc(nmemb: usize, size: usize, offset: usize) -> *mut ::core::ffi::c_void;
    safe fn _safe_femalloc(nmemb: usize, size: usize, offset: usize) -> *mut ::core::ffi::c_void;
    safe fn _safe_emalloc(nmemb: usize, size: usize, offset: usize) -> *mut ::core::ffi::c_void;
    safe fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut ::core::ffi::c_void;
    safe fn _safe_ferealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut ::core::ffi::c_void;
    safe fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut ::core::ffi::c_void;
    safe fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
}

#[inline(always)]
pub fn zend_str_has_nul_byte(str: *const zend_string) -> bool {
    unsafe {
    (*str).len != strlen(&raw const (*str).val as *const ::core::ffi::c_char)
    }
}

#[inline(always)]
pub fn zend_parse_arg_str_ex(
    arg: *mut zval,
    dest: *mut *mut zend_string,
    check_null: bool,
    arg_num: u32,
    frameless: bool,
) -> bool {
    unsafe {
    if zval_get_type(arg) as ::core::ffi::c_int == 6 {
        *dest = (*arg).value.str_0;
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *dest = ::core::ptr::null_mut();
    } else if frameless {
        return zend_flf_parse_arg_str_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_str_slow(arg, dest, arg_num);
    }
    true
    }
}

#[inline(always)]
pub fn zend_parse_arg_str(
    arg: *mut zval,
    dest: *mut *mut zend_string,
    check_null: bool,
    arg_num: u32,
) -> bool {
    unsafe {
    zend_parse_arg_str_ex(arg, dest, check_null, arg_num, false)
    }
}

#[inline(always)]
pub fn zend_parse_arg_long_ex(
    arg: *mut zval,
    dest: *mut zend_long,
    is_null: *mut bool,
    check_null: bool,
    arg_num: u32,
    frameless: bool,
) -> bool {
    unsafe {
    if check_null {
        *is_null = false;
    }
    if zval_get_type(arg) as ::core::ffi::c_int == 4 {
        *dest = (*arg).value.lval;
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *is_null = true;
        *dest = 0;
    } else if frameless {
        return zend_flf_parse_arg_long_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_long_slow(arg, dest, arg_num);
    }
    true
    }
}

#[inline(always)]
pub fn zend_parse_arg_long(
    arg: *mut zval,
    dest: *mut zend_long,
    is_null: *mut bool,
    check_null: bool,
    arg_num: u32,
) -> bool {
    unsafe {
    zend_parse_arg_long_ex(arg, dest, is_null, check_null, arg_num, false)
    }
}

#[inline(always)]
pub fn zend_parse_arg_zval_deref(
    arg: *mut zval,
    dest: *mut *mut zval,
    check_null: bool,
) {
    unsafe {
    *dest = if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        ::core::ptr::null_mut()
    } else {
        arg
    };
    }
}

#[inline(always)]
pub fn zend_parse_arg_string(
    arg: *mut zval,
    dest: *mut *mut ::core::ffi::c_char,
    dest_len: *mut usize,
    check_null: bool,
    arg_num: u32,
) -> bool {
    unsafe {
    let mut str: *mut zend_string = ::core::ptr::null_mut();
    if !zend_parse_arg_str(arg, &raw mut str, check_null, arg_num) {
        return false;
    }
    if check_null && str.is_null() {
        *dest = ::core::ptr::null_mut();
        *dest_len = 0;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    true
    }
}

#[inline(always)]
pub fn zend_parse_arg_bool_ex(
    arg: *const zval,
    dest: *mut bool,
    is_null: *mut bool,
    check_null: bool,
    arg_num: u32,
    frameless: bool,
) -> bool {
    unsafe {
    if check_null {
        *is_null = false;
    }
    if zval_get_type(arg) as ::core::ffi::c_int == 3 {
        *dest = true;
    } else if zval_get_type(arg) as ::core::ffi::c_int == 2 {
        *dest = false;
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *is_null = true;
        *dest = false;
    } else if frameless {
        return zend_flf_parse_arg_bool_slow(arg, dest, arg_num);
    } else {
        return zend_parse_arg_bool_slow(arg, dest, arg_num);
    }
    true
    }
}

#[inline(always)]
pub fn zend_parse_arg_bool(
    arg: *const zval,
    dest: *mut bool,
    is_null: *mut bool,
    check_null: bool,
    arg_num: u32,
) -> bool {
    unsafe {
    zend_parse_arg_bool_ex(arg, dest, is_null, check_null, arg_num, false)
    }
}

#[inline(always)]
pub fn zend_parse_arg_path_str(
    arg: *mut zval,
    dest: *mut *mut zend_string,
    check_null: bool,
    arg_num: u32,
) -> bool {
    unsafe {
    if !zend_parse_arg_str(arg, dest, check_null, arg_num)
        || (!(*dest).is_null() && zend_str_has_nul_byte(*dest))
    {
        return false;
    }
    true
    }
}

#[inline(always)]
pub fn zend_parse_arg_array_ht(
    arg: *const zval,
    dest: *mut *mut HashTable,
    check_null: bool,
    or_object: bool,
    separate: bool,
) -> bool {
    unsafe {
    if zval_get_type(arg) as ::core::ffi::c_int == 7 {
        *dest = (*arg).value.arr;
    } else if or_object && zval_get_type(arg) as ::core::ffi::c_int == 8 {
        let zobj: *mut zend_object = (*arg).value.obj;
        if separate
            && !(*zobj).properties.is_null()
            && zend_gc_refcount(&(*(*zobj).properties).gc) > 1
        {
            if zval_gc_flags((*(*zobj).properties).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 6) as u32
                == 0
            {
                zend_gc_delref(&mut (*(*zobj).properties).gc);
            }
            (*zobj).properties = zend_array_dup((*zobj).properties);
        }
        *dest = (*(*zobj).handlers)
            .get_properties
            .expect("non-null function pointer")(zobj);
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *dest = ::core::ptr::null_mut();
    } else {
        return false;
    }
    true
    }
}

#[inline(always)]
pub fn zend_string_equals_cstr(
    s1: *const zend_string,
    s2: *const ::core::ffi::c_char,
    s2_length: usize,
) -> bool {
    unsafe {
    (*s1).len == s2_length
        && memcmp(
            &raw const (*s1).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            s2 as *const ::core::ffi::c_void,
            s2_length,
        ) == 0
    }
}

#[inline(always)]
pub fn zend_string_forget_hash_val(mut s: *mut zend_string) {
    unsafe {
    (*s).h = 0;
    (*s).gc.u.type_info =
        php_zend_type_core::TypeInfo::new((*s).gc.u.type_info).with_gc_flags_cleared(1 << 9).bits();
    }
}

#[inline(always)]
pub fn zend_string_addref(s: *mut zend_string) -> u32 {
    unsafe {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) {
        return zend_gc_addref(&mut (*s).gc);
    }
    1
    }
}

#[inline(always)]
pub fn zend_string_equal_content(
    s1: *const zend_string,
    s2: *const zend_string,
) -> bool {
    unsafe {
    (*s1).len == (*s2).len && zend_string_equal_val(s1, s2)
    }
}

#[inline(always)]
pub fn zend_string_equals(
    s1: *const zend_string,
    s2: *const zend_string,
) -> bool {
    unsafe {
    s1 == s2 || zend_string_equal_content(s1, s2)
    }
}

#[inline(always)]
pub fn zend_string_efree(s: *mut zend_string) {
    unsafe {
    _efree(s as *mut ::core::ffi::c_void);
    }
}

#[inline(always)]
pub fn zend_tmp_string_release(tmp: *mut zend_string) {
    unsafe {
    if !tmp.is_null() {
        zend_string_release_ex(tmp, false);
    }
    }
}

fn zend_string_alloc_size(l: usize) -> usize {
    (24 as usize)
        .wrapping_add(l)
        .wrapping_add(1)
        .wrapping_add(8)
        .wrapping_sub(1)
        & !7usize
}

#[inline(always)]
pub fn zend_string_safe_falloc(
    n: usize,
    m: usize,
    l: usize,
    persistent: bool,
    fallible: bool,
) -> *mut zend_string {
    unsafe {
    let ret = (if persistent {
        _safe_malloc(n, m, zend_string_alloc_size(l))
    } else if fallible {
        _safe_femalloc(n, m, zend_string_alloc_size(l))
    } else {
        _safe_emalloc(n, m, zend_string_alloc_size(l))
    }) as *mut zend_string;
    if ret.is_null() {
        return ret;
    }
    zend_gc_set_refcount(&mut (*ret).gc, 1);
    (*ret).gc.u.type_info = (GC_STRING
        | (if persistent { IS_STR_PERSISTENT } else { 0 }) << GC_FLAGS_SHIFT)
        as u32;
    (*ret).h = 0;
    (*ret).len = n.wrapping_mul(m).wrapping_add(l);
    ret
    }
}

#[inline(always)]
pub fn zend_string_frealloc(
    s: *mut zend_string,
    len: usize,
    persistent: bool,
    fallible: bool,
) -> *mut zend_string {
    unsafe {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) && zend_gc_refcount(&(*s).gc) == 1
    {
        let ret = (if persistent {
            _safe_realloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        } else if fallible {
            _safe_ferealloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        } else {
            _safe_erealloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        }) as *mut zend_string;
        if ret.is_null() {
            return ::core::ptr::null_mut();
        }
        (*ret).len = len;
        zend_string_forget_hash_val(ret);
        return ret;
    }
    let ret = zend_string_falloc(len, persistent, fallible);
    if ret.is_null() {
        return ::core::ptr::null_mut();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if len < (*s).len { len } else { (*s).len }).wrapping_add(1),
    );
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) {
        zend_gc_delref(&mut (*s).gc);
    }
    ret
    }
}

#[inline(always)]
pub fn zend_string_realloc(
    s: *mut zend_string,
    len: usize,
    persistent: bool,
) -> *mut zend_string {
    unsafe {
    zend_string_frealloc(s, len, persistent, false)
    }
}

#[inline(always)]
pub fn zval_get_long(op: *const zval) -> zend_long {
    unsafe {
    if zval_get_type(op) as ::core::ffi::c_int == 4 {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false)
    }
    }
}

// --- round 111 b4: smart_str / object / assoc helpers ---

pub type zend_class_entry = php_zend_layout::NominalClassEntry;
pub type zend_refcounted = php_zend_layout::ZendRefcounted;
pub type smart_str = php_zend_layout::SmartStr<zend_string>;
pub type zend_result = ::core::ffi::c_int;
const ZEND_ACC_USE_GUARDS: u32 = 1 << 30;

unsafe extern "C" {
    fn memset(
        s: *mut ::core::ffi::c_void,
        c: ::core::ffi::c_int,
        n: usize,
    ) -> *mut ::core::ffi::c_void;
    safe fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    safe fn smart_str_frealloc(str: *mut smart_str, len: usize, fallible: bool) -> bool;
    safe fn smart_str_ferealloc(str: *mut smart_str, len: usize, fallible: bool) -> bool;
    safe fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: usize,
        n: zend_long,
    );
    safe fn add_assoc_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: usize,
        str: *const ::core::ffi::c_char,
    );
    safe fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: usize,
        value: *mut zval,
    );
    safe fn zend_hash_next_index_insert(ht: *mut HashTable, p_data: *mut zval) -> *mut zval;
    safe fn zend_objects_store_del(object: *mut zend_object);
    safe fn gc_possible_root(ref_0: *mut zend_refcounted);
    safe fn rc_dtor_func(p: *mut zend_refcounted);
    safe fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
    safe fn _zend_handle_numeric_str_ex(
        key: *const ::core::ffi::c_char,
        length: usize,
        idx: *mut u64,
    ) -> bool;
}

#[inline(always)]
pub fn instanceof_function(
    instance_ce: *const zend_class_entry,
    ce: *const zend_class_entry,
) -> bool {
    unsafe {
    instance_ce == ce || instanceof_function_slow(instance_ce, ce)
    }
}

#[inline(always)]
pub fn smart_str_falloc(
    str: *mut smart_str,
    mut len: usize,
    persistent: bool,
    fallible: bool,
) -> usize {
    unsafe {
    if !(*str).s.is_null() {
        len = len.wrapping_add((*(*str).s).len);
        if len < (*str).a {
            return len;
        }
    }
    let success = if persistent {
        smart_str_frealloc(str, len, fallible)
    } else {
        smart_str_ferealloc(str, len, fallible)
    };
    if !success {
        return -(1 as ::core::ffi::c_int) as usize;
    }
    len
    }
}

#[inline(always)]
pub fn smart_str_0(str: *mut smart_str) {
    unsafe {
    if !(*str).s.is_null() {
        *(&raw mut (*(*str).s).val as *mut ::core::ffi::c_char)
            .offset((*(*str).s).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    }
}

#[inline(always)]
pub fn smart_str_fappendl_ex(
    dest: *mut smart_str,
    str: *const ::core::ffi::c_char,
    len: usize,
    persistent: bool,
    fallible: bool,
) -> bool {
    unsafe {
    let new_len = smart_str_falloc(dest, len, persistent, fallible);
    if new_len == -(1 as ::core::ffi::c_int) as usize {
        return false;
    }
    memcpy(
        (&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
            .offset((*(*dest).s).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*(*dest).s).len = new_len;
    true
    }
}

#[inline(always)]
pub fn smart_str_appendl_ex(
    dest: *mut smart_str,
    str: *const ::core::ffi::c_char,
    len: usize,
    persistent: bool,
) {
    unsafe {
    smart_str_fappendl_ex(dest, str, len, persistent, false);
    }
}

#[inline(always)]
pub fn smart_str_free_ex(str: *mut smart_str, persistent: bool) {
    unsafe {
    if !(*str).s.is_null() {
        zend_string_release_ex((*str).s, persistent);
        (*str).s = ::core::ptr::null_mut();
    }
    (*str).a = 0;
    }
}

#[inline(always)]
pub fn smart_str_appendl(
    dest: *mut smart_str,
    src: *const ::core::ffi::c_char,
    length: usize,
) {
    unsafe {
    smart_str_appendl_ex(dest, src, length, false);
    }
}

#[inline(always)]
pub fn smart_str_free(str: *mut smart_str) {
    unsafe {
    smart_str_free_ex(str, false);
    }
}

#[inline(always)]
pub fn smart_str_alloc(
    str: *mut smart_str,
    len: usize,
    persistent: bool,
) -> usize {
    unsafe {
    smart_str_falloc(str, len, persistent, false)
    }
}

#[inline(always)]
pub fn smart_str_appendc_ex(
    dest: *mut smart_str,
    ch: ::core::ffi::c_char,
    persistent: bool,
) {
    unsafe {
    let new_len = smart_str_alloc(dest, 1, persistent);
    *(&raw mut (*(*dest).s).val as *mut ::core::ffi::c_char)
        .offset(new_len.wrapping_sub(1) as isize) = ch;
    (*(*dest).s).len = new_len;
    }
}

#[inline(always)]
pub fn smart_str_appendc(dest: *mut smart_str, ch: ::core::ffi::c_char) {
    unsafe {
    smart_str_appendc_ex(dest, ch, false);
    }
}

#[inline(always)]
pub fn smart_str_appends(dest: *mut smart_str, src: *const ::core::ffi::c_char) {
    unsafe {
    smart_str_appendl_ex(dest, src, strlen(src), false);
    }
}

#[inline(always)]
pub fn smart_str_trim_to_size_ex(str: *mut smart_str, persistent: bool) {
    unsafe {
    if !(*str).s.is_null() && (*str).a > (*(*str).s).len {
        (*str).s = zend_string_realloc((*str).s, (*(*str).s).len, persistent);
        (*str).a = (*(*str).s).len;
    }
    }
}

#[inline(always)]
pub fn zend_object_properties_size(ce: &mut zend_class_entry) -> usize {
    ::core::mem::size_of::<zval>().wrapping_mul(
        ((*ce).default_properties_count
            - (if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_USE_GUARDS) {
                0
            } else {
                1
            })) as usize,
    )
}

#[inline(always)]
pub fn add_assoc_long(
    arg: *mut zval,
    key: *const ::core::ffi::c_char,
    n: zend_long,
) {
    unsafe {
    add_assoc_long_ex(arg, key, strlen(key), n);
    }
}

#[inline(always)]
pub fn add_next_index_zval(arg: *mut zval, value: *mut zval) -> zend_result {
    unsafe {
    if !zend_hash_next_index_insert((*arg).value.arr, value).is_null() {
        0
    } else {
        -1
    }
    }
}

#[inline(always)]
pub fn zend_object_release(obj: *mut zend_object) {
    unsafe {
    if zend_gc_delref(&mut (*obj).gc) == 0 {
        zend_objects_store_del(obj);
    } else if (*(obj as *mut zend_refcounted)).gc.u.type_info
        & (0xfffffc00u32 | ((1u32 << 4) << 0))
        == 0
    {
        gc_possible_root(obj as *mut zend_refcounted);
    }
    }
}

#[inline(always)]
pub fn zend_object_alloc(
    obj_size: usize,
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = _emalloc(obj_size.wrapping_add(zend_object_properties_size(&mut *(ce))));
    memset(
        obj,
        0,
        obj_size.wrapping_sub(::core::mem::size_of::<zend_object>()),
    );
    obj
    }
}

#[inline(always)]
pub fn zval_ptr_dtor_nogc(zval_ptr: *mut zval) {
    unsafe {
    if php_zend_type_core::TypeFlags::new((*zval_ptr).u1.v.type_flags).is_nonzero()
        && zval_delref_p(zval_ptr) == 0
    {
        rc_dtor_func((*zval_ptr).value.counted);
    }
    }
}

#[inline(always)]
pub fn add_assoc_string(
    arg: *mut zval,
    key: *const ::core::ffi::c_char,
    str: *const ::core::ffi::c_char,
) {
    unsafe {
    add_assoc_string_ex(arg, key, strlen(key), str);
    }
}

#[inline(always)]
pub fn zend_hash_exists(ht: *const HashTable, key: *mut zend_string) -> bool {
    unsafe {
    !zend_hash_find(ht, key).is_null()
    }
}

#[inline(always)]
pub fn add_assoc_zval(
    arg: *mut zval,
    key: *const ::core::ffi::c_char,
    value: *mut zval,
) {
    unsafe {
    add_assoc_zval_ex(arg, key, strlen(key), value);
    }
}

#[inline(always)]
pub fn zval_ptr_dtor_str(zval_ptr: *mut zval) {
    unsafe {
    if php_zend_type_core::TypeFlags::new((*zval_ptr).u1.v.type_flags).is_nonzero()
        && zval_delref_p(zval_ptr) == 0
    {
        _efree((*zval_ptr).value.str_0 as *mut ::core::ffi::c_void);
    }
    }
}

#[inline(always)]
pub fn zval_get_tmp_string(
    op: *mut zval,
    tmp: *mut *mut zend_string,
) -> *mut zend_string {
    unsafe {
    if zval_get_type(op) as ::core::ffi::c_int == 6 {
        *tmp = ::core::ptr::null_mut();
        (*op).value.str_0
    } else {
        *tmp = zval_get_string_func(op);
        *tmp
    }
    }
}

#[inline(always)]
pub fn _zend_handle_numeric_str(
    key: *const ::core::ffi::c_char,
    length: usize,
    idx: *mut u64,
) -> bool {
    unsafe {
    let mut tmp = key;
    if *tmp as ::core::ffi::c_int > '9' as i32 {
        return false;
    } else if (*tmp as ::core::ffi::c_int) < '0' as i32 {
        if *tmp as ::core::ffi::c_int != '-' as i32 {
            return false;
        }
        tmp = tmp.offset(1);
        if *tmp as ::core::ffi::c_int > '9' as i32 || (*tmp as ::core::ffi::c_int) < '0' as i32 {
            return false;
        }
    }
    _zend_handle_numeric_str_ex(key, length, idx)
    }
}

// --- round 111 b5: hash/string/smart_str misc helpers ---

pub type zend_array = NominalArray;
const IS_PTR: u32 = 13;
const IS_ARRAY_IMMUTABLE: u32 = GC_IMMUTABLE as u32;
const GC_TYPE_MASK: u32 = 0xf;

unsafe extern "C" {
    static mut zend_empty_string: *mut zend_string;
    static mut zend_one_char_string: [*mut zend_string; 256];
    safe fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, p_data: *mut zval) -> *mut zval;
    safe fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, p_data: *mut zval) -> *mut zval;
    safe fn zend_hash_str_update(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: usize,
        p_data: *mut zval,
    ) -> *mut zval;
    safe fn zend_hash_index_find(ht: *const HashTable, h: u64) -> *mut zval;
    safe fn zend_hash_index_update(ht: *mut HashTable, h: u64, p_data: *mut zval) -> *mut zval;
    safe fn zend_array_destroy(ht: *mut HashTable);
    safe fn add_assoc_str_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: usize,
        str: *mut zend_string,
    );
    safe fn add_assoc_stringl_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: usize,
        str: *const ::core::ffi::c_char,
        length: usize,
    );
    safe fn add_assoc_bool_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: usize,
        b: bool,
    );
    safe fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    safe fn zval_get_double_func(op: *const zval) -> ::core::ffi::c_double;
    fn mempcpy(
        dest: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
        n: usize,
    ) -> *mut ::core::ffi::c_void;
}

fn ptr_zval(p_data: *mut ::core::ffi::c_void) -> zval {
    let mut tmp = zval {
        value: php_zend_layout::NominalZendValue { lval: 0 },
        u1: php_zend_layout::ZvalU1 { type_info: 0 },
        u2: php_zend_layout::ZvalU2 { next: 0 },
    };
    tmp.value.ptr = p_data;
    tmp.u1.type_info = IS_PTR;
    tmp
}

#[inline(always)]
pub fn smart_str_extract_ex(
    str: *mut smart_str,
    persistent: bool,
) -> *mut zend_string {
    unsafe {
    if !(*str).s.is_null() {
        smart_str_0(str);
        smart_str_trim_to_size_ex(str, persistent);
        let res = (*str).s;
        (*str).s = ::core::ptr::null_mut();
        res
    } else {
        zend_empty_string
    }
    }
}

#[inline(always)]
pub fn smart_str_extract(dest: *mut smart_str) -> *mut zend_string {
    unsafe {
    smart_str_extract_ex(dest, false)
    }
}

#[inline(always)]
pub fn zend_hash_add_ptr(
    ht: *mut HashTable,
    key: *mut zend_string,
    p_data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp = ptr_zval(p_data);
    let zv = zend_hash_add(ht, key, &raw mut tmp);
    if !zv.is_null() {
        (*zv).value.ptr
    } else {
        ::core::ptr::null_mut()
    }
    }
}

#[inline(always)]
pub fn zend_parse_arg_array(
    arg: *mut zval,
    dest: *mut *mut zval,
    check_null: bool,
    or_object: bool,
) -> bool {
    unsafe {
    if zval_get_type(arg) as ::core::ffi::c_int == 7
        || (or_object && zval_get_type(arg) as ::core::ffi::c_int == 8)
    {
        *dest = arg;
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *dest = ::core::ptr::null_mut();
    } else {
        return false;
    }
    true
    }
}

#[inline(always)]
pub fn zend_string_finit(
    str: *const ::core::ffi::c_char,
    len: usize,
    persistent: bool,
    fallible: bool,
) -> *mut zend_string {
    unsafe {
    let ret = zend_string_safe_falloc(len, 1, 0, persistent, fallible);
    if ret.is_null() {
        return ::core::ptr::null_mut();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    *(&raw mut (*ret).val as *mut ::core::ffi::c_char).offset(len as isize) =
        '\0' as i32 as ::core::ffi::c_char;
    ret
    }
}

#[inline(always)]
pub fn zend_hash_str_exists(
    ht: *const HashTable,
    str: *const ::core::ffi::c_char,
    len: usize,
) -> bool {
    unsafe {
    !zend_hash_str_find(ht, str, len).is_null()
    }
}

#[inline(always)]
pub fn zend_string_free(s: *mut zend_string) {
    unsafe {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) {
        if zval_gc_flags((*s).gc.u.type_info) & ((1 as ::core::ffi::c_int) << 7) as u32 != 0 {
            free(s as *mut ::core::ffi::c_void);
        } else {
            _efree(s as *mut ::core::ffi::c_void);
        }
    }
    }
}

#[inline(always)]
pub fn zval_refcount_p(pz: *const zval) -> u32 {
    unsafe {
    zend_gc_refcount(&(*(*pz).value.counted).gc)
    }
}

#[inline(always)]
pub fn zend_parse_arg_path(
    arg: *mut zval,
    dest: *mut *mut ::core::ffi::c_char,
    dest_len: *mut usize,
    check_null: bool,
    arg_num: u32,
) -> bool {
    unsafe {
    let mut str: *mut zend_string = ::core::ptr::null_mut();
    if !zend_parse_arg_path_str(arg, &raw mut str, check_null, arg_num) {
        return false;
    }
    if check_null && str.is_null() {
        *dest = ::core::ptr::null_mut();
        *dest_len = 0;
    } else {
        *dest = &raw mut (*str).val as *mut ::core::ffi::c_char;
        *dest_len = (*str).len;
    }
    true
    }
}

#[inline(always)]
pub fn zval_get_string(op: *mut zval) -> *mut zend_string {
    unsafe {
    if zval_get_type(op) as ::core::ffi::c_int == 6 {
        zend_string_copy((*op).value.str_0)
    } else {
        zval_get_string_func(op)
    }
    }
}

#[inline(always)]
pub fn smart_str_append_ex(
    dest: *mut smart_str,
    src: *const zend_string,
    persistent: bool,
) {
    unsafe {
    smart_str_appendl_ex(
        dest,
        &raw const (*src).val as *const ::core::ffi::c_char,
        (*src).len,
        persistent,
    );
    }
}

#[inline(always)]
pub fn zend_hash_index_find_ptr(
    ht: *const HashTable,
    h: u64,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let zv = zend_hash_index_find(ht, h);
    if !zv.is_null() {
        (*zv).value.ptr
    } else {
        ::core::ptr::null_mut()
    }
    }
}

#[inline(always)]
pub fn zend_array_release(array: *mut zend_array) {
    unsafe {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*array).gc.u.type_info),
        IS_ARRAY_IMMUTABLE,
    ) && zend_gc_delref(&mut (*array).gc) == 0
    {
        zend_array_destroy(array);
    }
    }
}

#[inline(always)]
pub fn add_assoc_str(
    arg: *mut zval,
    key: *const ::core::ffi::c_char,
    str: *mut zend_string,
) {
    unsafe {
    add_assoc_str_ex(arg, key, strlen(key), str);
    }
}

#[inline(always)]
pub fn zend_parse_arg_object(
    arg: *mut zval,
    dest: *mut *mut zval,
    ce: *mut zend_class_entry,
    check_null: bool,
) -> bool {
    unsafe {
    if zval_get_type(arg) as ::core::ffi::c_int == 8
        && (ce.is_null() || instanceof_function((*(*arg).value.obj).ce, ce))
    {
        *dest = arg;
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *dest = ::core::ptr::null_mut();
    } else {
        return false;
    }
    true
    }
}

#[inline(always)]
pub fn zend_string_safe_alloc(
    n: usize,
    m: usize,
    l: usize,
    persistent: bool,
) -> *mut zend_string {
    unsafe {
    zend_string_safe_falloc(n, m, l, persistent, false)
    }
}

#[inline(always)]
pub fn smart_str_append(dest: *mut smart_str, src: *const zend_string) {
    unsafe {
    smart_str_append_ex(dest, src, false);
    }
}

#[inline(always)]
pub fn zval_try_get_string(op: *mut zval) -> *mut zend_string {
    unsafe {
    if zval_get_type(op) as ::core::ffi::c_int == 6 {
        zend_string_copy((*op).value.str_0)
    } else {
        zval_try_get_string_func(op)
    }
    }
}

#[inline(always)]
pub fn zend_string_ftruncate(
    s: *mut zend_string,
    len: usize,
    persistent: bool,
    fallible: bool,
) -> *mut zend_string {
    unsafe {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) && zend_gc_refcount(&(*s).gc) == 1
    {
        let ret = (if persistent {
            _safe_realloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        } else if fallible {
            _safe_ferealloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        } else {
            _safe_erealloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        }) as *mut zend_string;
        if ret.is_null() {
            return ::core::ptr::null_mut();
        }
        (*ret).len = len;
        zend_string_forget_hash_val(ret);
        return ret;
    }
    let ret = zend_string_falloc(len, persistent, fallible);
    if ret.is_null() {
        return ::core::ptr::null_mut();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        len.wrapping_add(1),
    );
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) {
        zend_gc_delref(&mut (*s).gc);
    }
    ret
    }
}

#[inline(always)]
pub fn zval_get_double(op: *const zval) -> ::core::ffi::c_double {
    unsafe {
    if zval_get_type(op) as ::core::ffi::c_int == 5 {
        (*op).value.dval
    } else {
        zval_get_double_func(op)
    }
    }
}

#[inline(always)]
pub fn zend_string_truncate(
    s: *mut zend_string,
    len: usize,
    persistent: bool,
) -> *mut zend_string {
    unsafe {
    zend_string_ftruncate(s, len, persistent, false)
    }
}

#[inline(always)]
pub fn zend_string_finit_fast(
    str: *const ::core::ffi::c_char,
    len: usize,
    fallible: bool,
) -> *mut zend_string {
    unsafe {
    if len > 1 {
        zend_string_finit(str, len, false, fallible)
    } else if len == 0 {
        zend_empty_string
    } else {
        zend_one_char_string[*str as u8 as usize]
    }
    }
}

#[inline(always)]
pub fn zend_hash_update_ptr(
    ht: *mut HashTable,
    key: *mut zend_string,
    p_data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp = ptr_zval(p_data);
    let zv = zend_hash_update(ht, key, &raw mut tmp);
    (*zv).value.ptr
    }
}

#[inline(always)]
pub fn zend_string_hash_val(s: *mut zend_string) -> u64 {
    unsafe {
    if (*s).h != 0 {
        (*s).h
    } else {
        zend_string_hash_func(s)
    }
    }
}

#[inline(always)]
pub fn zend_string_init_fast(
    str: *const ::core::ffi::c_char,
    len: usize,
) -> *mut zend_string {
    unsafe {
    zend_string_finit_fast(str, len, false)
    }
}

#[inline(always)]
pub fn zend_hash_index_exists(ht: *const HashTable, h: u64) -> bool {
    unsafe {
    !zend_hash_index_find(ht, h).is_null()
    }
}

#[inline(always)]
pub fn zend_mempcpy(
    dest: *mut ::core::ffi::c_void,
    src: *const ::core::ffi::c_void,
    n: usize,
) -> *mut ::core::ffi::c_void {
    unsafe {
    mempcpy(dest, src, n)
    }
}

#[inline(always)]
pub fn zend_hash_str_update_ptr(
    ht: *mut HashTable,
    str: *const ::core::ffi::c_char,
    len: usize,
    p_data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp = ptr_zval(p_data);
    let zv = zend_hash_str_update(ht, str, len, &raw mut tmp);
    (*zv).value.ptr
    }
}

#[inline(always)]
pub fn zval_gc_type(gc_type_info: u32) -> u8 {
    (gc_type_info & GC_TYPE_MASK) as u8
}

#[inline(always)]
pub fn zend_print_long_to_buf(
    buf: *mut ::core::ffi::c_char,
    num: zend_long,
) -> *mut ::core::ffi::c_char {
    unsafe {
    let (buf_digits, start) = php_zend_numeric_core::print_long_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    res
    }
}

#[inline(always)]
pub fn zend_print_ulong_to_buf(
    buf: *mut ::core::ffi::c_char,
    num: u64,
) -> *mut ::core::ffi::c_char {
    unsafe {
    let (buf_digits, start) = php_zend_numeric_core::print_ulong_to_buf(num);
    let len = 21 - start;
    let res = buf.offset(-((len - 1) as isize));
    ::core::ptr::copy_nonoverlapping(buf_digits[start..].as_ptr(), res as *mut u8, len);
    res
    }
}

#[inline(always)]
pub fn smart_str_append_long_ex(
    dest: *mut smart_str,
    num: zend_long,
    persistent: bool,
) {
    unsafe {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let end = (&raw mut buf as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<[::core::ffi::c_char; 32]>() as isize)
        .offset(-1);
    let result = zend_print_long_to_buf(end, num);
    smart_str_appendl_ex(dest, result, end.offset_from(result) as usize, persistent);
    }
}

#[inline(always)]
pub fn smart_str_append_long(dest: *mut smart_str, num: zend_long) {
    unsafe {
    smart_str_append_long_ex(dest, num, false);
    }
}

#[inline(always)]
pub fn add_assoc_stringl(
    arg: *mut zval,
    key: *const ::core::ffi::c_char,
    str: *const ::core::ffi::c_char,
    length: usize,
) {
    unsafe {
    add_assoc_stringl_ex(arg, key, strlen(key), str, length);
    }
}

#[inline(always)]
pub fn add_index_zval(
    arg: *mut zval,
    index: u64,
    value: *mut zval,
) -> zend_result {
    unsafe {
    if !zend_hash_index_update((*arg).value.arr, index, value).is_null() {
        0
    } else {
        -1
    }
    }
}

#[inline(always)]
pub fn add_assoc_bool(
    arg: *mut zval,
    key: *const ::core::ffi::c_char,
    b: bool,
) {
    unsafe {
    add_assoc_bool_ex(arg, key, strlen(key), b);
    }
}

// --- round 111 b6: misc helpers ---

const IS_OBJ_LAZY_UNINITIALIZED: u32 = 1 << 31;
const IS_OBJ_LAZY_PROXY: u32 = 1 << 30;

unsafe extern "C" {
    safe fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
    safe fn _is_numeric_string_ex(
        str: *const ::core::ffi::c_char,
        length: usize,
        lval: *mut zend_long,
        dval: *mut ::core::ffi::c_double,
        allow_errors: bool,
        oflow_info: *mut ::core::ffi::c_int,
        trailing_data: *mut bool,
    ) -> u8;
    safe fn zend_parse_arg_str_or_long_slow(
        arg: *mut zval,
        dest_str: *mut *mut zend_string,
        dest_long: *mut zend_long,
        arg_num: u32,
    ) -> bool;
    safe fn zend_parse_arg_double_slow(
        arg: *const zval,
        dest: *mut ::core::ffi::c_double,
        arg_num: u32,
    ) -> bool;
    safe fn zend_hash_str_add(
        ht: *mut HashTable,
        key: *const ::core::ffi::c_char,
        len: usize,
        p_data: *mut zval,
    ) -> *mut zval;
    fn memrchr(
        s: *const ::core::ffi::c_void,
        c: ::core::ffi::c_int,
        n: usize,
    ) -> *mut ::core::ffi::c_void;
    safe fn zend_hash_index_fupdate(ht: *mut HashTable, h: u64, p_data: *mut zval) -> *mut zval;
    safe fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut u32);
}

#[inline(always)]
pub fn zend_string_tolower(str: *mut zend_string) -> *mut zend_string {
    unsafe {
    zend_string_tolower_ex(str, false)
    }
}

#[inline(always)]
pub fn zend_safe_address(
    nmemb: usize,
    size: usize,
    offset: usize,
    overflow: &mut bool,
) -> usize {
    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {
        Some(res) => {
            *overflow = false;
            res
        }
        None => {
            *overflow = true;
            0
        }
    }
}

#[inline(always)]
pub fn zend_object_is_lazy(obj: &zend_object) -> bool {
    (*obj).extra_flags & (IS_OBJ_LAZY_UNINITIALIZED | IS_OBJ_LAZY_PROXY) != 0
}

#[inline(always)]
pub fn zend_object_is_lazy_proxy(obj: &zend_object) -> bool {
    php_zend_type_core::flags_any_set((*obj).extra_flags, IS_OBJ_LAZY_PROXY)
}

#[inline(always)]
pub fn is_numeric_string_ex(
    str: *const ::core::ffi::c_char,
    length: usize,
    lval: *mut zend_long,
    dval: *mut ::core::ffi::c_double,
    allow_errors: bool,
    oflow_info: *mut ::core::ffi::c_int,
    trailing_data: *mut bool,
) -> u8 {
    unsafe {
    if *str as ::core::ffi::c_int > '9' as i32 {
        return 0;
    }
    _is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        oflow_info,
        trailing_data,
    )
    }
}

#[inline(always)]
pub fn is_numeric_string(
    str: *const ::core::ffi::c_char,
    length: usize,
    lval: *mut zend_long,
    dval: *mut ::core::ffi::c_double,
    allow_errors: bool,
) -> u8 {
    unsafe {
    is_numeric_string_ex(
        str,
        length,
        lval,
        dval,
        allow_errors,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
    )
    }
}

#[inline(always)]
pub fn zend_symtable_update(
    ht: *mut HashTable,
    key: *mut zend_string,
    p_data: *mut zval,
) -> *mut zval {
    unsafe {
    let mut idx: u64 = 0;
    if _zend_handle_numeric_str(&raw mut (*key).val as *mut ::core::ffi::c_char, (*key).len, &raw mut idx)
    {
        zend_hash_index_update(ht, idx, p_data)
    } else {
        zend_hash_update(ht, key, p_data)
    }
    }
}

#[inline(always)]
pub fn zend_parse_arg_str_or_long(
    arg: *mut zval,
    dest_str: *mut *mut zend_string,
    dest_long: *mut zend_long,
    is_null: *mut bool,
    allow_null: bool,
    arg_num: u32,
) -> bool {
    unsafe {
    if allow_null {
        *is_null = false;
    }
    if zval_get_type(arg) as ::core::ffi::c_int == 6 {
        *dest_str = (*arg).value.str_0;
    } else if zval_get_type(arg) as ::core::ffi::c_int == 4 {
        *dest_str = ::core::ptr::null_mut();
        *dest_long = (*arg).value.lval;
    } else if allow_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *dest_str = ::core::ptr::null_mut();
        *is_null = true;
    } else {
        return zend_parse_arg_str_or_long_slow(arg, dest_str, dest_long, arg_num);
    }
    true
    }
}

#[inline(always)]
pub fn zend_parse_arg_double(
    arg: *const zval,
    dest: *mut ::core::ffi::c_double,
    is_null: *mut bool,
    check_null: bool,
    arg_num: u32,
) -> bool {
    unsafe {
    if check_null {
        *is_null = false;
    }
    if zval_get_type(arg) as ::core::ffi::c_int == 5 {
        *dest = (*arg).value.dval;
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *is_null = true;
        *dest = 0.0;
    } else {
        return zend_parse_arg_double_slow(arg, dest, arg_num);
    }
    true
    }
}

#[inline(always)]
pub fn zend_parse_arg_resource(
    arg: *mut zval,
    dest: *mut *mut zval,
    check_null: bool,
) -> bool {
    unsafe {
    if zval_get_type(arg) as ::core::ffi::c_int == 9 {
        *dest = arg;
    } else if check_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *dest = ::core::ptr::null_mut();
    } else {
        return false;
    }
    true
    }
}

#[inline(always)]
pub fn zend_parse_arg_array_ht_or_str(
    arg: *mut zval,
    dest_ht: *mut *mut HashTable,
    dest_str: *mut *mut zend_string,
    allow_null: bool,
    arg_num: u32,
) -> bool {
    unsafe {
    if zval_get_type(arg) as ::core::ffi::c_int == 6 {
        *dest_ht = ::core::ptr::null_mut();
        *dest_str = (*arg).value.str_0;
    } else if zval_get_type(arg) as ::core::ffi::c_int == 7 {
        *dest_ht = (*arg).value.arr;
        *dest_str = ::core::ptr::null_mut();
    } else if allow_null && zval_get_type(arg) as ::core::ffi::c_int == IS_NULL {
        *dest_ht = ::core::ptr::null_mut();
        *dest_str = ::core::ptr::null_mut();
    } else {
        *dest_ht = ::core::ptr::null_mut();
        return zend_parse_arg_str_slow(arg, dest_str, arg_num);
    }
    true
    }
}

#[inline(always)]
pub fn zend_hash_str_add_ptr(
    ht: *mut HashTable,
    str: *const ::core::ffi::c_char,
    len: usize,
    p_data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp = ptr_zval(p_data);
    let zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if !zv.is_null() {
        (*zv).value.ptr
    } else {
        ::core::ptr::null_mut()
    }
    }
}

#[inline(always)]
pub fn zend_memrchr(
    s: *const ::core::ffi::c_void,
    c: ::core::ffi::c_int,
    n: usize,
) -> *const ::core::ffi::c_void {
    unsafe {
    memrchr(s, c, n) as *const ::core::ffi::c_void
    }
}

#[inline(always)]
pub fn zend_string_fextend(
    s: *mut zend_string,
    len: usize,
    persistent: bool,
    fallible: bool,
) -> *mut zend_string {
    unsafe {
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) && zend_gc_refcount(&(*s).gc) == 1
    {
        let ret = (if persistent {
            _safe_realloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        } else if fallible {
            _safe_ferealloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        } else {
            _safe_erealloc(s as *mut ::core::ffi::c_void, 1, len, zend_string_alloc_size(0))
        }) as *mut zend_string;
        if ret.is_null() {
            return ::core::ptr::null_mut();
        }
        (*ret).len = len;
        zend_string_forget_hash_val(ret);
        return ret;
    }
    let ret = zend_string_falloc(len, persistent, fallible);
    if ret.is_null() {
        return ::core::ptr::null_mut();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (*s).len.wrapping_add(1),
    );
    if php_zend_type_core::flags_are_clear(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) {
        zend_gc_delref(&mut (*s).gc);
    }
    ret
    }
}

#[inline(always)]
pub fn zend_hash_add_mem(
    ht: *mut HashTable,
    key: *mut zend_string,
    p_data: *mut ::core::ffi::c_void,
    size: usize,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp = ptr_zval(::core::ptr::null_mut());
    let zv = zend_hash_add(ht, key, &raw mut tmp);
    if !zv.is_null() {
        (*zv).value.ptr =
            if zval_gc_flags((*ht).gc.u.type_info) & ((1 as ::core::ffi::c_int) << 7) as u32 != 0 {
                __zend_malloc(size)
            } else {
                _emalloc(size)
            };
        memcpy((*zv).value.ptr, p_data, size);
        return (*zv).value.ptr;
    }
    ::core::ptr::null_mut()
    }
}

#[inline(always)]
pub fn zend_hash_index_fupdate_ptr(
    ht: *mut HashTable,
    h: u64,
    p_data: *mut ::core::ffi::c_void,
    fallible: bool,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp = ptr_zval(p_data);
    let zv = if fallible {
        let zv = zend_hash_index_fupdate(ht, h, &raw mut tmp);
        if zv == -(1 as ::core::ffi::c_int) as *mut zval {
            return -(1 as ::core::ffi::c_int) as *mut ::core::ffi::c_void;
        }
        zv
    } else {
        zend_hash_index_update(ht, h, &raw mut tmp)
    };
    (*zv).value.ptr
    }
}

#[inline(always)]
pub fn zend_hash_index_update_ptr(
    ht: *mut HashTable,
    h: u64,
    p_data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    zend_hash_index_fupdate_ptr(ht, h, p_data, false)
    }
}

#[inline(always)]
pub fn zend_hash_next_index_insert_ptr(
    ht: *mut HashTable,
    p_data: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp = ptr_zval(p_data);
    let zv = zend_hash_next_index_insert(ht, &raw mut tmp);
    if !zv.is_null() {
        (*zv).value.ptr
    } else {
        ::core::ptr::null_mut()
    }
    }
}

#[inline]
pub fn zend_bitset_in(set: *mut u64, n: u32) -> bool {
    unsafe {
    *set.offset(
        (n as usize).wrapping_div(::core::mem::size_of::<u64>().wrapping_mul(8)) as isize,
    ) >> (n as usize
        & ::core::mem::size_of::<u64>()
            .wrapping_mul(8)
            .wrapping_sub(1))
        & 1
        != 0
    }
}

#[inline(always)]
pub fn zend_string_dup(
    s: *mut zend_string,
    persistent: bool,
) -> *mut zend_string {
    unsafe {
    if php_zend_type_core::flags_any_set(
        zval_gc_flags((*s).gc.u.type_info),
        IS_STR_INTERNED as u32,
    ) {
        s
    } else {
        zend_string_init(&raw mut (*s).val as *mut ::core::ffi::c_char, (*s).len, persistent)
    }
    }
}

#[inline(always)]
pub fn zend_hash_internal_pointer_reset(ht: *mut HashTable) {
    unsafe {
    zend_hash_internal_pointer_reset_ex(ht, &raw mut (*ht).nInternalPointer);
    }
}

// ---- round 112 b1: call/attribute/fcc/gc-buffer helpers ----
use php_zend_layout::{
    NominalClassEntry, NominalFunction, NominalObject, ZendAttribute, ZendAttributeArg,
    ZendFcallInfoCache, ZendGetGcBuffer,
};
pub type zend_function = NominalFunction;
pub type zend_attribute_arg = ZendAttributeArg<zend_string, zval>;
pub type zend_attribute = ZendAttribute<zend_string, zend_attribute_arg>;
pub type zend_fcall_info_cache =
    ZendFcallInfoCache<zend_function, zend_class_entry, zend_object>;
pub type zend_get_gc_buffer = ZendGetGcBuffer<zval>;
pub type uint32_t = u32;
const ZEND_USER_FUNCTION: ::core::ffi::c_int = 2;
const ZEND_ATTRIBUTE_PERSISTENT: ::core::ffi::c_int = 1 << 0;
const empty_fcall_info_cache: zend_fcall_info_cache = zend_fcall_info_cache {
    function_handler: ::core::ptr::null_mut(),
    calling_scope: ::core::ptr::null_mut(),
    called_scope: ::core::ptr::null_mut(),
    object: ::core::ptr::null_mut(),
    closure: ::core::ptr::null_mut(),
};
unsafe extern "C" {
    safe fn zend_call_known_function(
        fn_0: *mut zend_function,
        object: *mut zend_object,
        called_scope: *mut zend_class_entry,
        retval_ptr: *mut zval,
        param_count: uint32_t,
        params: *mut zval,
        named_params: *mut HashTable,
    );
    safe fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: uint32_t,
        flags: uint32_t,
        offset: uint32_t,
        lineno: uint32_t,
    ) -> *mut zend_attribute;
    safe fn _try_convert_to_string(op: *mut zval) -> bool;
    safe fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
}
#[inline(always)]
pub fn zend_call_known_instance_method(
    fn_0: *mut zend_function,
    object: *mut zend_object,
    retval_ptr: *mut zval,
    param_count: uint32_t,
    params: *mut zval,
) {
    unsafe {
    zend_call_known_function(
        fn_0,
        object,
        (*object).ce,
        retval_ptr,
        param_count,
        params,
        ::core::ptr::null_mut::<HashTable>(),
    );
    }
}
#[inline(always)]
pub fn zend_call_known_instance_method_with_0_params(
    fn_0: *mut zend_function,
    object: *mut zend_object,
    retval_ptr: *mut zval,
) {
    unsafe {
    zend_call_known_instance_method(
        fn_0,
        object,
        retval_ptr,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
    );
    }
}
#[inline(always)]
pub fn zend_add_function_attribute(
    func: *mut zend_function,
    name: *mut zend_string,
    argc: uint32_t,
) -> *mut zend_attribute {
    unsafe {
    let flags: uint32_t = (if (*func).common.type_0 as ::core::ffi::c_int != ZEND_USER_FUNCTION {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    zend_add_attribute(
        &raw mut (*func).common.attributes,
        name,
        argc,
        flags,
        0 as uint32_t,
        0 as uint32_t,
    )
    }
}
#[inline(always)]
pub fn zend_add_parameter_attribute(
    func: *mut zend_function,
    offset: uint32_t,
    name: *mut zend_string,
    argc: uint32_t,
) -> *mut zend_attribute {
    unsafe {
    let flags: uint32_t = (if (*func).common.type_0 as ::core::ffi::c_int != ZEND_USER_FUNCTION {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    zend_add_attribute(
        &raw mut (*func).common.attributes,
        name,
        argc,
        flags,
        offset.wrapping_add(1 as uint32_t),
        0 as uint32_t,
    )
    }
}
#[inline(always)]
pub fn zend_call_known_fcc(
    fcc: *const zend_fcall_info_cache,
    retval_ptr: *mut zval,
    param_count: uint32_t,
    params: *mut zval,
    named_params: *mut HashTable,
) {
    unsafe {
    let mut func: *mut zend_function = (*fcc).function_handler;
    if (*func).common.fn_flags & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        // TU copies carried a dead `if false` size-class allocator
        // branch; the live path is plain _emalloc (round 111 rule).
        func = _emalloc(::core::mem::size_of::<zend_function>()) as *mut zend_function;
        memcpy(
            func as *mut ::core::ffi::c_void,
            (*fcc).function_handler as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_function>(),
        );
        zend_string_addref((*func).op_array.function_name);
    }
    zend_call_known_function(
        func,
        (*fcc).object,
        (*fcc).called_scope,
        retval_ptr,
        param_count,
        params,
        named_params,
    );
    }
}
#[inline(always)]
pub fn try_convert_to_string(op: *mut zval) -> bool {
    unsafe {
    if zval_get_type(op) as ::core::ffi::c_int == IS_STRING {
        return true;
    }
    _try_convert_to_string(op)
    }
}
#[inline(always)]
pub fn zend_get_gc_buffer_use(
    gc_buffer: *mut zend_get_gc_buffer,
    table: *mut *mut zval,
    n: *mut ::core::ffi::c_int,
) {
    unsafe {
    *table = (*gc_buffer).start;
    *n = (*gc_buffer).cur.offset_from((*gc_buffer).start) as ::core::ffi::c_long
        as ::core::ffi::c_int;
    }
}
#[inline(always)]
pub fn zend_fcc_dtor(fcc: *mut zend_fcall_info_cache) {
    unsafe {
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_object_release((*fcc).object);
    }
    zend_release_fcall_info_cache(fcc);
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_object_release((*fcc).closure);
    }
    *fcc = empty_fcall_info_cache;
    }
}

// ---- round 112 b2: array-init/gc-buffer/call-stack helpers ----
use php_zend_layout::{NominalReference, ZendConstant};
pub type zend_reference = NominalReference;
pub type zend_constant = ZendConstant<zval, zend_string, HashTable>;
pub type size_t = usize;
const IS_ARRAY_EX: ::core::ffi::c_int = 7 | (1 << 8) | (2 << 8);
const IS_OBJECT_EX: ::core::ffi::c_int = 8 | (1 << 8) | (2 << 8);
const FAILURE: zend_result = -1;
const PHP_USER_CONSTANT: ::core::ffi::c_int = 0x7fffff;
unsafe extern "C" {
    safe fn _zend_new_array(size: uint32_t) -> *mut HashTable;
    safe fn zend_try_assign_typed_ref_arr(
        ref_0: *mut zend_reference,
        arr: *mut zend_array,
    ) -> zend_result;
    safe fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
    safe fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
    safe fn zend_oob_double_to_long_error(d: ::core::ffi::c_double);
    safe fn zend_dval_to_lval_slow(d: ::core::ffi::c_double) -> zend_long;
}
#[inline(always)]
pub fn zend_try_array_init_size(
    mut zv: *mut zval,
    size: uint32_t,
) -> *mut zval {
    unsafe {
    // TU copies carried a dead `if false` HT_MIN_SIZE branch.
    let arr: *mut zend_array = _zend_new_array(size);
    if zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int {
        let ref_0: *mut zend_reference = (*zv).value.ref_0;
        if php_zend_type_core::ptr_is_present((*ref_0).sources.ptr.is_null()) {
            if zend_try_assign_typed_ref_arr(ref_0, arr) as ::core::ffi::c_int
                == FAILURE as ::core::ffi::c_int
            {
                return ::core::ptr::null_mut::<zval>();
            }
            return &raw mut (*ref_0).val;
        }
        zv = &raw mut (*ref_0).val;
    }
    zval_ptr_safe_dtor(zv);
    (*zv).value.arr = arr;
    (*zv).u1.type_info = IS_ARRAY_EX as uint32_t;
    zv
    }
}
#[inline(always)]
pub fn zend_try_array_init(zv: *mut zval) -> *mut zval {
    unsafe {
    zend_try_array_init_size(zv, 0 as uint32_t)
    }
}
#[inline(always)]
pub fn zend_get_gc_buffer_add_zval(
    gc_buffer: *mut zend_get_gc_buffer,
    zv: *mut zval,
) {
    unsafe {
    if php_zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_nonzero() {
        if (*gc_buffer).cur == (*gc_buffer).end {
            zend_get_gc_buffer_grow(gc_buffer);
        }
        let z1: *mut zval = (*gc_buffer).cur;
        (*z1).value.counted = (*zv).value.counted;
        (*z1).u1.type_info = (*zv).u1.type_info;
        (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
    }
    }
}
#[inline(always)]
pub fn zend_get_gc_buffer_add_obj(
    gc_buffer: *mut zend_get_gc_buffer,
    obj: *mut zend_object,
) {
    unsafe {
    if (*gc_buffer).cur == (*gc_buffer).end {
        zend_get_gc_buffer_grow(gc_buffer);
    }
    let z: *mut zval = (*gc_buffer).cur;
    (*z).value.obj = obj;
    (*z).u1.type_info = IS_OBJECT_EX as uint32_t;
    (*gc_buffer).cur = (*gc_buffer).cur.offset(1);
    }
}
#[inline(always)]
pub fn zend_call_stack_position() -> *mut ::core::ffi::c_void {
    // Header fallback for __builtin_frame_address(0): address of a
    // stack local; inline(always) keeps it in the caller frame.
    let slot: u8 = 0;
    &slot as *const u8 as *mut ::core::ffi::c_void
}
#[inline(always)]
pub fn zend_call_stack_overflowed(
    stack_limit: *mut ::core::ffi::c_void,
) -> bool {
    zend_call_stack_position() as usize <= stack_limit as usize
}
#[inline(always)]
pub fn zend_lazy_object_must_init(mut obj: *const zend_object) -> bool {
    unsafe {
    zend_object_is_lazy(&*(obj))
    }
}
#[inline(always)]
pub fn zend_add_global_constant_attribute(
    c: *mut zend_constant,
    name: *mut zend_string,
    argc: uint32_t,
) -> *mut zend_attribute {
    unsafe {
    let flags: uint32_t = (if (*c).value.u2.constant_flags >> 8 as ::core::ffi::c_int
        == PHP_USER_CONSTANT as uint32_t
    {
        0 as ::core::ffi::c_int
    } else {
        ZEND_ATTRIBUTE_PERSISTENT
    }) as uint32_t;
    zend_add_attribute(
        &raw mut (*c).attributes,
        name,
        argc,
        flags,
        0 as uint32_t,
        0 as uint32_t,
    )
    }
}
#[inline(always)]
pub fn zend_is_long_compatible(
    d: ::core::ffi::c_double,
    l: zend_long,
) -> bool {
    php_zend_numeric_core::is_long_compatible(d, l)
}
#[inline(always)]
pub fn zend_hash_str_find_deref(
    ht: *const HashTable,
    str: *const ::core::ffi::c_char,
    len: size_t,
) -> *mut zval {
    unsafe {
    let mut zv: *mut zval = zend_hash_str_find(ht, str, len);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    zv
    }
}
#[inline(always)]
pub fn zend_dval_to_lval(d: ::core::ffi::c_double) -> zend_long {
    unsafe {
    match php_zend_numeric_core::dval_to_lval_classify(d) {
        php_zend_numeric_core::DvalClass::InRange(v) => v,
        php_zend_numeric_core::DvalClass::NonFinite => {
            zend_oob_double_to_long_error(d);
            0 as zend_long
        }
        php_zend_numeric_core::DvalClass::OutOfRange => {
            zend_oob_double_to_long_error(d);
            zend_dval_to_lval_slow(d)
        }
    }
    }
}
#[inline(always)]
pub fn zend_string_starts_with_cstr(
    str: *const zend_string,
    prefix: *const ::core::ffi::c_char,
    prefix_length: size_t,
) -> bool {
    unsafe {
    (*str).len >= prefix_length
        && memcmp(
            &raw const (*str).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefix_length,
        ) == 0
    }
}

// ---- round 112 b3: libc/mysqlnd-debug/mb primitive helpers ----
pub type __uint16_t = u16;
unsafe extern "C" {
    fn strtol(
        nptr: *const ::core::ffi::c_char,
        endptr: *mut *mut ::core::ffi::c_char,
        base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn strtoll(
        nptr: *const ::core::ffi::c_char,
        endptr: *mut *mut ::core::ffi::c_char,
        base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
}
#[inline]
pub fn atoi(nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    unsafe {
    strtol(nptr, ::core::ptr::null_mut(), 10 as ::core::ffi::c_int) as ::core::ffi::c_int
    }
}
#[inline]
pub fn atoll(nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_longlong {
    unsafe {
    strtoll(nptr, ::core::ptr::null_mut(), 10 as ::core::ffi::c_int)
    }
}
#[inline]
pub fn __bswap_16(bsx: __uint16_t) -> __uint16_t {
    (bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        as __uint16_t
}
#[inline]
pub fn DBG_ENTER(_func_name: *const ::core::ffi::c_char) {}
#[inline]
pub unsafe extern "C" fn DBG_INF_FMT(_format: *const ::core::ffi::c_char, mut _args: ...) {}
#[inline]
pub fn DBG_INF(_msg: *const ::core::ffi::c_char) {}
#[inline]
pub unsafe extern "C" fn DBG_ERR_FMT(_format: *const ::core::ffi::c_char, mut _args: ...) {}
#[inline]
pub fn mb_convert_buf_add(
    mut out: *mut ::core::ffi::c_uchar,
    c: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    unsafe {
    let fresh = out;
    out = out.offset(1);
    *fresh = c as ::core::ffi::c_uchar;
    out
    }
}
#[inline]
pub fn mb_convert_buf_add2(
    mut out: *mut ::core::ffi::c_uchar,
    c1: ::core::ffi::c_char,
    c2: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    unsafe {
    let fresh1 = out;
    out = out.offset(1);
    *fresh1 = c1 as ::core::ffi::c_uchar;
    let fresh2 = out;
    out = out.offset(1);
    *fresh2 = c2 as ::core::ffi::c_uchar;
    out
    }
}

// ---- round 112 b4: arena/fcc/parse-arg/unwrap/gc-root helpers ----
use php_zend_layout::{
    NominalErrorInfo, NominalExecuteData, NominalIniEntry, NominalModuleEntry, NominalOp,
    ZendArena, ZendExecutorGlobals, ZendFcallInfo, ZendFiber, ZendFiberContext,
    ZendStrtodBigint,
};
pub type zend_arena = ZendArena;
pub type zend_fcall_info = ZendFcallInfo<zval, zend_object, HashTable>;
pub type zend_executor_globals = ZendExecutorGlobals<
    zval,
    zend_array,
    HashTable,
    NominalExecuteData,
    zend_class_entry,
    zend_object,
    NominalOp,
    NominalModuleEntry,
    NominalIniEntry,
    zend_string,
    NominalErrorInfo,
    ZendFiberContext,
    ZendFiber,
    zend_function,
    ZendStrtodBigint,
>;
const ZEND_MM_ALIGNMENT: size_t = 8;
const ZEND_MM_ALIGNMENT_MASK: size_t = !(ZEND_MM_ALIGNMENT - 1);
const SUCCESS: zend_result = 0;
const E_ERROR: ::core::ffi::c_int = 1 << 0;
#[inline(always)]
pub fn zend_arena_alloc(
    arena_ptr: *mut *mut zend_arena,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let arena: *mut zend_arena = *arena_ptr;
    let mut ptr: *mut ::core::ffi::c_char = (*arena).ptr;
    size = size
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1)
        & ZEND_MM_ALIGNMENT_MASK;
    if size <= (*arena).end.offset_from(ptr) as ::core::ffi::c_long as size_t {
        (*arena).ptr = ptr.offset(size as isize);
    } else {
        let header = (::core::mem::size_of::<zend_arena>())
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1)
            & ZEND_MM_ALIGNMENT_MASK;
        let arena_size: size_t = if size.wrapping_add(header)
            > (*arena).end.offset_from(arena as *mut ::core::ffi::c_char) as ::core::ffi::c_long
                as size_t
        {
            size.wrapping_add(header)
        } else {
            (*arena).end.offset_from(arena as *mut ::core::ffi::c_char) as ::core::ffi::c_long
                as size_t
        };
        // TU copies carried a dead `if false` size-class branch.
        let new_arena: *mut zend_arena = _emalloc(arena_size) as *mut zend_arena;
        ptr = (new_arena as *mut ::core::ffi::c_char).offset(header as isize);
        (*new_arena).ptr = ptr.offset(size as isize);
        (*new_arena).end = (new_arena as *mut ::core::ffi::c_char).offset(arena_size as isize);
        (*new_arena).prev = arena;
        *arena_ptr = new_arena;
    }
    ptr as *mut ::core::ffi::c_void
    }
}
#[inline(always)]
pub fn zend_arena_calloc(
    arena_ptr: *mut *mut zend_arena,
    count: size_t,
    unit_size: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut overflow: bool = false;
    let size: size_t = zend_safe_address(unit_size, count, 0 as size_t, &mut overflow);
    if overflow {
        zend_error_noreturn(
            E_ERROR,
            b"Possible integer overflow in zend_arena_calloc() (%zu * %zu)\0" as *const u8
                as *const ::core::ffi::c_char,
            unit_size,
            count,
        );
    }
    let ret: *mut ::core::ffi::c_void = zend_arena_alloc(arena_ptr, size);
    memset(ret, 0 as ::core::ffi::c_int, size);
    ret
    }
}
#[inline(always)]
pub fn zend_arena_release(
    arena_ptr: *mut *mut zend_arena,
    checkpoint: *mut ::core::ffi::c_void,
) {
    unsafe {
    let mut arena: *mut zend_arena = *arena_ptr;
    while checkpoint as *mut ::core::ffi::c_char > (*arena).end
        || checkpoint as *mut ::core::ffi::c_char <= arena as *mut ::core::ffi::c_char
    {
        let prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        *arena_ptr = arena;
    }
    (*arena).ptr = checkpoint as *mut ::core::ffi::c_char;
    }
}
#[inline(always)]
pub fn zend_arena_checkpoint(arena: &mut zend_arena) -> *mut ::core::ffi::c_void {
    (*arena).ptr as *mut ::core::ffi::c_void
}
#[inline(always)]
pub fn zend_fcc_addref(fcc: *mut zend_fcall_info_cache) {
    unsafe {
    if (*fcc).function_handler == &raw mut executor_globals.trampoline {
        // TU copies carried a dead `if false` size-class branch.
        let copy: *mut zend_function =
            _emalloc(::core::mem::size_of::<zend_function>()) as *mut zend_function;
        memcpy(
            copy as *mut ::core::ffi::c_void,
            (*fcc).function_handler as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_function>(),
        );
        (*(*fcc).function_handler).common.function_name =
            ::core::ptr::null_mut::<zend_string>();
        (*fcc).function_handler = copy;
    }
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_gc_addref(&mut (*(*fcc).object).gc);
    }
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_gc_addref(&mut (*(*fcc).closure).gc);
    }
    }
}
#[inline(always)]
pub fn zend_fcc_dup(
    dest: *mut zend_fcall_info_cache,
    src: *const zend_fcall_info_cache,
) {
    unsafe {
    memcpy(
        dest as *mut ::core::ffi::c_void,
        src as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_fcall_info_cache>(),
    );
    zend_fcc_addref(dest);
    }
}
#[inline(always)]
pub fn zend_parse_arg_func(
    arg: *mut zval,
    dest_fci: *mut zend_fcall_info,
    dest_fcc: *mut zend_fcall_info_cache,
    check_null: bool,
    error: *mut *mut ::core::ffi::c_char,
    free_trampoline: bool,
) -> bool {
    unsafe {
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int)
    {
        (*dest_fci).size = 0 as size_t;
        (*dest_fcc).function_handler = ::core::ptr::null_mut::<zend_function>();
        *error = ::core::ptr::null_mut::<::core::ffi::c_char>();
    } else if zend_fcall_info_init(
        arg,
        0 as uint32_t,
        dest_fci,
        dest_fcc,
        ::core::ptr::null_mut::<*mut zend_string>(),
        error,
    ) as ::core::ffi::c_int
        != SUCCESS as ::core::ffi::c_int
    {
        return false;
    }
    if free_trampoline {
        zend_release_fcall_info_cache(dest_fcc);
    }
    true
    }
}
#[inline(always)]
pub fn zend_unwrap_reference(op: *mut zval) {
    unsafe {
    if zval_refcount_p(op) == 1 as uint32_t {
        let ref_0: *mut zend_reference = (*op).value.ref_0;
        (*op).value.counted = (*ref_0).val.value.counted;
        (*op).u1.type_info = (*ref_0).val.u1.type_info;
        // TU copies carried a dead `if false` size-class branch.
        _efree(ref_0 as *mut ::core::ffi::c_void);
    } else {
        zval_delref_p(op);
        let gc: *mut zend_refcounted = (*(*op).value.ref_0).val.value.counted;
        let t: uint32_t = (*(*op).value.ref_0).val.u1.type_info;
        (*op).value.counted = gc;
        (*op).u1.type_info = t;
        if php_zend_type_core::flags_any_set(t, 0xff00 as uint32_t) {
            zend_gc_addref(&mut (*gc).gc);
        }
    }
    }
}
#[inline(always)]
pub fn gc_check_possible_root(mut ref_0: *mut zend_refcounted) {
    unsafe {
    if (*ref_0).gc.u.type_info
        == (10 as ::core::ffi::c_int
            | ((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
            as uint32_t
    {
        let zv: *mut zval = &raw mut (*(ref_0 as *mut zend_reference)).val;
        if !php_zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_collectable() {
            return;
        }
        ref_0 = (*zv).value.counted;
    }
    if (*ref_0).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t
    {
        gc_possible_root(ref_0);
    }
    }
}

// ---- round 112 b5: hash/ast/call-method/libc helpers ----
use php_zend_layout::{BucketCompareFuncT, NominalBucket, ZendAst, ZendAstList, ZendAstZval};
pub type Bucket = NominalBucket;
pub type bucket_compare_func_t = BucketCompareFuncT<Bucket>;
pub type HashPosition = uint32_t;
pub type zend_ulong = u64;
pub type zend_ast = ZendAst;
pub type zend_ast_kind = u16;
pub type zend_ast_attr = u16;
pub type zend_ast_list = ZendAstList<zend_ast_kind, zend_ast_attr, zend_ast>;
pub type zend_ast_zval = ZendAstZval<zval, zend_ast_kind, zend_ast_attr>;
pub type __uint32_t = u32;
pub type __int32_t = i32;
const HASH_KEY_NON_EXISTENT: ::core::ffi::c_int = 0;
unsafe extern "C" {
    safe fn zend_call_method(
        object: *mut zend_object,
        obj_ce: *mut zend_class_entry,
        fn_proxy: *mut *mut zend_function,
        function_name: *const ::core::ffi::c_char,
        function_name_len: size_t,
        retval: *mut zval,
        param_count: uint32_t,
        arg1: *mut zval,
        arg2: *mut zval,
    ) -> *mut zval;
    safe fn zend_sort(
        base: *mut ::core::ffi::c_void,
        nmemb: size_t,
        siz: size_t,
        cmp: php_zend_layout::OptRustFn2<*const ::core::ffi::c_void, *const ::core::ffi::c_void, ::core::ffi::c_int>,
        swp: Option<
            unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void),
        >,
    );
    safe fn zend_hash_sort_ex(
        ht: *mut HashTable,
        sort_func: Option<
            unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                size_t,
                size_t,
                php_zend_layout::OptRustFn2<*const ::core::ffi::c_void, *const ::core::ffi::c_void, ::core::ffi::c_int>,
                Option<
                    unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void),
                >,
            ),
        >,
        compare_func: bucket_compare_func_t,
        renumber: bool,
    );
    safe fn zend_hash_get_current_key_type_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> ::core::ffi::c_uint;
    safe fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    safe fn add_assoc_null_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
    ) -> zend_result;
    fn __ctype_tolower_loc() -> *mut *const __int32_t;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
}
#[inline(always)]
pub fn zend_get_gc_buffer_add_fcc(
    gc_buffer: *mut zend_get_gc_buffer,
    fcc: *mut zend_fcall_info_cache,
) {
    unsafe {
    if php_zend_type_core::ptr_is_present((*fcc).object.is_null()) {
        zend_get_gc_buffer_add_obj(gc_buffer, (*fcc).object);
    }
    if php_zend_type_core::ptr_is_present((*fcc).closure.is_null()) {
        zend_get_gc_buffer_add_obj(gc_buffer, (*fcc).closure);
    }
    }
}
#[inline(always)]
pub fn zend_call_method_with_0_params(
    object: *mut zend_object,
    obj_ce: *mut zend_class_entry,
    fn_proxy: *mut *mut zend_function,
    function_name: *const ::core::ffi::c_char,
    retval: *mut zval,
) -> *mut zval {
    unsafe {
    zend_call_method(
        object,
        obj_ce,
        fn_proxy,
        function_name,
        strlen(function_name),
        retval,
        0 as uint32_t,
        ::core::ptr::null_mut::<zval>(),
        ::core::ptr::null_mut::<zval>(),
    )
    }
}
#[inline(always)]
pub fn zend_call_method_with_1_params(
    object: *mut zend_object,
    obj_ce: *mut zend_class_entry,
    fn_proxy: *mut *mut zend_function,
    function_name: *const ::core::ffi::c_char,
    retval: *mut zval,
    arg1: *mut zval,
) -> *mut zval {
    unsafe {
    zend_call_method(
        object,
        obj_ce,
        fn_proxy,
        function_name,
        strlen(function_name),
        retval,
        1 as uint32_t,
        arg1,
        ::core::ptr::null_mut::<zval>(),
    )
    }
}
#[inline(always)]
pub fn zend_call_known_instance_method_with_1_params(
    fn_0: *mut zend_function,
    object: *mut zend_object,
    retval_ptr: *mut zval,
    param: *mut zval,
) {
    unsafe {
    zend_call_known_instance_method(fn_0, object, retval_ptr, 1 as uint32_t, param);
    }
}
#[inline(always)]
pub fn gc_check_possible_root_no_ref(ref_0: *mut zend_refcounted) {
    unsafe {
    if (*ref_0).gc.u.type_info
        & (0xfffffc00 as uint32_t
            | (((1 as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) << 0 as ::core::ffi::c_int)
                as uint32_t)
        == 0 as uint32_t
    {
        gc_possible_root(ref_0);
    }
    }
}
#[inline(always)]
pub fn zend_hash_update_mem(
    ht: *mut HashTable,
    key: *mut zend_string,
    p_data: *mut ::core::ffi::c_void,
    size: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
    // TU copies carried a dead `else if false` size-class branch.
    let p: *mut ::core::ffi::c_void = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        __zend_malloc(size)
    } else {
        _emalloc(size)
    };
    memcpy(p, p_data, size);
    zend_hash_update_ptr(ht, key, p)
    }
}
#[inline(always)]
pub fn zend_hash_str_update_mem(
    ht: *mut HashTable,
    str: *const ::core::ffi::c_char,
    len: size_t,
    p_data: *mut ::core::ffi::c_void,
    size: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let p: *mut ::core::ffi::c_void = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        __zend_malloc(size)
    } else {
        _emalloc(size)
    };
    memcpy(p, p_data, size);
    zend_hash_str_update_ptr(ht, str, len, p)
    }
}
#[inline(always)]
pub fn zend_hash_sort(
    ht: *mut HashTable,
    compare_func: bucket_compare_func_t,
    renumber: bool,
) {
    unsafe {
    zend_hash_sort_ex(ht, Some(zend_sort), compare_func, renumber);
    }
}
#[inline(always)]
pub fn zend_hash_has_more_elements_ex(
    ht: *const HashTable,
    pos: *const HashPosition,
) -> zend_result {
    unsafe {
    if zend_hash_get_current_key_type_ex(ht, pos)
        == HASH_KEY_NON_EXISTENT as ::core::ffi::c_uint
    {
        FAILURE
    } else {
        SUCCESS
    }
    }
}
#[inline(always)]
pub fn zend_symtable_find(
    ht: *const HashTable,
    key: *mut zend_string,
) -> *mut zval {
    unsafe {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(
        &raw mut (*key).val as *mut ::core::ffi::c_char,
        (*key).len,
        &raw mut idx,
    ) {
        zend_hash_index_find(ht, idx)
    } else {
        zend_hash_find(ht, key)
    }
    }
}
#[inline(always)]
pub fn zend_ast_get_list(ast: *mut zend_ast) -> *mut zend_ast_list {
    ast as *mut zend_ast_list
}
#[inline(always)]
pub fn zend_hash_find_ex(
    ht: *const HashTable,
    key: *mut zend_string,
    known_hash: bool,
) -> *mut zval {
    unsafe {
    if known_hash {
        zend_hash_find_known_hash(ht, key)
    } else {
        zend_hash_find(ht, key)
    }
    }
}
#[inline(always)]
pub fn zend_ast_get_zval(mut ast: *mut zend_ast) -> *mut zval {
    unsafe {
    &raw mut (*(ast as *mut zend_ast_zval)).val
    }
}
#[inline(always)]
pub fn zend_char_has_nul_byte(
    s: *const ::core::ffi::c_char,
    known_length: size_t,
) -> bool {
    unsafe {
    known_length != strlen(s)
    }
}
#[inline(always)]
pub fn add_assoc_null(arg: *mut zval, key: *const ::core::ffi::c_char) {
    unsafe {
    add_assoc_null_ex(arg, key, strlen(key));
    }
}
#[inline]
pub fn __bswap_32(bsx: __uint32_t) -> __uint32_t {
    (bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int
}
#[inline]
pub fn DBG_ERR(msg: *const ::core::ffi::c_char) {
    let _ = msg;
}
#[inline]
pub fn atol(nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_long {
    unsafe {
    strtol(nptr, ::core::ptr::null_mut(), 10 as ::core::ffi::c_int)
    }
}
#[inline]
pub fn tolower(c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
    if c >= -(128 as ::core::ffi::c_int) && c < 256 as ::core::ffi::c_int {
        *(*__ctype_tolower_loc()).offset(c as isize) as ::core::ffi::c_int
    } else {
        c
    }
    }
}
#[inline]
pub fn toupper(c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    unsafe {
    if c >= -(128 as ::core::ffi::c_int) && c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(c as isize) as ::core::ffi::c_int
    } else {
        c
    }
    }
}

// ---- round 112 b6: mb/enum/atomic/memnstr/parse-obj helpers ----
use php_zend_layout::{MbConvertBuf, ZendClassConstant};
pub type mb_convert_buf = MbConvertBuf<zend_string>;
pub type zend_class_constant =
    ZendClassConstant<zval, zend_string, HashTable, zend_class_entry, php_zend_layout::ZendType>;
const ZEND_USER_CLASS: ::core::ffi::c_int = 2;
const IS_STR_CLASS_NAME_MAP_PTR: ::core::ffi::c_int = 1 << 5;
unsafe extern "C" {
    fn memchr(
        s: *const ::core::ffi::c_void,
        c: ::core::ffi::c_int,
        n: size_t,
    ) -> *mut ::core::ffi::c_void;
    safe fn zend_memnstr_ex(
        haystack: *const ::core::ffi::c_char,
        needle: *const ::core::ffi::c_char,
        needle_len: size_t,
        end: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    safe fn zend_hash_move_forward_ex(
        ht: *mut HashTable,
        pos: *mut HashPosition,
    ) -> zend_result;
}
#[inline]
pub fn mb_convert_buf_ensure(
    buf: *mut mb_convert_buf,
    out: *mut *mut ::core::ffi::c_uchar,
    limit: *mut *mut ::core::ffi::c_uchar,
    needed: size_t,
) -> zend_result {
    unsafe {
    if ((*limit).offset_from(*out) as ::core::ffi::c_long as size_t) < needed {
        let oldsize: size_t = (*limit).offset_from(
            &raw mut (*(*buf).str_0).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar,
        ) as ::core::ffi::c_long as size_t;
        let newsize: size_t =
            oldsize.wrapping_add(if oldsize >> 1 > needed { oldsize >> 1 } else { needed });
        // TU copies carried a dead `if true` branch; live path is
        // _safe_ferealloc.
        let newstr: *mut zend_string = _safe_ferealloc(
            (*buf).str_0 as *mut ::core::ffi::c_void,
            1 as size_t,
            newsize,
            24usize.wrapping_add(1),
        ) as *mut zend_string;
        if php_zend_type_core::ptr_is_absent(newstr.is_null()) {
            (*buf).out = *out;
            (*buf).limit = *limit;
            return FAILURE;
        }
        *out = (&raw mut (*newstr).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
            .offset((*out).offset_from(
                &raw mut (*(*buf).str_0).val as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_uchar,
            ) as ::core::ffi::c_long as isize);
        *limit = (&raw mut (*newstr).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
            .offset(newsize as isize);
        (*buf).str_0 = newstr;
    }
    SUCCESS
    }
}
#[inline(always)]
pub fn zend_enum_fetch_case_name(zobj: &mut zend_object) -> *mut zval {
    &raw mut (*zobj).properties_table as *mut zval
}
#[inline(always)]
pub fn zend_atomic_load_acquire_32(ptr: *const uint32_t) -> uint32_t {
    unsafe {
    ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)
        .load(::core::sync::atomic::Ordering::Acquire)
    }
}
#[inline(always)]
pub fn zstr_has_ce_cache(s: *const zend_string) -> bool {
    unsafe {
    let type_info: uint32_t = zend_atomic_load_acquire_32(&raw const (*s).gc.u.type_info);
    type_info & (IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as uint32_t != 0 as uint32_t
    }
}
#[inline(always)]
pub fn zend_memnstr(
    haystack: *const ::core::ffi::c_char,
    needle: *const ::core::ffi::c_char,
    needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
    let mut p: *const ::core::ffi::c_char = haystack;
    if php_zend_type_core::value_is_one(needle_len) {
        return memchr(
            p as *const ::core::ffi::c_void,
            *needle as ::core::ffi::c_int,
            end.offset_from(p) as ::core::ffi::c_long as size_t,
        ) as *const ::core::ffi::c_char;
    } else if php_zend_type_core::value_is_zero(needle_len) {
        return p;
    }
    let off_s: size_t = end.offset_from(p) as ::core::ffi::c_long as size_t;
    if needle_len > off_s {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if off_s < 1024 as size_t || needle_len < 9 as size_t {
        let ne: ::core::ffi::c_char =
            *needle.offset(needle_len.wrapping_sub(1 as size_t) as isize);
        end = end.offset(-(needle_len as isize));
        while p <= end {
            p = memchr(
                p as *const ::core::ffi::c_void,
                *needle as ::core::ffi::c_int,
                (end.offset_from(p) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as size_t,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_present(p.is_null()) {
                if ne as ::core::ffi::c_int
                    == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int
                    && memcmp(
                        needle.offset(1) as *const ::core::ffi::c_void,
                        p.offset(1) as *const ::core::ffi::c_void,
                        needle_len.wrapping_sub(2 as size_t),
                    ) == 0
                {
                    return p;
                }
            } else {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            p = p.offset(1);
        }
        ::core::ptr::null::<::core::ffi::c_char>()
    } else {
        zend_memnstr_ex(haystack, needle, needle_len, end)
    }
    }
}
#[inline]
pub fn zend_bitset_len(n: uint32_t) -> uint32_t {
    (n as usize)
        .wrapping_add(
            (::core::mem::size_of::<zend_long>() as usize)
                .wrapping_mul(8 as usize)
                .wrapping_sub(1 as usize),
        )
        .wrapping_div((::core::mem::size_of::<zend_long>() as usize).wrapping_mul(8 as usize))
        as uint32_t
}
#[inline(always)]
pub fn zend_string_extend(
    s: *mut zend_string,
    len: size_t,
    persistent: bool,
) -> *mut zend_string {
    unsafe {
    zend_string_fextend(s, len, persistent, false)
    }
}
#[inline(always)]
pub fn zend_parse_arg_obj(
    arg: *const zval,
    dest: *mut *mut zend_object,
    ce: *mut zend_class_entry,
    check_null: bool,
) -> bool {
    unsafe {
    if zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int
        && (php_zend_type_core::ptr_is_absent(ce.is_null())
            || instanceof_function((*(*arg).value.obj).ce, ce))
    {
        *dest = (*arg).value.obj;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int)
    {
        *dest = ::core::ptr::null_mut::<zend_object>();
    } else {
        return false;
    }
    true
    }
}
#[inline(always)]
pub fn zend_gc_try_addref(p: *mut zend_refcounted_h) {
    unsafe {
    if php_zend_type_core::flags_are_clear((*p).u.type_info, GC_IMMUTABLE as uint32_t) {
        (*p).refcount = (*p).refcount.wrapping_add(1);
    }
    }
}
#[inline(always)]
pub fn i_zval_ptr_dtor(zval_ptr: *mut zval) {
    unsafe {
    if php_zend_type_core::TypeFlags::new((*zval_ptr).u1.v.type_flags).is_nonzero() {
        let ref_0: *mut zend_refcounted = (*zval_ptr).value.counted;
        if zend_gc_delref(&mut (*ref_0).gc) == 0 {
            rc_dtor_func(ref_0);
        } else {
            gc_check_possible_root(ref_0);
        }
    }
    }
}
#[inline(always)]
pub fn zend_hash_move_forward(ht: *mut HashTable) -> zend_result {
    unsafe {
    zend_hash_move_forward_ex(ht, &raw mut (*ht).nInternalPointer)
    }
}
#[inline(always)]
pub fn zend_add_class_constant_attribute(
    ce: *mut zend_class_entry,
    c: *mut zend_class_constant,
    name: *mut zend_string,
    argc: uint32_t,
) -> *mut zend_attribute {
    unsafe {
    let flags: uint32_t = (if (*ce).type_0 as ::core::ffi::c_int != ZEND_USER_CLASS {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    zend_add_attribute(
        &raw mut (*c).attributes,
        name,
        argc,
        flags,
        0 as uint32_t,
        0 as uint32_t,
    )
    }
}

pub fn add_assoc_double(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut d: ::core::ffi::c_double,
) {
    unsafe {
    add_assoc_double_ex(arg, key, strlen(key), d);
    }
}

pub fn zend_dval_to_lval_safe(mut d: ::core::ffi::c_double) -> zend_long {
    unsafe {
    let mut l: zend_long = zend_dval_to_lval(d);
    // pure-Rust line: warning condition in forbid php-zend-numeric-core.
    if php_zend_numeric_core::dval_incompatible(d, l) {
        zend_incompatible_double_to_long_error(d);
    }
    return l;
    }
}

pub fn zend_std_get_properties_ex(mut object: *mut zend_object) -> *mut HashTable {
    unsafe {
    if zend_lazy_object_must_init(object) {
        return zend_lazy_object_get_properties(object);
    }
    if php_zend_type_core::ptr_is_absent((*object).properties.is_null()) {
        return rebuild_object_properties_internal(object);
    }
    return (*object).properties;
    }
}

pub fn zend_get_unmangled_property_name(
    mut mangled_prop: *const zend_string,
) -> *const ::core::ffi::c_char {
    unsafe {
    let mut class_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut prop_name: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    zend_unmangle_property_name_ex(
        mangled_prop,
        &raw mut class_name,
        &raw mut prop_name,
        ::core::ptr::null_mut::<size_t>(),
    );
    return prop_name;
    }
}

pub fn smart_string_appendl_ex(
    mut dest: *mut smart_string,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut persistent: bool,
) {
    unsafe {
    let mut new_len: size_t = smart_string_alloc(dest, len, persistent);
    memcpy(
        (*dest).c.offset((*dest).len as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        len,
    );
    (*dest).len = new_len;
    }
}

pub fn zend_hash_get_current_data(mut ht: *const HashTable) -> *mut zval {
    unsafe {
    return zend_hash_get_current_data_ex(ht, &raw const (*ht).nInternalPointer);
    }
}

pub fn php_random_bytes_throw(
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> zend_result {
    unsafe {
    return php_random_bytes(bytes, size, true_0 != 0);
    }
}

pub fn zend_bitset_clear(mut set: zend_bitset, mut len: uint32_t) {
    unsafe {
    memset(
        set as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (len as size_t).wrapping_mul(ZEND_BITSET_ELM_SIZE as size_t),
    );
    }
}

pub fn php_base64_encode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    unsafe {
    return php_base64_encode_ex(str, len, 0 as zend_long);
    }
}

pub fn zend_hash_index_add_new_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_index_add_new(ht, h, &raw mut tmp);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL };
    }
}

pub fn zval_try_get_tmp_string(
    mut op: *mut zval,
    mut tmp: *mut *mut zend_string,
) -> *mut zend_string {
    unsafe {
    if (zval_get_type(op) as ::core::ffi::c_int == 6 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut ret: *mut zend_string = (*op).value.str_0 as *mut zend_string;
        *tmp = ::core::ptr::null_mut::<zend_string>();
        return ret;
    } else {
        *tmp = zval_try_get_string_func(op);
        return *tmp;
    };
    }
}

pub fn php_hash_bin2hex(
    mut out: *mut ::core::ffi::c_char,
    mut in_0: *const ::core::ffi::c_uchar,
    mut in_len: size_t,
) {
    unsafe {
    static hexits: [::core::ffi::c_char; 17] = { const __S: &[u8; 17] = b"0123456789abcdef\0"; let mut __a = [0 as ::core::ffi::c_char; 17]; let mut __i = 0usize; while __i < 17 { __a[__i] = __S[__i] as ::core::ffi::c_char; __i += 1; } __a };
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < in_len {
        *out.offset(i.wrapping_mul(2 as size_t) as isize) = hexits[(*in_0
            .offset(i as isize) as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
            as usize];
        *out.offset(i.wrapping_mul(2 as size_t).wrapping_add(1 as size_t) as isize) = hexits[(*in_0
            .offset(i as isize) as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
            as usize];
        i = i.wrapping_add(1);
    }
    }
}

pub fn zend_ulong_ntz(mut num: zend_ulong) -> ::core::ffi::c_int {
    return num.trailing_zeros() as i32;
}

pub fn zend_bitset_incl(mut set: zend_bitset, mut n: uint32_t) {
    unsafe {
    let ref mut fresh6 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh6 = (*fresh6 as ::core::ffi::c_ulong
        | (1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong))
        as zend_ulong;
    }
}

pub fn zend_rethrow_exception(mut execute_data: *mut zend_execute_data) {
    unsafe {
    if (*(*execute_data).opline).opcode as ::core::ffi::c_int != ZEND_HANDLE_EXCEPTION {
        executor_globals.opline_before_exception = (*execute_data).opline;
        (*execute_data).opline = &raw mut executor_globals.exception_op as *mut zend_op;
    }
    }
}

pub fn _const_op_type(mut zv: *const zval) -> uint32_t {
    unsafe {
    if zval_get_type(zv) as ::core::ffi::c_int == IS_CONSTANT_AST {
        return MAY_BE_RC1 as uint32_t
            | MAY_BE_RCN as uint32_t
            | MAY_BE_ANY as uint32_t
            | MAY_BE_ARRAY_KEY_ANY as uint32_t
            | MAY_BE_ARRAY_OF_ANY as uint32_t;
    } else if zval_get_type(zv) as ::core::ffi::c_int == IS_ARRAY {
        return zend_array_type_info(zv);
    } else {
        let mut tmp: uint32_t =
            ((1 as ::core::ffi::c_int) << zval_get_type(zv) as ::core::ffi::c_int) as uint32_t;
        if php_zend_type_core::TypeFlags::new((*zv).u1.v.type_flags).is_nonzero() {
            tmp = (tmp as ::core::ffi::c_uint | (MAY_BE_RC1 as ::core::ffi::c_uint | MAY_BE_RCN))
                as uint32_t;
        } else if zval_get_type(zv) as ::core::ffi::c_int == IS_STRING {
            tmp = (tmp as ::core::ffi::c_uint | MAY_BE_RCN) as uint32_t;
        }
        return tmp;
    };
    }
}

pub fn zend_safe_address_guarded(
    mut nmemb: size_t,
    mut size: size_t,
    mut offset: size_t,
) -> size_t {
    unsafe {
    let mut overflow: bool = false;
    let mut ret: size_t = zend_safe_address(nmemb, size, offset, &mut overflow);
    if overflow {
        zend_error_noreturn(
            E_ERROR,
            b"Possible integer overflow in memory allocation (%zu * %zu + %zu)\0"
                as *const u8 as *const ::core::ffi::c_char,
            nmemb,
            size,
            offset,
        );
    }
    return ret;
    }
}

pub fn zend_hash_add_new_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_add_new(ht, key, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
    }
}

pub fn smart_str_append_unsigned_ex(
    mut dest: *mut smart_str,
    mut num: zend_ulong,
    mut persistent: bool,
) {
    unsafe {
    let mut buf: [::core::ffi::c_char; 32] = [0; 32];
    let mut result: *mut ::core::ffi::c_char = zend_print_ulong_to_buf(
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize)),
        num,
    );
    smart_str_appendl_ex(
        dest,
        result,
        (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(
                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize as isize,
            )
            .offset(-(1 as ::core::ffi::c_int as isize))
            .offset_from(result) as ::core::ffi::c_long as size_t,
        persistent,
    );
    }
}

pub fn php_random_bytes_silent(
    mut bytes: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> zend_result {
    unsafe {
    return php_random_bytes(bytes, size, false_0 != 0);
    }
}

pub fn zend_get_property_info_for_slot(
    mut obj: *mut zend_object,
    mut slot: *mut zval,
) -> *mut zend_property_info {
    unsafe {
    if zend_object_is_lazy_proxy(&*(obj)) {
        return zend_lazy_object_get_property_info_for_slot(obj, slot as *mut zval)
            as *mut zend_property_info;
    }
    let mut table: *mut *mut zend_property_info =
        (*(*obj).ce).properties_info_table as *mut *mut zend_property_info;
    let mut prop_num: intptr_t =
        slot.offset_from(&raw mut (*obj).properties_table as *mut zval) as intptr_t;
    if !(*table.offset(prop_num as isize)).is_null() {
        return *table.offset(prop_num as isize);
    } else {
        return zend_get_property_info_for_slot_slow(obj, slot);
    };
    }
}

pub fn zend_string_starts_with_cstr_ci(
    mut str: *const zend_string,
    mut prefix: *const ::core::ffi::c_char,
    mut prefix_length: size_t,
) -> bool {
    unsafe {
    return (*str).len >= prefix_length
        && strncasecmp(
            &raw const (*str).val as *const ::core::ffi::c_char,
            prefix,
            prefix_length,
        ) == 0;
    }
}

pub fn zend_dval_to_lval_silent(mut d: ::core::ffi::c_double) -> zend_long {
    // pure-Rust line: logic in forbid php-zend-numeric-core.
    php_zend_numeric_core::dval_to_lval_silent(d)
}

pub fn i_zend_is_true(mut op: *const zval) -> bool {
    unsafe {
    // pure-Rust line: truthiness logic in forbid php-zend-type-core.
    use php_zend_type_core::{IsTrueDecision, IsTrueInput};
    loop {
        let input = match zval_get_type(op) as ::core::ffi::c_int {
            IS_TRUE => IsTrueInput::True,
            IS_LONG => IsTrueInput::Long((*op).value.lval),
            IS_DOUBLE => IsTrueInput::Double((*op).value.dval),
            IS_STRING => IsTrueInput::Str {
                len: (*(*op).value.str_0).len as usize,
                first: if (*(*op).value.str_0).len == 0 {
                    0
                } else {
                    *(&raw mut (*(*op).value.str_0).val as *mut u8)
                },
            },
            IS_ARRAY => IsTrueInput::Array(zend_hash_num_elements(&*((*op).value.arr))),
            IS_OBJECT => IsTrueInput::Object,
            IS_RESOURCE => IsTrueInput::Resource((*(*op).value.res).handle),
            IS_REFERENCE => IsTrueInput::Reference,
            _ => IsTrueInput::Other,
        };
        match php_zend_type_core::is_true_value(input) {
            IsTrueDecision::Bool(b) => return b,
            IsTrueDecision::NanBool(b) => {
                zend_nan_coerced_to_type_warning(_IS_BOOL as uint8_t);
                return b;
            }
            IsTrueDecision::Object => {
                if ((*(*(*op).value.obj).handlers).cast_object
                    == Some(
                        crate::transmute_const(zend_std_cast_object_tostring as *const ())
                           ,
                    ))
                {
                    return true;
                } else {
                    return zend_object_is_true(op);
                }
            }
            IsTrueDecision::Reference => {
                op = &raw mut (*(*op).value.ref_0).val;
            }
        }
    }
    }
}

pub fn zend_ast_is_special(ast: &zend_ast) -> bool {
    return (*ast).kind as ::core::ffi::c_int >> ZEND_AST_SPECIAL_SHIFT & 1 as ::core::ffi::c_int
        != 0;
}

pub fn zend_ast_is_list(ast: &zend_ast) -> bool {
    return (*ast).kind as ::core::ffi::c_int >> ZEND_AST_IS_LIST_SHIFT & 1 as ::core::ffi::c_int
        != 0;
}

pub fn zend_ast_get_num_children(ast: &zend_ast) -> uint32_t {
    return ((*ast).kind as ::core::ffi::c_int >> ZEND_AST_NUM_CHILDREN_SHIFT) as uint32_t;
}

pub fn zend_hash_index_update_mem(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = if zval_gc_flags((*ht).gc.u.type_info)
        & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
        != 0
    {
        __zend_malloc(size)
    } else if false {
        if size <= 8 as size_t {
            _emalloc_8()
        } else if size <= 16 as size_t {
            _emalloc_16()
        } else if size <= 24 as size_t {
            _emalloc_24()
        } else if size <= 32 as size_t {
            _emalloc_32()
        } else if size <= 40 as size_t {
            _emalloc_40()
        } else if size <= 48 as size_t {
            _emalloc_48()
        } else if size <= 56 as size_t {
            _emalloc_56()
        } else if size <= 64 as size_t {
            _emalloc_64()
        } else if size <= 80 as size_t {
            _emalloc_80()
        } else if size <= 96 as size_t {
            _emalloc_96()
        } else if size <= 112 as size_t {
            _emalloc_112()
        } else if size <= 128 as size_t {
            _emalloc_128()
        } else if size <= 160 as size_t {
            _emalloc_160()
        } else if size <= 192 as size_t {
            _emalloc_192()
        } else if size <= 224 as size_t {
            _emalloc_224()
        } else if size <= 256 as size_t {
            _emalloc_256()
        } else if size <= 320 as size_t {
            _emalloc_320()
        } else if size <= 384 as size_t {
            _emalloc_384()
        } else if size <= 448 as size_t {
            _emalloc_448()
        } else if size <= 512 as size_t {
            _emalloc_512()
        } else if size <= 640 as size_t {
            _emalloc_640()
        } else if size <= 768 as size_t {
            _emalloc_768()
        } else if size <= 896 as size_t {
            _emalloc_896()
        } else if size <= 1024 as size_t {
            _emalloc_1024()
        } else if size <= 1280 as size_t {
            _emalloc_1280()
        } else if size <= 1536 as size_t {
            _emalloc_1536()
        } else if size <= 1792 as size_t {
            _emalloc_1792()
        } else if size <= 2048 as size_t {
            _emalloc_2048()
        } else if size <= 2560 as size_t {
            _emalloc_2560()
        } else if size <= 3072 as size_t {
            _emalloc_3072()
        } else if size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size)
        } else {
            _emalloc_huge(size)
        }
    } else {
        _emalloc(size)
    };
    memcpy(p, pData, size);
    return zend_hash_index_update_ptr(ht, h, p);
    }
}

pub fn zend_ast_get_str(mut ast: *mut zend_ast) -> *mut zend_string {
    unsafe {
    let mut zv: *const zval = zend_ast_get_zval(ast);
    return (*zv).value.str_0 as *mut zend_string;
    }
}

pub fn zend_ast_get_constant_name(mut ast: *mut zend_ast) -> *mut zend_string {
    unsafe {
    return (*(ast as *mut zend_ast_zval)).val.value.str_0 as *mut zend_string;
    }
}

pub fn zend_lazy_object_initialized(obj: &zend_object) -> bool {
    return php_zend_type_core::flags_are_clear((*obj).extra_flags, IS_OBJ_LAZY_UNINITIALIZED as uint32_t);
}

pub fn zend_check_method_accessible(
    mut fn_0: *const zend_function,
    mut scope: *const zend_class_entry,
) -> bool {
    unsafe {
    if php_zend_type_core::flags_are_clear((*fn_0).common.fn_flags, ZEND_ACC_PUBLIC as uint32_t)
        && (*fn_0).common.scope != scope as *mut zend_class_entry
        && (((*fn_0).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as uint32_t
            != 0)
            || !zend_check_protected(
                (if php_zend_type_core::ptr_is_present((*fn_0).common.prototype.is_null()) {
                    (*(*fn_0).common.prototype).common.scope
                } else {
                    (*fn_0).common.scope
                }),
                scope,
            ))
    {
        return false_0 != 0;
    }
    return true_0 != 0;
    }
}

pub fn zend_hash_str_find_ind(
    mut ht: *const HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    unsafe {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_str_find(ht, str, len);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) && zval_get_type(zv) as ::core::ffi::c_int == IS_INDIRECT {
        if zval_get_type((*zv).value.zv) as ::core::ffi::c_int != IS_UNDEF {
            (*zv).value.zv
        } else {
            ::core::ptr::null_mut::<zval>()
        }
    } else {
        zv
    };
    }
}

pub fn zend_strnieq(
    mut ptr1: *const ::core::ffi::c_char,
    mut ptr2: *const ::core::ffi::c_char,
    mut num: size_t,
) -> bool {
    unsafe {
    let mut end: *const ::core::ffi::c_char = ptr1.wrapping_offset(num as isize);
    while ptr1 < end {
        let fresh0 = ptr1;
        ptr1 = ptr1.wrapping_offset(1);
        let fresh1 = ptr2;
        ptr2 = ptr2.wrapping_offset(1);
        if zend_tolower_map[*fresh0 as ::core::ffi::c_uchar as usize]
            as ::core::ffi::c_int
            != zend_tolower_map[*fresh1 as ::core::ffi::c_uchar as usize]
                as ::core::ffi::c_int
        {
            return false;
        }
    }
    return true;
    }
}

pub fn zend_memnistr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: size_t,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
    if (php_zend_type_core::value_is_zero(needle_len)) {
        return haystack;
    }
    if (needle_len > end.offset_from(haystack) as ::core::ffi::c_long as size_t)
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let first_lower: ::core::ffi::c_char = zend_tolower_map[*needle
        as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    let first_upper: ::core::ffi::c_char = zend_toupper_map[*needle
        as ::core::ffi::c_uchar as usize] as ::core::ffi::c_char;
    let mut p_lower: *const ::core::ffi::c_char = memchr(
        haystack as *const ::core::ffi::c_void,
        first_lower as ::core::ffi::c_int,
        end.offset_from(haystack) as ::core::ffi::c_long as size_t,
    ) as *const ::core::ffi::c_char;
    let mut p_upper: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if first_lower as ::core::ffi::c_int != first_upper as ::core::ffi::c_int {
        let mut upper_search_length: size_t = (if php_zend_type_core::value_is_one(needle_len)
            && php_zend_type_core::ptr_is_present(p_lower.is_null())
        {
            p_lower.offset_from(haystack) as ::core::ffi::c_long
        } else {
            end.offset_from(haystack) as ::core::ffi::c_long
        }) as size_t;
        p_upper = memchr(
            haystack as *const ::core::ffi::c_void,
            first_upper as ::core::ffi::c_int,
            upper_search_length,
        ) as *const ::core::ffi::c_char;
    }
    let mut p: *const ::core::ffi::c_char = if php_zend_type_core::ptr_is_absent(p_upper.is_null())
        || php_zend_type_core::ptr_is_present(p_lower.is_null()) && p_lower < p_upper
    {
        p_lower
    } else {
        p_upper
    };
    if php_zend_type_core::value_is_one(needle_len) {
        return p;
    }
    let needle_end_lower: ::core::ffi::c_char = zend_tolower_map[*needle
        .offset(needle_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_uchar
        as usize] as ::core::ffi::c_char;
    let needle_end_upper: ::core::ffi::c_char = zend_toupper_map[*needle
        .offset(needle_len.wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_uchar
        as usize] as ::core::ffi::c_char;
    end = end.offset(-(needle_len as isize));
    while php_zend_type_core::ptr_is_present(p.is_null()) && p <= end {
        if needle_end_lower as ::core::ffi::c_int
            == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int
            || needle_end_upper as ::core::ffi::c_int
                == *p.offset(needle_len.wrapping_sub(1 as size_t) as isize)
                    as ::core::ffi::c_int
        {
            if zend_strnieq(needle.offset(1 as ::core::ffi::c_int as isize), p.offset(1 as ::core::ffi::c_int as isize), needle_len.wrapping_sub(2 as size_t)) {
                return p;
            }
        }
        if p_lower == p {
            p_lower = memchr(
                p_lower.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                first_lower as ::core::ffi::c_int,
                end.offset_from(p_lower) as ::core::ffi::c_long as size_t,
            ) as *const ::core::ffi::c_char;
        }
        if p_upper == p {
            p_upper = memchr(
                p_upper.offset(1 as ::core::ffi::c_int as isize)
                    as *const ::core::ffi::c_void,
                first_upper as ::core::ffi::c_int,
                end.offset_from(p_upper) as ::core::ffi::c_long as size_t,
            ) as *const ::core::ffi::c_char;
        }
        p = if php_zend_type_core::ptr_is_absent(p_upper.is_null()) || php_zend_type_core::ptr_is_present(p_lower.is_null()) && p_lower < p_upper {
            p_lower
        } else {
            p_upper
        };
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
    }
}

// support decls copied from TU definitions (round 114)
pub const MAY_BE_ARRAY_KEY_ANY: ::core::ffi::c_int =
    MAY_BE_ARRAY_KEY_LONG | MAY_BE_ARRAY_KEY_STRING | MAY_BE_ARRAY_EMPTY;
pub const MAY_BE_ARRAY_OF_ANY: ::core::ffi::c_int = MAY_BE_ANY << MAY_BE_ARRAY_SHIFT;
pub const MAY_BE_RC1: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const MAY_BE_RCN: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const ZEND_AST_IS_LIST_SHIFT: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const ZEND_AST_NUM_CHILDREN_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ZEND_AST_SPECIAL_SHIFT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const ZEND_BITSET_ELM_SIZE: ::core::ffi::c_ulong = ::core::mem::size_of::<zend_ulong>() as ::core::ffi::c_ulong;
pub const ZEND_HANDLE_EXCEPTION: ::core::ffi::c_int = 149 as ::core::ffi::c_int;
pub const _IS_BOOL: ::core::ffi::c_int = 18 as ::core::ffi::c_int;
pub type intptr_t = isize;
unsafe extern "C" {
    safe fn php_base64_encode_ex(
        _: *const ::core::ffi::c_uchar,
        _: size_t,
        flags: zend_long,
    ) -> *mut zend_string;
}
unsafe extern "C" {
    safe fn php_random_bytes(
        bytes: *mut ::core::ffi::c_void,
        size: size_t,
        should_throw: bool,
    ) -> zend_result;
}
unsafe extern "C" {
    safe fn rebuild_object_properties_internal(zobj: *mut zend_object) -> *mut HashTable;
}
pub type smart_string = php_zend_layout::SmartString;
unsafe extern "C" {
    safe fn zend_array_type_info(zv: *const zval) -> uint32_t;
}
pub type zend_bitset = *mut zend_ulong;
unsafe extern "C" {
    safe fn zend_check_protected(ce: *const zend_class_entry, scope: *const zend_class_entry) -> bool;
}
unsafe extern "C" {
    safe fn zend_get_property_info_for_slot_slow(
        obj: *mut zend_object,
        slot: *mut zval,
    ) -> *mut zend_property_info;
}
unsafe extern "C" {
    safe fn zend_incompatible_double_to_long_error(d: ::core::ffi::c_double);
}
unsafe extern "C" {
    safe fn zend_lazy_object_get_properties(object: *mut zend_object) -> *mut HashTable;
}
unsafe extern "C" {
    safe fn zend_lazy_object_get_property_info_for_slot(
        obj: *mut zend_object,
        slot: *mut zval,
    ) -> *mut zend_property_info;
}
unsafe extern "C" {
    safe fn zend_nan_coerced_to_type_warning(type_0: uint8_t);
}
unsafe extern "C" {
    safe fn zend_object_is_true(op: *const zval) -> bool;
}

// support decls copied from TU definitions (round 114)
pub type C2RustUnnamed = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU1;
pub const IS_ARRAY: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const IS_CONSTANT_AST: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const IS_INDIRECT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const IS_UNDEF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MAY_BE_ANY: ::core::ffi::c_int = MAY_BE_NULL
    | MAY_BE_FALSE
    | MAY_BE_TRUE
    | MAY_BE_LONG
    | MAY_BE_DOUBLE
    | MAY_BE_STRING
    | MAY_BE_ARRAY
    | MAY_BE_OBJECT
    | (1 << 9);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_ACC_PUBLIC: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
unsafe extern "C" {
    safe fn _emalloc_1024() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_112() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_128() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_1280() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_1536() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_16() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_160() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_1792() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_192() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_2048() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_224() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_24() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_256() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_2560() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_3072() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_32() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_320() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_384() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_40() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_448() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_48() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_512() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_56() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_64() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_640() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_768() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_8() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_80() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_896() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_96() -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
}
unsafe extern "C" {
    safe fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
}
pub type _zend_value = php_zend_layout::NominalZendValue;
pub type _zval_struct = php_zend_layout::NominalZval;
unsafe extern "C" {
    safe fn add_assoc_double_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        d: ::core::ffi::c_double,
    );
}
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" {
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub type uint8_t = __uint8_t;
pub type zend_execute_data = php_zend_layout::NominalExecuteData;
unsafe extern "C" {
    safe fn zend_hash_add_new(
        ht: *mut HashTable,
        key: *mut zend_string,
        pData: *mut zval,
    ) -> *mut zval;
}
unsafe extern "C" {
    safe fn zend_hash_get_current_data_ex(
        ht: *const HashTable,
        pos: *const HashPosition,
    ) -> *mut zval;
}
unsafe extern "C" {
    safe fn zend_hash_index_add_new(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
}
pub type zend_op = php_zend_layout::NominalOp;
pub type zend_property_info = php_zend_layout::NominalPropertyInfo;
unsafe extern "C" {
    safe fn zend_std_cast_object_tostring(
        object: *mut zend_object,
        writeobj: *mut zval,
        type_0: ::core::ffi::c_int,
    ) -> zend_result;
}
unsafe extern "C" {
    static zend_tolower_map: [::core::ffi::c_uchar; 256];
}
unsafe extern "C" {
    static zend_toupper_map: [::core::ffi::c_uchar; 256];
}
unsafe extern "C" {
    safe fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const ::core::ffi::c_char,
        prop_name: *mut *const ::core::ffi::c_char,
        prop_len: *mut size_t,
    ) -> zend_result;
}
pub const MAY_BE_NULL: ::core::ffi::c_int = 1 << 1;
pub const MAY_BE_FALSE: ::core::ffi::c_int = 1 << 2;
pub const MAY_BE_TRUE: ::core::ffi::c_int = 1 << 3;
pub const MAY_BE_LONG: ::core::ffi::c_int = 1 << 4;
pub const MAY_BE_DOUBLE: ::core::ffi::c_int = 1 << 5;
pub const MAY_BE_STRING: ::core::ffi::c_int = 1 << 6;
pub const MAY_BE_ARRAY: ::core::ffi::c_int = 1 << 7;
pub const MAY_BE_OBJECT: ::core::ffi::c_int = 1 << 8;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub type __uint8_t = u8;
unsafe extern "C" {
    static mut executor_globals: zend_executor_globals;
    safe fn zend_fcall_info_init(
        callable: *mut zval,
        check_flags: uint32_t,
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
        callable_name: *mut *mut zend_string,
        error: *mut *mut ::core::ffi::c_char,
    ) -> zend_result;
    fn zend_error_noreturn(type_0: ::core::ffi::c_int, format: *const ::core::ffi::c_char, ...)
        -> !;
}

// support decls copied from TU definitions (round 114)
pub const MAY_BE_ARRAY_KEY_LONG: ::core::ffi::c_int =
    MAY_BE_ARRAY_PACKED | MAY_BE_ARRAY_NUMERIC_HASH;
pub const MAY_BE_ARRAY_KEY_STRING: ::core::ffi::c_int = 1 << 23;
pub const MAY_BE_ARRAY_EMPTY: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int;
pub const MAY_BE_ARRAY_SHIFT: ::core::ffi::c_int = 10;
pub const MAY_BE_ARRAY_PACKED: ::core::ffi::c_int = 1 << 21;
pub const MAY_BE_ARRAY_NUMERIC_HASH: ::core::ffi::c_int = 1 << 22;

pub fn smart_string_alloc(
    mut str: *mut smart_string,
    mut len: size_t,
    mut persistent: bool,
) -> size_t {
    unsafe {
    if php_zend_type_core::ptr_is_absent((*str).c.is_null())
        || (len >= (*str).a.wrapping_sub((*str).len))
    {
        if persistent {
            _smart_string_alloc_persistent(str, len);
        } else {
            _smart_string_alloc(str, len);
        }
    }
    return (*str).len.wrapping_add(len);
    }
}

// support decls copied from TU definitions (round 114)
unsafe extern "C" {
    safe fn _smart_string_alloc_persistent(str: *mut smart_string, len: size_t);
    safe fn _smart_string_alloc(str: *mut smart_string, len: size_t);
}

pub fn zend_hash_find_deref(
    mut ht: *const HashTable,
    mut str: *mut zend_string,
) -> *mut zval {
    unsafe {
    let mut zv: *mut zval = zend_hash_find(ht, str);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
    }
}

pub fn ZVAL_FSTRINGL(
    mut z: *mut zval,
    mut s: *const ::core::ffi::c_char,
    mut l: size_t,
) -> bool {
    unsafe {
    let mut str: *mut zend_string = zend_string_finit(s, l, false_0 != 0, true_0 != 0)
        as *mut zend_string;
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        let mut __z: *mut zval = z;
        let mut __s: *mut zend_string = zend_empty_string as *mut zend_string;
        (*__z).value.str_0 = __s as *mut zend_string;
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        return false_0 != 0;
    }
    let mut __z_0: *mut zval = z;
    let mut __s_0: *mut zend_string = str;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    return true_0 != 0;
    }
}

pub fn smart_str_append_unsigned(
    mut dest: *mut smart_str,
    mut num: zend_ulong,
) {
    unsafe {
    smart_str_append_unsigned_ex(dest, num, false_0 != 0);
    }
}

pub fn zend_hash_index_find_deref(
    mut ht: *const HashTable,
    mut h: zend_ulong,
) -> *mut zval {
    unsafe {
    let mut zv: *mut zval = zend_hash_index_find(ht, h);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        if (zval_get_type(zv) as ::core::ffi::c_int == 10 as ::core::ffi::c_int)
        {
            zv = &raw mut (*(*zv).value.ref_0).val;
        }
    }
    return zv;
    }
}

pub fn php_base64_decode(
    mut str: *const ::core::ffi::c_uchar,
    mut len: size_t,
) -> *mut zend_string {
    unsafe {
    return php_base64_decode_ex(str, len, false);
    }
}

pub fn __bswap_64(mut __bsx: __uint64_t) -> __uint64_t {
    return ((__bsx as ::core::ffi::c_ulonglong
        & 0xff00000000000000 as ::core::ffi::c_ulonglong) >> 56 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong
            & 0xff000000000000 as ::core::ffi::c_ulonglong) >> 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong
            & 0xff0000000000 as ::core::ffi::c_ulonglong) >> 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00000000 as ::core::ffi::c_ulonglong)
            >> 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000 as ::core::ffi::c_ulonglong)
            << 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000 as ::core::ffi::c_ulonglong)
            << 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00 as ::core::ffi::c_ulonglong)
            << 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff as ::core::ffi::c_ulonglong)
            << 56 as ::core::ffi::c_int) as __uint64_t;
}

pub fn zend_get_typed_property_info_for_slot(
    mut obj: *mut zend_object,
    mut slot: *mut zval,
) -> *mut zend_property_info {
    unsafe {
    let mut prop_info: *mut zend_property_info = zend_get_property_info_for_slot(obj, slot);
    if php_zend_type_core::ptr_is_present(prop_info.is_null())
        && (*prop_info).type_0.type_mask & _ZEND_TYPE_MASK as uint32_t != 0 as uint32_t
    {
        return prop_info;
    }
    return ::core::ptr::null_mut::<zend_property_info>();
    }
}

pub fn smart_string_free_ex(
    mut str: *mut smart_string,
    mut persistent: bool,
) {
    unsafe {
    if php_zend_type_core::ptr_is_present((*str).c.is_null()) {
        if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
            free((*str).c as *mut ::core::ffi::c_void);
        } else {
            _efree((*str).c as *mut ::core::ffi::c_void);
        };
        (*str).c = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (*str).len = 0 as size_t;
    (*str).a = (*str).len;
    }
}

pub fn smart_string_0(mut str: *mut smart_string) {
    unsafe {
    if php_zend_type_core::ptr_is_present((*str).c.is_null()) {
        *(*str).c.offset((*str).len as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    }
}

pub fn zend_enum_fetch_case_value(mut zobj: *mut zend_object) -> *mut zval {
    unsafe {
    return (&raw mut (*zobj).properties_table as *mut zval).offset(1 as ::core::ffi::c_int as isize)
        as *mut zval;
    }
}

pub fn add_property_long(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut n: zend_long,
) {
    unsafe {
    add_property_long_ex(arg, key, strlen(key), n);
    }
}

pub fn add_property_string(
    mut arg: *mut zval,
    mut key: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
) {
    unsafe {
    add_property_string_ex(arg, key, strlen(key), str);
    }
}

pub fn smart_str_get_len(mut str: *mut smart_str) -> size_t {
    unsafe {
    return if php_zend_type_core::ptr_is_present((*str).s.is_null()) {
        (*(*str).s).len
    } else {
        0 as size_t
    };
    }
}

pub fn _array_finit_ex(
    mut arg: *mut zval,
    mut size: size_t,
    mut packed: bool,
) -> bool {
    unsafe {
    let mut ht: *mut zend_array = if false {
        if size as uint32_t <= HT_MIN_SIZE as uint32_t {
            _zend_fnew_array_0() as *mut zend_array
        } else {
            _zend_fnew_array(size as uint32_t) as *mut zend_array
        }
    } else {
        _zend_fnew_array(size as uint32_t) as *mut zend_array
    };
    if php_zend_type_core::ptr_is_absent(ht.is_null()) {
        (*arg).u1.type_info = IS_NULL as uint32_t;
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    if (zend_hash_real_finit(ht as *mut HashTable, packed, true)
        as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int)
    {
        _efree(ht as *mut ::core::ffi::c_void);
        (*arg).u1.type_info = IS_NULL as uint32_t;
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    let mut __arr: *mut zend_array = ht;
    let mut __z: *mut zval = arg;
    (*__z).value.arr = __arr as *mut zend_array;
    (*__z).u1.type_info = IS_ARRAY_EX as uint32_t;
    return php_zend_type_core::value_is_nonzero(true_0);
    }
}

pub fn zend_arena_create(mut size: size_t) -> *mut zend_arena {
    unsafe {
    let mut arena: *mut zend_arena = (if false {
        if size <= 8 as size_t {
            _emalloc_8()
        } else if size <= 16 as size_t {
            _emalloc_16()
        } else if size <= 24 as size_t {
            _emalloc_24()
        } else if size <= 32 as size_t {
            _emalloc_32()
        } else if size <= 40 as size_t {
            _emalloc_40()
        } else if size <= 48 as size_t {
            _emalloc_48()
        } else if size <= 56 as size_t {
            _emalloc_56()
        } else if size <= 64 as size_t {
            _emalloc_64()
        } else if size <= 80 as size_t {
            _emalloc_80()
        } else if size <= 96 as size_t {
            _emalloc_96()
        } else if size <= 112 as size_t {
            _emalloc_112()
        } else if size <= 128 as size_t {
            _emalloc_128()
        } else if size <= 160 as size_t {
            _emalloc_160()
        } else if size <= 192 as size_t {
            _emalloc_192()
        } else if size <= 224 as size_t {
            _emalloc_224()
        } else if size <= 256 as size_t {
            _emalloc_256()
        } else if size <= 320 as size_t {
            _emalloc_320()
        } else if size <= 384 as size_t {
            _emalloc_384()
        } else if size <= 448 as size_t {
            _emalloc_448()
        } else if size <= 512 as size_t {
            _emalloc_512()
        } else if size <= 640 as size_t {
            _emalloc_640()
        } else if size <= 768 as size_t {
            _emalloc_768()
        } else if size <= 896 as size_t {
            _emalloc_896()
        } else if size <= 1024 as size_t {
            _emalloc_1024()
        } else if size <= 1280 as size_t {
            _emalloc_1280()
        } else if size <= 1536 as size_t {
            _emalloc_1536()
        } else if size <= 1792 as size_t {
            _emalloc_1792()
        } else if size <= 2048 as size_t {
            _emalloc_2048()
        } else if size <= 2560 as size_t {
            _emalloc_2560()
        } else if size <= 3072 as size_t {
            _emalloc_3072()
        } else if size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size)
        } else {
            _emalloc_huge(size)
        }
    } else {
        _emalloc(size)
    }) as *mut zend_arena;
    (*arena).ptr = (arena as *mut ::core::ffi::c_char).offset(
        ((::core::mem::size_of::<zend_arena>() as usize)
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1 as usize)
            & ZEND_MM_ALIGNMENT_MASK) as isize,
    );
    (*arena).end = (arena as *mut ::core::ffi::c_char).offset(size as isize);
    (*arena).prev = ::core::ptr::null_mut::<zend_arena>();
    return arena;
    }
}

pub fn zend_atomic_load_acquire_uintptr(
    mut ptr: *const uintptr_t,
) -> uintptr_t {
    unsafe {
    return ::core::sync::atomic::AtomicUsize::from_ptr(ptr as *mut usize)
        .load(::core::sync::atomic::Ordering::Acquire);
    }
}

pub fn zend_accel_hash_load_data(
    mut entry: *const zend_accel_hash_entry,
) -> uintptr_t {
    unsafe {
    return zend_atomic_load_acquire_uintptr(&raw const (*entry).data);
    }
}

pub fn _zend_hash_append(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut zv: *mut zval,
) -> *mut zval {
    unsafe {
    return _zend_hash_append_ex(ht, key, zv, false);
    }
}

pub fn _zend_hash_append_ptr(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut ::core::ffi::c_void,
) -> *mut zval {
    unsafe {
    return _zend_hash_append_ptr_ex(ht, key, ptr, false);
    }
}

pub fn zend_ast_size(mut children: uint32_t) -> size_t {
    return (8 as size_t).wrapping_add(
        (::core::mem::size_of::<*mut zend_ast>() as size_t).wrapping_mul(children as size_t),
    );
}

pub fn zend_atomic_bool_store_ex(
    mut obj: *mut zend_atomic_bool,
    mut desired: bool,
) {
    unsafe {
    // Stable equivalent of core::intrinsics::atomic_store_seqcst
    // (nightly-only); AtomicBool::from_ptr is stable since 1.83.
    ::core::sync::atomic::AtomicBool::from_ptr(&raw mut (*obj).value)
        .store(desired, ::core::sync::atomic::Ordering::SeqCst);
    }
}

pub fn zend_parse_arg_iterable(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
) -> bool {
    unsafe {
    if zend_is_iterable(arg) {
        *dest = arg;
        return true;
    }
    if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
    {
        *dest = ::core::ptr::null_mut::<zval>();
        return true;
    }
    return false;
    }
}

pub fn zend_hash_get_current_data_ptr_ex(
    mut ht: *const HashTable,
    mut pos: *const HashPosition,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    zv = zend_hash_get_current_data_ex(ht, pos);
    if php_zend_type_core::ptr_is_present(zv.is_null()) { return (*zv).value.ptr } else { return NULL };
    }
}

pub fn smart_str_append_smart_str_ex(
    mut dest: *mut smart_str,
    mut src: *const smart_str,
    mut persistent: bool,
) {
    unsafe {
    if php_zend_type_core::ptr_is_present((*src).s.is_null()) && (*(*src).s).len != 0 {
        smart_str_append_ex(dest, (*src).s, persistent);
    }
    }
}

pub fn zend_bitset_union(
    mut set1: zend_bitset,
    mut set2: zend_bitset,
    mut len: uint32_t,
) {
    unsafe {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        *set1.offset(i as isize) |= *set2.offset(i as isize);
        i = i.wrapping_add(1);
    }
    }
}

pub fn zend_bitset_empty(mut set: zend_bitset, mut len: uint32_t) -> bool {
    unsafe {
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < len {
        if *set.offset(i as isize) != 0 {
            return false;
        }
        i = i.wrapping_add(1);
    }
    return true;
    }
}

pub fn zend_vm_calc_used_stack(
    mut num_args: uint32_t,
    mut func: *mut zend_function,
) -> uint32_t {
    unsafe {
    let mut used_stack: uint32_t = (ZEND_CALL_FRAME_SLOT as uint32_t)
        .wrapping_add(num_args)
        .wrapping_add((*func).common.T);
    if (php_zend_type_core::value_is_not_one((*func).type_0 as ::core::ffi::c_int)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        used_stack = used_stack.wrapping_add(((*func).op_array.last_var as uint32_t).wrapping_sub(
            (if (*func).op_array.num_args < num_args {
                (*func).op_array.num_args
            } else {
                num_args
            }),
        ));
    }
    return (used_stack as usize).wrapping_mul(::core::mem::size_of::<zval>() as usize) as uint32_t;
    }
}

pub fn zend_vm_init_call_frame(
    call: &mut zend_execute_data,
    mut call_info: uint32_t,
    func: &mut zend_function,
    mut num_args: uint32_t,
    object_or_called_scope: &mut ::core::ffi::c_void,
) {
    (*call).func = (func as *mut zend_function);
    (*call).This.value.ptr = (object_or_called_scope as *mut ::core::ffi::c_void);
    (*call).This.u1.type_info = call_info;
    (*call).This.u2.num_args = num_args;
}

pub fn zend_vm_stack_free_call_frame(mut call: *mut zend_execute_data) {
    unsafe {
    zend_vm_stack_free_call_frame_ex((*call).This.u1.type_info, call);
    }
}

pub fn zend_array_is_list(mut array: *const zend_array) -> bool {
    unsafe {
    let mut expected_idx: zend_ulong = 0 as zend_ulong;
    let mut num_idx: zend_ulong = 0;
    let mut str_idx: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if zend_hash_num_elements(&*(array as *const HashTable)) == 0 as uint32_t {
        return true;
    }
    if php_zend_type_core::flags_any_set((*array).u.flags, HASH_FLAG_PACKED as uint32_t) {
        if (*array).nNumUsed == (*array).nNumOfElements {
            return true;
        }
        let mut __ht: *const HashTable = array as *const HashTable;
        let mut _idx: zend_ulong = 0 as zend_ulong;
        let mut _z: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *mut zval = (*__ht)
            .c2rust_unnamed
            .arPacked
            .offset((*__ht).nNumUsed as isize);
        while _z != _end {
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z) as ::core::ffi::c_int)))
            {
                num_idx = _idx;
                let fresh0 = expected_idx;
                expected_idx = expected_idx.wrapping_add(1);
                if num_idx != fresh0 {
                    return false;
                }
            }
            _z = _z.offset(1);
            _idx = _idx.wrapping_add(1);
        }
    } else {
        let mut __ht_0: *const HashTable = array as *const HashTable;
        let mut _p: *mut Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end_0: *const Bucket = (*__ht_0)
            .c2rust_unnamed
            .arData
            .offset((*__ht_0).nNumUsed as isize);
        while _p != _end_0 as *mut Bucket {
            let mut _z_0: *mut zval = &raw mut (*_p).val;
            if false
                && zval_get_type(_z_0) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z_0 = (*_z_0).value.zv;
            }
            if !((php_zend_type_core::value_is_zero(zval_get_type(_z_0) as ::core::ffi::c_int)))
            {
                num_idx = (*_p).h;
                str_idx = (*_p).key as *mut zend_string;
                if php_zend_type_core::ptr_is_present(str_idx.is_null()) || {
                    let fresh1 = expected_idx;
                    expected_idx = expected_idx.wrapping_add(1);
                    num_idx != fresh1
                } {
                    return false;
                }
            }
            _p = _p.offset(1);
        }
    }
    return true;
    }
}

pub fn php_stream_zend_parse_arg_into_stream(
    mut arg: *mut zval,
    mut destination_stream_ptr: *mut *mut php_stream,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    unsafe {
    if (zval_get_type(arg) as ::core::ffi::c_int == 9 as ::core::ffi::c_int) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        let mut res: *mut zend_resource = (*arg).value.res;
        if ((*res).type_0 == php_file_le_stream() || (*res).type_0 == php_file_le_pstream())
        {
            *destination_stream_ptr = (*res).ptr as *mut php_stream;
            return php_zend_type_core::value_is_nonzero(true_0);
        } else {
            zend_argument_type_error(
                arg_num,
                b"must be an open stream resource\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return php_zend_type_core::value_is_nonzero(false_0);
        }
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
    {
        *destination_stream_ptr = ::core::ptr::null_mut::<php_stream>();
    } else {
        return php_zend_type_core::value_is_nonzero(false_0);
    }
    return php_zend_type_core::value_is_nonzero(true_0);
    }
}

pub fn get_ssa_var_info(
    mut ssa: *const zend_ssa,
    mut ssa_var_num: ::core::ffi::c_int,
) -> uint32_t {
    unsafe {
    if php_zend_type_core::ptr_is_present((*ssa).var_info.is_null()) && ssa_var_num >= 0 as ::core::ffi::c_int {
        return (*(*ssa).var_info.offset(ssa_var_num as isize)).type_0;
    } else {
        return (MAY_BE_UNDEF | MAY_BE_RC1) as uint32_t
            | MAY_BE_RCN as uint32_t
            | MAY_BE_REF as uint32_t
            | MAY_BE_INDIRECT as uint32_t
            | MAY_BE_ANY as uint32_t
            | MAY_BE_ARRAY_KEY_ANY as uint32_t
            | MAY_BE_ARRAY_OF_ANY as uint32_t
            | MAY_BE_ARRAY_OF_REF as uint32_t;
    };
    }
}
pub const IS_FALSE: ::core::ffi::c_int = 2;
pub const IS_TRUE: ::core::ffi::c_int = 3;
pub const IS_LONG: ::core::ffi::c_int = 4;
pub const IS_DOUBLE: ::core::ffi::c_int = 5;
pub const IS_OBJECT: ::core::ffi::c_int = 8;
pub const IS_RESOURCE: ::core::ffi::c_int = 9;
pub const IS_REFERENCE: ::core::ffi::c_int = 10;

// support decls copied from TU definitions (round 114)
pub const HASH_FLAG_PACKED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 2 as ::core::ffi::c_int;
pub const HT_MIN_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const IS_INTERNED_STRING_EX: ::core::ffi::c_int = IS_STRING;
pub const IS_STRING_EX: ::core::ffi::c_int = IS_STRING
    | IS_TYPE_REFCOUNTED << Z_TYPE_FLAGS_SHIFT;
pub const MAY_BE_ARRAY_OF_REF: ::core::ffi::c_int = 1 << 20;
pub const MAY_BE_INDIRECT: ::core::ffi::c_int = 1 << 25;
pub const MAY_BE_REF: ::core::ffi::c_int = 1 << 10;
pub const MAY_BE_UNDEF: ::core::ffi::c_int = 1 << 0;
pub const ZEND_CALL_FRAME_SLOT: ::core::ffi::c_int = (::core::mem::size_of::<
    zend_execute_data,
>() as ::core::ffi::c_ulong)
    .wrapping_add(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    .wrapping_sub(1 as ::core::ffi::c_ulong)
    .wrapping_div(::core::mem::size_of::<zval>() as ::core::ffi::c_ulong)
    as ::core::ffi::c_int;
pub const _ZEND_TYPE_MASK: ::core::ffi::c_uint = ((1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_int)
    .wrapping_sub(1 as ::core::ffi::c_uint);
pub type __uint64_t = u64;
unsafe extern "C" {
    safe fn _zend_fnew_array(size: uint32_t) -> *mut HashTable;
}
unsafe extern "C" {
    safe fn _zend_fnew_array_0() -> *mut HashTable;
}
unsafe extern "C" {
    safe fn add_property_long_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        l: zend_long,
    );
}
unsafe extern "C" {
    safe fn add_property_string_ex(
        arg: *mut zval,
        key: *const ::core::ffi::c_char,
        key_len: size_t,
        str: *const ::core::ffi::c_char,
    );
}
unsafe extern "C" {
    safe fn php_base64_decode_ex(
        _: *const ::core::ffi::c_uchar,
        _: size_t,
        _: bool,
    ) -> *mut zend_string;
}
unsafe extern "C" {
    safe fn php_file_le_pstream() -> ::core::ffi::c_int;
}
unsafe extern "C" {
    safe fn php_file_le_stream() -> ::core::ffi::c_int;
}
pub type php_stream = _php_stream;
pub type uintptr_t = usize;
pub type zend_accel_hash_entry = _zend_accel_hash_entry;
unsafe extern "C" {
    fn zend_argument_type_error(
        arg_num: uint32_t,
        format: *const ::core::ffi::c_char,
        ...
    );
}
pub type zend_atomic_bool = zend_atomic_bool_s;
unsafe extern "C" {
    safe fn zend_hash_real_finit(ht: *mut HashTable, packed: bool, fallible: bool) -> zend_result;
}
unsafe extern "C" {
    safe fn zend_is_iterable(iterable: *const zval) -> bool;
}
pub type zend_resource = _zend_resource;
pub type zend_ssa = _zend_ssa;
pub const IS_TYPE_REFCOUNTED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_int;
pub const Z_TYPE_FLAGS_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub type _php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
pub type _zend_accel_hash_entry = php_zend_layout::ZendAccelHashEntry<zend_string, uintptr_t>;
pub type _zend_resource = php_zend_layout::ZendResource;
pub type _zend_ssa = php_zend_layout::ZendSsa<zend_cfg, zend_ssa_block, zend_ssa_op, zend_ssa_var, zend_ssa_var_info>;

pub fn _zend_hash_append_ex(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut zv: *mut zval,
    mut key_guaranteed_interned: bool,
) -> *mut zval {
    unsafe {
    let fresh0 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh0;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    let mut _z1: *mut zval = &raw mut (*p).val;
    let mut _z2: *const zval = zv;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if !key_guaranteed_interned
        && php_zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
        zend_string_addref(key);
        zend_string_hash_val(key);
    }
    (*p).key = key as *mut zend_string;
    (*p).h = (*key).h;
    nIndex = (*p).h as uint32_t | (*ht).nTableMask;
    (*p).val.u2.next = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize) = idx;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
    return &raw mut (*p).val;
    }
}

pub fn _zend_hash_append_ptr_ex(
    mut ht: *mut HashTable,
    mut key: *mut zend_string,
    mut ptr: *mut ::core::ffi::c_void,
    mut key_guaranteed_interned: bool,
) -> *mut zval {
    unsafe {
    let fresh0 = (*ht).nNumUsed;
    (*ht).nNumUsed = (*ht).nNumUsed.wrapping_add(1);
    let mut idx: uint32_t = fresh0;
    let mut nIndex: uint32_t = 0;
    let mut p: *mut Bucket = (*ht).c2rust_unnamed.arData.offset(idx as isize);
    (*p).val.value.ptr = ptr;
    (*p).val.u1.type_info = IS_PTR as uint32_t;
    if !key_guaranteed_interned
        && php_zend_type_core::flags_are_clear(zval_gc_flags((*key).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        (*ht).u.flags &= !HASH_FLAG_STATIC_KEYS as uint32_t;
        zend_string_addref(key);
        zend_string_hash_val(key);
    }
    (*p).key = key as *mut zend_string;
    (*p).h = (*key).h;
    nIndex = (*p).h as uint32_t | (*ht).nTableMask;
    (*p).val.u2.next = *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize);
    *(*ht)
        .c2rust_unnamed
        .arHash
        .offset(nIndex as int32_t as isize) = idx;
    (*ht).nNumOfElements = (*ht).nNumOfElements.wrapping_add(1);
    return &raw mut (*p).val;
    }
}

pub fn zend_vm_stack_free_call_frame_ex(
    mut call_info: uint32_t,
    mut call: *mut zend_execute_data,
) {
    unsafe {
    if (call_info & ((1 as ::core::ffi::c_int) << 18 as ::core::ffi::c_int) as uint32_t != 0)
    {
        let mut p: zend_vm_stack = executor_globals.vm_stack;
        let mut prev: zend_vm_stack = (*p).prev;
        executor_globals.vm_stack_top = (*prev).top;
        executor_globals.vm_stack_end = (*prev).end;
        executor_globals.vm_stack = prev;
        _efree(p as *mut ::core::ffi::c_void);
    } else {
        executor_globals.vm_stack_top = call as *mut zval;
    };
    }
}

// support decls copied from TU definitions (round 114)
pub type zend_atomic_bool_s = php_zend_layout::ZendAtomicBool;
pub type ssize_t = isize;
pub type zend_cfg = _zend_cfg;
pub type zend_ssa_block = _zend_ssa_block;
pub type zend_ssa_op = _zend_ssa_op;
pub type zend_ssa_var = _zend_ssa_var;
pub type zend_ssa_var_info = _zend_ssa_var_info;
pub type _zend_cfg = php_zend_layout::ZendCfg<zend_basic_block>;
pub type _zend_ssa_block = php_zend_layout::ZendSsaBlock<zend_ssa_phi>;
pub type _zend_ssa_op = php_zend_layout::ZendSsaOp;
pub type _zend_ssa_var = php_zend_layout::ZendSsaVar<zend_ssa_phi>;
pub type _zend_ssa_var_info = php_zend_layout::ZendSsaVarInfo<zend_ssa_range, zend_class_entry>;

// support decls copied from TU definitions (round 114)
pub const HASH_FLAG_STATIC_KEYS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 4 as ::core::ffi::c_int;
pub type int32_t = __int32_t;
pub type zend_basic_block = _zend_basic_block;
pub type zend_ssa_phi = _zend_ssa_phi;
pub type zend_ssa_range = _zend_ssa_range;
pub type zend_vm_stack = *mut _zend_vm_stack;
pub type _zend_basic_block = php_zend_layout::ZendBasicBlock;
pub type _zend_ssa_phi = php_zend_layout::ZendSsaPhi<zend_ssa_pi_constraint>;
pub type _zend_ssa_range = php_zend_layout::ZendSsaRange;
pub type _zend_vm_stack = php_zend_layout::ZendVmStack<zval>;

// support decls copied from TU definitions (round 114)
pub type zend_ssa_pi_constraint = _zend_ssa_pi_constraint;
pub type _zend_ssa_pi_constraint = php_zend_layout::ZendSsaPiConstraint<zend_ssa_range_constraint, zend_ssa_type_constraint>;

// support decls copied from TU definitions (round 114)
pub type zend_ssa_range_constraint = _zend_ssa_range_constraint;
pub type zend_ssa_type_constraint = _zend_ssa_type_constraint;
pub type _zend_ssa_range_constraint = php_zend_layout::ZendSsaRangeConstraint<zend_ssa_range, zend_ssa_negative_lat>;
pub type _zend_ssa_type_constraint = php_zend_layout::ZendSsaTypeConstraint<zend_class_entry>;

// support decls copied from TU definitions (round 114)
pub type zend_ssa_negative_lat = _zend_ssa_negative_lat;
pub type _zend_ssa_negative_lat = ::core::ffi::c_uint;

pub fn bc_copy_num(mut num: bc_num) -> bc_num {
    unsafe {
    (*num).n_refs = (*num).n_refs.wrapping_add(1);
    return num;
    }
}

pub fn php_event_base_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_base_t {
    unsafe {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut php_event_base_t
    } else {
        ::core::ptr::null_mut::<php_event_base_t>()
    };
    }
}

pub fn pdo_attr_lval(
    mut options: *mut zval,
    mut option_name: ::core::ffi::c_uint,
    mut defval: zend_long,
) -> zend_long {
    unsafe {
    let mut v: *mut zval = ::core::ptr::null_mut::<zval>();
    if php_zend_type_core::ptr_is_present(options.is_null())
        && {
            v = zend_hash_index_find((*options).value.arr, option_name as zend_ulong)
                as *mut zval;
            php_zend_type_core::ptr_is_present(v.is_null())
        }
    {
        return zval_get_long(v);
    }
    return defval;
    }
}

pub fn php_event_free_callback(mut cb: *mut php_event_callback_t) {
    unsafe {
    if !(zval_get_type(&raw const (*cb).func_name) as ::core::ffi::c_int == IS_UNDEF) {
        zval_ptr_dtor(&raw mut (*cb).func_name);
    }
    }
}

pub fn php_event_copy_callback(
    mut cb: *mut php_event_callback_t,
    mut zcb: *mut zval,
) {
    unsafe {
    let mut _z1: *mut zval = &raw mut (*cb).func_name;
    let mut _z2: *const zval = zcb;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&mut (*_gc).gc);
    }
    (*cb).fci_cache = empty_fcall_info_cache;
    }
}

pub fn php_imagickpixel_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickpixel_object {
    unsafe {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut php_imagickpixel_object;
    }
}

pub fn redis_strncmp(
    mut s1: *const ::core::ffi::c_char,
    mut s2: *const ::core::ffi::c_char,
    mut n: size_t,
) -> ::core::ffi::c_int {
    unsafe {
    return strncmp(s1, s2, n);
    }
}

pub fn redis_cmd_free(mut cmd: *mut RedisCmd) {
    unsafe {
    redis_cmd_free_ex(cmd, 0 as ::core::ffi::c_int);
    }
}

pub fn php_event_buffer_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_buffer_t {
    unsafe {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut php_event_buffer_t
    } else {
        ::core::ptr::null_mut::<php_event_buffer_t>()
    };
    }
}

pub fn php_event_replace_callback(
    mut cb: *mut php_event_callback_t,
    mut zcb: *mut zval,
) {
    unsafe {
    php_event_free_callback(cb);
    php_event_copy_callback(cb, zcb);
    }
}

pub fn php_event_release_base(mut base_obj: *mut zend_object) {
    unsafe {
    let mut b: *mut php_event_base_t = php_event_base_fetch_object(base_obj);
    (*b).bound_events = (*b).bound_events.wrapping_sub(1);
    if (*b).bound_events == 0 && !(*b).deferred.is_null()
        && php_zend_type_core::flags_any_set(zval_gc_flags((*base_obj).gc.u.type_info), IS_OBJ_FREE_CALLED as uint32_t)
    {
        event_base_free((*b).deferred);
        (*b).deferred = ::core::ptr::null_mut::<event_base>();
    }
    zend_object_release(base_obj);
    }
}

pub fn php_event_ssl_context_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_ssl_context_t {
    unsafe {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut php_event_ssl_context_t
    } else {
        ::core::ptr::null_mut::<php_event_ssl_context_t>()
    };
    }
}

pub fn socket_from_obj(mut obj: *mut zend_object) -> *mut php_socket {
    unsafe {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut php_socket;
    }
}

pub fn php_mysqli_fetch_object(mut obj: *mut zend_object) -> *mut mysqli_object {
    unsafe {
    return (obj as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
        as *mut mysqli_object;
    }
}

pub fn php_random_engine_from_obj(
    mut object: *mut zend_object,
) -> *mut php_random_engine {
    unsafe {
    return (object as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
        as *mut php_random_engine;
    }
}

pub fn phpredis_zval_object(mut zv: *mut zval) -> *mut zend_object {
    unsafe {
    return (*zv).value.obj as *mut zend_object;
    }
}

pub fn xdebug_vector_element_get(
    mut v: *mut xdebug_vector,
    mut index: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
    if php_zend_type_core::ptr_is_absent(v.is_null()) || index >= (*v).count {
        return NULL;
    }
    return ((*v).data as *mut ::core::ffi::c_char)
        .offset(index.wrapping_mul((*v).element_size) as isize)
        as *mut ::core::ffi::c_void;
    }
}

pub fn php_event_dns_base_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_dns_base_t {
    unsafe {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(24 as ::core::ffi::c_ulong as isize))
            as *mut php_event_dns_base_t
    } else {
        ::core::ptr::null_mut::<php_event_dns_base_t>()
    };
    }
}

pub fn php_event_http_req_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_http_req_t {
    unsafe {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(112 as ::core::ffi::c_ulong as isize))
            as *mut php_event_http_req_t
    } else {
        ::core::ptr::null_mut::<php_event_http_req_t>()
    };
    }
}

pub fn php_imagick_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagick_object {
    unsafe {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(24 as ::core::ffi::c_ulong as isize)) as *mut php_imagick_object;
    }
}

pub fn mb_convert_buf_add3(
    mut out: *mut ::core::ffi::c_uchar,
    mut c1: ::core::ffi::c_char,
    mut c2: ::core::ffi::c_char,
    mut c3: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    unsafe {
    let fresh3 = out;
    out = out.offset(1);
    *fresh3 = c1 as ::core::ffi::c_uchar;
    let fresh4 = out;
    out = out.offset(1);
    *fresh4 = c2 as ::core::ffi::c_uchar;
    let fresh5 = out;
    out = out.offset(1);
    *fresh5 = c3 as ::core::ffi::c_uchar;
    return out;
    }
}

pub fn mysqlnd_set_string(
    mut buf: *mut MYSQLND_STRING,
    mut string: *const ::core::ffi::c_char,
    mut len: size_t,
) {
    unsafe {
    if php_zend_type_core::ptr_is_present((*buf).s.is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")((*buf).s as *mut ::core::ffi::c_void);
        (*buf).s = ::core::ptr::null_mut::<::core::ffi::c_char>();
        (*buf).l = 0 as size_t;
    }
    if php_zend_type_core::ptr_is_present(string.is_null()) {
        (*buf).s = mysqlnd_allocator
            .m_pestrndup
            .expect("non-null function pointer")(
            string, len, false
        );
        (*buf).l = len;
    }
    }
}

pub fn php_pdo_dbh_fetch_inner(mut obj: *mut zend_object) -> *mut pdo_dbh_t {
    unsafe {
    return (*((obj as *mut ::core::ffi::c_char).offset(-(8 as ::core::ffi::c_ulong as isize))
        as *mut pdo_dbh_object_t))
        .inner;
    }
}

pub fn phar_validate_alias(
    mut alias: *const ::core::ffi::c_char,
    mut alias_len: size_t,
) -> bool {
    unsafe {
    return !(!memchr(alias as *const ::core::ffi::c_void, '/' as i32, alias_len)
        .is_null()
        || !memchr(alias as *const ::core::ffi::c_void, '\\' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, ':' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, ';' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, '\n' as i32, alias_len).is_null()
        || !memchr(alias as *const ::core::ffi::c_void, '\r' as i32, alias_len)
            .is_null());
    }
}

pub fn phar_set_inode(mut entry: *mut phar_entry_info) {
    unsafe {
    let mut tmp: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut tmp_len: size_t = 0;
    let mut len1: size_t = 0;
    let mut len2: size_t = 0;
    tmp_len = if (4096 as size_t)
        < (*(*entry).filename).len.wrapping_add((*(*entry).phar).fname_len as size_t)
    {
        4096 as size_t
    } else {
        (*(*entry).filename).len.wrapping_add((*(*entry).phar).fname_len as size_t)
    };
    len1 = if ((*(*entry).phar).fname_len as size_t) < tmp_len {
        (*(*entry).phar).fname_len as size_t
    } else {
        tmp_len
    };
    if !(*(*entry).phar).fname.is_null() {
        memcpy(
            &raw mut tmp as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            (*(*entry).phar).fname as *const ::core::ffi::c_void,
            len1,
        );
    }
    len2 = if tmp_len.wrapping_sub(len1) < (*(*entry).filename).len {
        tmp_len.wrapping_sub(len1)
    } else {
        (*(*entry).filename).len
    };
    memcpy(
        (&raw mut tmp as *mut ::core::ffi::c_char).offset(len1 as isize)
            as *mut ::core::ffi::c_void,
        &raw mut (*(*entry).filename).val as *mut ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        len2,
    );
    (*entry).inode = zend_hash_func(&raw mut tmp as *mut ::core::ffi::c_char, tmp_len)
        as ::core::ffi::c_ushort;
    }
}

pub fn redis_cmd_ctx_free(mut ctx: RedisCmdCtx) {
    unsafe {
    if ctx.dtor.is_some() {
        ctx.dtor.expect("non-null function pointer")(ctx.c2rust_unnamed.ptr);
    }
    }
}

pub fn redis_class_deny_serialization(mut ce: *mut zend_class_entry) {}

pub fn bc_partial_convert_to_vector(
    mut n: *const ::core::ffi::c_char,
    mut len: size_t,
) -> BC_VECTOR {
    unsafe {
    if len == BC_VECTOR_SIZE as size_t {
        return bc_parse_chunk_chars(
            n.offset(-(BC_VECTOR_SIZE as isize)).offset(1 as ::core::ffi::c_int as isize),
        );
    }
    let mut num: BC_VECTOR = 0 as BC_VECTOR;
    let mut digit_base_value: BC_VECTOR = 1 as BC_VECTOR;
    let mut i: size_t = 0 as size_t;
    while i < len {
        num = num.wrapping_add((*n as BC_VECTOR).wrapping_mul(digit_base_value));
        digit_base_value = digit_base_value.wrapping_mul(BASE as BC_VECTOR);
        n = n.offset(-1);
        i = i.wrapping_add(1);
    }
    return num;
    }
}

pub fn bc_convert_to_vector(
    mut n_vector: *mut BC_VECTOR,
    mut nend: *const ::core::ffi::c_char,
    mut nlen: size_t,
) {
    unsafe {
    let mut i: size_t = 0 as size_t;
    while php_zend_type_core::value_is_positive(nlen) {
        let mut len: size_t = if 8 as size_t > nlen { nlen } else { 8 as size_t };
        *n_vector.offset(i as isize) = bc_partial_convert_to_vector(nend, len);
        nend = nend.offset(-(len as isize));
        nlen = nlen.wrapping_sub(len);
        i = i.wrapping_add(1);
    }
    }
}

pub fn bc_convert_vector_to_char(
    mut vector: *const BC_VECTOR,
    mut nptr: *mut ::core::ffi::c_char,
    mut nend: *mut ::core::ffi::c_char,
    mut arr_size: size_t,
) {
    unsafe {
    let mut i: size_t = 0 as size_t;
    while i < arr_size.wrapping_sub(1 as size_t) {
        bc_write_bcd_representation(
            (*vector.offset(i as isize)).wrapping_div(10000 as BC_VECTOR) as uint32_t,
            nend.offset(-(7 as ::core::ffi::c_int as isize)),
        );
        bc_write_bcd_representation(
            (*vector.offset(i as isize)).wrapping_rem(10000 as BC_VECTOR) as uint32_t,
            nend.offset(-(3 as ::core::ffi::c_int as isize)),
        );
        nend = nend.offset(-(8 as ::core::ffi::c_int as isize));
        i = i.wrapping_add(1);
    }
    let mut last: BC_VECTOR = *vector.offset(i as isize);
    while nend >= nptr {
        let fresh0 = nend;
        nend = nend.offset(-1);
        *fresh0 = last.wrapping_rem(BASE as BC_VECTOR) as ::core::ffi::c_char;
        last = last.wrapping_div(BASE as BC_VECTOR);
    }
    }
}

pub fn zend_string_safe_frealloc(
    mut s: *mut zend_string,
    mut n: size_t,
    mut m: size_t,
    mut l: size_t,
    mut persistent: bool,
    mut fallible: bool,
) -> *mut zend_string {
    unsafe {
    let mut ret: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        if zend_gc_refcount(&(*s).gc) == 1 as uint32_t {
            ret = (if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
                _safe_realloc(
                    s as *mut ::core::ffi::c_void,
                    n,
                    m,
                    (24 as size_t)
                        .wrapping_add(l)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else if php_zend_type_core::value_is_nonzero(fallible as ::core::ffi::c_int) {
                _safe_ferealloc(
                    s as *mut ::core::ffi::c_void,
                    n,
                    m,
                    (24 as size_t)
                        .wrapping_add(l)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            } else {
                _safe_erealloc(
                    s as *mut ::core::ffi::c_void,
                    n,
                    m,
                    (24 as size_t)
                        .wrapping_add(l)
                        .wrapping_add(1 as size_t)
                        .wrapping_add(8 as ::core::ffi::c_int as size_t)
                        .wrapping_sub(1 as size_t)
                        & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
                )
            }) as *mut zend_string;
            if (if false {
                fallible as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) != 0 && php_zend_type_core::ptr_is_absent(ret.is_null())
            {
                return ::core::ptr::null_mut::<zend_string>();
            }
            (*ret).len = n.wrapping_mul(m).wrapping_add(l);
            zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    ret = zend_string_safe_falloc(n, m, l, persistent, fallible);
    if (if false { fallible as ::core::ffi::c_int } else { 1 as ::core::ffi::c_int })
        != 0 && php_zend_type_core::ptr_is_absent(ret.is_null())
    {
        return ::core::ptr::null_mut::<zend_string>();
    }
    memcpy(
        &raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        &raw mut (*s).val as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        (if n.wrapping_mul(m).wrapping_add(l) < (*s).len {
            n.wrapping_mul(m).wrapping_add(l)
        } else {
            (*s).len
        })
            .wrapping_add(1 as size_t),
    );
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*s).gc.u.type_info), IS_STR_INTERNED as uint32_t) {
        zend_gc_delref(&mut (*s).gc);
    }
    return ret;
    }
}

pub fn zend_parse_arg_number(
    mut arg: *mut zval,
    mut dest: *mut *mut zval,
    mut check_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    unsafe {
    if (zval_get_type(arg) as ::core::ffi::c_int == 4 as ::core::ffi::c_int
        || zval_get_type(arg) as ::core::ffi::c_int == 5 as ::core::ffi::c_int)
    {
        *dest = arg;
    } else if php_zend_type_core::value_is_nonzero(check_null as ::core::ffi::c_int)
        && (php_zend_type_core::value_is_one(zval_get_type(arg) as ::core::ffi::c_int))
    {
        *dest = ::core::ptr::null_mut::<zval>();
    } else {
        return zend_parse_arg_number_slow(arg, dest, arg_num);
    }
    return true;
    }
}








// support decls copied from TU definitions (round 114)
pub const BASE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub type BC_VECTOR = uint64_t;
pub const BC_VECTOR_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
pub const IS_OBJ_FREE_CALLED: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 9 as ::core::ffi::c_int;
pub type MYSQLND_STRING = st_mysqlnd_string;
pub type RedisCmd = php_zend_layout::Rediscmd<RedisSock, smart_string, RedisCmdCtx>;
pub type RedisCmdCtx = php_zend_layout::Rediscmdctx<C2RustUnnamed_15, RedisCmdCtxDtor>;
pub type Scanner = _Scanner;
pub const TIMELIB_ERR_NUMBER_OUT_OF_RANGE: ::core::ffi::c_int = 0x226
    as ::core::ffi::c_int;
pub const TIMELIB_ERR_UNEXPECTED_DATA: ::core::ffi::c_int = 0x207 as ::core::ffi::c_int;
pub const TIMELIB_UNSET: ::core::ffi::c_int = -(9999999 as ::core::ffi::c_int);
pub const Z_TYPE_FLAGS_MASK: ::core::ffi::c_int = 0xff00 as ::core::ffi::c_int;


pub type bc_num = *mut bc_struct;
unsafe extern "C" {
    safe fn bc_parse_chunk_chars(str: *const ::core::ffi::c_char) -> BC_VECTOR;
}
unsafe extern "C" {
    safe fn bc_write_bcd_representation(value: uint32_t, str: *mut ::core::ffi::c_char);
}
pub type event_base = php_zend_layout::EventBase;
unsafe extern "C" {
    fn event_base_free(_: *mut event_base);
}
pub type mysqli_object = _mysqli_object;
pub type pdo_dbh_object_t = _pdo_dbh_object_t;
pub type pdo_dbh_t = _pdo_dbh_t;
pub type phar_entry_info = _phar_entry_info;
pub type php_event_base_t = _php_event_base_t;
pub type php_event_buffer_t = _php_event_buffer_t;
pub type php_event_callback_t = _php_event_callback_t;
pub type php_event_dns_base_t = _php_event_dns_base_t;
pub type php_event_http_req_t = php_zend_layout::PhpEventHttpReq<zval, HashTable, evhttp_request, php_event_callback_t, zend_object>;
pub type php_event_ssl_context_t = _php_event_ssl_context_t;
pub type php_imagick_object = _php_imagick_object;
pub type php_imagickpixel_object = _php_imagickpixel_object;
pub type php_random_engine = _php_random_engine;
pub type php_socket = php_zend_layout::PhpSocket<zval, PHP_SOCKET, zend_object>;
unsafe extern "C" {
    safe fn redis_cmd_free_ex(cmd: *mut RedisCmd, free_ctx: ::core::ffi::c_int);
}
unsafe extern "C" {
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
}
pub type timelib_long = int64_t;
pub type timelib_lookup_table = _timelib_lookup_table;
pub type timelib_relunit = _timelib_relunit;
pub type timelib_sll = ::core::ffi::c_longlong;

pub type timelib_ull = ::core::ffi::c_ulonglong;
pub type xdebug_vector = _xdebug_vector;
unsafe extern "C" {
}
unsafe extern "C" {
    safe fn zend_parse_arg_number_slow(arg: *mut zval, dest: *mut *mut zval, arg_num: uint32_t) -> bool;
}
unsafe extern "C" {
    safe fn zval_ptr_dtor(zval_ptr: *mut zval);
}
pub type uint64_t = __uint64_t;
pub type st_mysqlnd_string = php_zend_layout::StMysqlndString;
pub type C2RustUnnamed_15 = php_zend_layout::C2rustunnamed15V8<RedisCtxMode>;
pub type RedisCmdCtxDtor = php_zend_layout::RedisCmdCtxDtor;
pub type _Scanner = php_zend_layout::Scanner<uchar, timelib_error_container, timelib_time, timelib_tzdb>;
pub type bc_struct = php_zend_layout::BcStruct<sign>;
pub type _mysqli_object = php_zend_layout::MysqliObject<HashTable, zend_object>;
pub type _pdo_dbh_object_t = php_zend_layout::PdoDbhObject<pdo_dbh_t, zend_object>;
pub type _phar_entry_info = php_zend_layout::PharEntryInfo<zend_string, phar_metadata_tracker, phar_fp_type, php_stream, phar_archive_data>;
pub type _php_event_base_t = php_zend_layout::PhpEventBase<HashTable, event_base, zend_object>;
pub type _php_event_buffer_t = php_zend_layout::PhpEventBuffer<HashTable, evbuffer, zend_object>;
pub type _php_event_callback_t = php_zend_layout::PhpEventCallback<zval, zend_fcall_info_cache>;
pub type _php_event_dns_base_t = php_zend_layout::PhpEventDnsBase<HashTable, evdns_base, zend_object>;
pub type evhttp_request = php_zend_layout::EvhttpRequest;
pub type _php_event_ssl_context_t = php_zend_layout::PhpEventSslContext<HashTable, SSL_CTX, zend_object>;
pub type _php_imagick_object = php_zend_layout::PhpImagickObject<MagickWand, zend_object>;
pub type _php_imagickpixel_object = php_zend_layout::PhpImagickpixelObject<PixelWand, zend_object>;
pub type _php_random_engine = php_zend_layout::PhpRandomEngine<php_random_algo_with_state, zend_object>;
pub type PHP_SOCKET = ::core::ffi::c_int;
pub type int64_t = __int64_t;
pub type _timelib_lookup_table = php_zend_layout::TimelibLookupTable;
pub type _timelib_relunit = php_zend_layout::TimelibRelunit;
pub type _xdebug_vector = php_zend_layout::XdebugVector;
pub type C2RustUnnamed_24 = php_zend_layout::C2rustunnamed24V2<__pid_t, __uid_t>;
pub type C2RustUnnamed_23 = php_zend_layout::C2rustunnamed23V2<__sigval_t>;
pub type C2RustUnnamed_22 = php_zend_layout::C2rustunnamed22V4<__pid_t, __uid_t, __sigval_t>;
pub type C2RustUnnamed_21 = php_zend_layout::C2rustunnamed21V4<__pid_t, __uid_t, __clock_t>;
pub type C2RustUnnamed_18 = php_zend_layout::C2rustunnamed18V3<C2RustUnnamed_19>;
pub type C2RustUnnamed_17 = php_zend_layout::C2rustunnamed17V5;
pub type C2RustUnnamed_16 = php_zend_layout::C2rustunnamed16V9;
pub type uchar = ::core::ffi::c_uchar;
pub type timelib_error_container = _timelib_error_container;
pub type timelib_time = _timelib_time;
pub type timelib_tzdb = _timelib_tzdb;
pub type sign = ::core::ffi::c_uint;
pub type phar_metadata_tracker = _phar_metadata_tracker;
pub type phar_fp_type = ::core::ffi::c_uint;
pub type phar_archive_data = _phar_archive_data;
pub type evbuffer = php_zend_layout::Evbuffer;
pub type evdns_base = php_zend_layout::EvdnsBase;
pub type SSL_CTX = ssl_ctx_st;
pub type MagickWand = _MagickWand;
pub type PixelWand = _PixelWand;
pub type php_random_algo_with_state = _php_random_algo_with_state;
pub type __int64_t = i64;
pub type __pid_t = ::core::ffi::c_int;
pub type __uid_t = ::core::ffi::c_uint;
pub type __sigval_t = sigval;
pub type __clock_t = ::core::ffi::c_long;
pub type C2RustUnnamed_19 = php_zend_layout::C2rustunnamed19V3<C2RustUnnamed_20, __uint32_t>;
pub type _timelib_error_container = php_zend_layout::TimelibErrorContainer<timelib_error_message>;
pub type _timelib_time = php_zend_layout::TimelibTime<timelib_sll, timelib_tzinfo, timelib_rel_time>;
pub type _timelib_tzdb = php_zend_layout::TimelibTzdb<timelib_tzdb_index_entry>;
pub type _phar_metadata_tracker = php_zend_layout::PharMetadataTracker<zend_string, zval>;
pub type _phar_archive_data = php_zend_layout::PharArchiveData<HashTable, php_stream, phar_metadata_tracker>;
pub type ssl_ctx_st = php_zend_layout::SslCtxSt;
pub type _MagickWand = php_zend_layout::Magickwand;
pub type _PixelWand = php_zend_layout::Pixelwand;
pub type _php_random_algo_with_state = php_zend_layout::PhpRandomAlgoWithState<php_random_algo>;
pub type sigval = php_zend_layout::Sigval;
pub type C2RustUnnamed_20 = php_zend_layout::C2rustunnamed20V4;
pub type timelib_error_message = _timelib_error_message;
pub type timelib_tzinfo = _timelib_tzinfo;
pub type timelib_rel_time = _timelib_rel_time;
pub type timelib_tzdb_index_entry = _timelib_tzdb_index_entry;
pub type php_random_algo = _php_random_algo;
pub type _timelib_error_message = php_zend_layout::TimelibErrorMessage;
pub type _timelib_tzinfo = php_zend_layout::TimelibTzinfo<C2RustUnnamed_18, C2RustUnnamed_17, ttinfo, tlinfo, tlocinfo, timelib_posix_str>;
pub type _timelib_rel_time = php_zend_layout::TimelibRelTime<C2RustUnnamed_19, timelib_sll>;
pub type _timelib_tzdb_index_entry = php_zend_layout::TimelibTzdbIndexEntry;
pub type _php_random_algo = php_zend_layout::PhpRandomAlgo<HashTable, php_random_result>;
pub type ttinfo = _ttinfo;
pub type tlinfo = _tlinfo;
pub type tlocinfo = _tlocinfo;
pub type timelib_posix_str = _timelib_posix_str;
pub type php_random_result = _php_random_result;
pub type _ttinfo = php_zend_layout::Ttinfo;
pub type _tlinfo = php_zend_layout::Tlinfo;
pub type _tlocinfo = php_zend_layout::Tlocinfo;
pub type _timelib_posix_str = php_zend_layout::TimelibPosixStr<timelib_sll, timelib_posix_trans_info>;
pub type _php_random_result = php_zend_layout::PhpRandomResult;
pub type timelib_posix_trans_info = _timelib_posix_trans_info;
pub type _timelib_posix_trans_info = php_zend_layout::TimelibPosixTransInfo<C2RustUnnamed_15>;

pub type RedisSock = php_zend_layout::NominalRedisSock<zend_string, HashTable, php_stream, zend_execute_data, zval, RedisCmdCtx>;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_dbh_t {
    pub methods: *const pdo_dbh_methods,
    pub driver_data: *mut ::core::ffi::c_void,
    pub username: *mut ::core::ffi::c_char,
    pub password: *mut ::core::ffi::c_char,
                            pub is_persistent_auto_commit_is_closed_alloc_own_columns_in_txn_stringify: [u8; 1],
    pub skip_param_evt: uint8_t,
    pub error_mode: uint8_t,
    pub oracle_nulls: uint8_t,
    pub native_case: uint8_t,
    pub desired_case: uint8_t,
    pub max_escaped_char_length: uint8_t,
    pub data_source: *const ::core::ffi::c_char,
    pub data_source_len: size_t,
    pub error_code: pdo_error_type,
    pub default_fetch_type: uint16_t,
    pub persistent_id: *const ::core::ffi::c_char,
    pub persistent_id_len: size_t,
    pub refcount: uint32_t,
    pub cls_methods: [*mut HashTable; 2],
    pub driver: *mut pdo_driver_t,
    pub def_stmt_ce: *mut zend_class_entry,
    pub def_stmt_ctor_args: zval,
    pub query_stmt: *mut pdo_stmt_t,
    pub query_stmt_obj: *mut zend_object,
}
unsafe extern "C" {
    static mut mysqlnd_allocator: st_mysqlnd_allocator_methods;
}

// support decls copied from TU definitions (round 114)
pub type RedisBackoff = php_zend_layout::Redisbackoff;
pub type RedisHello = php_zend_layout::Redishello<zend_string>;
pub type RedisSockType = ::core::ffi::c_uint;
pub type fold_item = php_zend_layout::FoldItem<FailableResultCallback, RedisCmdCtx>;
pub type pdo_dbh_methods = php_zend_layout::PdoDbhMethods<pdo_dbh_close_func, pdo_dbh_prepare_func, pdo_dbh_do_func, pdo_dbh_quote_func, pdo_dbh_txn_func, pdo_dbh_set_attr_func, pdo_dbh_last_id_func, pdo_dbh_fetch_error_func, pdo_dbh_get_attr_func, pdo_dbh_check_liveness_func, pdo_dbh_get_driver_methods_func, pdo_dbh_request_shutdown, pdo_dbh_get_gc_func, pdo_dbh_sql_scanner>;
pub type pdo_driver_t = php_zend_layout::PdoDriver<zval, pdo_dbh_t>;
pub type pdo_error_type = [::core::ffi::c_char; 6];
pub type pdo_stmt_t = _pdo_stmt_t;
pub type redis_serializer = ::core::ffi::c_uint;
pub type redis_sock_status = ::core::ffi::c_int;
pub type st_mysqlnd_allocator_methods = php_zend_layout::StMysqlndAllocatorMethods;
pub type uint16_t = __uint16_t;
pub type zend_bool = bool;
pub type FailableResultCallback = php_zend_layout::FailableResultCallback<zend_execute_data, zval, RedisSock, RedisCmdCtx>;
pub type pdo_dbh_close_func = php_zend_layout::PdoDbhCloseFunc<pdo_dbh_t>;
pub type pdo_dbh_prepare_func = php_zend_layout::PdoDbhPrepareFunc<pdo_dbh_t, zend_string, pdo_stmt_t, zval>;
pub type pdo_dbh_do_func = php_zend_layout::PdoDbhDoFunc<pdo_dbh_t, zend_string>;
pub type pdo_dbh_quote_func = php_zend_layout::PdoDbhQuoteFunc<pdo_dbh_t, zend_string, pdo_param_type>;
pub type pdo_dbh_txn_func = php_zend_layout::PdoDbhTxnFunc<pdo_dbh_t>;
pub type pdo_dbh_set_attr_func = php_zend_layout::PdoDbhSetAttrFunc<pdo_dbh_t, zval>;
pub type pdo_dbh_last_id_func = php_zend_layout::PdoDbhLastIdFunc<pdo_dbh_t, zend_string>;
pub type pdo_dbh_fetch_error_func = php_zend_layout::PdoDbhFetchErrorFunc<pdo_dbh_t, pdo_stmt_t, zval>;
pub type pdo_dbh_get_attr_func = php_zend_layout::PdoDbhGetAttrFunc<pdo_dbh_t, zval>;
pub type pdo_dbh_check_liveness_func = php_zend_layout::PdoDbhCheckLivenessFunc<pdo_dbh_t>;
pub type pdo_dbh_get_driver_methods_func = php_zend_layout::PdoDbhGetDriverMethodsFunc<pdo_dbh_t, zend_function_entry>;
pub type pdo_dbh_request_shutdown = php_zend_layout::PdoDbhRequestShutdown<pdo_dbh_t>;
pub type pdo_dbh_get_gc_func = php_zend_layout::PdoDbhGetGcFunc<pdo_dbh_t, zend_get_gc_buffer>;
pub type pdo_dbh_sql_scanner = php_zend_layout::PdoDbhSqlScanner<pdo_scanner_t>;
pub type pdo_param_type = ::core::ffi::c_uint;
pub type zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type pdo_scanner_t = _pdo_scanner_t;
pub type NominalFunctionEntry = php_zend_layout::NominalFunctionEntry;
pub type _pdo_scanner_t = php_zend_layout::PdoScanner;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_stmt_t {
    pub methods: *const pdo_stmt_methods,
    pub driver_data: *mut ::core::ffi::c_void,
    pub error_code: pdo_error_type,
                            pub executed_in_fetch_supports_placeholders_in_param_event_execute_incomplete_reserved: [u8; 2],
    pub bound_params: *mut HashTable,
    pub bound_param_map: *mut HashTable,
    pub bound_columns: *mut HashTable,
    pub columns: *mut pdo_column_data,
    pub column_count: int32_t,
    pub default_fetch_type: pdo_fetch_type,
    pub fetch: C2RustUnnamed_15,
    pub lazy_object_ref: *mut zend_object,
    pub dbh: *mut pdo_dbh_t,
    pub database_object_handle: *mut zend_object,
    pub row_count: zend_long,
    pub query_string: *mut zend_string,
    pub active_query_string: *mut zend_string,
    pub named_rewrite_template: *const ::core::ffi::c_char,
    pub std: zend_object,
}

// support decls copied from TU definitions (round 114)
pub type pdo_column_data = php_zend_layout::PdoColumnData<zend_string>;
pub type pdo_fetch_type = ::core::ffi::c_uint;
pub type pdo_stmt_methods = php_zend_layout::PdoStmtMethods<pdo_stmt_dtor_func, pdo_stmt_execute_func, pdo_stmt_fetch_func, pdo_stmt_describe_col_func, pdo_stmt_get_col_data_func, pdo_stmt_param_hook_func, pdo_stmt_set_attr_func, pdo_stmt_get_attr_func, pdo_stmt_get_column_meta_func, pdo_stmt_next_rowset_func, pdo_stmt_cursor_closer_func>;
pub type pdo_stmt_dtor_func = php_zend_layout::PdoStmtDtorFunc<pdo_stmt_t>;
pub type pdo_stmt_execute_func = php_zend_layout::PdoStmtExecuteFunc<pdo_stmt_t>;
pub type pdo_stmt_fetch_func = php_zend_layout::PdoStmtFetchFunc<pdo_stmt_t, pdo_fetch_orientation>;
pub type pdo_stmt_describe_col_func = php_zend_layout::PdoStmtDescribeColFunc<pdo_stmt_t>;
pub type pdo_stmt_get_col_data_func = php_zend_layout::PdoStmtGetColDataFunc<pdo_stmt_t, zval, pdo_param_type>;
pub type pdo_stmt_param_hook_func = php_zend_layout::PdoStmtParamHookFunc<pdo_stmt_t, pdo_bound_param_data, pdo_param_event>;
pub type pdo_stmt_set_attr_func = php_zend_layout::PdoStmtSetAttrFunc<pdo_stmt_t, zval>;
pub type pdo_stmt_get_attr_func = php_zend_layout::PdoStmtGetAttrFunc<pdo_stmt_t, zval>;
pub type pdo_stmt_get_column_meta_func = php_zend_layout::PdoStmtGetColumnMetaFunc<pdo_stmt_t, zval>;
pub type pdo_stmt_next_rowset_func = php_zend_layout::PdoStmtNextRowsetFunc<pdo_stmt_t>;
pub type pdo_stmt_cursor_closer_func = php_zend_layout::PdoStmtCursorCloserFunc<pdo_stmt_t>;
pub type pdo_fetch_orientation = ::core::ffi::c_uint;
pub type pdo_bound_param_data = php_zend_layout::PdoBoundParamData<zend_string, zval, pdo_stmt_t, pdo_param_type>;
pub type pdo_param_event = ::core::ffi::c_uint;


// support decls copied from TU definitions (round 114)
pub type RedisCtxMode = ::core::ffi::c_uint;
pub const TIMELIB_MAX_ERRORS: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;



// support decls copied from TU definitions (round 114)


pub fn php_event_event_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_event_t {
    unsafe {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(104 as ::core::ffi::c_ulong as isize))
            as *mut php_event_event_t
    } else {
        ::core::ptr::null_mut::<php_event_event_t>()
    };
    }
}

pub fn php_event_config_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_config_t {
    unsafe {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(16 as ::core::ffi::c_ulong as isize))
            as *mut php_event_config_t
    } else {
        ::core::ptr::null_mut::<php_event_config_t>()
    };
    }
}

pub fn php_event_copy_zval(mut zdst: *mut zval, mut zsrc: *mut zval) {
    unsafe {
    if !zsrc.is_null() {
        let mut _z1: *mut zval = zdst;
        let mut _z2: *const zval = zsrc;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
            zend_gc_addref(&mut (*_gc).gc);
        }
    } else {
        (*zdst).u1.type_info = IS_UNDEF as uint32_t;
    };
    }
}

pub fn php_event_replace_zval(mut zdst: *mut zval, mut zsrc: *mut zval) {
    unsafe {
    if !zsrc.is_null() {
        if !(zval_get_type(zdst) as ::core::ffi::c_int == IS_UNDEF) {
            zval_ptr_dtor(zdst as *mut zval);
        }
        php_event_copy_zval(zdst, zsrc);
    }
    }
}

pub fn php_event_bevent_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_bevent_t {
    unsafe {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(272 as ::core::ffi::c_ulong as isize))
            as *mut php_event_bevent_t
    } else {
        ::core::ptr::null_mut::<php_event_bevent_t>()
    };
    }
}

pub fn php_event_base_zval_copy(mut dst: *mut zval, mut zbase: *mut zval) {
    unsafe {
    let mut _z1: *mut zval = dst;
    let mut _z2: *const zval = zbase;
    let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
    let mut _t: uint32_t = (*_z2).u1.type_info;
    (*_z1).value.counted = _gc;
    (*_z1).u1.type_info = _t;
    if php_zend_type_core::flags_any_set(_t, Z_TYPE_FLAGS_MASK as uint32_t) {
        zend_gc_addref(&mut (*_gc).gc);
    }
    if zval_get_type(dst) as ::core::ffi::c_int == IS_OBJECT {
        let ref mut fresh0 = (*php_event_base_fetch_object(
            (*dst).value.obj as *mut zend_object,
        ))
            .bound_events;
        *fresh0 = (*fresh0).wrapping_add(1);
    }
    }
}

pub fn php_event_bind_base_obj(
    mut slot: *mut *mut zend_object,
    mut zbase: *mut zval,
) {
    unsafe {
    let mut old: *mut zend_object = *slot;
    *slot = (*zbase).value.obj as *mut zend_object;
    zend_gc_addref(&mut (**slot).gc);
    let ref mut fresh0 = (*php_event_base_fetch_object(*slot)).bound_events;
    *fresh0 = (*fresh0).wrapping_add(1);
    if !old.is_null() {
        php_event_release_base(old);
    }
    }
}

pub fn php_event_unbind_base_obj(mut slot: *mut *mut zend_object) {
    unsafe {
    if !(*slot).is_null() {
        let mut base_obj: *mut zend_object = *slot;
        *slot = ::core::ptr::null_mut::<zend_object>();
        php_event_release_base(base_obj);
    }
    }
}

pub fn php_event_http_conn_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_event_http_conn_t {
    unsafe {
    return if !obj.is_null() {
        (obj as *mut ::core::ffi::c_char).offset(-(144 as ::core::ffi::c_ulong as isize))
            as *mut php_event_http_conn_t
    } else {
        ::core::ptr::null_mut::<php_event_http_conn_t>()
    };
    }
}

pub fn zend_hash_index_add_ptr(
    mut ht: *mut HashTable,
    mut h: zend_ulong,
    mut pData: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = pData;
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_index_add(ht, h, &raw mut tmp);
    return if php_zend_type_core::ptr_is_present(zv.is_null()) { (*zv).value.ptr } else { NULL };
    }
}

pub fn zend_strnlen(mut s: *const ::core::ffi::c_char, mut maxlen: size_t) -> size_t {
    unsafe {
    return strnlen(s, maxlen);
    }
}

pub fn zend_parse_arg_obj_or_str(
    mut arg: *mut zval,
    mut destination_object: *mut *mut zend_object,
    mut base_ce: *mut zend_class_entry,
    mut destination_string: *mut *mut zend_string,
    mut allow_null: bool,
    mut arg_num: uint32_t,
) -> bool {
    unsafe {
    if (zval_get_type(arg) as ::core::ffi::c_int == 8 as ::core::ffi::c_int)
    {
        if php_zend_type_core::ptr_is_absent(base_ce.is_null())
            || instanceof_function((*(*arg).value.obj).ce, base_ce) as ::core::ffi::c_int
                as ::core::ffi::c_long != 0
        {
            *destination_object = (*arg).value.obj as *mut zend_object;
            *destination_string = ::core::ptr::null_mut::<zend_string>();
            return true;
        }
    }
    *destination_object = ::core::ptr::null_mut::<zend_object>();
    return zend_parse_arg_str(arg, destination_string, allow_null, arg_num);
    }
}

pub fn zend_hrtime() -> zend_hrtime_t {
    unsafe {
    let mut ts: timespec = timespec {
        tv_sec: 0 as __time_t,
        tv_nsec: 0 as __syscall_slong_t,
    };
    if (0 as ::core::ffi::c_int == clock_gettime(1 as clockid_t, &raw mut ts)) as ::core::ffi::c_int
        as ::core::ffi::c_long
        != 0
    {
        return (ts.tv_sec as zend_hrtime_t)
            .wrapping_mul(1000000000 as ::core::ffi::c_ulong as zend_hrtime_t)
            .wrapping_add(ts.tv_nsec as zend_hrtime_t);
    }
    return 0 as zend_hrtime_t;
    }
}

pub fn zend_class_constants_table(mut ce: *mut zend_class_entry) -> *mut HashTable {
    unsafe {
    if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_HAS_AST_CONSTANTS as uint32_t)
        && php_zend_type_core::ptr_is_present((*ce).mutable_data__ptr.is_null())
    {
        let mut mutable_data: *mut zend_class_mutable_data =
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*ce).mutable_data__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void) as *mut zend_class_mutable_data;
        if php_zend_type_core::ptr_is_present(mutable_data.is_null()) && php_zend_type_core::ptr_is_present((*mutable_data).constants_table.is_null()) {
            return (*mutable_data).constants_table;
        } else {
            return zend_separate_class_constants_table(ce);
        }
    } else {
        return &raw mut (*ce).constants_table;
    };
    }
}

pub fn php_imagickdraw_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickdraw_object {
    unsafe {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut php_imagickdraw_object;
    }
}

pub fn php_imagickkernel_fetch_object(
    mut obj: *mut zend_object,
) -> *mut php_imagickkernel_object {
    unsafe {
    return (obj as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut php_imagickkernel_object;
    }
}

pub fn zend_arena_destroy(mut arena: *mut zend_arena) {
    unsafe {
    loop {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        if php_zend_type_core::ptr_is_absent(arena.is_null()) {
            break;
        }
    };
    }
}

pub fn zend_symtable_str_find(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut zval {
    unsafe {
    let mut idx: zend_ulong = 0;
    if _zend_handle_numeric_str(str, len, &raw mut idx) {
        return zend_hash_index_find(ht, idx)
    } else {
        return zend_hash_str_find(ht, str, len)
    };
    }
}

pub fn mb_convert_buf_add4(
    mut out: *mut ::core::ffi::c_uchar,
    mut c1: ::core::ffi::c_char,
    mut c2: ::core::ffi::c_char,
    mut c3: ::core::ffi::c_char,
    mut c4: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_uchar {
    unsafe {
    let fresh6 = out;
    out = out.offset(1);
    *fresh6 = c1 as ::core::ffi::c_uchar;
    let fresh7 = out;
    out = out.offset(1);
    *fresh7 = c2 as ::core::ffi::c_uchar;
    let fresh8 = out;
    out = out.offset(1);
    *fresh8 = c3 as ::core::ffi::c_uchar;
    let fresh9 = out;
    out = out.offset(1);
    *fresh9 = c4 as ::core::ffi::c_uchar;
    return out;
    }
}

pub fn mb_convert_buf_init(
    mut buf: *mut mb_convert_buf,
    mut initsize: size_t,
    mut repl_char: uint32_t,
    mut err_mode: ::core::ffi::c_uint,
) {
    unsafe {
    (*buf).errors = 0 as uint32_t;
    (*buf).state = (*buf).errors;
    (*buf).str_0 = (if false {
        if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 8 as size_t
        {
            _emalloc_8()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 16 as size_t
        {
            _emalloc_16()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 24 as size_t
        {
            _emalloc_24()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 32 as size_t
        {
            _emalloc_32()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 40 as size_t
        {
            _emalloc_40()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 48 as size_t
        {
            _emalloc_48()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 56 as size_t
        {
            _emalloc_56()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 64 as size_t
        {
            _emalloc_64()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 80 as size_t
        {
            _emalloc_80()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 96 as size_t
        {
            _emalloc_96()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 112 as size_t
        {
            _emalloc_112()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 128 as size_t
        {
            _emalloc_128()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 160 as size_t
        {
            _emalloc_160()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 192 as size_t
        {
            _emalloc_192()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 224 as size_t
        {
            _emalloc_224()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 256 as size_t
        {
            _emalloc_256()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 320 as size_t
        {
            _emalloc_320()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 384 as size_t
        {
            _emalloc_384()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 448 as size_t
        {
            _emalloc_448()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 512 as size_t
        {
            _emalloc_512()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 640 as size_t
        {
            _emalloc_640()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 768 as size_t
        {
            _emalloc_768()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 896 as size_t
        {
            _emalloc_896()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 1024 as size_t
        {
            _emalloc_1024()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 1280 as size_t
        {
            _emalloc_1280()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 1536 as size_t
        {
            _emalloc_1536()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 1792 as size_t
        {
            _emalloc_1792()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 2048 as size_t
        {
            _emalloc_2048()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 2560 as size_t
        {
            _emalloc_2560()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= 3072 as size_t
        {
            _emalloc_3072()
        } else if (24 as size_t)
            .wrapping_add(initsize)
            .wrapping_add(1 as size_t)
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(
                (24 as size_t)
                    .wrapping_add(initsize)
                    .wrapping_add(1 as size_t),
            )
        } else {
            _emalloc_huge(
                (24 as size_t)
                    .wrapping_add(initsize)
                    .wrapping_add(1 as size_t),
            )
        }
    } else {
        _emalloc(
            (24 as size_t)
                .wrapping_add(initsize)
                .wrapping_add(1 as size_t),
        )
    }) as *mut zend_string;
    (*buf).out =
        &raw mut (*(*buf).str_0).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar;
    (*buf).limit = (*buf).out.offset(initsize as isize);
    (*buf).replacement_char = repl_char;
    (*buf).error_mode = err_mode;
    }
}

pub fn mb_convert_buf_result_raw(mut buf: *mut mb_convert_buf) -> *mut zend_string {
    unsafe {
    let mut ret: *mut zend_string = (*buf).str_0;
    zend_gc_set_refcount(&mut (*ret).gc, 1 as uint32_t);
    (*ret).gc.u.type_info = GC_STRING as uint32_t;
    (*ret).h = 0 as zend_ulong;
    (*ret).len = (*buf)
        .out
        .offset_from(&raw mut (*ret).val as *mut ::core::ffi::c_char as *mut ::core::ffi::c_uchar)
        as ::core::ffi::c_long as size_t;
    *(*buf).out = '\0' as i32 as ::core::ffi::c_uchar;
    return ret;
    }
}

pub fn mb_convert_buf_result(
    mut buf: *mut mb_convert_buf,
    mut enc: *const mbfl_encoding,
) -> *mut zend_string {
    unsafe {
    let mut ret: *mut zend_string = mb_convert_buf_result_raw(buf);
    if enc == &raw const mbfl_encoding_utf8
        && (*buf).error_mode != MBFL_OUTPUTFILTER_ILLEGAL_MODE_BADUTF8 as ::core::ffi::c_uint
    {
        (*ret).gc.u.type_info = php_zend_type_core::TypeInfo::new((*ret).gc.u.type_info).with_bits_set(1 << 9).bits();
    }
    return ret;
    }
}

pub fn zend_hash_str_add_mem(
    mut ht: *mut HashTable,
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
    mut pData: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut tmp: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut zv: *mut zval = ::core::ptr::null_mut::<zval>();
    tmp.value.ptr = ::core::ptr::null_mut::<::core::ffi::c_void>();
    tmp.u1.type_info = IS_PTR as uint32_t;
    zv = zend_hash_str_add(ht, str, len, &raw mut tmp);
    if php_zend_type_core::ptr_is_present(zv.is_null()) {
        (*zv).value.ptr = if zval_gc_flags((*ht).gc.u.type_info)
            & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
            != 0
        {
            __zend_malloc(size)
        } else if false {
            if size <= 8 as size_t {
                _emalloc_8()
            } else if size <= 16 as size_t {
                _emalloc_16()
            } else if size <= 24 as size_t {
                _emalloc_24()
            } else if size <= 32 as size_t {
                _emalloc_32()
            } else if size <= 40 as size_t {
                _emalloc_40()
            } else if size <= 48 as size_t {
                _emalloc_48()
            } else if size <= 56 as size_t {
                _emalloc_56()
            } else if size <= 64 as size_t {
                _emalloc_64()
            } else if size <= 80 as size_t {
                _emalloc_80()
            } else if size <= 96 as size_t {
                _emalloc_96()
            } else if size <= 112 as size_t {
                _emalloc_112()
            } else if size <= 128 as size_t {
                _emalloc_128()
            } else if size <= 160 as size_t {
                _emalloc_160()
            } else if size <= 192 as size_t {
                _emalloc_192()
            } else if size <= 224 as size_t {
                _emalloc_224()
            } else if size <= 256 as size_t {
                _emalloc_256()
            } else if size <= 320 as size_t {
                _emalloc_320()
            } else if size <= 384 as size_t {
                _emalloc_384()
            } else if size <= 448 as size_t {
                _emalloc_448()
            } else if size <= 512 as size_t {
                _emalloc_512()
            } else if size <= 640 as size_t {
                _emalloc_640()
            } else if size <= 768 as size_t {
                _emalloc_768()
            } else if size <= 896 as size_t {
                _emalloc_896()
            } else if size <= 1024 as size_t {
                _emalloc_1024()
            } else if size <= 1280 as size_t {
                _emalloc_1280()
            } else if size <= 1536 as size_t {
                _emalloc_1536()
            } else if size <= 1792 as size_t {
                _emalloc_1792()
            } else if size <= 2048 as size_t {
                _emalloc_2048()
            } else if size <= 2560 as size_t {
                _emalloc_2560()
            } else if size <= 3072 as size_t {
                _emalloc_3072()
            } else if size <= ZEND_MM_MAX_LARGE_SIZE {
                _emalloc_large(size)
            } else {
                _emalloc_huge(size)
            }
        } else {
            _emalloc(size)
        };
        memcpy((*zv).value.ptr, pData, size);
        return (*zv).value.ptr;
    }
    return NULL;
    }
}

pub fn zend_inline_hash_func(
    mut str: *const ::core::ffi::c_char,
    mut len: size_t,
) -> zend_ulong {
    unsafe {
    let mut hash: zend_ulong = 5381 as zend_ulong;
    while len >= 8 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(4 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(5 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(6 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(7 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(8 as size_t);
        str = str.offset(8 as ::core::ffi::c_int as isize);
    }
    if len >= 4 as size_t {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(
                ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                ((*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(
                (*str.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                    * 33 as ::core::ffi::c_long) as zend_ulong,
            )
            .wrapping_add(*str.offset(3 as ::core::ffi::c_int as isize) as zend_ulong);
        len = len.wrapping_sub(4 as size_t);
        str = str.offset(4 as ::core::ffi::c_int as isize);
    }
    if len >= 2 as size_t {
        if len > 2 as size_t {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    ((*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        * 33 as ::core::ffi::c_int) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(
                    (*str.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(*str.offset(2 as ::core::ffi::c_int as isize) as zend_ulong);
        } else {
            hash = hash
                .wrapping_mul(33 as zend_ulong)
                .wrapping_mul(33 as zend_ulong)
                .wrapping_add(
                    (*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_long
                        * 33 as ::core::ffi::c_long) as zend_ulong,
                )
                .wrapping_add(*str.offset(1 as ::core::ffi::c_int as isize) as zend_ulong);
        }
    } else if php_zend_type_core::value_is_nonzero(len) {
        hash = hash
            .wrapping_mul(33 as zend_ulong)
            .wrapping_add(*str as zend_ulong);
    }
    return hash | 0x8000000000000000 as zend_ulong;
    }
}

pub fn zend_ast_is_decl(mut ast: *const zend_ast) -> bool {
    unsafe {
    return php_zend_type_core::value_is_nonzero(zend_ast_is_special(&*(ast)) as ::core::ffi::c_int)
        && (*ast).kind as ::core::ffi::c_int >= ZEND_AST_FUNC_DECL as ::core::ffi::c_int;
    }
}

pub fn pdo_declare_deprecated_class_constant_long(
    mut ce: *mut zend_class_entry,
    mut name: *const ::core::ffi::c_char,
    mut value: zend_long,
    mut since: *mut zend_string,
    mut message: *const ::core::ffi::c_char,
) {
    unsafe {
    let mut zvalue: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut __z: *mut zval = &raw mut zvalue;
    (*__z).value.lval = value;
    (*__z).u1.type_info = IS_LONG as uint32_t;
    let mut name_str: *mut zend_string = zend_string_init_interned
        .expect("non-null function pointer")(name, strlen(name), true_0 != 0)
        as *mut zend_string;
    let mut constant: *mut zend_class_constant = zend_declare_class_constant_ex(
        ce,
        name_str,
        &raw mut zvalue,
        ZEND_ACC_PUBLIC | ZEND_ACC_DEPRECATED,
        ::core::ptr::null_mut::<zend_string>(),
    );
    let mut attr: *mut zend_attribute = zend_add_class_constant_attribute(
        ce,
        constant,
        *zend_known_strings
            .offset(ZEND_STR_DEPRECATED_CAPITALIZED as ::core::ffi::c_int as isize)
            as *mut zend_string,
        (1 as ::core::ffi::c_int
            + (message != NULL as *const ::core::ffi::c_char) as ::core::ffi::c_int)
            as uint32_t,
    );
    let ref mut fresh0 = (*(&raw mut (*attr).args as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .name;
    *fresh0 = *zend_known_strings.offset(ZEND_STR_SINCE as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let mut __z_0: *mut zval = &raw mut (*(&raw mut (*attr).args
        as *mut zend_attribute_arg)
        .offset(0 as ::core::ffi::c_int as isize))
        .value;
    let mut __s: *mut zend_string = since;
    (*__z_0).value.str_0 = __s as *mut zend_string;
    (*__z_0).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s).gc.u.type_info), IS_STR_INTERNED as uint32_t)
    {
        IS_INTERNED_STRING_EX
    } else {
        IS_STRING_EX
    }) as uint32_t;
    if php_zend_type_core::ptr_is_present(message.is_null()) {
        let mut message_str: *mut zend_string = zend_string_init_interned
            .expect("non-null function pointer")(message, strlen(message), true_0 != 0)
            as *mut zend_string;
        let ref mut fresh1 = (*(&raw mut (*attr).args as *mut zend_attribute_arg)
            .offset(1 as ::core::ffi::c_int as isize))
            .name;
        *fresh1 = *zend_known_strings
            .offset(ZEND_STR_MESSAGE as ::core::ffi::c_int as isize) as *mut zend_string;
        let mut __z_1: *mut zval = &raw mut (*(&raw mut (*attr).args
            as *mut zend_attribute_arg)
            .offset(1 as ::core::ffi::c_int as isize))
            .value;
        let mut __s_0: *mut zend_string = message_str;
        (*__z_1).value.str_0 = __s_0 as *mut zend_string;
        (*__z_1).u1.type_info = (if php_zend_type_core::flags_any_set(zval_gc_flags((*__s_0).gc.u.type_info), IS_STR_INTERNED as uint32_t)
        {
            IS_INTERNED_STRING_EX
        } else {
            IS_STRING_EX
        }) as uint32_t;
    }
    }
}

pub fn zend_hash_release(mut array: *mut zend_array) {
    unsafe {
    if php_zend_type_core::flags_are_clear(zval_gc_flags((*array).gc.u.type_info), IS_ARRAY_IMMUTABLE as uint32_t) {
        if zend_gc_delref(&mut (*array).gc) == 0 as uint32_t {
            zend_hash_destroy(array as *mut HashTable);
            if zval_gc_flags((*array).gc.u.type_info)
                & ((1 as ::core::ffi::c_int) << 7 as ::core::ffi::c_int) as uint32_t
                != 0
            {
                free(array as *mut ::core::ffi::c_void);
            } else {
                _efree(array as *mut ::core::ffi::c_void);
            };
        }
    }
    }
}

pub fn phar_path_is_magic_phar_ex(
    mut path: *const ::core::ffi::c_char,
    mut path_len: size_t,
) -> bool {
    unsafe {
    if php_zend_type_core::value_is_positive(path_len)
        && *path.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32
    {
        path = path.offset(1);
        path_len = path_len.wrapping_sub(1);
    }
    if path_len
        < (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize)
        || memcmp(
            path as *const ::core::ffi::c_void,
            b".phar\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
                .wrapping_sub(1 as size_t),
        ) != 0 as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    if path_len
        == (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize)
    {
        return true_0 != 0;
    }
    return *path
        .offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as isize,
        ) as ::core::ffi::c_int == '/' as i32
        || *path
            .offset(
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as isize,
            ) as ::core::ffi::c_int == '\\' as i32;
    }
}

pub fn phar_get_pharfp(
    mut phar: *const phar_archive_data,
) -> *mut php_stream {
    unsafe {
    if (*phar).is_persistent() == 0 {
        return (*phar).fp;
    }
    return (*phar_globals.cached_fp.offset((*phar).phar_pos as isize)).fp;
    }
}

pub fn phar_entry_can_remove(entry: &mut phar_entry_info) -> bool {
    return (*entry).fp_refcount == 0 as ::core::ffi::c_int
        && (*entry).fileinfo_lock_count == 0 as ::core::ffi::c_uint;
}

pub fn zend_class_default_properties_table(
    mut ce: *mut zend_class_entry,
) -> *mut zval {
    unsafe {
    if php_zend_type_core::flags_any_set((*ce).ce_flags, ZEND_ACC_HAS_AST_PROPERTIES as uint32_t)
        && php_zend_type_core::ptr_is_present((*ce).mutable_data__ptr.is_null())
    {
        let mut mutable_data: *mut zend_class_mutable_data =
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*ce).mutable_data__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void) as *mut zend_class_mutable_data;
        return (*mutable_data).default_properties_table as *mut zval;
    } else {
        return (*ce).default_properties_table as *mut zval;
    };
    }
}

pub fn zend_object_store_ctor_failed(mut obj: *mut zend_object) {
    unsafe {
    (*obj).gc.u.type_info = php_zend_type_core::TypeInfo::new((*obj).gc.u.type_info).with_gc_flags_set(1 << 8).bits();
    }
}

pub fn smart_str_append_smart_str(
    mut dest: *mut smart_str,
    mut src: *const smart_str,
) {
    unsafe {
    smart_str_append_smart_str_ex(dest, src, false_0 != 0);
    }
}

pub fn zend_add_class_attribute(
    mut ce: *mut zend_class_entry,
    mut name: *mut zend_string,
    mut argc: uint32_t,
) -> *mut zend_attribute {
    unsafe {
    let mut flags: uint32_t = (if (*ce).type_0 as ::core::ffi::c_int != ZEND_USER_CLASS {
        ZEND_ATTRIBUTE_PERSISTENT
    } else {
        0 as ::core::ffi::c_int
    }) as uint32_t;
    return zend_add_attribute(
        &raw mut (*ce).attributes,
        name,
        argc,
        flags,
        0 as uint32_t,
        0 as uint32_t,
    );
    }
}

pub fn xdebug_vector_element_is_valid(
    mut v: *mut xdebug_vector,
    mut element: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    unsafe {
    if (element as *mut ::core::ffi::c_char) < (*v).data as *mut ::core::ffi::c_char {
        return 0 as ::core::ffi::c_int;
    }
    if element as *mut ::core::ffi::c_char
        > ((*v).data as *mut ::core::ffi::c_char)
            .offset(
                (*v).count.wrapping_sub(1 as size_t).wrapping_mul((*v).element_size)
                    as isize,
            )
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
    }
}

pub fn zend_vm_stack_new_page(
    mut size: size_t,
    mut prev: zend_vm_stack,
) -> zend_vm_stack {
    unsafe {
    let mut page: zend_vm_stack = (if false {
        if size <= 8 as size_t {
            _emalloc_8()
        } else if size <= 16 as size_t {
            _emalloc_16()
        } else if size <= 24 as size_t {
            _emalloc_24()
        } else if size <= 32 as size_t {
            _emalloc_32()
        } else if size <= 40 as size_t {
            _emalloc_40()
        } else if size <= 48 as size_t {
            _emalloc_48()
        } else if size <= 56 as size_t {
            _emalloc_56()
        } else if size <= 64 as size_t {
            _emalloc_64()
        } else if size <= 80 as size_t {
            _emalloc_80()
        } else if size <= 96 as size_t {
            _emalloc_96()
        } else if size <= 112 as size_t {
            _emalloc_112()
        } else if size <= 128 as size_t {
            _emalloc_128()
        } else if size <= 160 as size_t {
            _emalloc_160()
        } else if size <= 192 as size_t {
            _emalloc_192()
        } else if size <= 224 as size_t {
            _emalloc_224()
        } else if size <= 256 as size_t {
            _emalloc_256()
        } else if size <= 320 as size_t {
            _emalloc_320()
        } else if size <= 384 as size_t {
            _emalloc_384()
        } else if size <= 448 as size_t {
            _emalloc_448()
        } else if size <= 512 as size_t {
            _emalloc_512()
        } else if size <= 640 as size_t {
            _emalloc_640()
        } else if size <= 768 as size_t {
            _emalloc_768()
        } else if size <= 896 as size_t {
            _emalloc_896()
        } else if size <= 1024 as size_t {
            _emalloc_1024()
        } else if size <= 1280 as size_t {
            _emalloc_1280()
        } else if size <= 1536 as size_t {
            _emalloc_1536()
        } else if size <= 1792 as size_t {
            _emalloc_1792()
        } else if size <= 2048 as size_t {
            _emalloc_2048()
        } else if size <= 2560 as size_t {
            _emalloc_2560()
        } else if size <= 3072 as size_t {
            _emalloc_3072()
        } else if size <= ZEND_MM_MAX_LARGE_SIZE {
            _emalloc_large(size)
        } else {
            _emalloc_huge(size)
        }
    } else {
        _emalloc(size)
    }) as zend_vm_stack;
    (*page).top = (page as *mut zval).offset(ZEND_VM_STACK_HEADER_SLOTS as isize);
    (*page).end = (page as *mut ::core::ffi::c_char).offset(size as isize) as *mut zval;
    (*page).prev = prev;
    return page;
    }
}

pub fn zend_bitset_excl(mut set: zend_bitset, mut n: uint32_t) {
    unsafe {
    let ref mut fresh7 = *set.offset((n >> 6 as ::core::ffi::c_int) as isize);
    *fresh7 = (*fresh7 as ::core::ffi::c_ulong
        & !((1 as ::core::ffi::c_ulong) << (n as zend_ulong & 0x3f as zend_ulong)))
        as zend_ulong;
    }
}

pub fn _zend_ssa_remove_def(var: &mut zend_ssa_var) {
    (*var).definition = -(1 as ::core::ffi::c_int);
}

pub fn zend_check_arg_send_type(
    mut zf: *const zend_function,
    mut arg_num: uint32_t,
    mut mask: uint32_t,
) -> bool {
    unsafe {
    arg_num = arg_num.wrapping_sub(1);
    if (arg_num >= (*zf).common.num_args) {
        if ((*zf).common.fn_flags
            & ((1 as ::core::ffi::c_int) << 14 as ::core::ffi::c_int) as uint32_t
            == 0 as uint32_t)
        {
            return false;
        }
        arg_num = (*zf).common.num_args;
    }
    return ((*(*zf).common.arg_info.offset(arg_num as isize))
        .type_0
        .type_mask
        >> 25 as ::core::ffi::c_int
        & 3 as uint32_t
        & mask
        != 0 as uint32_t);
    }
}

pub fn zend_vm_stack_push_call_frame(
    mut call_info: uint32_t,
    mut func: *mut zend_function,
    mut num_args: uint32_t,
    mut object_or_called_scope: *mut ::core::ffi::c_void,
) -> *mut zend_execute_data {
    unsafe {
    let mut used_stack: uint32_t = zend_vm_calc_used_stack(num_args, func);
    return zend_vm_stack_push_call_frame_ex(
        used_stack,
        call_info,
        func,
        num_args,
        object_or_called_scope,
    );
    }
}

// support decls copied from TU definitions (round 114)
pub const MBFL_OUTPUTFILTER_ILLEGAL_MODE_BADUTF8: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ZEND_ACC_DEPRECATED: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 11 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_CONSTANTS: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 24 as ::core::ffi::c_int;
pub const ZEND_ACC_HAS_AST_PROPERTIES: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 25 as ::core::ffi::c_int;
pub const ZEND_AST_FUNC_DECL: _zend_ast_kind = 68;
pub const ZEND_STR_DEPRECATED_CAPITALIZED: _zend_known_string_id = 78;
pub const ZEND_STR_MESSAGE: _zend_known_string_id = 27;
pub const ZEND_STR_SINCE: _zend_known_string_id = 79;
pub const ZEND_VM_STACK_HEADER_SLOTS: usize = (::core::mem::size_of::<_zend_vm_stack>()
    as usize)
    .wrapping_add(::core::mem::size_of::<zval>() as usize)
    .wrapping_sub(1 as usize)
    .wrapping_div(::core::mem::size_of::<zval>() as usize);
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
unsafe extern "C" {
    fn clock_gettime(__clock_id: clockid_t, __tp: *mut timespec) -> ::core::ffi::c_int;
}
pub type clockid_t = __clockid_t;
pub type mbfl_encoding = php_zend_layout::MbflEncoding<mbfl_no_encoding, mbfl_convert_vtbl, mb_to_wchar_fn, mb_from_wchar_fn, mb_check_fn, mb_cut_fn>;
unsafe extern "C" {
    static mbfl_encoding_utf8: mbfl_encoding;
}
pub type php_event_bevent_t = _php_event_bevent_t;
pub type php_event_config_t = _php_event_config_t;
pub type php_event_event_t = php_event_t;
pub type php_event_http_conn_t = _php_event_http_conn_t;
pub type php_imagickdraw_object = _php_imagickdraw_object;
pub type php_imagickkernel_object = _php_imagickkernel_object;
unsafe extern "C" {
    fn strnlen(__string: *const ::core::ffi::c_char, __maxlen: size_t) -> size_t;
}
pub type timespec = php_zend_layout::Timespec;
pub type zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
unsafe extern "C" {
    safe fn zend_declare_class_constant_ex(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        access_type: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
    ) -> *mut zend_class_constant;
}
unsafe extern "C" {
    safe fn zend_hash_destroy(ht: *mut HashTable);
}
unsafe extern "C" {
    safe fn zend_hash_index_add(
        ht: *mut HashTable,
        h: zend_ulong,
        pData: *mut zval,
    ) -> *mut zval;
}
pub type zend_hrtime_t = uint64_t;
unsafe extern "C" {
    safe fn zend_separate_class_constants_table(
        class_type: *mut zend_class_entry,
    ) -> *mut HashTable;
}
pub type _zend_ast_kind = ::core::ffi::c_uint;
pub type _zend_known_string_id = ::core::ffi::c_uint;
pub type __clockid_t = ::core::ffi::c_int;
pub type mbfl_no_encoding = ::core::ffi::c_int;
pub type mbfl_convert_vtbl = php_zend_layout::MbflConvertVtbl<mbfl_no_encoding, _mbfl_convert_filter>;
pub type mb_to_wchar_fn = php_zend_layout::MbToWcharFn;
pub type mb_from_wchar_fn = php_zend_layout::MbFromWcharFn<mb_convert_buf>;
pub type mb_check_fn = php_zend_layout::MbCheckFn;
pub type mb_cut_fn = php_zend_layout::MbCutFn<zend_string>;
pub type _php_event_bevent_t = php_zend_layout::PhpEventBevent<zval, HashTable, bufferevent, php_event_callback_t, zend_object>;
pub type _php_event_config_t = php_zend_layout::PhpEventConfig<HashTable, event_config, zend_object>;
pub type php_event_t = _php_event_t;
pub type _php_event_http_conn_t = php_zend_layout::PhpEventHttpConn<zval, HashTable, evhttp_connection, php_event_callback_t, zend_object>;
pub type _php_imagickdraw_object = php_zend_layout::PhpImagickdrawObject<DrawingWand, zend_object>;
pub type _php_imagickkernel_object = php_zend_layout::PhpImagickkernelObject<KernelInfo, zend_object>;
pub type MbToWcharFn = OptRustFn5<*mut *mut core::ffi::c_uchar, *mut usize, *mut u32, usize, *mut core::ffi::c_uint, usize>;
pub type MbCheckFn = OptRustFn2<*mut core::ffi::c_uchar, usize, bool>;
pub type bufferevent = php_zend_layout::Bufferevent;
pub type event_config = php_zend_layout::EventConfig;
pub type _php_event_t = php_zend_layout::PhpEvent<zval, HashTable, zend_object, zend_resource, php_event_callback_t>;
pub type evhttp_connection = php_zend_layout::EvhttpConnection;
pub type DrawingWand = _DrawingWand;
pub type KernelInfo = php_zend_layout::Kernelinfo<KernelInfoType>;
pub type _DrawingWand = php_zend_layout::Drawingwand;
pub type KernelInfoType = ::core::ffi::c_uint;

pub fn zend_vm_stack_push_call_frame_ex(
    mut used_stack: uint32_t,
    mut call_info: uint32_t,
    mut func: *mut zend_function,
    mut num_args: uint32_t,
    mut object_or_called_scope: *mut ::core::ffi::c_void,
) -> *mut zend_execute_data {
    unsafe {
    let mut call: *mut zend_execute_data = executor_globals.vm_stack_top as *mut zend_execute_data;
    if (used_stack as size_t
        > (executor_globals.vm_stack_end as *mut ::core::ffi::c_char)
            .offset_from(call as *mut ::core::ffi::c_char) as ::core::ffi::c_long
            as size_t)
    {
        call = zend_vm_stack_extend(used_stack as size_t) as *mut zend_execute_data;
        zend_vm_init_call_frame(&mut *(call), call_info | ZEND_CALL_ALLOCATED as uint32_t, &mut *(func), num_args, &mut *(object_or_called_scope));
        return call;
    } else {
        executor_globals.vm_stack_top =
            (call as *mut ::core::ffi::c_char).offset(used_stack as isize) as *mut zval;
        zend_vm_init_call_frame(&mut *(call), call_info, &mut *(func), num_args, &mut *(object_or_called_scope));
        return call;
    };
    }
}
use php_zend_layout::{OptRustFn1, OptRustFn2, OptRustFn5};
unsafe extern "C" {
    static mut compiler_globals: _zend_compiler_globals;
    static mut phar_globals: zend_phar_globals;
    static mut zend_known_strings: *mut *mut zend_string;
    static mut zend_string_init_interned: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            usize,
            bool,
        ) -> *mut zend_string,
    >;
}

// support decls copied from TU definitions (round 114)
pub const ZEND_CALL_ALLOCATED: u32 = 1 << 18;
pub type _zend_compiler_globals = php_zend_layout::ZendCompilerGlobals<zend_class_entry, zend_string, zend_op_array, HashTable, _zend_ini_parser_param>;
pub type zend_phar_globals = _zend_phar_globals;
unsafe extern "C" {
    safe fn zend_vm_stack_extend(size: usize) -> *mut ::core::ffi::c_void;
}
pub type zend_op_array = php_zend_layout::NominalOpArray;
pub type _zend_ini_parser_param = php_zend_layout::ZendIniParserParam<zval>;
pub type _zend_phar_globals = php_zend_layout::ZendPharGlobals<zend_string, HashTable, phar_entry_fp, zif_handler, phar_archive_data>;
pub type NominalOpArray = php_zend_layout::NominalOpArray;
pub type phar_entry_fp = _phar_entry_fp;
pub type zif_handler = php_zend_layout::NominalZifHandler;
pub type _phar_entry_fp = php_zend_layout::PharEntryFp<php_stream, phar_entry_fp_info>;
pub type phar_entry_fp_info = _phar_entry_fp_info;
pub type _phar_entry_fp_info = php_zend_layout::PharEntryFpInfo<phar_fp_type>;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mbfl_convert_filter {
    pub filter_dtor: php_zend_layout::OptRustFn1<*mut mbfl_convert_filter, ()>,
    pub filter_copy:
        php_zend_layout::OptRustFn2<*mut mbfl_convert_filter, *mut mbfl_convert_filter, ()>,
    pub filter_function: php_zend_layout::OptRustFn2<::core::ffi::c_int, *mut mbfl_convert_filter, ::core::ffi::c_int>,
    pub filter_flush: filter_flush_t,
    pub output_function: output_function_t,
    pub flush_function: flush_function_t,
    pub data: *mut ::core::ffi::c_void,
    pub status: ::core::ffi::c_int,
    pub cache: ::core::ffi::c_int,
    pub from: *const mbfl_encoding,
    pub to: *const mbfl_encoding,
    pub illegal_mode: ::core::ffi::c_int,
    pub illegal_substchar: uint32_t,
    pub num_illegalchar: size_t,
    pub opaque: *mut ::core::ffi::c_void,
}

// support decls copied from TU definitions (round 114)
pub type filter_flush_t = php_zend_layout::FilterFlushT<mbfl_convert_filter>;
pub type flush_function_t = php_zend_layout::FlushFunctionT;
pub type mbfl_convert_filter = _mbfl_convert_filter;
pub type output_function_t = php_zend_layout::OutputFunctionT;
pub type FlushFunctionT = OptRustFn1<*mut core::ffi::c_void, core::ffi::c_int>;
pub type OutputFunctionT = OptRustFn2<core::ffi::c_int, *mut core::ffi::c_void, core::ffi::c_int>;

/// System-boundary isolation: canonical libc declarations,
/// defined once (pure-Rust round 155). TU copies of these
/// extern declarations are replaced by `use` of this module;
/// unsafe remains only at the call sites and here.
pub mod sys {
    use php_zend_layout::{Addrinfo, XmlFreeFunc, XmlMallocFunc, ComparFnT, ConstSockaddrArg, FdSet, In6Addr, InAddr, IoFile, JmpBufTag, Passwd, Pollfd, Sigset, Sockaddr, SockaddrArg, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn, SockaddrIn6, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn, SockaddrX25, Stat, Timespec, Timeval, Tm};
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_longlong, c_short, c_uint, c_ulong, c_ulonglong, c_uchar, c_ushort, c_void};
    unsafe extern "C" {
        pub static mut environ: *mut *mut c_char;
        pub static mut stdin: *mut IoFile;
        pub static mut stdout: *mut IoFile;
        pub static mut stderr: *mut IoFile;
        pub static mut xmlFree: XmlFreeFunc;
        pub static mut xmlMalloc: XmlMallocFunc;
        pub fn memcpy(__dest: *mut c_void, __src: *const c_void, __n: usize) -> *mut c_void;
        pub fn memmove(__dest: *mut c_void, __src: *const c_void, __n: usize) -> *mut c_void;
        pub fn memset(__s: *mut c_void, __c: c_int, __n: usize) -> *mut c_void;
        pub fn memcmp(__s1: *const c_void, __s2: *const c_void, __n: usize) -> c_int;
        pub fn memchr(__s: *const c_void, __c: c_int, __n: usize) -> *mut c_void;
        pub fn strlen(__s: *const c_char) -> usize;
        pub fn strcmp(__s1: *const c_char, __s2: *const c_char) -> c_int;
        pub fn strncmp(__s1: *const c_char, __s2: *const c_char, __n: usize) -> c_int;
        pub fn strchr(__s: *const c_char, __c: c_int) -> *mut c_char;
        pub fn strrchr(__s: *const c_char, __c: c_int) -> *mut c_char;
        pub fn strstr(__haystack: *const c_char, __needle: *const c_char) -> *mut c_char;
        pub fn strdup(__s: *const c_char) -> *mut c_char;
        pub fn strerror(__errnum: c_int) -> *mut c_char;
        pub fn strcasecmp(__s1: *const c_char, __s2: *const c_char) -> c_int;
        pub fn strncasecmp(__s1: *const c_char, __s2: *const c_char, __n: usize) -> c_int;
        pub fn malloc(__size: usize) -> *mut c_void;
        pub fn calloc(__nmemb: usize, __size: usize) -> *mut c_void;
        pub fn realloc(__ptr: *mut c_void, __size: usize) -> *mut c_void;
        pub fn free(__ptr: *mut c_void);
        pub fn abort() -> !;
        pub fn exit(__status: c_int) -> !;
        pub fn getenv(__name: *const c_char) -> *mut c_char;
        pub fn atol(__nptr: *const c_char) -> c_long;
        pub fn abs(__x: c_int) -> c_int;
        pub fn labs(__x: c_long) -> c_long;
        pub fn close(__fd: c_int) -> c_int;
        pub fn read(__fd: c_int, __buf: *mut c_void, __nbytes: usize) -> isize;
        pub fn write(__fd: c_int, __buf: *const c_void, __n: usize) -> isize;
        pub fn lseek(__fd: c_int, __offset: i64, __whence: c_int) -> i64;
        pub fn unlink(__name: *const c_char) -> c_int;
        pub fn access(__name: *const c_char, __type: c_int) -> c_int;
        pub fn isatty(__fd: c_int) -> c_int;
        pub fn getpid() -> i32;
        pub fn sleep(__seconds: u32) -> u32;
        pub fn usleep(__useconds: u32) -> c_int;
        pub fn raise(__sig: c_int) -> c_int;
        pub fn __errno_location() -> *mut c_int;
        pub fn __ctype_b_loc() -> *mut *const c_ushort;
        pub fn time(__timer: *mut i64) -> i64;
        pub fn strlcpy( __dest: *mut c_char, __src: *const c_char, __n: usize, ) -> usize;
        pub fn strcpy( __dest: *mut c_char, __src: *const c_char, ) -> *mut c_char;
        pub fn strpbrk( __s: *const c_char, __accept: *const c_char, ) -> *mut c_char;
        pub fn strtol( __nptr: *const c_char, __endptr: *mut *mut c_char, __base: c_int, ) -> c_long;
        pub fn inet_ntop( __af: c_int, __cp: *const c_void, __buf: *mut c_char, __len: u32, ) -> *const c_char;
        pub fn getcwd(__buf: *mut c_char, __size: usize) -> *mut c_char;
        pub fn setsockopt( __fd: c_int, __level: c_int, __optname: c_int, __optval: *const c_void, __optlen: u32, ) -> c_int;
        pub fn strncpy( __dest: *mut c_char, __src: *const c_char, __n: usize, ) -> *mut c_char;
        pub fn socket( __domain: c_int, __type: c_int, __protocol: c_int, ) -> c_int;
        pub fn strtok_r( __s: *mut c_char, __delim: *const c_char, __save_ptr: *mut *mut c_char, ) -> *mut c_char;
        pub fn strtoul( __nptr: *const c_char, __endptr: *mut *mut c_char, __base: c_int, ) -> c_ulong;
        pub fn __assert_fail( __assertion: *const c_char, __file: *const c_char, __line: c_uint, __function: *const c_char, ) -> !;
        pub fn dup(__fd: c_int) -> c_int;
        pub fn floor(__x: c_double) -> c_double;
        pub fn xmlSubstituteEntitiesDefault(val: c_int) -> c_int;
        pub fn xmlKeepBlanksDefault(val: c_int) -> c_int;
        pub fn xmlPedanticParserDefault(val: c_int) -> c_int;
        pub fn xmlLineNumbersDefault(val: c_int) -> c_int;
        pub fn __xmlDoValidityCheckingDefaultValue() -> *mut c_int;
        pub fn __xmlLoadExtDtdDefaultValue() -> *mut c_int;
        pub fn __ctype_tolower_loc() -> *mut *const i32;
        pub fn getuid() -> u32;
        pub fn mmap( __addr: *mut c_void, __len: usize, __prot: c_int, __flags: c_int, __fd: c_int, __offset: i64, ) -> *mut c_void;
        pub fn munmap(__addr: *mut c_void, __len: usize) -> c_int;
        pub fn fabs(__x: c_double) -> c_double;
        pub fn __ctype_toupper_loc() -> *mut *const i32;
        pub fn strcspn( __s: *const c_char, __reject: *const c_char, ) -> c_ulong;
        pub fn explicit_bzero(__s: *mut c_void, __n: usize);
        pub fn dlsym( __handle: *mut c_void, __name: *const c_char, ) -> *mut c_void;
        pub fn listen(__fd: c_int, __n: c_int) -> c_int;
        pub fn recv( __fd: c_int, __buf: *mut c_void, __n: usize, __flags: c_int, ) -> isize;
        pub fn inet_pton( __af: c_int, __cp: *const c_char, __buf: *mut c_void, ) -> c_int;
        pub fn kill(__pid: i32, __sig: c_int) -> c_int;
        pub fn pow( __x: c_double, __y: c_double, ) -> c_double;
        pub fn strtod( __nptr: *const c_char, __endptr: *mut *mut c_char, ) -> c_double;
        pub fn CRYPTO_free( ptr: *mut c_void, file: *const c_char, line: c_int, );
        pub fn geteuid() -> u32;
        pub fn sysconf(__name: c_int) -> c_long;
        pub fn MagickRelinquishMemory(_: *mut c_void) -> *mut c_void;
        pub fn strcat( __dest: *mut c_char, __src: *const c_char, ) -> *mut c_char;
        pub fn ftruncate(__fd: c_int, __length: i64) -> c_int;
        pub fn shmat( __shmid: c_int, __shmaddr: *const c_void, __shmflg: c_int, ) -> *mut c_void;
        pub fn shmdt(__shmaddr: *const c_void) -> c_int;
        pub fn strspn( __s: *const c_char, __accept: *const c_char, ) -> c_ulong;
        pub fn fork() -> i32;
        pub fn waitpid( __pid: i32, __stat_loc: *mut c_int, __options: c_int, ) -> i32;
        pub fn strtok( __s: *mut c_char, __delim: *const c_char, ) -> *mut c_char;
        pub fn socketpair( __domain: c_int, __type: c_int, __protocol: c_int, __fds: *mut c_int, ) -> c_int;
        pub fn getsockopt( __fd: c_int, __level: c_int, __optname: c_int, __optval: *mut c_void, __optlen: *mut u32, ) -> c_int;
        pub fn chdir(__path: *const c_char) -> c_int;
        pub fn ceil(__x: c_double) -> c_double;
        pub fn setlocale( __category: c_int, __locale: *const c_char, ) -> *mut c_char;
        pub fn readlink( __path: *const c_char, __buf: *mut c_char, __len: usize, ) -> isize;
        pub fn flock(__fd: c_int, __operation: c_int) -> c_int;
        pub fn mprotect( __addr: *mut c_void, __len: usize, __prot: c_int, ) -> c_int;
        pub fn PQfreemem(ptr: *mut c_void);
        pub fn getgid() -> u32;
        pub fn mkstemp(__template: *mut c_char) -> c_int;
        pub fn isdigit(_: c_int) -> c_int;
        pub fn isspace(_: c_int) -> c_int;
        pub fn evutil_make_socket_nonblocking(sock: c_int) -> c_int;
        pub fn strnlen(__string: *const c_char, __maxlen: usize) -> usize;
        pub fn dlopen( __file: *const c_char, __mode: c_int, ) -> *mut c_void;
        pub fn dlclose(__handle: *mut c_void) -> c_int;
        pub fn dlerror() -> *mut c_char;
        pub fn tzset();
        pub fn getppid() -> i32;
        pub fn pipe(__pipedes: *mut c_int) -> c_int;
        pub fn chown( __file: *const c_char, __owner: u32, __group: u32, ) -> c_int;
        pub fn setuid(__uid: u32) -> c_int;
        pub fn setgid(__gid: u32) -> c_int;
        pub fn initgroups( __user: *const c_char, __group: u32, ) -> c_int;
        pub fn send( __fd: c_int, __buf: *const c_void, __n: usize, __flags: c_int, ) -> isize;
        pub fn ERR_get_error() -> c_ulong;
        pub fn ERR_error_string_n( e: c_ulong, buf: *mut c_char, len: usize, );
        pub fn sqrt(__x: c_double) -> c_double;
        pub fn shutdown( __fd: c_int, __how: c_int, ) -> c_int;
        pub fn strcoll( __s1: *const c_char, __s2: *const c_char, ) -> c_int;
        pub fn rename( __old: *const c_char, __new: *const c_char, ) -> c_int;
        pub fn sqlite3_libversion() -> *const c_char;
        pub fn getgroups(__size: c_int, __list: *mut u32) -> c_int;
        pub fn gethostname(__name: *mut c_char, __len: usize) -> c_int;
        pub fn rand() -> c_int;
        pub fn if_nametoindex(__ifname: *const c_char) -> c_uint;
        pub fn mblen(__s: *const c_char, __n: usize) -> c_int;
        pub fn madvise( __addr: *mut c_void, __len: usize, __advice: c_int, ) -> c_int;
        pub fn isalnum(_: c_int) -> c_int;
        pub fn isalpha(_: c_int) -> c_int;
        pub fn iscntrl(_: c_int) -> c_int;
        pub fn islower(_: c_int) -> c_int;
        pub fn isgraph(_: c_int) -> c_int;
        pub fn isprint(_: c_int) -> c_int;
        pub fn ispunct(_: c_int) -> c_int;
        pub fn isupper(_: c_int) -> c_int;
        pub fn isxdigit(_: c_int) -> c_int;
        pub fn fmod(__x: c_double, __y: c_double) -> c_double;
        pub fn trunc(__x: c_double) -> c_double;
        pub fn acos(__x: c_double) -> c_double;
        pub fn cos(__x: c_double) -> c_double;
        pub fn sin(__x: c_double) -> c_double;
        pub fn xmlInitParser();
        pub fn __xmlSaveNoEmptyTags() -> *mut c_int;
        pub fn evutil_closesocket(sock: c_int) -> c_int;
        pub fn evutil_inet_ntop( af: c_int, src: *const c_void, dst: *mut c_char, len: usize, ) -> *const c_char;
        pub fn SSL_get_ex_data_X509_STORE_CTX_idx() -> c_int;
        pub fn setenv( __name: *const c_char, __value: *const c_char, __replace: c_int, ) -> c_int;
        pub fn dup2(__fd: c_int, __fd2: c_int) -> c_int;
        pub fn unsetenv(__name: *const c_char) -> c_int;
        pub fn gai_strerror(__ecode: c_int) -> *const c_char;
        pub fn setsid() -> i32;
        pub fn chroot(__path: *const c_char) -> c_int;
        pub fn ERR_clear_error();
        pub fn MagickQueryFormats( _: *const c_char, _: *mut usize, ) -> *mut *mut c_char;
        pub fn MagickGetReleaseDate() -> *const c_char;
        pub fn MagickGetVersion(_: *mut usize) -> *const c_char;
        pub fn MagickGetCopyright() -> *const c_char;
        pub fn AcquireAlignedMemory(_: usize, _: usize) -> *mut c_void;
        pub fn MagickQueryFonts( _: *const c_char, _: *mut usize, ) -> *mut *mut c_char;
        pub fn xmlResetLastError();
        pub fn strlcat( __dest: *mut c_char, __src: *const c_char, __n: usize, ) -> usize;
        pub fn EVP_PKEY_type(type_0: c_int) -> c_int;
        pub fn OBJ_nid2ln(n: c_int) -> *const c_char;
        pub fn OBJ_nid2sn(n: c_int) -> *const c_char;
        pub fn OBJ_txt2nid(s: *const c_char) -> c_int;
        pub fn OBJ_sn2nid(s: *const c_char) -> c_int;
        pub fn PQlibVersion() -> c_int;
        pub fn sqlite3_free(_: *mut c_void);
        pub fn readline(_: *const c_char) -> *mut c_char;
        pub fn add_history(_: *const c_char);
        pub fn read_history(_: *const c_char) -> c_int;
        pub fn ZSTD_maxCLevel() -> c_int;
        pub fn if_indextoname( __ifindex: c_uint, __ifname: *mut c_char, ) -> *mut c_char;
        pub fn crypto_pwhash_str_verify( str: *const c_char, passwd: *const c_char, passwdlen: c_ulonglong, ) -> c_int;
        pub fn crypto_pwhash_str_needs_rehash( str: *const c_char, opslimit: c_ulonglong, memlimit: usize, ) -> c_int;
        pub fn log2(__x: c_double) -> c_double;
        pub fn memrchr( __s: *const c_void, __c: c_int, __n: usize, ) -> *mut c_void;
        pub fn fclose(__stream: *mut IoFile) -> c_int;
        pub fn fflush(__stream: *mut IoFile) -> c_int;
        pub fn fileno(__stream: *mut IoFile) -> c_int;
        pub fn fstat(__fd: c_int, __buf: *mut Stat) -> c_int;
        pub fn stat(__file: *const c_char, __buf: *mut Stat) -> c_int;
        pub fn lstat(__file: *const c_char, __buf: *mut Stat) -> c_int;
        pub fn localtime_r(__timer: *const i64, __tp: *mut Tm) -> *mut Tm;
        pub fn gmtime_r(__timer: *const i64, __tp: *mut Tm) -> *mut Tm;
        pub fn mktime(__tp: *mut Tm) -> i64;
        pub fn gettimeofday( __tv: *mut Timeval, __tz: *mut c_void, ) -> c_int;
        pub fn clock_gettime(__clock_id: i32, __tp: *mut Timespec) -> c_int;
        pub fn pclose(__stream: *mut IoFile) -> c_int;
        pub fn fputc(__c: c_int, __stream: *mut IoFile) -> c_int;
        pub fn fputs(__s: *const c_char, __stream: *mut IoFile) -> c_int;
        pub fn getc(__stream: *mut IoFile) -> c_int;
        pub fn ftell(__stream: *mut IoFile) -> c_long;
        pub fn asctime(__tp: *const Tm) -> *mut c_char;
        pub fn fopen( __filename: *const c_char, __modes: *const c_char, ) -> *mut IoFile;
        pub fn fdopen(__fd: c_int, __modes: *const c_char) -> *mut IoFile;
        pub fn fread( __ptr: *mut c_void, __size: usize, __n: usize, __stream: *mut IoFile, ) -> c_ulong;
        pub fn fwrite( __ptr: *const c_void, __size: usize, __n: usize, __s: *mut IoFile, ) -> c_ulong;
        pub fn fgets( __s: *mut c_char, __n: c_int, __stream: *mut IoFile, ) -> *mut c_char;
        pub fn fseek( __stream: *mut IoFile, __off: c_long, __whence: c_int, ) -> c_int;
        pub fn poll( __fds: *mut Pollfd, __nfds: u64, __timeout: c_int, ) -> c_int;
        pub fn fgetc(__stream: *mut IoFile) -> c_int;
        pub fn feof(__stream: *mut IoFile) -> c_int;
        pub fn __sigsetjmp(__env: *mut JmpBufTag, __savemask: c_int) -> c_int;
        pub fn siglongjmp(__env: *mut JmpBufTag, __val: c_int) -> !;
        pub fn strtoll(__nptr: *const c_char, __endptr: *mut *mut c_char, __base: c_int) -> c_longlong;
        pub fn strftime(__s: *mut c_char, __maxsize: usize, __format: *const c_char, __tp: *const Tm) -> usize;
        pub fn popen(__command: *const c_char, __modes: *const c_char) -> *mut IoFile;
        pub fn localtime(__timer: *const i64) -> *mut Tm;
        pub fn sigemptyset(__set: *mut Sigset) -> c_int;
        pub fn select(__nfds: c_int, __readfds: *mut FdSet<c_long>, __writefds: *mut FdSet<c_long>, __exceptfds: *mut FdSet<c_long>, __timeout: *mut Timeval) -> c_int;
        pub fn qsort(__base: *mut c_void, __nmemb: usize, __size: usize, __compar: ComparFnT);
        pub fn chmod(__file: *const c_char, __mode: c_uint) -> c_int;
        pub fn umask(__mask: c_uint) -> c_uint;
        pub fn getpwnam(__name: *const c_char) -> *mut Passwd<c_uint, c_uint>;
        pub fn getaddrinfo(__name: *const c_char, __service: *const c_char, __req: *const Addrinfo<c_uint, Sockaddr<c_ushort>>, __pai: *mut *mut Addrinfo<c_uint, Sockaddr<c_ushort>>) -> c_int;
        pub fn freeaddrinfo(__ai: *mut Addrinfo<c_uint, Sockaddr<c_ushort>>);
        pub fn xmlStrEqual(str1: *const c_uchar, str2: *const c_uchar) -> c_int;
        pub fn xmlStrlen(str: *const c_uchar) -> c_int;
        pub fn xmlStrdup(cur: *const c_uchar) -> *mut c_uchar;
        pub fn fprintf(__stream: *mut IoFile, __format: *const c_char, ...) -> c_int;
        pub fn printf(__format: *const c_char, ...) -> c_int;
        pub fn snprintf(__s: *mut c_char, __maxlen: usize, __format: *const c_char, ...) -> c_int;
        pub fn sprintf(__s: *mut c_char, __format: *const c_char, ...) -> c_int;
        pub fn sscanf(__s: *const c_char, __format: *const c_char, ...) -> c_int;
        pub fn open(__file: *const c_char, __oflag: c_int, ...) -> c_int;
        pub fn fcntl(__fd: c_int, __cmd: c_int, ...) -> c_int;
        pub fn ioctl(__fd: c_int, __request: c_ulong, ...) -> c_int;
        pub fn bind(__fd: c_int, __addr: ConstSockaddrArg<Sockaddr<c_ushort>, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn<c_ushort, u16, InAddr<u32>>, SockaddrIn6<c_ushort, u16, In6Addr<[u8; 16]>>, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn<c_ushort>, SockaddrX25>, __len: u32) -> c_int;
        pub fn connect(__fd: c_int, __addr: ConstSockaddrArg<Sockaddr<c_ushort>, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn<c_ushort, u16, InAddr<u32>>, SockaddrIn6<c_ushort, u16, In6Addr<[u8; 16]>>, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn<c_ushort>, SockaddrX25>, __len: u32) -> c_int;
        pub fn accept(__fd: c_int, __addr: SockaddrArg<Sockaddr<c_ushort>, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn<c_ushort, u16, InAddr<u32>>, SockaddrIn6<c_ushort, u16, In6Addr<[u8; 16]>>, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn<c_ushort>, SockaddrX25>, __addr_len: *mut u32) -> c_int;
        pub fn getpeername(__fd: c_int, __addr: SockaddrArg<Sockaddr<c_ushort>, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn<c_ushort, u16, InAddr<u32>>, SockaddrIn6<c_ushort, u16, In6Addr<[u8; 16]>>, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn<c_ushort>, SockaddrX25>, __len: *mut u32) -> c_int;
        pub fn getsockname(__fd: c_int, __addr: SockaddrArg<Sockaddr<c_ushort>, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn<c_ushort, u16, InAddr<u32>>, SockaddrIn6<c_ushort, u16, In6Addr<[u8; 16]>>, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn<c_ushort>, SockaddrX25>, __len: *mut u32) -> c_int;
        pub fn sendto(__fd: c_int, __buf: *const c_void, __n: usize, __flags: c_int, __addr: ConstSockaddrArg<Sockaddr<c_ushort>, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn<c_ushort, u16, InAddr<u32>>, SockaddrIn6<c_ushort, u16, In6Addr<[u8; 16]>>, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn<c_ushort>, SockaddrX25>, __addr_len: u32) -> isize;
        pub fn recvfrom(__fd: c_int, __buf: *mut c_void, __n: usize, __flags: c_int, __addr: SockaddrArg<Sockaddr<c_ushort>, SockaddrAt, SockaddrAx25, SockaddrDl, SockaddrEon, SockaddrIn<c_ushort, u16, InAddr<u32>>, SockaddrIn6<c_ushort, u16, In6Addr<[u8; 16]>>, SockaddrInarp, SockaddrIpx, SockaddrIso, SockaddrNs, SockaddrUn<c_ushort>, SockaddrX25>, __addr_len: *mut u32) -> isize;
    }
}

/// Internal allocator declaration isolation (round 163): canonical
/// declarations for the src-defined _emalloc family, defined once.
/// TU copies replaced by `use`; definitions remain in src.
pub mod alloc {
    unsafe extern "C" {
    pub safe fn _ecalloc(nmemb: usize, size: usize) -> *mut c_void;
    pub safe fn _erealloc(ptr: *mut c_void, size: usize) -> *mut c_void;
    pub safe fn _estrdup(s: *const c_char) -> *mut c_char;
    pub safe fn _estrndup( s: *const c_char, length: usize, ) -> *mut c_char;
    }
    use ::core::ffi::{c_char, c_void};
    unsafe extern "C" {
        pub safe fn __zend_malloc(len: usize) -> *mut c_void;
        pub safe fn _efree(ptr: *mut c_void);
        pub safe fn _emalloc(size: usize) -> *mut c_void;
        pub safe fn _emalloc_1024() -> *mut c_void;
        pub safe fn _emalloc_112() -> *mut c_void;
        pub safe fn _emalloc_128() -> *mut c_void;
        pub safe fn _emalloc_1280() -> *mut c_void;
        pub safe fn _emalloc_1536() -> *mut c_void;
        pub safe fn _emalloc_16() -> *mut c_void;
        pub safe fn _emalloc_160() -> *mut c_void;
        pub safe fn _emalloc_1792() -> *mut c_void;
        pub safe fn _emalloc_192() -> *mut c_void;
        pub safe fn _emalloc_2048() -> *mut c_void;
        pub safe fn _emalloc_224() -> *mut c_void;
        pub safe fn _emalloc_24() -> *mut c_void;
        pub safe fn _emalloc_256() -> *mut c_void;
        pub safe fn _emalloc_2560() -> *mut c_void;
        pub safe fn _emalloc_3072() -> *mut c_void;
        pub safe fn _emalloc_32() -> *mut c_void;
        pub safe fn _emalloc_320() -> *mut c_void;
        pub safe fn _emalloc_384() -> *mut c_void;
        pub safe fn _emalloc_40() -> *mut c_void;
        pub safe fn _emalloc_448() -> *mut c_void;
        pub safe fn _emalloc_48() -> *mut c_void;
        pub safe fn _emalloc_512() -> *mut c_void;
        pub safe fn _emalloc_56() -> *mut c_void;
        pub safe fn _emalloc_64() -> *mut c_void;
        pub safe fn _emalloc_640() -> *mut c_void;
        pub safe fn _emalloc_768() -> *mut c_void;
        pub safe fn _emalloc_8() -> *mut c_void;
        pub safe fn _emalloc_80() -> *mut c_void;
        pub safe fn _emalloc_896() -> *mut c_void;
        pub safe fn _emalloc_96() -> *mut c_void;
        pub safe fn _emalloc_huge(size: usize) -> *mut c_void;
        pub safe fn _emalloc_large(size: usize) -> *mut c_void;
        pub safe fn _safe_emalloc( nmemb: usize, size: usize, offset: usize, ) -> *mut c_void;
    }
}

/// Core API declaration isolation (round 164): canonical
/// declarations for src-defined hash/zval/error functions,
/// defined once. TU copies replaced by `use`.
pub mod core_api {
    unsafe extern "C" {

        pub safe fn zend_error_zstr(type_0: c_int, message: *mut zend_string);
        pub fn zend_spprintf( message: *mut *mut c_char, max_len: size_t, format: *const c_char, ... ) -> size_t;

        pub fn zend_error_at( type_0: c_int, filename: *mut zend_string, lineno: uint32_t, format: *const c_char, ... );


        pub safe fn _zend_bailout(filename: *const c_char, lineno: uint32_t) -> !;
        pub safe fn add_next_index_str(arg: *mut zval, str: *mut zend_string) -> zend_result;
        pub safe fn add_next_index_string( arg: *mut zval, str: *const c_char, ) -> zend_result;
        pub safe fn object_init_ex(arg: *mut zval, ce: *mut zend_class_entry) -> zend_result;
        pub fn zend_argument_error( error_ce: *mut zend_class_entry, arg_num: uint32_t, format: *const c_char, ... );
        pub fn zend_argument_value_error( arg_num: uint32_t, format: *const c_char, ... );
        pub fn zend_class_implements( class_entry: *mut zend_class_entry, num_interfaces: c_int, ... );
        pub fn zend_error(type_0: c_int, format: *const c_char, ...);
        pub fn zend_error_unchecked(level: c_int, format: *const c_char, ...);
        pub fn zend_parse_parameters( num_args: uint32_t, type_spec: *const c_char, ... ) -> zend_result;
        pub fn zend_strpprintf( max_len: size_t, format: *const c_char, ... ) -> *mut zend_string;
        pub fn zend_strpprintf_unchecked( max_len: size_t, format: *const c_char, ... ) -> *mut zend_string;
        pub fn zend_throw_error( exception_ce: *mut zend_class_entry, format: *const c_char, ... );
        pub fn zend_type_error(format: *const c_char, ...);
        pub safe fn zend_wrong_parameter_error( error_code: c_int, num: uint32_t, name: *mut c_char, expected_type: zend_expected_type, arg: *mut zval, );
        pub safe fn zend_wrong_parameters_count_error(min_num_args: uint32_t, max_num_args: uint32_t);
        pub safe fn zend_wrong_parameters_none_error();
        pub safe fn zend_zval_get_legacy_type(arg: *const zval) -> *mut zend_string;
        pub safe fn zend_zval_type_name(arg: *const zval) -> *const c_char;
        pub safe fn zend_zval_value_name(arg: *const zval) -> *const c_char;
        pub safe fn zval_update_constant_ex(pp: *mut zval, scope: *mut zend_class_entry) -> zend_result;

    pub safe fn zend_object_std_init(object: *mut zend_object, ce: *mut zend_class_entry);
    pub safe fn zend_hash_str_del( ht: *mut HashTable, key: *const c_char, len: size_t, ) -> zend_result;
    pub safe fn _zend_hash_init( ht: *mut HashTable, nSize: uint32_t, pDestructor: dtor_func_t, persistent: bool, );
    pub safe fn _zend_new_array_0() -> *mut HashTable;
    pub safe fn zend_hash_index_del(ht: *mut HashTable, h: zend_ulong) -> zend_result;
    }
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uint, c_void};
    use php_zend_layout::{ApplyFuncArgsT, ApplyFuncArgT, ApplyFuncT, BucketCompareFuncT, CompareFuncT, CopyCtorFuncT, NominalArray, NominalBucket, NominalClassEntry, NominalDtorFunc, NominalObject, NominalZval, SortFuncT, SwapFuncT, ZendConstant, ZendResource, ZendString};
    pub type HashTable = NominalArray;
    pub type zval = NominalZval;
    pub type zend_string = ZendString;
    pub type zend_class_entry = NominalClassEntry;
    pub type zend_object = NominalObject;
    pub type zend_constant = ZendConstant<zval, zend_string, HashTable>;
    pub type dtor_func_t = NominalDtorFunc;
    pub type zend_result = c_int;
    pub type zend_long = i64;
    pub type zend_ulong = u64;
    pub type zend_expected_type = c_uint;
    pub type uint32_t = u32;
    pub type size_t = usize;
    pub type ssize_t = isize;
    pub type HashPosition = u32;
    pub type Bucket = NominalBucket;
    pub type zend_resource = ZendResource;
    pub type zend_hash_key_type = c_uint;
    pub type compare_func_t = CompareFuncT;
    pub type swap_func_t = SwapFuncT;
    pub type sort_func_t = SortFuncT<compare_func_t, swap_func_t>;
    pub type bucket_compare_func_t = BucketCompareFuncT<Bucket>;
    pub type copy_ctor_func_t = CopyCtorFuncT<zval>;
    pub type apply_func_t = ApplyFuncT<zval>;
    pub type apply_func_arg_t = ApplyFuncArgT<zval>;
    pub type apply_func_args_t = ApplyFuncArgsT<zval, php_zend_layout::ZendHashKey<zend_string>>;
    unsafe extern "C" {
        pub safe fn _safe_erealloc( ptr: *mut c_void, nmemb: size_t, size: size_t, offset: size_t, ) -> *mut c_void;
        pub safe fn _zend_new_array(size: uint32_t) -> *mut HashTable;
        pub safe fn add_assoc_bool_ex(arg: *mut zval, key: *const c_char, key_len: size_t, b: bool);
        pub safe fn add_assoc_double_ex( arg: *mut zval, key: *const c_char, key_len: size_t, d: c_double, );
        pub safe fn add_assoc_long_ex( arg: *mut zval, key: *const c_char, key_len: size_t, n: zend_long, );
        pub safe fn add_assoc_null_ex( arg: *mut zval, key: *const c_char, key_len: size_t, );
        pub safe fn add_assoc_str_ex( arg: *mut zval, key: *const c_char, key_len: size_t, str: *mut zend_string, );
        pub safe fn add_assoc_string_ex( arg: *mut zval, key: *const c_char, key_len: size_t, str: *const c_char, );
        pub safe fn add_assoc_stringl_ex( arg: *mut zval, key: *const c_char, key_len: size_t, str: *const c_char, length: size_t, );
        pub safe fn add_assoc_zval_ex( arg: *mut zval, key: *const c_char, key_len: size_t, value: *mut zval, );
        pub fn ap_php_snprintf( _: *mut c_char, _: size_t, _: *const c_char, ... ) -> c_int;
        pub fn php_error_docref( docref: *const c_char, type_0: c_int, format: *const c_char, ... );
        pub safe fn php_info_print_table_end();
        pub fn php_info_print_table_header(num_cols: c_int, ...);
        pub fn php_info_print_table_row(num_cols: c_int, ...);
        pub safe fn php_info_print_table_start();
        pub fn zend_argument_type_error( arg_num: uint32_t, format: *const c_char, ... );
        pub safe fn zend_array_destroy(ht: *mut HashTable);
        pub safe fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
        pub safe fn zend_array_type_info(zv: *const zval) -> u32;
        pub fn zend_error_noreturn( type_0: c_int, format: *const c_char, ... ) -> !;
        pub safe fn zend_hash_add(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
        pub safe fn zend_hash_add_new(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
        pub safe fn zend_hash_destroy(ht: *mut HashTable);
        pub safe fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
        pub safe fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
        pub safe fn zend_hash_get_current_data_ex( ht: *const HashTable, pos: *const HashPosition, ) -> *mut zval;
        pub safe fn zend_hash_get_current_key_type_ex( ht: *const HashTable, pos: *const HashPosition, ) -> zend_hash_key_type;
        pub safe fn zend_hash_index_add(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
        pub safe fn zend_hash_index_add_new(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
        pub safe fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
        pub safe fn zend_hash_index_fupdate(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
        pub safe fn zend_hash_index_update(ht: *mut HashTable, h: zend_ulong, pData: *mut zval) -> *mut zval;
        pub safe fn zend_hash_internal_pointer_reset_ex(ht: *const HashTable, pos: *mut HashPosition);
        pub safe fn zend_hash_move_forward_ex( ht: *const HashTable, pos: *mut HashPosition, ) -> zend_result;
        pub safe fn zend_hash_next_index_insert(ht: *mut HashTable, pData: *mut zval) -> *mut zval;
        pub safe fn zend_hash_real_finit(ht: *mut HashTable, packed: bool, fallible: bool) -> zend_result;
        pub safe fn zend_hash_sort_ex( ht: *mut HashTable, sort_func: sort_func_t, compare_func: bucket_compare_func_t, renumber: bool, );
        pub safe fn zend_hash_str_add( ht: *mut HashTable, key: *const c_char, len: size_t, pData: *mut zval, ) -> *mut zval;
        pub safe fn zend_hash_str_find( ht: *const HashTable, key: *const c_char, len: size_t, ) -> *mut zval;
        pub safe fn zend_hash_str_update( ht: *mut HashTable, key: *const c_char, len: size_t, pData: *mut zval, ) -> *mut zval;
        pub safe fn zend_hash_update(ht: *mut HashTable, key: *mut zend_string, pData: *mut zval) -> *mut zval;
        pub safe fn zend_object_is_true(op: *const zval) -> bool;
        pub safe fn zval_get_double_func(op: *const zval) -> c_double;
        pub safe fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
        pub safe fn zval_get_string_func(op: *mut zval) -> *mut zend_string;
        pub safe fn zval_ptr_dtor(zval_ptr: *mut zval);
        pub safe fn zval_ptr_safe_dtor(zval_ptr: *mut zval);
        pub safe fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    }
}

/// Core API declaration isolation (round 164): canonical
/// declarations for src-defined hash/zval/error functions,
/// defined once. TU copies replaced by `use`.
pub mod core_api2 {
    unsafe extern "C" {



        pub safe fn zend_is_callable_ex( callable: *mut zval, object: *mut zend_object, check_flags: uint32_t, callable_name: *mut *mut zend_string, fcc: *mut zend_fcall_info_cache, error: *mut *mut c_char, ) -> bool;

        pub safe fn _call_user_function_impl( object: *mut zval, function_name: *mut zval, retval_ptr: *mut zval, param_count: uint32_t, params: *mut zval, named_params: *mut HashTable, ) -> zend_result;
        pub safe fn get_active_function_or_method_name() -> *mut zend_string;
        pub safe fn zend_call_function( fci: *mut zend_fcall_info, fci_cache: *mut zend_fcall_info_cache, ) -> zend_result;
        pub safe fn zend_get_executed_filename() -> *const c_char;
        pub safe fn zend_get_executed_filename_ex() -> *mut zend_string;
        pub safe fn zend_get_executed_lineno() -> uint32_t;
        pub safe fn zend_get_executed_scope() -> *mut zend_class_entry;
        pub safe fn zend_lookup_class(name: *mut zend_string) -> *mut zend_class_entry;
        pub safe fn zend_lookup_class_ex( name: *mut zend_string, lcname: *mut zend_string, flags: uint32_t, ) -> *mut zend_class_entry;
        pub safe fn zend_read_property_ex( scope: *mut zend_class_entry, object: *mut zend_object, name: *mut zend_string, silent: bool, rv: *mut zval, ) -> *mut zval;
        pub safe fn zend_register_class_alias_ex( name: *const c_char, name_len: size_t, ce: *mut zend_class_entry, persistent: bool, ) -> zend_result;
        pub safe fn zend_register_internal_class_with_flags( class_entry: *mut zend_class_entry, parent_ce: *mut zend_class_entry, flags: uint32_t, ) -> *mut zend_class_entry;

    }
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uchar, c_uint, c_void};
    use php_zend_layout::{ApplyFuncArgsT, ApplyFuncArgT, ApplyFuncT, BucketCompareFuncT, CompareFuncT, CopyCtorFuncT, LlistDtorFuncT, NominalArray, NominalBucket, NominalClassEntry, NominalDtorFunc, NominalFunction, NominalIniEntry, NominalIniEntryDef, NominalObject, NominalObjectIterator, NominalReference, NominalZval, PhpStream, PhpStreamContext, PhpStreamOps, SortFuncT, SwapFuncT, ZendConstant, ZendFcallInfo, ZendFcallInfoCache, ZendGetGcBuffer, ZendLlist, ZendResource, ZendString, ZendType};
    pub type HashTable = NominalArray;
    pub type zval = NominalZval;
    pub type zend_string = ZendString;
    pub type zend_class_entry = NominalClassEntry;
    pub type zend_object = NominalObject;
    pub type zend_constant = ZendConstant<zval, zend_string, HashTable>;
    pub type dtor_func_t = NominalDtorFunc;
    pub type zend_result = c_int;
    pub type zend_long = i64;
    pub type zend_ulong = u64;
    pub type zend_expected_type = c_uint;
    pub type uint32_t = u32;
    pub type size_t = usize;
    pub type ssize_t = isize;
    pub type HashPosition = u32;
    pub type Bucket = NominalBucket;
    pub type zend_resource = ZendResource;
    pub type zend_hash_key_type = c_uint;
    pub type compare_func_t = CompareFuncT;
    pub type swap_func_t = SwapFuncT;
    pub type sort_func_t = SortFuncT<compare_func_t, swap_func_t>;
    pub type bucket_compare_func_t = BucketCompareFuncT<Bucket>;
    pub type copy_ctor_func_t = CopyCtorFuncT<zval>;
    pub type apply_func_t = ApplyFuncT<zval>;
    pub type apply_func_arg_t = ApplyFuncArgT<zval>;
    pub type apply_func_args_t = ApplyFuncArgsT<zval, php_zend_layout::ZendHashKey<zend_string>>;
    pub type zend_ini_entry = NominalIniEntry;
    pub type zend_ini_entry_def = NominalIniEntryDef;
    pub type zend_type = ZendType;
    pub type zend_fcall_info = ZendFcallInfo<zval, zend_object, HashTable>;
    pub type zend_fcall_info_cache = ZendFcallInfoCache<NominalFunction, zend_class_entry, zend_object>;
    pub type php_stream = PhpStream<zval, zend_resource, zend_string, ssize_t>;
    pub type php_stream_ops = PhpStreamOps<zval, zend_resource, zend_string, ssize_t>;
    pub type php_stream_context = PhpStreamContext<zval, zend_resource, ssize_t>;
    pub type zend_off_t = i64;
    pub type zend_reference = NominalReference;
    pub type zend_llist = ZendLlist;
    pub type llist_dtor_func_t = LlistDtorFuncT;
    pub type zend_object_iterator = NominalObjectIterator;
    pub type zend_get_gc_buffer = ZendGetGcBuffer<zval>;
    unsafe extern "C" {
        pub safe fn _php_stream_alloc( ops: *const php_stream_ops, abstract_0: *mut c_void, persistent_id: *const c_char, mode: *const c_char, ) -> *mut php_stream;
        pub safe fn _php_stream_eof(stream: *mut php_stream) -> bool;
        pub safe fn _php_stream_free( stream: *mut php_stream, close_options: c_int, ) -> c_int;
        pub safe fn _php_stream_get_line( stream: *mut php_stream, buf: *mut c_char, maxlen: size_t, returned_len: *mut size_t, ) -> *mut c_char;
        pub safe fn _php_stream_open_wrapper_ex( path: *const c_char, mode: *const c_char, options: c_int, opened_path: *mut *mut zend_string, context: *mut php_stream_context, ) -> *mut php_stream;
        pub safe fn _php_stream_read( stream: *mut php_stream, buf: *mut c_char, count: size_t, ) -> ssize_t;
        pub safe fn _php_stream_seek( stream: *mut php_stream, offset: zend_off_t, whence: c_int, ) -> c_int;
        pub safe fn _php_stream_temp_create( mode: c_int, max_memory_usage: size_t, ) -> *mut php_stream;
        pub safe fn _php_stream_write( stream: *mut php_stream, buf: *const c_char, count: size_t, ) -> ssize_t;
        pub safe fn expand_filepath( filepath: *const c_char, real_path: *mut c_char, ) -> *mut c_char;
        pub safe fn expand_filepath_ex( filepath: *const c_char, real_path: *mut c_char, relative_to: *const c_char, relative_to_len: size_t, ) -> *mut c_char;
        pub safe fn php_file_le_pstream() -> c_int;
        pub safe fn php_file_le_stream() -> c_int;
        pub safe fn php_output_end_all();
        pub safe fn php_output_set_status(status: c_int);
        pub safe fn php_output_write(str: *const c_char, len: size_t) -> size_t;
        pub safe fn zend_get_gc_buffer_grow(gc_buffer: *mut zend_get_gc_buffer);
        pub safe fn zend_memnstr_ex( haystack: *const c_char, needle: *const c_char, needle_len: size_t, end: *const c_char, ) -> *const c_char;
        pub safe fn zend_objects_not_comparable(o1: *mut zval, o2: *mut zval) -> c_int;
        pub safe fn zend_objects_store_del(obj: *mut c_void);
        pub safe fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
        pub safe fn zend_std_cast_object_tostring( object: *mut zend_object, writeobj: *mut zval, type_0: c_int, ) -> zend_result;
        pub safe fn zend_string_tolower_ex(str: *mut zend_string, persistent: bool) -> *mut zend_string;
        pub safe fn zend_string_truncate( s: *mut zend_string, len: usize, persistent: bool, ) -> *mut zend_string;
        pub safe fn zend_unmangle_property_name_ex( name: *const zend_string, class_name: *mut *const c_char, prop_name: *mut *const c_char, prop_len: *mut size_t, ) -> zend_result;
        pub fn zlog_ex( function: *const c_char, line: c_int, flags: c_int, fmt: *const c_char, ... );
    }
}

/// Core API declaration isolation (round 165): canonical
/// declarations for src-defined hash/zval/error functions,
/// defined once. TU copies replaced by `use`.
pub mod core_api3 {
    unsafe extern "C" {
        pub safe fn zend_get_user_opcode_handler(opcode: uint8_t) -> user_opcode_handler_t;
        pub safe fn zend_set_user_opcode_handler( opcode: uint8_t, handler: user_opcode_handler_t, ) -> zend_result;

        pub safe fn zend_add_system_entropy( module_name: *const c_char, hook_name: *const c_char, data: *const c_void, size: size_t, ) -> zend_result;
        pub safe fn zend_append_version_info(extension: *const zend_extension);
        pub safe fn zend_get_compiled_filename() -> *mut zend_string;
        pub safe fn zend_ref_del_type_source( source_list: *mut zend_property_info_source_list, prop: *const zend_property_info, );
        pub safe fn zend_vm_set_opcode_handler(opcode: *mut zend_op);

    pub safe fn zend_mm_set_heap(new_heap: *mut zend_mm_heap) -> *mut zend_mm_heap;
    }
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uchar, c_uint, c_void};
    use php_zend_layout::{ApplyFuncArgsT, ApplyFuncArgT, ApplyFuncT, BucketCompareFuncT, CompareFuncT, CopyCtorFuncT, LlistDtorFuncT, NominalArray, NominalBucket, NominalClassEntry, NominalDtorFunc, NominalFunction, NominalIniEntry, NominalIniEntryDef, NominalObject, NominalObjectIterator, NominalReference, NominalZval, PhpStream, PhpStreamContext, PhpStreamOps, SortFuncT, SwapFuncT, ZendConstant, ZendFcallInfo, ZendFcallInfoCache, ZendGetGcBuffer, ZendLlist, ZendResource, ZendString, ZendType};
    pub type HashTable = NominalArray;
    pub type zval = NominalZval;
    pub type zend_string = ZendString;
    pub type zend_class_entry = NominalClassEntry;
    pub type zend_object = NominalObject;
    pub type zend_constant = ZendConstant<zval, zend_string, HashTable>;
    pub type dtor_func_t = NominalDtorFunc;
    pub type zend_result = c_int;
    pub type zend_long = i64;
    pub type zend_ulong = u64;
    pub type zend_expected_type = c_uint;
    pub type uint32_t = u32;
    pub type size_t = usize;
    pub type ssize_t = isize;
    pub type HashPosition = u32;
    pub type Bucket = NominalBucket;
    pub type zend_resource = ZendResource;
    pub type zend_hash_key_type = c_uint;
    pub type compare_func_t = CompareFuncT;
    pub type swap_func_t = SwapFuncT;
    pub type sort_func_t = SortFuncT<compare_func_t, swap_func_t>;
    pub type bucket_compare_func_t = BucketCompareFuncT<Bucket>;
    pub type copy_ctor_func_t = CopyCtorFuncT<zval>;
    pub type apply_func_t = ApplyFuncT<zval>;
    pub type apply_func_arg_t = ApplyFuncArgT<zval>;
    pub type apply_func_args_t = ApplyFuncArgsT<zval, php_zend_layout::ZendHashKey<zend_string>>;
    pub type zend_ini_entry = NominalIniEntry;
    pub type zend_ini_entry_def = NominalIniEntryDef;
    pub type zend_type = ZendType;
    pub type zend_fcall_info = ZendFcallInfo<zval, zend_object, HashTable>;
    pub type zend_fcall_info_cache = ZendFcallInfoCache<NominalFunction, zend_class_entry, zend_object>;
    pub type php_stream = PhpStream<zval, zend_resource, zend_string, ssize_t>;
    pub type php_stream_ops = PhpStreamOps<zval, zend_resource, zend_string, ssize_t>;
    pub type php_stream_context = PhpStreamContext<zval, zend_resource, ssize_t>;
    pub type zend_off_t = i64;
    pub type zend_reference = NominalReference;
    pub type zend_llist = ZendLlist;
    pub type llist_dtor_func_t = LlistDtorFuncT;
    pub type zend_object_iterator = NominalObjectIterator;
    pub type zend_get_gc_buffer = ZendGetGcBuffer<zval>;
    pub type zend_bool = bool;
    pub type uint8_t = u8; pub type uint16_t = u16; pub type uint64_t = u64; pub type int64_t = i64;
    pub type time_t = i64; pub type gid_t = u32; pub type uid_t = u32; pub type accel_time_t = i64;
    pub type VaList = ::core::ffi::VaList<'static>;
    pub type zend_op_array = php_zend_layout::NominalOpArray;
    pub type zend_function = php_zend_layout::NominalFunction;
    pub type zend_execute_data = php_zend_layout::NominalExecuteData;
    pub type zend_property_info = php_zend_layout::NominalPropertyInfo;
    pub type _zend_property_info = zend_property_info;
    pub type zend_class_constant = php_zend_layout::ZendClassConstant<zval, zend_string, HashTable, zend_class_entry, zend_type>;
    pub type zend_file_handle = php_zend_layout::ZendFileHandle<c_void, zend_string>;
    pub type smart_str = php_zend_layout::SmartStr<zend_string>;
    pub type php_serialize_data_t = php_zend_layout::PhpSerializeData;
    pub type php_unserialize_data_t = php_zend_layout::PhpUnserializeData;
    pub type zend_ast = php_zend_layout::ZendAst;
    pub type zend_ast_kind = c_int;
    pub type zend_attribute = php_zend_layout::ZendAttribute<zend_string, zval>;
    pub type zend_extension = php_zend_layout::NominalZendExtension<c_void, c_void>;
    pub type zend_module_entry = php_zend_layout::NominalModuleEntry;
    pub type zend_refcounted = php_zend_layout::ZendRefcounted;
    pub type zend_array = HashTable;
    pub type zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
    pub type zend_arg_info = php_zend_layout::NominalArgInfo;
    pub type zend_function_entry = php_zend_layout::NominalFunctionEntry;
    pub type rsrc_dtor_func_t = dtor_func_t;
    pub type zend_prop_purpose = c_int;
    pub type zend_internal_attribute = php_zend_layout::ZendInternalAttribute<zend_string, zval, zend_function_entry>;
    pub type zend_error_handling = php_zend_layout::ZendErrorHandling<c_void, c_void>;
    pub type zend_error_handling_t = c_int;
    pub type zend_lex_state = php_zend_layout::ZendLexState<zend_string, zend_string, zend_string, zend_string, zend_string, zend_string, zend_string, zend_string, c_void>;
    pub type zend_mm_heap = php_zend_layout::ZendMmHeap;
    pub type zend_encoding = php_zend_layout::ZendEncoding;
    pub type zend_multibyte_functions = php_zend_layout::ZendMultibyteFunctions<c_void, c_void, c_void, c_void, c_void, c_void, c_void, c_void>;
    pub type zend_gc_status = php_zend_layout::ZendGcStatus<c_void>;
    pub type zend_generator = php_zend_layout::ZendGenerator<zend_object, zend_execute_data, zval, zend_function, HashTable>;
    pub type zend_fiber = php_zend_layout::ZendFiber;
    pub type zend_fiber_context = php_zend_layout::NominalZendFiberContext<c_void, c_void, c_void>;
    pub type zend_fiber_stack = php_zend_layout::ZendFiberStack;
    pub type zend_fiber_transfer = php_zend_layout::ZendFiberTransfer<zend_object, zval>;
    pub type zend_fiber_coroutine = c_void;
    pub type zend_script = php_zend_layout::ZendScript<zend_string, zend_op_array, HashTable>;
    pub type zend_arena = php_zend_layout::ZendArena;
    pub type _zend_arena = zend_arena;
    pub type zend_op = php_zend_layout::NominalOp;
    pub type znode = c_void; pub type znode_op = c_void;
    pub type zend_call_stack = php_zend_layout::ZendCallStack;
    pub type zend_objects_store = php_zend_layout::ZendObjectsStore<zend_object>;
    pub type zend_ptr_stack = php_zend_layout::ZendPtrStack;
    pub type zend_stack = php_zend_layout::ZendStack;
    pub type zend_utility_values = php_zend_layout::ZendUtilityValues;
    pub type zend_cpu_feature = c_int;
    pub type zend_lazy_object_flags_t = c_uint;
    pub type user_opcode_handler_t = php_zend_layout::OptRustFn1<*mut zend_execute_data, c_int>;
    pub type llist_apply_func_t = php_zend_layout::OptRustFn1<*mut c_void, ()>;
    pub type llist_apply_with_arg_func_t = php_zend_layout::OptRustFn2<*mut c_void, *mut c_void, ()>;
    pub type llist_compare_func_t = php_zend_layout::OptRustFn2<*const c_void, *const c_void, c_int>;
    pub type zend_llist_position = *mut c_void;
    pub type zend_auto_global_callback = php_zend_layout::ZendAutoGlobalCallback<zend_string>;
    pub type zend_observer_fcall_begin_handler = php_zend_layout::ZendObserverFcallBeginHandler<zend_execute_data>;
    pub type zend_observer_fcall_end_handler = php_zend_layout::ZendObserverFcallEndHandler<zend_execute_data, zval>;
    pub type zend_observer_fcall_init = php_zend_layout::ZendObserverFcallInit<zend_execute_data, zend_observer_fcall_begin_handler>;
    pub type zend_observer_class_linked_cb = php_zend_layout::ZendObserverClassLinkedCb<zend_class_entry, zend_string>;
    pub type zend_observer_function_declared_cb = php_zend_layout::ZendObserverFunctionDeclaredCb<zend_op_array, zend_string>;
    pub type zend_observer_fiber_destroy_handler = php_zend_layout::ZendObserverFiberDestroyHandler<zend_fiber_context>;
    pub type zend_observer_fiber_init_handler = php_zend_layout::ZendObserverFiberInitHandler<zend_fiber_context>;
    pub type zend_observer_fiber_switch_handler = php_zend_layout::ZendObserverFiberSwitchHandler<zend_fiber_context>;
    pub type zend_ini_parser_cb_t = php_zend_layout::ZendIniParserCbT<zval>;
    pub type zend_optimizer_pass_t = php_zend_layout::ZendOptimizerPassT<zend_script>;
    pub type zend_persistent_script = php_zend_layout::ZendPersistentScript<zend_script, zend_string, HashTable, HashTable, HashTable>;
    pub type zend_error_info = php_zend_layout::ZendErrorInfo<zend_string>;
    pub type zend_ssa = php_zend_layout::ZendSsa<zend_ssa_var, zend_ssa_op, zend_basic_block, zend_cfg, zend_ssa_var_info>;
    pub type zend_ssa_op = php_zend_layout::ZendSsaOp;
    pub type zend_basic_block = php_zend_layout::ZendBasicBlock;
    pub type zend_cfg = php_zend_layout::ZendCfg<zend_basic_block>;
    pub type zend_call_info = php_zend_layout::ZendCallInfo<zend_function, zend_op_array, zend_ssa_var, zend_ssa_var_info>;
    pub type zend_func_info = php_zend_layout::ZendFuncInfo<zend_function, zend_op_array, zend_ssa_var>;
    pub type zend_call_graph = c_void;
    pub type zend_bitset = *mut usize;
    pub type zend_ssa_var = php_zend_layout::ZendSsaVar<zend_ssa_var_info>;
    pub type zend_ssa_var_info = php_zend_layout::ZendSsaVarInfo<zend_class_entry, zend_ssa_range>;
    pub type zend_ssa_range = php_zend_layout::ZendSsaRange;
    pub type zend_property_info_source_list = php_zend_layout::NominalPropertyInfoSourceList;
    pub type zend_property_hook_kind = c_int;
    pub type php_stream_filter = php_zend_layout::PhpStreamFilter<zval, zend_string, php_stream, c_void>;
    pub type php_stream_filter_ops = php_zend_layout::PhpStreamFilterOps<zval, zend_string, php_stream, php_stream_filter>;
    pub type php_stream_filter_chain = php_zend_layout::PhpStreamFilterChain<php_stream, php_stream_filter, c_void, c_void>;
    pub type php_stream_wrapper = php_zend_layout::PhpStreamWrapper<php_stream_wrapper_ops, c_void, c_void, c_void>;
    pub type php_stream_wrapper_ops = php_zend_layout::PhpStreamWrapperOps<zval, zend_resource, zend_string, ssize_t>;
    pub type php_stream_statbuf = php_zend_layout::PhpStreamStatbuf;
    pub type php_socket_t = c_int;
    pub type FILE = c_void;
    pub type php_hash_ops = php_zend_layout::PhpHashOps<c_void, c_void, c_void, c_void, c_void, c_void>;
    pub type php_hashcontext_object = php_zend_layout::NominalPhpHashcontextObject<c_void, c_void, c_void>;
    pub type hash_spec_result = c_int;
    pub type php_json_encoder = c_void;
    pub type php_ini_builder = php_zend_layout::PhpIniBuilder;
    pub type php_date_obj = c_void;
    pub type php_random_algo = php_zend_layout::PhpRandomAlgo<zval, zend_class_entry>;
    pub type zend_random_bytes_insecure_state = php_zend_layout::ZendRandomBytesInsecureState<u64>;
    pub type zend_mb_regex_globals = php_zend_layout::ZendMbRegexGlobals;
    pub type mbfl_encoding = c_void;
    pub type php_case_mode = c_int;
    pub type php_uri = php_zend_layout::PhpUri<zval>;
    pub type php_uri_parser = php_zend_layout::PhpUriParser<c_void, c_void, c_void, c_void>;
    pub type php_uri_component_read_mode = c_int;
    pub type php_glob_t = php_zend_layout::PhpGlob<c_void, c_void>;
    pub type php_socket = php_zend_layout::PhpSocket<zend_object, zend_string, c_void>;
    pub type sockaddr_in6 = c_void;
    pub type sigaction = c_void;
    pub type zend_utility_functions = c_void;
    pub type zend_string_init_interned_func_t = php_zend_layout::ZendStringInitInternedFuncT<zend_string>;
    pub type zend_string_init_existing_interned_func_t = php_zend_layout::ZendStringInitExistingInternedFuncT<zend_string>;
    pub type zend_new_interned_string_func_t = php_zend_layout::ZendNewInternedStringFuncT<zend_string>;
    pub type zend_mm_handlers = c_void;
    pub type php_dom_libxml_ns_mapper = php_zend_layout::PhpDomLibxmlNsMapper<c_void, c_void>;
    pub type php_dom_in_scope_ns = php_zend_layout::PhpDomInScopeNs<c_void>;
    pub type php_dom_private_data = php_zend_layout::PhpDomPrivateData<dom_object, php_dom_libxml_ns_mapper, c_void>;
    pub type php_dom_ns_magic_token = php_zend_layout::PhpDomNsMagicToken;
    pub type dom_object = zend_object;
    pub type xmlNode = c_void; pub type xmlNsPtr = *mut c_void; pub type xmlChar = u8;
    pub type xmlXPathContextPtr = *mut c_void; pub type xmlXPathParserContextPtr = *mut c_void;
    pub type php_dom_xpath_callbacks = php_zend_layout::PhpDomXpathCallbacks<zval, zend_object>;
    pub type php_dom_xpath_register_func_ctx_alias = php_zend_layout::PhpDomXpathCallbacksRegisterFuncCtx<zval>;
    pub type php_dom_xpath_callbacks_proxy_factory = php_zend_layout::PhpDomXpathCallbacksProxyFactory<zval, zend_object, zend_string, php_dom_xpath_callbacks>;
    pub type php_dom_xpath_callbacks_register_func_ctx = php_dom_xpath_register_func_ctx_alias;
    pub type php_dom_xpath_callback_name_validation = php_zend_layout::PhpDomXpathCallbacksRegisterFuncCtx<zval>;
    pub type php_dom_xpath_nodeset_evaluation_mode = c_int;
    pub type pdo_driver_t = c_void;
    pub type pdo_stmt_t = php_zend_layout::NominalPdoStmt<c_void, c_void, c_void, c_void, c_void, c_void, c_void>;
    pub type pdo_dbh_t = php_zend_layout::NominalPdoDbh<c_void, c_void, c_void, c_void, c_void, c_void, c_void, c_void>;
    pub type MY_MYSQL = c_void; pub type MY_STMT = c_void; pub type MYSQLND_RES = c_void;
    pub type MYSQLI_WARNING = c_void; pub type MYSQLND_CONN_DATA = c_void;
    pub type php_curl = c_void; pub type php_event_http_cb_t = c_void; pub type php_mb_encoding_handler_info_t = c_void;
    pub type php_imagick_file_t = c_void; pub type php_imagick_object = php_zend_layout::PhpImagickObject<zend_object, c_void>;
    pub type php_imagick_rw_result_t = c_int; pub type php_imagick_class_type_t = c_int; pub type ImagickOperationType = c_int;
    pub type PointInfo = c_void;
    pub type php_json_parser = c_void; pub type php_json_parser_methods = c_void; pub type php_json_error_code = c_int;
    pub type php_openssl_libctx = c_void; pub type php_x509_request = c_void;
    pub type BIO = c_void; pub type X509_REQ = c_void; pub type CMS_ContentInfo = c_void; pub type CONF = c_void;
    pub type EVP_PKEY = c_void; pub type PKCS7 = c_void; pub type stack_st_X509_INFO = c_void;
    pub type pcre2_code_8 = c_void; pub type pcre2_compile_context_8 = c_void; pub type pcre2_general_context_8 = c_void;
    pub type pcre2_match_context_8 = c_void; pub type pcre2_match_data_8 = c_void; pub type pcre2_jit_stack_8 = c_void;
    pub type PCRE2_SPTR8 = *const u8; pub type PCRE2_UCHAR8 = u8; pub type pcre_cache_entry = c_void; pub type php_pcre2_jit_callback = c_void;
    pub type php_random_fallback_seed_state = c_void; pub type php_random_status_state_xoshiro256starstar = c_void;
    pub type zend_ffi_dcl = c_void; pub type zend_ffi_val = c_void;
    pub type XML_Parser = *mut c_void; pub type XML_Char = c_char; pub type XML_Memory_Handling_Suite = c_void;
    pub type XML_CharacterDataHandler = c_void; pub type XML_DefaultHandler = c_void; pub type XML_StartElementHandler = c_void;
    pub type XML_EndElementHandler = c_void; pub type XML_ExternalEntityRefHandler = c_void; pub type XML_NotationDeclHandler = c_void;
    pub type XML_ProcessingInstructionHandler = c_void; pub type XML_StartNamespaceDeclHandler = c_void;
    pub type XML_EndNamespaceDeclHandler = c_void; pub type XML_UnparsedEntityDeclHandler = c_void;
    pub type zip_stat = c_void; pub type ze_zip_object = c_void; pub type zip_flags_t = c_uint; pub type php_zip_archive = c_void;
    unsafe extern "C" {
        pub safe fn _femalloc(size: size_t) -> *mut c_void;
        pub safe fn _safe_femalloc( nmemb: size_t, size: size_t, offset: size_t, ) -> *mut c_void;
        pub safe fn _safe_ferealloc( ptr: *mut c_void, nmemb: size_t, size: size_t, offset: size_t, ) -> *mut c_void;
        pub safe fn _safe_malloc( nmemb: size_t, size: size_t, offset: size_t, ) -> *mut c_void;
        pub safe fn _safe_realloc( ptr: *mut c_void, nmemb: size_t, size: size_t, offset: size_t, ) -> *mut c_void;
        pub safe fn _zend_fnew_array(size: uint32_t) -> *mut HashTable;
        pub safe fn _zend_fnew_array_0() -> *mut HashTable;
        pub safe fn _zend_handle_numeric_str_ex( key: *const c_char, length: usize, idx: *mut zend_ulong, ) -> bool;
        pub safe fn add_property_long_ex( arg: *mut zval, key: *const c_char, key_len: size_t, l: zend_long, );
        pub safe fn add_property_string_ex( arg: *mut zval, key: *const c_char, key_len: size_t, str: *const c_char, );
        pub safe fn php_base64_decode_ex(_: *const c_uchar, _: size_t, _: bool) -> *mut zend_string;
        pub safe fn php_base64_encode_ex( _: *const c_uchar, _: size_t, flags: zend_long, ) -> *mut zend_string;
        pub safe fn php_crypt( password: *const c_char, pass_len: c_int, salt: *const c_char, salt_len: c_int, quiet: bool, ) -> *mut zend_string;
        pub safe fn php_escape_html_entities_ex( old: *const c_uchar, oldlen: size_t, all: c_int, flags: c_int, hint_charset: *const c_char, double_encode: bool, quiet: bool, ) -> *mut zend_string;
        pub safe fn php_format_date( format: *const c_char, format_len: size_t, ts: time_t, localtime: bool, ) -> *mut zend_string;
        pub safe fn php_hash_copy( ops: *const c_void, orig_context: *const c_void, dest_context: *mut c_void, ) -> zend_result;
        pub safe fn php_hash_serialize( context: *const php_hashcontext_object, magic: *mut zend_long, zv: *mut zval, ) -> hash_spec_result;
        pub safe fn php_hash_unserialize( context: *mut php_hashcontext_object, magic: zend_long, zv: *const zval, ) -> hash_spec_result;
        pub safe fn php_header() -> bool;
        pub safe fn php_le_stream_context() -> c_int;
        pub safe fn php_pdo_get_exception() -> *mut zend_class_entry;
        pub safe fn php_random_bytes( bytes: *mut c_void, size: size_t, should_throw: bool, ) -> zend_result;
        pub safe fn php_random_generate_fallback_seed() -> uint64_t;
        pub safe fn php_raw_url_decode(str: *mut c_char, len: size_t) -> size_t;
        pub safe fn php_register_extensions(modules: *mut *mut c_void, count: c_int) -> c_int;
        pub safe fn php_time() -> time_t;
        pub safe fn php_uri_get_parser(uri_parser_name: *mut zend_string) -> *const php_uri_parser;
        pub safe fn php_url_decode(str: *mut c_char, len: size_t) -> size_t;
        pub safe fn php_url_scanner_add_var( name: *const c_char, name_len: size_t, value: *const c_char, value_len: size_t, encode: bool, ) -> zend_result;
        pub safe fn php_url_scanner_reset_vars() -> zend_result;
        pub safe fn rc_dtor_func(p: *mut zend_refcounted);
        pub fn zend_accel_error(type_0: c_int, format: *const c_char, ...);
        // zend_shared_alloc.h (SHM_PROTECT / // SHM_UNPROTECT, ZendAccelerator.h:357-370). fn zend_accel_shared_protect(protected: bool);
        pub safe fn zend_add_attribute( attributes: *mut *mut HashTable, name: *mut zend_string, argc: uint32_t, flags: uint32_t, offset: uint32_t, lineno: uint32_t, ) -> *mut zend_attribute;
        pub safe fn zend_call_known_function( fn_0: *mut zend_function, object: *mut zend_object, called_scope: *mut zend_class_entry, retval_ptr: *mut zval, param_count: uint32_t, params: *mut zval, named_params: *mut HashTable, );
        pub safe fn zend_call_method( object: *mut zend_object, obj_ce: *mut zend_class_entry, fn_proxy: *mut *mut zend_function, function_name: *const c_char, function_name_len: size_t, retval: *mut zval, param_count: uint32_t, arg1: *mut zval, arg2: *mut zval, ) -> *mut zval;
        pub safe fn zend_check_protected(ce: *const zend_class_entry, scope: *const zend_class_entry) -> bool;
        pub static mut zend_printf: Option<unsafe extern "C" fn(*const c_char, ...) -> size_t>;
        pub static mut zend_fopen: php_zend_layout::OptRustFn2<*mut zend_string, *mut *mut zend_string, *mut php_zend_layout::IoFile>;
        pub fn zend_cpu_supports_avx2() -> c_int;
        pub fn zend_cpu_supports_avx512() -> c_int;
        pub fn zend_cpu_supports_avx512_vbmi() -> c_int;
        pub fn zend_cpu_supports_ssse3() -> c_int;
        pub safe fn zend_declare_class_constant_ex( ce: *mut zend_class_entry, name: *mut zend_string, value: *mut zval, access_type: c_int, doc_comment: *mut zend_string, ) -> *mut zend_class_constant;
        pub safe fn zend_dval_to_lval_slow(d: f64) -> zend_long;
        pub safe fn zend_fcall_info_init( callable: *mut zval, check_flags: uint32_t, fci: *mut zend_fcall_info, fcc: *mut zend_fcall_info_cache, callable_name: *mut *mut zend_string, error: *mut *mut c_char, ) -> zend_result;
        pub safe fn zend_flf_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: u32) -> bool;
        pub safe fn zend_flf_parse_arg_long_slow( arg: *const zval, dest: *mut zend_long, arg_num: u32, ) -> bool;
        pub safe fn zend_flf_parse_arg_str_slow( arg: *mut zval, dest: *mut *mut zend_string, arg_num: uint32_t, ) -> bool;
        pub safe fn zend_get_property_info_for_slot_slow( obj: *mut zend_object, slot: *mut zval, ) -> *mut zend_property_info;
        pub safe fn zend_get_type_by_const(type_0: c_int) -> *const c_char;
        pub safe fn zend_incompatible_double_to_long_error(d: c_double);
        pub safe fn zend_is_iterable(iterable: *const zval) -> bool;
        pub safe fn zend_jit_check_support() -> c_int;
        pub safe fn zend_lazy_object_get_properties(object: *mut zend_object) -> *mut HashTable;
        pub safe fn zend_lazy_object_get_property_info_for_slot( obj: *mut zend_object, slot: *mut zval, ) -> *mut zend_property_info;
        pub safe fn zend_nan_coerced_to_type_warning(type_0: uint8_t);
        pub safe fn zend_oob_double_to_long_error(d: f64);
        pub safe fn zend_parse_arg_bool_slow(arg: *const zval, dest: *mut bool, arg_num: u32) -> bool;
        pub safe fn zend_parse_arg_double_slow( arg: *const zval, dest: *mut c_double, arg_num: u32, ) -> bool;
        pub safe fn zend_parse_arg_long_slow( arg: *const zval, dest: *mut zend_long, arg_num: uint32_t, ) -> bool;
        pub safe fn zend_parse_arg_number_slow(arg: *mut zval, dest: *mut *mut zval, arg_num: uint32_t) -> bool;
        pub safe fn zend_parse_arg_str_or_long_slow( arg: *mut zval, dest_str: *mut *mut zend_string, dest_long: *mut zend_long, arg_num: u32, ) -> bool;
        pub safe fn zend_parse_arg_str_slow(arg: *mut zval, dest: *mut *mut zend_string, arg_num: u32) -> bool;
        pub safe fn zend_separate_class_constants_table( class_type: *mut zend_class_entry, ) -> *mut HashTable;
        pub safe fn zend_sort( base: *mut c_void, nmemb: size_t, siz: size_t, cmp: compare_func_t, swp: swap_func_t, );
        pub safe fn zend_try_assign_typed_ref_arr( ref_0: *mut zend_reference, arr: *mut zend_array, ) -> zend_result;
        pub safe fn zend_visibility_string(fn_flags: uint32_t) -> *mut c_char;
        pub safe fn zend_vm_stack_extend(size: usize) -> *mut c_void;
    }
}

/// XML/Xdebug declaration isolation (round 166): canonical
/// declarations defined once; TU copies replaced by `use`.
pub mod decl2 {
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uchar, c_uint, c_void};
    pub type size_t = usize; pub type ssize_t = isize;
    pub type uint8_t = u8; pub type uint16_t = u16; pub type uint32_t = u32; pub type uint64_t = u64; pub type int64_t = i64; pub type int8_t = i8; pub type uintptr_t = usize;
    pub type VaList = ::core::ffi::VaList<'static>;
    pub type c_ulong = u64; pub type FILE = c_void; pub type UConverter = c_void; pub type UChar = u16;
    pub type HashTable = php_zend_layout::NominalArray;
    pub type OptRustFn2 = c_void;
    pub type OptRustFn3 = c_void;
    pub type _xdebug_branch_info = c_void;
    pub type _xdebug_xml_attribute = php_zend_layout::XdebugXmlAttribute;
    pub type _xdebug_xml_text_node = php_zend_layout::XdebugXmlTextNode;
    pub type _xmlAttr = php_xml_layout::XmlAttr<_xmlDoc>;
    pub type _xmlBuffer = c_void;
    pub type _xmlDict = php_xml_layout::XmlDict;
    pub type _xmlDoc = php_xml_layout::XmlDoc<_xmlDict>;
    pub type _xmlDtd = php_xml_layout::XmlDtd<_xmlNode, _xmlDoc>;
    pub type _xmlNode = php_xml_layout::XmlNode<_xmlDoc, _xmlAttr>;
    pub type _xmlRelaxNG = c_void;
    pub type _xmlRelaxNGParserCtxt = c_void;
    pub type _xmlSAXHandler = php_xml_layout::Xmlsaxhandler<internalSubsetSAXFunc, isStandaloneSAXFunc, hasInternalSubsetSAXFunc, hasExternalSubsetSAXFunc, resolveEntitySAXFunc, getEntitySAXFunc, entityDeclSAXFunc, notationDeclSAXFunc, attributeDeclSAXFunc, elementDeclSAXFunc, unparsedEntityDeclSAXFunc, setDocumentLocatorSAXFunc, startDocumentSAXFunc, endDocumentSAXFunc, startElementSAXFunc, endElementSAXFunc, referenceSAXFunc, charactersSAXFunc, ignorableWhitespaceSAXFunc, processingInstructionSAXFunc, commentSAXFunc, warningSAXFunc, errorSAXFunc, fatalErrorSAXFunc, getParameterEntitySAXFunc, cdataBlockSAXFunc, externalSubsetSAXFunc, startElementNsSAX2Func, endElementNsSAX2Func, xmlStructuredErrorFunc>;
    pub type _xmlTextReader = c_void;
    pub type _xmlXPathContext = c_void;
    pub type attributeDeclSAXFunc = php_zend_layout::AttributeDeclSAXFunc<xmlChar, xmlEnumerationPtr>;
    pub type cdataBlockSAXFunc = php_zend_layout::CdataBlockSAXFunc<xmlChar>;
    pub type charactersSAXFunc = php_zend_layout::CharactersSAXFunc<xmlChar>;
    pub type commentSAXFunc = php_zend_layout::CommentSAXFunc<xmlChar>;
    pub type elementDeclSAXFunc = php_zend_layout::ElementDeclSAXFunc<xmlChar, xmlElementContentPtr>;
    pub type endDocumentSAXFunc = php_zend_layout::EndDocumentSAXFunc;
    pub type endElementNsSAX2Func = php_zend_layout::EndElementNsSAX2Func<xmlChar>;
    pub type endElementSAXFunc = php_zend_layout::EndElementSAXFunc<xmlChar>;
    pub type entityDeclSAXFunc = php_zend_layout::EntityDeclSAXFunc<xmlChar>;
    pub type errorSAXFunc = php_zend_layout::ErrorSAXFunc;
    pub type externalSubsetSAXFunc = php_zend_layout::ExternalSubsetSAXFunc<xmlChar>;
    pub type fatalErrorSAXFunc = php_zend_layout::FatalErrorSAXFunc;
    pub type function_stack_entry = c_void;
    pub type getEntitySAXFunc = php_zend_layout::GetEntitySAXFunc<xmlChar, xmlEntityPtr>;
    pub type getParameterEntitySAXFunc = php_zend_layout::GetParameterEntitySAXFunc<xmlChar, xmlEntityPtr>;
    pub type hasExternalSubsetSAXFunc = php_zend_layout::HasExternalSubsetSAXFunc;
    pub type hasInternalSubsetSAXFunc = php_zend_layout::HasInternalSubsetSAXFunc;
    pub type iconv_t = *mut ::core::ffi::c_void;
    pub type ignorableWhitespaceSAXFunc = php_zend_layout::IgnorableWhitespaceSAXFunc<xmlChar>;
    pub type internalSubsetSAXFunc = php_zend_layout::InternalSubsetSAXFunc<xmlChar>;
    pub type isStandaloneSAXFunc = php_zend_layout::IsStandaloneSAXFunc;
    pub type notationDeclSAXFunc = php_zend_layout::NotationDeclSAXFunc<xmlChar>;
    pub type processingInstructionSAXFunc = php_zend_layout::ProcessingInstructionSAXFunc<xmlChar>;
    pub type referenceSAXFunc = php_zend_layout::ReferenceSAXFunc<xmlChar>;
    pub type resolveEntitySAXFunc = php_zend_layout::ResolveEntitySAXFunc<xmlChar, xmlParserInputPtr>;
    pub type setDocumentLocatorSAXFunc = php_zend_layout::SetDocumentLocatorSAXFunc<xmlSAXLocatorPtr>;
    pub type startDocumentSAXFunc = php_zend_layout::StartDocumentSAXFunc;
    pub type startElementNsSAX2Func = php_zend_layout::StartElementNsSAX2Func<xmlChar>;
    pub type startElementSAXFunc = php_zend_layout::StartElementSAXFunc<xmlChar>;
    pub type uconv_t = php_zend_layout::Uconv<UConverter, UChar>;
    pub type unparsedEntityDeclSAXFunc = php_zend_layout::UnparsedEntityDeclSAXFunc<xmlChar>;
    pub type user_opcode_handler_t = php_zend_layout::UserOpcodeHandlerT<zend_execute_data>;
    pub type warningSAXFunc = php_zend_layout::WarningSAXFunc;
    pub type xdebug_branch_info = _xdebug_branch_info;
    pub type xdebug_coverage_function = c_void;
    pub type xdebug_coverage_globals_t = c_void;
    pub type xdebug_func = php_zend_layout::XdebugFunc<zend_string>;
    pub type xdebug_hash = php_zend_layout::XdebugHash<xdebug_llist>;
    pub type xdebug_hash_element = php_zend_layout::XdebugHashElement<xdebug_hash_key>;
    pub type xdebug_hash_key = c_void;
    pub type xdebug_library_globals_t = php_zend_layout::XdebugLibraryGlobals<zval, HashTable, zend_execute_data, FILE, xdebug_hash, xdebug_llist, xdebug_path_maps, function_stack_entry, user_opcode_handler_t>;
    pub type xdebug_llist = php_zend_layout::XdebugLlist<xdebug_llist_element>;
    pub type xdebug_llist_element = php_zend_layout::XdebugLlistElement;
    pub type xdebug_path_map_range = c_void;
    pub type xdebug_path_mapping = c_void;
    pub type xdebug_path_maps = php_zend_layout::XdebugPathMaps<xdebug_hash>;
    pub type xdebug_set = php_zend_layout::XdebugSet;
    pub type xdebug_str = php_zend_layout::XdebugStr;
    pub type xdebug_xml_node = php_zend_layout::XdebugXmlNode<_xdebug_xml_text_node, _xdebug_xml_attribute>;
    pub type xmlAttr = php_xml_layout::XmlAttr<_xmlDoc>;
    pub type xmlAttrPtr = *mut xmlAttr;
    pub type xmlAutomata = php_xml_layout::Xmlautomata;
    pub type xmlAutomataPtr = *mut xmlAutomata;
    pub type xmlAutomataState = php_xml_layout::Xmlautomatastate;
    pub type xmlAutomataStatePtr = *mut xmlAutomataState;
    pub type xmlBuf = php_xml_layout::Xmlbuf;
    pub type xmlBufPtr = *mut xmlBuf;
    pub type xmlBuffer = _xmlBuffer;
    pub type xmlBufferPtr = *mut xmlBuffer;
    pub type xmlC14NIsVisibleCallback = c_void;
    pub type xmlChar = ::core::ffi::c_uchar;
    pub type xmlCharEncoding = ::core::ffi::c_int;
    pub type xmlCharEncodingHandler = php_xml_layout::Xmlcharencodinghandler<xmlCharEncodingInputFunc, xmlCharEncodingOutputFunc, iconv_t, uconv_t>;
    pub type xmlCharEncodingHandlerPtr = *mut xmlCharEncodingHandler;
    pub type xmlCharEncodingInputFunc = php_zend_layout::XmlCharEncodingInputFunc;
    pub type xmlCharEncodingOutputFunc = php_zend_layout::XmlCharEncodingOutputFunc;
    pub type xmlDOMWrapCtxtPtr = c_void;
    pub type xmlDict = php_xml_layout::XmlDict;
    pub type xmlDictPtr = *mut xmlDict;
    pub type xmlDoc = php_xml_layout::XmlDoc<_xmlDict>;
    pub type xmlDocPtr = *mut xmlDoc;
    pub type xmlDtd = php_xml_layout::XmlDtd<_xmlNode, _xmlDoc>;
    pub type xmlDtdPtr = *mut xmlDtd;
    pub type xmlElementContent = php_xml_layout::Xmlelementcontent<xmlElementContentType, xmlElementContentOccur, xmlChar>;
    pub type xmlElementContentOccur = ::core::ffi::c_uint;
    pub type xmlElementContentPtr = *mut xmlElementContent;
    pub type xmlElementContentType = ::core::ffi::c_uint;
    pub type xmlElementType = ::core::ffi::c_uint;
    pub type xmlEntity = php_xml_layout::Xmlentity<xmlElementType, xmlChar, _xmlNode, _xmlDtd, _xmlDoc, xmlEntityType>;
    pub type xmlEntityPtr = *mut xmlEntity;
    pub type xmlEntityType = ::core::ffi::c_uint;
    pub type xmlEnumeration = php_xml_layout::Xmlenumeration<xmlChar>;
    pub type xmlEnumerationPtr = *mut xmlEnumeration;
    pub type xmlError = php_xml_layout::Xmlerror<xmlErrorLevel>;
    pub type xmlErrorLevel = ::core::ffi::c_uint;
    pub type xmlErrorPtr = *mut xmlError;
    pub type xmlExternalEntityLoader = c_void;
    pub type xmlGenericErrorFunc = php_zend_layout::XmlGenericErrorFunc;
    pub type xmlHashDeallocator = c_void;
    pub type xmlHashScanner = php_zend_layout::XmlHashScanner<xmlChar>;
    pub type xmlHashTable = php_xml_layout::Xmlhashtable;
    pub type xmlHashTablePtr = *mut xmlHashTable;
    pub type xmlIDPtr = c_void;
    pub type xmlInputCloseCallback = php_zend_layout::XmlInputCloseCallback;
    pub type xmlInputReadCallback = php_zend_layout::XmlInputReadCallback;
    pub type xmlNode = php_xml_layout::XmlNode<_xmlDoc, _xmlAttr>;
    pub type xmlNodePtr = *mut xmlNode;
    pub type xmlNodeSet = php_xml_layout::Xmlnodeset<xmlNodePtr>;
    pub type xmlNodeSetPtr = *mut xmlNodeSet;
    pub type xmlNs = php_xml_layout::XmlNs<_xmlDoc>;
    pub type xmlNsPtr = *mut xmlNs;
    pub type xmlOutputBuffer = php_xml_layout::Xmloutputbuffer<xmlOutputWriteCallback, xmlOutputCloseCallback, xmlCharEncodingHandlerPtr, xmlBufPtr>;
    pub type xmlOutputBufferCreateFilenameFunc = c_void;
    pub type xmlOutputBufferPtr = *mut xmlOutputBuffer;
    pub type xmlOutputCloseCallback = php_zend_layout::XmlOutputCloseCallback;
    pub type xmlOutputWriteCallback = php_zend_layout::XmlOutputWriteCallback;
    pub type xmlParserCtxt = php_xml_layout::Xmlparserctxt<_xmlSAXHandler, xmlDocPtr, xmlChar, xmlParserInputPtr, xmlNodePtr, xmlParserNodeInfoSeq, xmlValidCtxt, xmlParserInputState, xmlDictPtr, xmlStartTag, xmlHashTablePtr, xmlAttrPtr, xmlError, xmlParserMode, xmlParserNodeInfo>;
    pub type xmlParserCtxtPtr = *mut xmlParserCtxt;
    pub type xmlParserInput = php_xml_layout::Xmlparserinput<xmlParserInputBufferPtr, xmlChar, xmlParserInputDeallocate, xmlEntityPtr>;
    pub type xmlParserInputBuffer = php_xml_layout::Xmlparserinputbuffer<xmlInputReadCallback, xmlInputCloseCallback, xmlCharEncodingHandlerPtr, xmlBufPtr>;
    pub type xmlParserInputBufferCreateFilenameFunc = c_void;
    pub type xmlParserInputBufferPtr = *mut xmlParserInputBuffer;
    pub type xmlParserInputDeallocate = php_zend_layout::XmlParserInputDeallocate<xmlChar>;
    pub type xmlParserInputPtr = *mut xmlParserInput;
    pub type xmlParserInputState = ::core::ffi::c_int;
    pub type xmlParserMode = ::core::ffi::c_uint;
    pub type xmlParserNodeInfo = php_xml_layout::Xmlparsernodeinfo<_xmlNode>;
    pub type xmlParserNodeInfoSeq = php_xml_layout::Xmlparsernodeinfoseq<xmlParserNodeInfo>;
    pub type xmlRelaxNG = _xmlRelaxNG;
    pub type xmlRelaxNGParserCtxt = _xmlRelaxNGParserCtxt;
    pub type xmlRelaxNGParserCtxtPtr = *mut xmlRelaxNGParserCtxt;
    pub type xmlRelaxNGPtr = *mut xmlRelaxNG;
    pub type xmlRelaxNGValidCtxtPtr = c_void;
    pub type xmlRelaxNGValidityErrorFunc = php_zend_layout::XmlRelaxNGValidityErrorFunc;
    pub type xmlRelaxNGValidityWarningFunc = php_zend_layout::XmlRelaxNGValidityWarningFunc;
    pub type xmlSAXHandler = php_xml_layout::Xmlsaxhandler<internalSubsetSAXFunc, isStandaloneSAXFunc, hasInternalSubsetSAXFunc, hasExternalSubsetSAXFunc, resolveEntitySAXFunc, getEntitySAXFunc, entityDeclSAXFunc, notationDeclSAXFunc, attributeDeclSAXFunc, elementDeclSAXFunc, unparsedEntityDeclSAXFunc, setDocumentLocatorSAXFunc, startDocumentSAXFunc, endDocumentSAXFunc, startElementSAXFunc, endElementSAXFunc, referenceSAXFunc, charactersSAXFunc, ignorableWhitespaceSAXFunc, processingInstructionSAXFunc, commentSAXFunc, warningSAXFunc, errorSAXFunc, fatalErrorSAXFunc, getParameterEntitySAXFunc, cdataBlockSAXFunc, externalSubsetSAXFunc, startElementNsSAX2Func, endElementNsSAX2Func, xmlStructuredErrorFunc>;
    pub type xmlSAXHandlerPtr = *mut xmlSAXHandler;
    pub type xmlSAXLocator = php_xml_layout::Xmlsaxlocator<xmlChar>;
    pub type xmlSAXLocatorPtr = *mut xmlSAXLocator;
    pub type xmlSaveCtxt = php_zend_layout::Xmlsavectxt;
    pub type xmlSaveCtxtPtr = *mut xmlSaveCtxt;
    pub type xmlSchemaParserCtxtPtr = c_void;
    pub type xmlSchemaPtr = c_void;
    pub type xmlSchemaValidCtxtPtr = c_void;
    pub type xmlSchemaValidityErrorFunc = c_void;
    pub type xmlSchemaValidityWarningFunc = c_void;
    pub type xmlStartTag = php_xml_layout::Xmlstarttag;
    pub type xmlStructuredErrorFunc = php_zend_layout::XmlStructuredErrorFunc<xmlErrorPtr>;
    pub type xmlTextReader = _xmlTextReader;
    pub type xmlTextReaderPtr = *mut xmlTextReader;
    pub type xmlTextWriterPtr = c_void;
    pub type xmlURI = php_zend_layout::Xmluri;
    pub type xmlURIPtr = *mut xmlURI;
    pub type xmlValidCtxt = php_xml_layout::Xmlvalidctxt<xmlValidityErrorFunc, xmlValidityWarningFunc, xmlNodePtr, xmlDocPtr, xmlValidState, xmlAutomataPtr, xmlAutomataStatePtr>;
    pub type xmlValidCtxtPtr = *mut xmlValidCtxt;
    pub type xmlValidState = php_xml_layout::Xmlvalidstate;
    pub type xmlValidityErrorFunc = php_zend_layout::XmlValidityErrorFunc;
    pub type xmlValidityWarningFunc = php_zend_layout::XmlValidityWarningFunc;
    pub type xmlXPathCompExpr = php_xml_layout::Xmlxpathcompexpr;
    pub type xmlXPathCompExprPtr = *mut xmlXPathCompExpr;
    pub type xmlXPathContext = _xmlXPathContext;
    pub type xmlXPathContextPtr = *mut xmlXPathContext;
    pub type xmlXPathFunction = php_zend_layout::XmlXPathFunction<xmlXPathParserContextPtr>;
    pub type xmlXPathObject = php_xml_layout::Xmlxpathobject<xmlXPathObjectType, xmlNodeSetPtr, xmlChar>;
    pub type xmlXPathObjectPtr = *mut xmlXPathObject;
    pub type xmlXPathObjectType = ::core::ffi::c_uint;
    pub type xmlXPathParserContext = php_xml_layout::Xmlxpathparsercontext<xmlChar, xmlXPathContextPtr, xmlXPathObjectPtr, xmlXPathCompExprPtr, xmlNodePtr>;
    pub type xmlXPathParserContextPtr = *mut xmlXPathParserContext;
    pub type zend_execute_data = php_zend_layout::NominalExecuteData;
    pub type zend_op_array = php_zend_layout::NominalOpArray;
    pub type zend_string = php_zend_layout::ZendString;
    pub type zval = php_zend_layout::NominalZval;
    unsafe extern "C" {
        pub safe fn xdebug_hash_add_or_update( h: *mut xdebug_hash, str_key: *const c_char, str_key_len: c_uint, num_key: c_ulong, p: *const c_void, ) -> c_int;
        pub safe fn xdebug_hash_extended_find( h: *mut xdebug_hash, str_key: *const c_char, str_key_len: c_uint, num_key: c_ulong, p: *mut *mut c_void, ) -> c_int;
        pub safe fn xdebug_set_create(size: c_uint) -> *mut xdebug_set;
        pub safe fn xdebug_show_fname( t: xdebug_func, flags: c_int, ) -> *mut c_char;
        pub fn xdebug_str_add_fmt(xs: *mut xdebug_str, fmt: *const c_char, ...);
        pub safe fn xdebug_str_new() -> *mut xdebug_str;
        pub safe fn xdebug_strndup( s: *const c_char, length: c_int, ) -> *mut c_char;
        pub safe fn xdebug_xml_add_child(xml: *mut xdebug_xml_node, child: *mut xdebug_xml_node);
        pub safe fn xdebug_xml_node_init_ex( tag: *const c_char, free_tag: c_int, ) -> *mut xdebug_xml_node;
        pub fn xmlAddChild(parent: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
        pub fn xmlAddNextSibling(cur: xmlNodePtr, elem: xmlNodePtr) -> xmlNodePtr;
        pub fn xmlBuildURI(URI: *const xmlChar, base: *const xmlChar) -> *mut xmlChar;
        pub fn xmlCopyDoc(doc: xmlDocPtr, recursive: c_int) -> xmlDocPtr;
        pub fn xmlCopyDtd(dtd: xmlDtdPtr) -> xmlDtdPtr;
        pub fn xmlCreateIntSubset( doc: xmlDocPtr, name: *const xmlChar, ExternalID: *const xmlChar, SystemID: *const xmlChar, ) -> xmlDtdPtr;
        pub fn xmlDictCreate() -> xmlDictPtr;
        pub fn xmlDictExists( dict: xmlDictPtr, name: *const xmlChar, len: c_int, ) -> *const xmlChar;
        pub fn xmlDictFree(dict: xmlDictPtr);
        pub fn xmlDictReference(dict: xmlDictPtr) -> c_int;
        pub fn xmlDictSetLimit(dict: xmlDictPtr, limit: size_t) -> size_t;
        pub fn xmlDocCopyNode( node: xmlNodePtr, doc: xmlDocPtr, recursive: c_int, ) -> xmlNodePtr;
        pub fn xmlDocGetRootElement(doc: *const xmlDoc) -> xmlNodePtr;
        pub fn xmlDocSetRootElement(doc: xmlDocPtr, root: xmlNodePtr) -> xmlNodePtr;
        pub fn xmlFreeDoc(cur: xmlDocPtr);
        pub fn xmlFreeNode(cur: xmlNodePtr);
        pub fn xmlFreeNs(cur: xmlNsPtr);
        pub fn xmlFreeURI(uri: xmlURIPtr);
        pub fn xmlGetDocEntity(doc: *const xmlDoc, name: *const xmlChar) -> xmlEntityPtr;
        pub fn xmlGetIntSubset(doc: *const xmlDoc) -> xmlDtdPtr;
        pub fn xmlGetLastError() -> xmlErrorPtr;
        pub fn xmlGetNsList(doc: *const xmlDoc, node: *const xmlNode) -> *mut xmlNsPtr;
        pub fn xmlHasNsProp( node: *const xmlNode, name: *const xmlChar, nameSpace: *const xmlChar, ) -> xmlAttrPtr;
        pub fn xmlHasProp(node: *const xmlNode, name: *const xmlChar) -> xmlAttrPtr;
        pub fn xmlHashLookup( table: xmlHashTablePtr, name: *const xmlChar, ) -> *mut c_void;
        pub fn xmlHashScan( table: xmlHashTablePtr, f: xmlHashScanner, data: *mut c_void, );
        pub fn xmlHashSize(table: xmlHashTablePtr) -> c_int;
        pub fn xmlIsBlankNode(node: *const xmlNode) -> c_int;
        pub fn xmlNewCDataBlock( doc: xmlDocPtr, content: *const xmlChar, len: c_int, ) -> xmlNodePtr;
        pub fn xmlNewComment(content: *const xmlChar) -> xmlNodePtr;
        pub fn xmlNewDoc(version: *const xmlChar) -> xmlDocPtr;
        pub fn xmlNewDocFragment(doc: xmlDocPtr) -> xmlNodePtr;
        pub fn xmlNewDocNode( doc: xmlDocPtr, ns: xmlNsPtr, name: *const xmlChar, content: *const xmlChar, ) -> xmlNodePtr;
        pub fn xmlNewDocRawNode( doc: xmlDocPtr, ns: xmlNsPtr, name: *const xmlChar, content: *const xmlChar, ) -> xmlNodePtr;
        pub fn xmlNewDocText(doc: *const xmlDoc, content: *const xmlChar) -> xmlNodePtr;
        pub fn xmlNewDocTextLen( doc: xmlDocPtr, content: *const xmlChar, len: c_int, ) -> xmlNodePtr;
        pub fn xmlNewNs( node: xmlNodePtr, href: *const xmlChar, prefix: *const xmlChar, ) -> xmlNsPtr;
        pub fn xmlNewPI(name: *const xmlChar, content: *const xmlChar) -> xmlNodePtr;
        pub fn xmlNewProp( node: xmlNodePtr, name: *const xmlChar, value: *const xmlChar, ) -> xmlAttrPtr;
        pub fn xmlNewReference(doc: *const xmlDoc, name: *const xmlChar) -> xmlNodePtr;
        pub fn xmlNewText(content: *const xmlChar) -> xmlNodePtr;
        pub fn xmlNodeAddContent(cur: xmlNodePtr, content: *const xmlChar);
        pub fn xmlNodeGetBase(doc: *const xmlDoc, cur: *const xmlNode) -> *mut xmlChar;
        pub fn xmlNodeGetContent(cur: *const xmlNode) -> *mut xmlChar;
        pub fn xmlNodeSetContent(cur: xmlNodePtr, content: *const xmlChar);
        pub fn xmlNodeSetContentLen( cur: xmlNodePtr, content: *const xmlChar, len: c_int, );
        pub fn xmlParseURI(str: *const c_char) -> xmlURIPtr;
        pub fn xmlPathToURI(path: *const xmlChar) -> *mut xmlChar;
        pub fn xmlReconciliateNs(doc: xmlDocPtr, tree: xmlNodePtr) -> c_int;
        pub fn xmlRemoveID(doc: xmlDocPtr, attr: xmlAttrPtr) -> c_int;
        pub fn xmlReplaceNode(old: xmlNodePtr, cur: xmlNodePtr) -> xmlNodePtr;
        pub fn xmlSearchNs( doc: xmlDocPtr, node: xmlNodePtr, nameSpace: *const xmlChar, ) -> xmlNsPtr;
        pub fn xmlSearchNsByHref( doc: xmlDocPtr, node: xmlNodePtr, href: *const xmlChar, ) -> xmlNsPtr;
        pub fn xmlSetNsProp( node: xmlNodePtr, ns: xmlNsPtr, name: *const xmlChar, value: *const xmlChar, ) -> xmlAttrPtr;
        pub fn xmlSetProp( node: xmlNodePtr, name: *const xmlChar, value: *const xmlChar, ) -> xmlAttrPtr;
        pub fn xmlSetTreeDoc(tree: xmlNodePtr, doc: xmlDocPtr);
        pub fn xmlSplitQName2(name: *const xmlChar, prefix: *mut *mut xmlChar) -> *mut xmlChar;
        pub fn xmlStrcat(cur: *mut xmlChar, add: *const xmlChar) -> *mut xmlChar;
        pub fn xmlStrchr(str: *const xmlChar, val: xmlChar) -> *const xmlChar;
        pub fn xmlStrcmp(str1: *const xmlChar, str2: *const xmlChar) -> c_int;
        pub fn xmlTextConcat( node: xmlNodePtr, content: *const xmlChar, len: c_int, ) -> c_int;
        pub fn xmlUTF8Strlen(utf: *const xmlChar) -> c_int;
        pub fn xmlUTF8Strndup(utf: *const xmlChar, len: c_int) -> *mut xmlChar;
        pub fn xmlUTF8Strsub( utf: *const xmlChar, start: c_int, len: c_int, ) -> *mut xmlChar;
        pub fn xmlUnlinkNode(cur: xmlNodePtr);
        pub fn xmlValidateNCName( value: *const xmlChar, space: c_int, ) -> c_int;
        pub fn xmlValidateName( value: *const xmlChar, space: c_int, ) -> c_int;
        pub fn xmlValidateQName( value: *const xmlChar, space: c_int, ) -> c_int;
        pub fn xmlXPathCastToString(val: xmlXPathObjectPtr) -> *mut xmlChar;
        pub fn xmlXPathFreeObject(obj: xmlXPathObjectPtr);
        pub fn xmlXPathNewBoolean(val: c_int) -> xmlXPathObjectPtr;
        pub fn xmlXPathNewNodeSet(val: xmlNodePtr) -> xmlXPathObjectPtr;
        pub fn xmlXPathNewString(val: *const xmlChar) -> xmlXPathObjectPtr;
    }
}

/// Redis/SQLite/OpenSSL declaration isolation (round 167): canonical
/// declarations defined once; TU copies replaced by `use`.
pub mod decl3 {
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uchar, c_uint, c_void};
    pub type size_t = usize; pub type ssize_t = isize;
    pub type uint8_t = u8; pub type uint16_t = u16; pub type uint32_t = u32; pub type uint64_t = u64; pub type int64_t = i64; pub type int8_t = i8; pub type uintptr_t = usize;
    pub type VaList = ::core::ffi::VaList<'static>;
    pub type ASN1_INTEGER = php_zend_layout::Asn1StringSt;
    pub type ASN1_ITEM = c_void;
    pub type ASN1_OBJECT = php_zend_layout::Asn1ObjectSt;
    pub type ASN1_OCTET_STRING = php_zend_layout::Asn1StringSt;
    pub type ASN1_STRING = php_zend_layout::Asn1StringSt;
    pub type ASN1_TIME = c_void;
    pub type ASN1_VALUE = php_zend_layout::Asn1ValueSt;
    pub type BIGNUM = php_zend_layout::BignumSt;
    pub type BIO = php_zend_layout::BioSt;
    pub type BIO_METHOD = php_zend_layout::BioMethodSt;
    pub type BN_CTX = bignum_ctx;
    pub type BN_MONT_CTX = c_void;
    pub type EC_GROUP = c_void;
    pub type EC_POINT = c_void;
    pub type EC_builtin_curve = c_void;
    pub type ENGINE = php_zend_layout::EngineSt;
    pub type EVP_CIPHER = php_zend_layout::EvpCipherSt;
    pub type EVP_CIPHER_CTX = evp_cipher_ctx_st;
    pub type EVP_MD = php_zend_layout::EvpMdSt;
    pub type EVP_MD_CTX = evp_md_ctx_st;
    pub type EVP_PKEY = php_zend_layout::EvpPkeySt;
    pub type EVP_PKEY_CTX = php_zend_layout::EvpPkeyCtxSt;
    pub type HashTable = php_zend_layout::NominalArray;
    pub type OPENSSL_INIT_SETTINGS = ossl_init_settings_st;
    pub type OPENSSL_STACK = php_zend_layout::StackSt;
    pub type OSSL_LIB_CTX = php_zend_layout::OsslLibCtxSt;
    pub type OSSL_PARAM = c_void;
    pub type OptRustFn0<R> = php_zend_layout::OptRustFn0<R>;
    pub type OptRustFn1<A, R> = php_zend_layout::OptRustFn1<A, R>;
    pub type OptRustFn2<A, B, R> = php_zend_layout::OptRustFn2<A, B, R>;
    pub type OptRustFn3<A, B, C, R> = php_zend_layout::OptRustFn3<A, B, C, R>;
    pub type OptRustFn4<A, B, C, D, R> = php_zend_layout::OptRustFn4<A, B, C, D, R>;
    pub type OptRustFn5<A, B, C, D, E, R> = php_zend_layout::OptRustFn5<A, B, C, D, E, R>;
    pub type OptRustFn6<A, B, C, D, E, F, R> = php_zend_layout::OptRustFn6<A, B, C, D, E, F, R>;
    pub type PKCS12 = c_void;
    pub type PKCS7 = pkcs7_st;
    pub type REDIS_REPLY_TYPE = ::core::ffi::c_int;
    pub type REDIS_SCAN_TYPE = ::core::ffi::c_uint;
    pub type RedisCmd = php_zend_layout::Rediscmd<RedisSock, smart_string, RedisCmdCtx>;
    pub type RedisCmdCtx = c_void;
    pub type RedisSock = php_zend_layout::NominalRedisSock<zend_string, HashTable, php_stream, zend_execute_data, zval, RedisCmdCtx>;
    pub type RedisSockType = ::core::ffi::c_uint;
    pub type SSL = php_zend_layout::SslSt;
    pub type SSL_CIPHER = ssl_cipher_st;
    pub type SSL_CTX = php_zend_layout::SslCtxSt;
    pub type SSL_CTX_alpn_select_cb_func = c_void;
    pub type SSL_METHOD = php_zend_layout::SslMethodSt;
    pub type SSL_SESSION = ssl_session_st;
    pub type SSL_verify_cb = php_zend_layout::SSLVerifyCb<X509_STORE_CTX>;
    pub type SuccessCallback = php_zend_layout::SuccessCallback<RedisSock>;
    pub type X509 = php_zend_layout::X509St;
    pub type X509_CRL = c_void;
    pub type X509_EXTENSION = c_void;
    pub type X509_INFO = c_void;
    pub type X509_LOOKUP = c_void;
    pub type X509_LOOKUP_METHOD = c_void;
    pub type X509_NAME = php_zend_layout::X509NameSt;
    pub type X509_NAME_ENTRY = c_void;
    pub type X509_PUBKEY = c_void;
    pub type X509_PURPOSE = c_void;
    pub type X509_REQ = php_zend_layout::X509ReqSt;
    pub type X509_STORE = php_zend_layout::X509StoreSt;
    pub type X509_STORE_CTX = php_zend_layout::X509StoreCtxSt;
    pub type bignum_ctx = c_void;
    pub type c_longlong = i64;
    pub type c_ulong = u64;
    pub type clusterFoldItem = c_void;
    pub type evp_cipher_ctx_st = c_void;
    pub type evp_md_ctx_st = c_void;
    pub type fold_item = c_void;
    pub type ossl_init_settings_st = c_void;
    pub type php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
    pub type pkcs7_st = c_void;
    pub type point_conversion_form_t = c_void;
    pub type redisCluster = c_void;
    pub type redisClusterNode = php_zend_layout::Redisclusternode<HashTable, RedisSock, zend_llist>;
    pub type smart_string = php_zend_layout::SmartString;
    pub type sqlite3 = php_zend_layout::Sqlite3;
    pub type sqlite3_backup = c_void;
    pub type sqlite3_blob = c_void;
    pub type sqlite3_context = c_void;
    pub type sqlite3_int64 = ::core::ffi::c_longlong;
    pub type sqlite3_stmt = php_zend_layout::Sqlite3Stmt;
    pub type sqlite3_value = c_void;
    pub type ssl_cipher_st = c_void;
    pub type ssl_session_st = c_void;
    pub type ssl_st = php_zend_layout::SslSt;
    pub type stack_st_X509 = php_zend_layout::StackStX509;
    pub type stack_st_X509_NAME = c_void;
    pub type zend_bool = bool;
    pub type zend_class_entry = php_zend_layout::NominalClassEntry;
    pub type zend_execute_data = php_zend_layout::NominalExecuteData;
    pub type zend_llist = php_zend_layout::ZendLlist;
    pub type zend_long = i64;
    pub type zend_object = php_zend_layout::NominalObject;
    pub type zend_resource = php_zend_layout::ZendResource;
    pub type zend_string = php_zend_layout::ZendString;
    pub type zend_ulong = u64;
    pub type zval = php_zend_layout::NominalZval;
    pub type CRYPTO_EX_dup = c_void;
    pub type CRYPTO_EX_free = c_void;
    pub type CRYPTO_EX_new = c_void;
    pub type pem_password_cb = c_void;
    unsafe extern "C" {
        pub fn SSL_new(ctx: *mut SSL_CTX) -> *mut SSL;
        pub fn SSL_set_ex_data( ssl: *mut SSL, idx: c_int, data: *mut c_void, ) -> c_int;
        pub fn sqlite3_bind_blob( _: *mut sqlite3_stmt, _: c_int, _: *const c_void, n: c_int, _: php_zend_layout::OptRustFn1<*mut c_void, ()>, ) -> c_int;
        pub fn sqlite3_bind_int64( _: *mut sqlite3_stmt, _: c_int, _: sqlite3_int64, ) -> c_int;
        pub fn sqlite3_bind_null(_: *mut sqlite3_stmt, _: c_int) -> c_int;
        pub fn sqlite3_bind_parameter_index( _: *mut sqlite3_stmt, zName: *const c_char, ) -> c_int;
        pub fn sqlite3_bind_text( _: *mut sqlite3_stmt, _: c_int, _: *const c_char, _: c_int, _: php_zend_layout::OptRustFn1<*mut c_void, ()>, ) -> c_int;
        pub fn sqlite3_changes(_: *mut sqlite3) -> c_int;
        pub fn sqlite3_column_blob( _: *mut sqlite3_stmt, iCol: c_int, ) -> *const c_void;
        pub fn sqlite3_column_bytes(_: *mut sqlite3_stmt, iCol: c_int) -> c_int;
        pub fn sqlite3_column_count(pStmt: *mut sqlite3_stmt) -> c_int;
        pub fn sqlite3_column_decltype( _: *mut sqlite3_stmt, _: c_int, ) -> *const c_char;
        pub fn sqlite3_column_double( _: *mut sqlite3_stmt, iCol: c_int, ) -> c_double;
        pub fn sqlite3_column_int64(_: *mut sqlite3_stmt, iCol: c_int) -> sqlite3_int64;
        pub fn sqlite3_column_name( _: *mut sqlite3_stmt, N: c_int, ) -> *const c_char;
        pub fn sqlite3_column_table_name( _: *mut sqlite3_stmt, _: c_int, ) -> *const c_char;
        pub fn sqlite3_column_text( _: *mut sqlite3_stmt, iCol: c_int, ) -> *const c_uchar;
        pub fn sqlite3_column_type(_: *mut sqlite3_stmt, iCol: c_int) -> c_int;
        pub fn sqlite3_data_count(pStmt: *mut sqlite3_stmt) -> c_int;
        pub fn sqlite3_finalize(pStmt: *mut sqlite3_stmt) -> c_int;
        pub fn sqlite3_reset(pStmt: *mut sqlite3_stmt) -> c_int;
        pub fn sqlite3_step(_: *mut sqlite3_stmt) -> c_int;
        pub fn sqlite3_stmt_busy(_: *mut sqlite3_stmt) -> c_int;
        pub fn sqlite3_stmt_explain( pStmt: *mut sqlite3_stmt, eMode: c_int, ) -> c_int;
        pub fn sqlite3_stmt_isexplain(pStmt: *mut sqlite3_stmt) -> c_int;
        pub fn sqlite3_stmt_readonly(pStmt: *mut sqlite3_stmt) -> c_int;}
}

/// Extension declaration isolation (round 167): canonical
/// declarations defined once; TU copies replaced by `use`.
pub mod decl4 {
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uchar, c_uint, c_void};
    pub type size_t = usize; pub type ssize_t = isize;
    pub type uint8_t = u8; pub type uint16_t = u16; pub type uint32_t = u32; pub type uint64_t = u64; pub type int64_t = i64; pub type int8_t = i8; pub type uintptr_t = usize;
    pub type VaList = ::core::ffi::VaList<'static>;
    pub type BerElement = c_void;
    pub type CURLINFO = c_void;
    pub type CURLMcode = c_void;
    pub type CURLMoption = c_void;
    pub type CURLMsg = c_void;
    pub type CURLSHcode = c_void;
    pub type CURLSHoption = c_void;
    pub type CURLcode = ::core::ffi::c_uint;
    pub type CURLoption = c_void;
    pub type CURLversion = c_void;
    pub type EnchantBroker = c_void;
    pub type EnchantBrokerDescribeFn = c_void;
    pub type EnchantDict = c_void;
    pub type EnchantDictDescribeFn = c_void;
    pub type FILE = php_zend_layout::IoFile;
    pub type HashTable = php_zend_layout::NominalArray;
    pub type LDAP = c_void;
    pub type LDAPControl = c_void;
    pub type LDAPMessage = c_void;
    pub type LDAPMod = c_void;
    pub type LDAPPasswordPolicyError = c_void;
    pub type LDAPSortKey = c_void;
    pub type LDAPVLVInfo = c_void;
    pub type MYSQLND = c_void;
    pub type MYSQLND_CHARSET = php_zend_layout::StMysqlndCharset;
    pub type MYSQLND_CONN_DATA = st_mysqlnd_connection_data;
    pub type MYSQLND_ERROR_INFO = php_zend_layout::NominalMysqlndErrorInfo<zend_llist>;
    pub type MYSQLND_MEMORY_POOL = php_zend_layout::NominalMysqlndMemoryPool<zend_arena>;
    pub type MYSQLND_PFC = c_void;
    pub type MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY = st_mysqlnd_protocol_payload_decoder_factory;
    pub type MYSQLND_RES = st_mysqlnd_res;
    pub type MYSQLND_RES_BUFFERED = st_mysqlnd_buffered_result;
    pub type MYSQLND_RES_METADATA = c_void;
    pub type MYSQLND_RES_UNBUFFERED = st_mysqlnd_unbuffered_result;
    pub type MYSQLND_SESSION_OPTIONS = php_zend_layout::StMysqlndSessionOptions<HashTable, enum_mysqlnd_session_protocol_type>;
    pub type MYSQLND_STATS = php_zend_layout::StMysqlndStats;
    pub type MYSQLND_STMT = st_mysqlnd_stmt;
    pub type MYSQLND_STMT_DATA = c_void;
    pub type MYSQLND_STRING = php_zend_layout::StMysqlndString;
    pub type MYSQLND_VIO = php_zend_layout::NominalMysqlndVio<st_mysqlnd_vio_data>;
    pub type OnigEncoding = c_void;
    pub type OnigErrorInfo = c_void;
    pub type OnigMatchParam = c_void;
    pub type OnigOptionType = c_void;
    pub type OnigRegex = c_void;
    pub type OnigRegion = c_void;
    pub type OnigSyntaxType = c_void;
    pub type OnigUChar = c_void;
    pub type OptRustFn0<R> = php_zend_layout::OptRustFn0<R>;
    pub type OptRustFn1<A, R> = php_zend_layout::OptRustFn1<A, R>;
    pub type OptRustFn2<A, B, R> = php_zend_layout::OptRustFn2<A, B, R>;
    pub type OptRustFn3<A, B, C, R> = php_zend_layout::OptRustFn3<A, B, C, R>;
    pub type OptRustFn5<A, B, C, D, E, R> = php_zend_layout::OptRustFn5<A, B, C, D, E, R>;
    pub type OptRustFn6<A, B, C, D, E, F, R> = php_zend_layout::OptRustFn6<A, B, C, D, E, F, R>;
    pub type REDIS_REPLY_TYPE = ::core::ffi::c_int;
    pub type REDIS_SCAN_TYPE = ::core::ffi::c_uint;
    pub type RedisCmdCtx = c_void;
    pub type __pthread_rwlock_arch_t = php_zend_layout::PthreadRwlockArch;
    pub type _mbfl_convert_filter = php_zend_layout::NominalMbflConvertFilter<mbfl_no_encoding, mb_to_wchar_fn, mb_from_wchar_fn, mb_check_fn, mb_cut_fn>;
    pub type _timelib_abbr_info = c_void;
    pub type _timelib_posix_transitions = c_void;
    pub type apc_cache_entry_t = php_zend_layout::ApcCacheEntry<zend_string, zval, uintptr_t, time_t>;
    pub type apc_cache_header_t = php_zend_layout::ApcCacheHeader<apc_lock_t, time_t, apc_cache_slam_key_t, uintptr_t>;
    pub type apc_cache_slam_key_t = php_zend_layout::ApcCacheSlamKey<time_t, pid_t>;
    pub type apc_cache_t = php_zend_layout::ApcCache<apc_cache_header_t, uintptr_t, apc_sma_t, apc_serializer_t>;
    pub type apc_lock_t = php_zend_layout::PthreadRwlock<__pthread_rwlock_arch_t>;
    pub type apc_mutex_t = pthread_mutex_t;
    pub type apc_serialize_t = php_zend_layout::ApcSerializeT<zval>;
    pub type apc_serializer_t = php_zend_layout::ApcSerializer<apc_serialize_t, apc_unserialize_t>;
    pub type apc_sma_expunge_f = php_zend_layout::ApcSmaExpungeF<zend_bool>;
    pub type apc_sma_info_t = c_void;
    pub type apc_sma_malloc_init_f = php_zend_layout::ApcSmaMallocInitF;
    pub type apc_sma_t = php_zend_layout::ApcSma<apc_sma_expunge_f>;
    pub type apc_stack_t = c_void;
    pub type apc_unserialize_t = php_zend_layout::ApcUnserializeT<zval>;
    pub type ber_int_t = c_void;
    pub type berval = c_void;
    pub type bufferevent = php_zend_layout::Bufferevent;
    pub type bufferevent_data_cb = c_void;
    pub type bufferevent_event_cb = c_void;
    pub type bufferevent_ssl_state = ::core::ffi::c_uint;
    pub type c_longlong = i64;
    pub type c_short = c_void;
    pub type c_ulong = u64;
    pub type c_ushort = c_void;
    pub type clusterFoldItem = c_void;
    pub type clusterMultiCmd = c_void;
    pub type clusterReply = php_zend_layout::Clusterreply<REDIS_REPLY_TYPE>;
    pub type curl_free_callback = c_void;
    pub type curl_mime = c_void;
    pub type curl_mimepart = c_void;
    pub type curl_off_t = c_void;
    pub type curl_pushheaders = c_void;
    pub type curl_read_callback = c_void;
    pub type curl_seek_callback = c_void;
    pub type curl_slist = c_void;
    pub type curl_version_info_data = c_void;
    pub type curl_waitfd = c_void;
    pub type dba_handler = php_zend_layout::DbaHandler<zend_string, dba_info, zend_result>;
    pub type dba_info = php_zend_layout::NominalDbaInfo<zend_string, php_stream, zend_result>;
    pub type enum_connection_close_type = ::core::ffi::c_uint;
    pub type enum_func_status = ::core::ffi::c_uint;
    pub type enum_mysqlnd_session_protocol_type = ::core::ffi::c_uint;
    pub type enum_mysqlnd_stmt_state = ::core::ffi::c_uint;
    pub type evbuffer = php_zend_layout::Evbuffer;
    pub type evbuffer_eol_style = ::core::ffi::c_uint;
    pub type evbuffer_ptr = c_void;
    pub type evbuffer_ptr_how = ::core::ffi::c_uint;
    pub type evdns_base = php_zend_layout::EvdnsBase;
    pub type event = php_zend_layout::Event;
    pub type event_base = php_zend_layout::EventBase;
    pub type event_callback_fn = c_void;
    pub type event_config = php_zend_layout::EventConfig;
    pub type event_fatal_cb = c_void;
    pub type event_log_cb = c_void;
    pub type evhttp = c_void;
    pub type evhttp_cmd_type = ::core::ffi::c_uint;
    pub type evhttp_connection = php_zend_layout::EvhttpConnection;
    pub type evhttp_request = php_zend_layout::EvhttpRequest;
    pub type evkeyvalq = c_void;
    pub type flush_function_t = php_zend_layout::FlushFunctionT;
    pub type fpm_address_domain = ::core::ffi::c_uint;
    pub type fpm_child_s = php_zend_layout::NominalFpmChild<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_scoreboard_s, zlog_stream_buffer>;
    pub type fpm_event_s = php_zend_layout::FpmEventS<timeval>;
    pub type fpm_scoreboard_proc_s = c_void;
    pub type fpm_scoreboard_s = php_zend_layout::FpmScoreboardSV2;
    pub type fpm_worker_pool_config_s = php_zend_layout::FpmWorkerPoolConfigS<key_value_s>;
    pub type fpm_worker_pool_s = php_zend_layout::FpmWorkerPoolSV2<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_child_s, fpm_scoreboard_s, fpm_event_s>;
    pub type ftpbuf = c_void;
    pub type ftpbuf_t = ftpbuf;
    pub type ftptype_t = ::core::ffi::c_uint;
    pub type gid_t = ::core::ffi::c_uint;
    pub type iovec = php_zend_layout::Iovec;
    pub type key_value_s = php_zend_layout::KeyValueS;
    pub type mb_check_fn = php_zend_layout::MbCheckFn;
    pub type mb_convert_buf = php_zend_layout::MbConvertBuf<zend_string>;
    pub type mb_cut_fn = php_zend_layout::MbCutFn<zend_string>;
    pub type mb_from_wchar_fn = php_zend_layout::MbFromWcharFn<mb_convert_buf>;
    pub type mb_to_wchar_fn = php_zend_layout::MbToWcharFn;
    pub type mbfl_convert_filter = php_zend_layout::NominalMbflConvertFilter<mbfl_no_encoding, mb_to_wchar_fn, mb_from_wchar_fn, mb_check_fn, mb_cut_fn>;
    pub type mbfl_convert_vtbl = php_zend_layout::MbflConvertVtbl<mbfl_no_encoding, _mbfl_convert_filter>;
    pub type mbfl_encoding = php_zend_layout::MbflEncoding<mbfl_no_encoding, mbfl_convert_vtbl, mb_to_wchar_fn, mb_from_wchar_fn, mb_check_fn, mb_cut_fn>;
    pub type mbfl_language = php_zend_layout::MbflLanguage<mbfl_no_language, mbfl_no_encoding>;
    pub type mbfl_memory_device = php_zend_layout::MbflMemoryDevice;
    pub type mbfl_no_encoding = ::core::ffi::c_int;
    pub type mbfl_no_language = ::core::ffi::c_int;
    pub type mbfl_string = php_zend_layout::MbflString<mbfl_encoding>;
    pub type mysqlnd_stmt_use_or_store_func = php_zend_layout::MysqlndStmtUseOrStoreFunc<MYSQLND_STMT, MYSQLND_RES>;
    pub type output_function_t = php_zend_layout::OutputFunctionT;
    pub type php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
    pub type phpdbg_btree = php_zend_layout::PhpdbgBtree<phpdbg_btree_branch>;
    pub type phpdbg_btree_branch = php_zend_layout::PhpdbgBtreeBranch<phpdbg_btree_result>;
    pub type phpdbg_btree_position = c_void;
    pub type phpdbg_btree_result = php_zend_layout::PhpdbgBtreeResult;
    pub type phpdbg_param_t = c_void;
    pub type pid_t = ::core::ffi::c_int;
    pub type pthread_attr_t = c_void;
    pub type pthread_mutex_t = c_void;
    pub type pthread_mutexattr_t = c_void;
    pub type pthread_rwlock_t = php_zend_layout::PthreadRwlock<__pthread_rwlock_arch_t>;
    pub type pthread_rwlockattr_t = c_void;
    pub type pthread_t = ::core::ffi::c_ulong;
    pub type redisCachedCluster = php_zend_layout::Rediscachedcluster<zend_string, redisCachedMaster>;
    pub type redisCachedHost = php_zend_layout::Rediscachedhost<zend_string>;
    pub type redisCachedMaster = php_zend_layout::Rediscachedmaster<redisCachedHost, redisSlotRange>;
    pub type redisCluster = c_void;
    pub type redisClusterNode = c_void;
    pub type redisSlotRange = php_zend_layout::Redisslotrange;
    pub type sa_family_t = ::core::ffi::c_ushort;
    pub type sapi_header_op_enum = ::core::ffi::c_uint;
    pub type sapi_header_struct = php_zend_layout::SapiHeader;
    pub type sapi_headers_struct = php_zend_layout::SapiHeaders<zend_llist>;
    pub type sapi_module_struct = php_zend_layout::SapiModuleStruct<zval, HashTable, zend_stat_t, sapi_header_struct, sapi_header_op_enum, sapi_headers_struct, zend_result, uid_t, gid_t, zend_function_entry>;
    pub type sapi_post_entry = php_zend_layout::SapiPostEntry;
    pub type siginfo_t = c_void;
    pub type sockaddr = php_zend_layout::Sockaddr<sa_family_t>;
    pub type ssl_st = php_zend_layout::SslSt;
    pub type st_mysqlnd_buffered_result = c_void;
    pub type st_mysqlnd_connection_data = c_void;
    pub type st_mysqlnd_object_factory_methods = c_void;
    pub type st_mysqlnd_plugin_header = c_void;
    pub type st_mysqlnd_protocol_frame_codec_data = c_void;
    pub type st_mysqlnd_protocol_payload_decoder_factory = c_void;
    pub type st_mysqlnd_res = c_void;
    pub type st_mysqlnd_stmt = c_void;
    pub type st_mysqlnd_unbuffered_result = c_void;
    pub type st_mysqlnd_vio_data = c_void;
    pub type time_t = ::core::ffi::c_long;
    pub type timelib_abbr_info = _timelib_abbr_info;
    pub type timelib_error_container = php_zend_layout::TimelibErrorContainer<timelib_error_message>;
    pub type timelib_error_message = php_zend_layout::TimelibErrorMessage;
    pub type timelib_long = i64;
    pub type timelib_posix_transitions = _timelib_posix_transitions;
    pub type timelib_rel_time = c_void;
    pub type timelib_sll = ::core::ffi::c_longlong;
    pub type timelib_time = php_zend_layout::TimelibTime<timelib_sll, timelib_tzinfo, timelib_rel_time>;
    pub type timelib_time_offset = php_zend_layout::TimelibTimeOffset<timelib_sll>;
    pub type timelib_tz_get_wrapper = php_zend_layout::TimelibTzGetWrapper<timelib_tzdb, timelib_tzinfo>;
    pub type timelib_tzdb = php_zend_layout::TimelibTzdb<timelib_tzdb_index_entry>;
    pub type timelib_tzdb_index_entry = php_zend_layout::TimelibTzdbIndexEntry;
    pub type timelib_tzinfo = c_void;
    pub type timeval = php_zend_layout::Timeval;
    pub type uid_t = ::core::ffi::c_uint;
    pub type zend_arena = php_zend_layout::ZendArena;
    pub type zend_bool = bool;
    pub type zend_execute_data = php_zend_layout::NominalExecuteData;
    pub type zend_function_entry = php_zend_layout::NominalFunctionEntry;
    pub type zend_llist = php_zend_layout::ZendLlist;
    pub type zend_long = i64;
    pub type zend_object = php_zend_layout::NominalObject;
    pub type zend_resource = php_zend_layout::ZendResource;
    pub type zend_result = ::core::ffi::c_int;
    pub type zend_stat_t = php_zend_layout::Stat;
    pub type zend_string = php_zend_layout::ZendString;
    pub type zend_uchar = ::core::ffi::c_uchar;
    pub type zend_ulong = u64;
    pub type zip = c_void;
    pub type zip_cancel_callback = c_void;
    pub type zip_error = c_void;
    pub type zip_error_t = zip_error;
    pub type zip_file = c_void;
    pub type zip_file_t = zip_file;
    pub type zip_flags_t = u32;
    pub type zip_int32_t = c_void;
    pub type zip_int64_t = i64;
    pub type zip_progress_callback = c_void;
    pub type zip_source_t = c_void;
    pub type zip_stat = c_void;
    pub type zip_stat_t = zip_stat;
    pub type zip_t = zip;
    pub type zip_uint16_t = u16;
    pub type zip_uint32_t = u32;
    pub type zip_uint64_t = u64;
    pub type zip_uint8_t = c_void;
    pub type zlog_stream_buffer = php_zend_layout::ZlogStreamBuffer;
    pub type zval = php_zend_layout::NominalZval;
    pub type LDAP_REBIND_PROC = c_void;
    pub type LDAP_SASL_INTERACT_PROC = c_void;
    unsafe extern "C" {
        pub safe fn apc_sma_free(sma: *mut apc_sma_t, p: *mut c_void);
        pub safe fn apc_sma_malloc( sma: *mut apc_sma_t, size: size_t, init_callback: apc_sma_malloc_init_f, ) -> *mut c_void;
        pub safe fn apc_time() -> time_t;
        pub fn bufferevent_openssl_socket_new( base: *mut event_base, fd: c_int, ssl: *mut ssl_st, state: bufferevent_ssl_state, options: c_int, ) -> *mut bufferevent;
        pub safe fn dba_delete_cdb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_delete_db1(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_delete_db4(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_delete_dbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_delete_flatfile(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_delete_gdbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_delete_inifile(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_delete_lmdb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_delete_ndbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_delete_tcadb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_exists_cdb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_exists_db1(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_exists_db4(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_exists_dbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_exists_flatfile(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_exists_gdbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_exists_inifile(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_exists_lmdb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_exists_ndbm(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_exists_tcadb(info: *mut dba_info, key: *mut zend_string) -> zend_result;
        pub safe fn dba_fetch_cdb( info: *mut dba_info, key: *mut zend_string, skip: c_int, ) -> *mut zend_string;
        pub safe fn dba_fetch_db1( info: *mut dba_info, key: *mut zend_string, skip: c_int, ) -> *mut zend_string;
        pub safe fn dba_fetch_db4( info: *mut dba_info, key: *mut zend_string, skip: c_int, ) -> *mut zend_string;
        pub safe fn dba_fetch_dbm( info: *mut dba_info, key: *mut zend_string, skip: c_int, ) -> *mut zend_string;
        pub safe fn dba_fetch_flatfile( info: *mut dba_info, key: *mut zend_string, skip: c_int, ) -> *mut zend_string;
        pub safe fn dba_fetch_gdbm( info: *mut dba_info, key: *mut zend_string, skip: c_int, ) -> *mut zend_string;
        pub safe fn dba_fetch_inifile( info: *mut dba_info, key: *mut zend_string, skip: c_int, ) -> *mut zend_string;
        pub safe fn dba_fetch_lmdb( info: *mut dba_info, key: *mut zend_string, skip: c_int, ) -> *mut zend_string;
        pub safe fn dba_fetch_ndbm( info: *mut dba_info, key: *mut zend_string, skip: c_int, ) -> *mut zend_string;
        pub safe fn dba_fetch_tcadb( info: *mut dba_info, key: *mut zend_string, skip: c_int, ) -> *mut zend_string;
        pub safe fn dba_firstkey_cdb(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_firstkey_db1(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_firstkey_db4(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_firstkey_dbm(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_firstkey_flatfile(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_firstkey_gdbm(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_firstkey_inifile(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_firstkey_lmdb(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_firstkey_ndbm(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_firstkey_tcadb(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_info_cdb( hnd: *const dba_handler, info: *mut dba_info, ) -> *mut c_char;
        pub safe fn dba_info_db1( hnd: *const dba_handler, info: *mut dba_info, ) -> *mut c_char;
        pub safe fn dba_info_db4( hnd: *const dba_handler, info: *mut dba_info, ) -> *mut c_char;
        pub safe fn dba_info_dbm( hnd: *const dba_handler, info: *mut dba_info, ) -> *mut c_char;
        pub safe fn dba_info_flatfile( hnd: *const dba_handler, info: *mut dba_info, ) -> *mut c_char;
        pub safe fn dba_info_gdbm( hnd: *const dba_handler, info: *mut dba_info, ) -> *mut c_char;
        pub safe fn dba_info_inifile( hnd: *const dba_handler, info: *mut dba_info, ) -> *mut c_char;
        pub safe fn dba_info_lmdb( hnd: *const dba_handler, info: *mut dba_info, ) -> *mut c_char;
        pub safe fn dba_info_ndbm( hnd: *const dba_handler, info: *mut dba_info, ) -> *mut c_char;
        pub safe fn dba_info_tcadb( hnd: *const dba_handler, info: *mut dba_info, ) -> *mut c_char;
        pub safe fn dba_nextkey_cdb(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_nextkey_db1(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_nextkey_db4(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_nextkey_dbm(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_nextkey_flatfile(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_nextkey_gdbm(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_nextkey_inifile(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_nextkey_lmdb(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_nextkey_ndbm(info: *mut dba_info) -> *mut zend_string;
        pub safe fn dba_nextkey_tcadb(info: *mut dba_info) -> *mut zend_string;
        pub fn dba_open_cdb( info: *mut dba_info, error: *mut *const c_char, ) -> zend_result;
        pub fn dba_open_db1( info: *mut dba_info, error: *mut *const c_char, ) -> zend_result;
        pub safe fn dba_open_db4( info: *mut dba_info, error: *mut *const c_char, ) -> zend_result;
        pub fn dba_open_dbm( info: *mut dba_info, error: *mut *const c_char, ) -> zend_result;
        pub fn dba_open_flatfile( info: *mut dba_info, error: *mut *const c_char, ) -> zend_result;
        pub fn dba_open_gdbm( info: *mut dba_info, error: *mut *const c_char, ) -> zend_result;
        pub safe fn dba_open_inifile( info: *mut dba_info, error: *mut *const c_char, ) -> zend_result;
        pub safe fn dba_open_lmdb( info: *mut dba_info, error: *mut *const c_char, ) -> zend_result;
        pub fn dba_open_ndbm( info: *mut dba_info, error: *mut *const c_char, ) -> zend_result;
        pub fn dba_open_tcadb( info: *mut dba_info, error: *mut *const c_char, ) -> zend_result;
        pub safe fn dba_optimize_cdb(info: *mut dba_info) -> zend_result;
        pub safe fn dba_optimize_db1(info: *mut dba_info) -> zend_result;
        pub safe fn dba_optimize_db4(info: *mut dba_info) -> zend_result;
        pub safe fn dba_optimize_dbm(info: *mut dba_info) -> zend_result;
        pub safe fn dba_optimize_flatfile(info: *mut dba_info) -> zend_result;
        pub safe fn dba_optimize_gdbm(info: *mut dba_info) -> zend_result;
        pub safe fn dba_optimize_inifile(info: *mut dba_info) -> zend_result;
        pub safe fn dba_optimize_lmdb(info: *mut dba_info) -> zend_result;
        pub safe fn dba_optimize_ndbm(info: *mut dba_info) -> zend_result;
        pub safe fn dba_optimize_tcadb(info: *mut dba_info) -> zend_result;
        pub safe fn dba_sync_cdb(info: *mut dba_info) -> zend_result;
        pub safe fn dba_sync_db1(info: *mut dba_info) -> zend_result;
        pub safe fn dba_sync_db4(info: *mut dba_info) -> zend_result;
        pub safe fn dba_sync_dbm(info: *mut dba_info) -> zend_result;
        pub safe fn dba_sync_flatfile(info: *mut dba_info) -> zend_result;
        pub safe fn dba_sync_gdbm(info: *mut dba_info) -> zend_result;
        pub safe fn dba_sync_inifile(info: *mut dba_info) -> zend_result;
        pub safe fn dba_sync_lmdb(info: *mut dba_info) -> zend_result;
        pub safe fn dba_sync_ndbm(info: *mut dba_info) -> zend_result;
        pub safe fn dba_sync_tcadb(info: *mut dba_info) -> zend_result;
        pub safe fn dba_update_cdb( info: *mut dba_info, key: *mut zend_string, val: *mut zend_string, mode: c_int, ) -> zend_result;
        pub safe fn dba_update_db1( info: *mut dba_info, key: *mut zend_string, val: *mut zend_string, mode: c_int, ) -> zend_result;
        pub safe fn dba_update_db4( info: *mut dba_info, key: *mut zend_string, val: *mut zend_string, mode: c_int, ) -> zend_result;
        pub safe fn dba_update_dbm( info: *mut dba_info, key: *mut zend_string, val: *mut zend_string, mode: c_int, ) -> zend_result;
        pub safe fn dba_update_flatfile( info: *mut dba_info, key: *mut zend_string, val: *mut zend_string, mode: c_int, ) -> zend_result;
        pub safe fn dba_update_gdbm( info: *mut dba_info, key: *mut zend_string, val: *mut zend_string, mode: c_int, ) -> zend_result;
        pub safe fn dba_update_inifile( info: *mut dba_info, key: *mut zend_string, val: *mut zend_string, mode: c_int, ) -> zend_result;
        pub safe fn dba_update_lmdb( info: *mut dba_info, key: *mut zend_string, val: *mut zend_string, mode: c_int, ) -> zend_result;
        pub safe fn dba_update_ndbm( info: *mut dba_info, key: *mut zend_string, val: *mut zend_string, mode: c_int, ) -> zend_result;
        pub safe fn dba_update_tcadb( info: *mut dba_info, key: *mut zend_string, val: *mut zend_string, mode: c_int, ) -> zend_result;
        pub fn event_base_loopbreak(_: *mut event_base) -> c_int;
        pub fn event_config_avoid_method( cfg: *mut event_config, method: *const c_char, ) -> c_int;
        pub fn event_config_new() -> *mut event_config;
        pub fn event_config_require_features( cfg: *mut event_config, feature: c_int, ) -> c_int;
        pub fn event_config_set_flag( cfg: *mut event_config, flag: c_int, ) -> c_int;
        pub fn event_config_set_max_dispatch_interval( cfg: *mut event_config, max_interval: *const timeval, max_callbacks: c_int, min_priority: c_int, ) -> c_int;
        pub fn evhttp_connection_base_bufferevent_new( base: *mut event_base, dnsbase: *mut evdns_base, bev: *mut bufferevent, address: *const c_char, port: uint16_t, ) -> *mut evhttp_connection;
        pub fn evhttp_connection_get_base(req: *mut evhttp_connection) -> *mut event_base;
        pub fn evhttp_connection_get_peer( evcon: *mut evhttp_connection, address: *mut *mut c_char, port: *mut uint16_t, );
        pub fn evhttp_connection_set_closecb( evcon: *mut evhttp_connection, _: php_zend_layout::OptRustFn2<*mut evhttp_connection, *mut c_void, ()>, _: *mut c_void, );
        pub fn evhttp_connection_set_local_address( evcon: *mut evhttp_connection, address: *const c_char, );
        pub fn evhttp_connection_set_local_port(evcon: *mut evhttp_connection, port: uint16_t);
        pub fn evhttp_connection_set_max_body_size( evcon: *mut evhttp_connection, new_max_body_size: ssize_t, );
        pub fn evhttp_connection_set_max_headers_size( evcon: *mut evhttp_connection, new_max_headers_size: ssize_t, );
        pub fn evhttp_connection_set_retries( evcon: *mut evhttp_connection, retry_max: c_int, );
        pub fn evhttp_connection_set_timeout( evcon: *mut evhttp_connection, timeout_in_secs: c_int, );
        pub fn evhttp_make_request( evcon: *mut evhttp_connection, req: *mut evhttp_request, type_0: evhttp_cmd_type, uri: *const c_char, ) -> c_int;
        pub safe fn fpm_clock_get(tv: *mut timeval) -> c_int;
        pub safe fn fpm_log_open(reopen: c_int) -> c_int;
        pub safe fn fpm_log_write(log_format: *mut c_char) -> c_int;
        pub safe fn fpm_run(max_requests: *mut c_int) -> c_int;
        pub safe fn fpm_status_handle_request() -> c_int;
        pub safe fn fpm_stdio_open_error_log(reopen: c_int) -> c_int;
        pub safe fn mbfl_convert_filter_copy(src: *mut mbfl_convert_filter, dist: *mut mbfl_convert_filter);
        pub safe fn mbfl_convert_filter_new( from: *const mbfl_encoding, to: *const mbfl_encoding, output_function: output_function_t, flush_function: flush_function_t, data: *mut c_void, ) -> *mut mbfl_convert_filter;
        pub safe fn mbfl_encoding_preferred_mime_name( encoding: *const mbfl_encoding, ) -> *const c_char;
        pub safe fn mbfl_filt_conv_common_flush(filter: *mut mbfl_convert_filter) -> c_int;
        pub safe fn mbfl_filt_conv_illegal_output( c: c_int, filter: *mut mbfl_convert_filter, ) -> c_int;
        pub safe fn mbfl_filt_conv_sjis_mobile_flush(filter: *mut mbfl_convert_filter) -> c_int;
        pub safe fn mbfl_filter_output_null( c: c_int, data: *mut c_void, ) -> c_int;
        pub safe fn mbfl_get_supported_encodings() -> *mut *const mbfl_encoding;
        pub safe fn mbfl_memory_device_output( c: c_int, data: *mut c_void, ) -> c_int;
        pub safe fn mbfl_memory_device_result( device: *mut mbfl_memory_device, result: *mut mbfl_string, ) -> *mut mbfl_string;
        pub safe fn mbfl_name2encoding(name: *const c_char) -> *const mbfl_encoding;
        pub safe fn mbfl_name2encoding_ex( name: *const c_char, name_len: size_t, ) -> *const mbfl_encoding;
        pub safe fn mbfl_no2encoding(no_encoding: mbfl_no_encoding) -> *const mbfl_encoding;
        pub safe fn mbfl_no2language(no_language: mbfl_no_language) -> *const mbfl_language;
        pub safe fn mbfl_strcut( string: *mut mbfl_string, result: *mut mbfl_string, from: size_t, length: size_t, ) -> *mut mbfl_string;
        pub safe fn mysqlnd_plugin_count() -> c_uint;
        pub fn phpdbg_print( severity: c_int, fd: c_int, strfmt: *const c_char, ... ) -> c_int;
        pub safe fn sapi_activate();
        pub safe fn sapi_add_header_ex( header_line: *const c_char, header_line_len: size_t, duplicate: bool, replace: bool, ) -> c_int;
        pub safe fn sapi_flush() -> c_int;
        pub safe fn sapi_get_request_time() -> c_double;
        pub safe fn sapi_get_stat() -> *mut zend_stat_t;
        pub safe fn sapi_getenv(name: *const c_char, name_len: size_t) -> *mut c_char;
        pub safe fn sapi_handle_post(arg: *mut c_void);
        pub safe fn sapi_header_op( op: sapi_header_op_enum, arg: *mut c_void, ) -> c_int;
        pub safe fn sapi_read_post_block(buffer: *mut c_char, buflen: usize) -> usize;
        pub safe fn sapi_read_post_data();
        pub safe fn sapi_read_standard_form_data();
        pub safe fn sapi_register_default_post_reader( default_post_reader: php_zend_layout::OptRustFn0<()>, ) -> c_int;
        pub safe fn sapi_register_input_filter( input_filter: php_zend_layout::OptRustFn5<c_int, *const c_char, *mut *mut c_char, size_t, *mut size_t, c_uint>, input_filter_init: php_zend_layout::OptRustFn0<c_uint>, ) -> c_int;
        pub safe fn sapi_register_post_entries(post_entry: *const sapi_post_entry) -> c_int;
        pub safe fn sapi_register_treat_data( treat_data: php_zend_layout::OptRustFn3<c_int, *mut c_char, *mut zval, ()>, ) -> c_int;
        pub safe fn sapi_send_headers() -> c_int;
        pub safe fn sapi_unregister_post_entry(post_entry: *const sapi_post_entry);}
}

/// Extension declaration isolation (round 167): canonical
/// declarations defined once; TU copies replaced by `use`.
pub mod decl5 {
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uchar, c_uint, c_void};
    pub type size_t = usize; pub type ssize_t = isize;
    pub type uint8_t = u8; pub type uint16_t = u16; pub type uint32_t = u32; pub type uint64_t = u64; pub type int64_t = i64; pub type int8_t = i8; pub type uintptr_t = usize;
    pub type VaList = ::core::ffi::VaList<'static>;
    pub type BIO = php_zend_layout::BioSt;
    pub type BIO_METHOD = php_zend_layout::BioMethodSt;
    pub type CMS_ContentInfo = c_void;
    pub type EVP_CIPHER = php_zend_layout::EvpCipherSt;
    pub type EVP_PKEY = php_zend_layout::EvpPkeySt;
    pub type HashTable = php_zend_layout::NominalArray;
    pub type ISC_DATE = c_void;
    pub type ISC_LONG = ::core::ffi::c_int;
    pub type ISC_QUAD = c_void;
    pub type ISC_SCHAR = ::core::ffi::c_char;
    pub type ISC_STATUS = isize;
    pub type ISC_TIME = c_void;
    pub type ISC_TIMESTAMP = c_void;
    pub type ISC_VERSION_CALLBACK = c_void;
    pub type MDB_cursor = c_void;
    pub type MDB_cursor_op = c_void;
    pub type MDB_dbi = c_void;
    pub type MDB_env = c_void;
    pub type MDB_txn = c_void;
    pub type MDB_val = c_void;
    pub type OPENSSL_INIT_SETTINGS = ossl_init_settings_st;
    pub type OPENSSL_STACK = php_zend_layout::StackSt;
    pub type OSSL_LIB_CTX = php_zend_layout::OsslLibCtxSt;
    pub type Oid = ::core::ffi::c_uint;
    pub type OptRustFn1<A, R> = php_zend_layout::OptRustFn1<A, R>;
    pub type PGconn = php_zend_layout::PgConn;
    pub type PHP_MD5_CTX = php_zend_layout::PhpMd5Ctx;
    pub type PHP_SHA1_CTX = php_zend_layout::PhpSha1Ctx;
    pub type PHP_SHA256_CTX = c_void;
    pub type PHP_SHA512_CTX = c_void;
    pub type PKCS7 = pkcs7_st;
    pub type REDIS_REPLY_TYPE = ::core::ffi::c_int;
    pub type REDIS_SCAN_TYPE = ::core::ffi::c_uint;
    pub type RedisCmdCtx = c_void;
    pub type X509 = php_zend_layout::X509St;
    pub type X509_CRL = c_void;
    pub type X509_REQ = php_zend_layout::X509ReqSt;
    pub type XSQLDA = c_void;
    pub type _encode = php_zend_layout::Encode<zval, encodeType, encodeTypePtr, xmlNodePtr>;
    pub type _encodeType = php_zend_layout::Encodetype<zend_string, sdlTypePtr, soapMappingPtr>;
    pub type _sdl = php_zend_layout::Sdl<HashTable>;
    pub type _sdlType = c_void;
    pub type _soapMapping = php_zend_layout::Soapmapping<zval>;
    pub type _xmlAttr = php_xml_layout::XmlAttr<_xmlDoc>;
    pub type _xmlDict = php_xml_layout::XmlDict;
    pub type _xmlDoc = php_xml_layout::XmlDoc<_xmlDict>;
    pub type ancillary_reg_entry = c_void;
    pub type binary_op_type = php_zend_layout::BinaryOpType<zval>;
    pub type buffer = php_zend_layout::Buffer<zend_stat_t, zend_off_t>;
    pub type bz_stream = c_void;
    pub type c_short = c_void;
    pub type c_ulong = u64;
    pub type c_ushort = c_void;
    pub type clusterFoldItem = c_void;
    pub type clusterMultiCmd = c_void;
    pub type clusterReply = php_zend_layout::Clusterreply<REDIS_REPLY_TYPE>;
    pub type encodePtr = *mut _encode;
    pub type encodeType = php_zend_layout::Encodetype<zend_string, sdlTypePtr, soapMappingPtr>;
    pub type encodeTypePtr = *mut _encodeType;
    pub type file_pushbuf_t = c_void;
    pub type file_unichar_t = ::core::ffi::c_ulong;
    pub type isc_blob_handle = c_void;
    pub type isc_db_handle = ::core::ffi::c_uint;
    pub type isc_stmt_handle = ::core::ffi::c_uint;
    pub type isc_tr_handle = ::core::ffi::c_uint;
    pub type magic = c_void;
    pub type magic_set = c_void;
    pub type mdb_mode_t = c_void;
    pub type ossl_init_settings_st = c_void;
    pub type pg_int64 = ::core::ffi::c_long;
    pub type php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
    pub type pkcs7_st = c_void;
    pub type redisCachedCluster = php_zend_layout::Rediscachedcluster<zend_string, redisCachedMaster>;
    pub type redisCachedHost = php_zend_layout::Rediscachedhost<zend_string>;
    pub type redisCachedMaster = php_zend_layout::Rediscachedmaster<redisCachedHost, redisSlotRange>;
    pub type redisCluster = c_void;
    pub type redisClusterNode = c_void;
    pub type redisSlotRange = php_zend_layout::Redisslotrange;
    pub type sdlPtr = *mut _sdl;
    pub type sdlTypePtr = *mut _sdlType;
    pub type soapMappingPtr = *mut _soapMapping;
    pub type stack_st_X509_INFO = c_void;
    pub type xmlAttr = php_xml_layout::XmlAttr<_xmlDoc>;
    pub type xmlAttrPtr = *mut xmlAttr;
    pub type xmlChar = ::core::ffi::c_uchar;
    pub type xmlNode = php_xml_layout::XmlNode<_xmlDoc, _xmlAttr>;
    pub type xmlNodePtr = *mut xmlNode;
    pub type zend_execute_data = php_zend_layout::NominalExecuteData;
    pub type zend_function = php_zend_layout::NominalFunction;
    pub type zend_llist = php_zend_layout::ZendLlist;
    pub type zend_object = php_zend_layout::NominalObject;
    pub type zend_off_t = i64;
    pub type zend_resource = php_zend_layout::ZendResource;
    pub type zend_stat_t = php_zend_layout::Stat;
    pub type zend_string = php_zend_layout::ZendString;
    pub type zval = php_zend_layout::NominalZval;
    pub type d2i_of_void = c_void;
    pub type pem_password_cb = c_void;
    unsafe extern "C" {

        pub safe fn get_function_or_method_name(func: *const zend_function) -> *mut zend_string;

        pub fn BIO_free(a: *mut BIO) -> c_int;
        pub fn BIO_new(type_0: *const BIO_METHOD) -> *mut BIO;
        pub fn BIO_new_file( filename: *const c_char, mode: *const c_char, ) -> *mut BIO;
        pub fn BIO_new_mem_buf( buf: *const c_void, len: c_int, ) -> *mut BIO;
        pub fn BIO_puts(bp: *mut BIO, buf: *const c_char) -> c_int;
        pub fn BIO_s_mem() -> *const BIO_METHOD;
        pub fn BIO_write( b: *mut BIO, data: *const c_void, dlen: c_int, ) -> c_int;
        pub fn OPENSSL_sk_free(_: *mut OPENSSL_STACK);
        pub fn OPENSSL_sk_new_null() -> *mut OPENSSL_STACK;
        pub fn OPENSSL_sk_num(_: *const OPENSSL_STACK) -> c_int;
        pub fn OPENSSL_sk_pop(st: *mut OPENSSL_STACK) -> *mut c_void;
        pub fn OPENSSL_sk_pop_free( st: *mut OPENSSL_STACK, func: php_zend_layout::OptRustFn1<*mut c_void, ()>, );
        pub fn OPENSSL_sk_push( st: *mut OPENSSL_STACK, data: *const c_void, ) -> c_int;
        pub fn OPENSSL_sk_value( _: *const OPENSSL_STACK, _: c_int, ) -> *mut c_void;
        pub fn PEM_read_bio_Parameters(bp: *mut BIO, x: *mut *mut EVP_PKEY) -> *mut EVP_PKEY;
        pub fn PEM_write_bio_PUBKEY(out: *mut BIO, x: *const EVP_PKEY) -> c_int;
        pub safe fn PHP_MD5Final(result: *mut c_uchar, ctx: *mut PHP_MD5_CTX);
        pub safe fn PHP_MD5InitArgs(context: *mut PHP_MD5_CTX, args: *mut HashTable);
        pub safe fn PHP_MD5Update( ctx: *mut PHP_MD5_CTX, data: *const c_void, size: size_t, );
        pub safe fn PHP_SHA1Final(_: *mut c_uchar, _: *mut PHP_SHA1_CTX);
        pub safe fn PHP_SHA1InitArgs(_: *mut PHP_SHA1_CTX, _: *mut HashTable);
        pub safe fn PHP_SHA1Update(_: *mut PHP_SHA1_CTX, _: *const c_uchar, _: size_t);
        pub safe fn get_attribute_ex( node: xmlAttrPtr, name: *const c_char, ns: *const c_char, ) -> xmlAttrPtr;
        pub safe fn get_node_ex( node: xmlNodePtr, name: *const c_char, ns: *const c_char, ) -> xmlNodePtr;
        pub safe fn get_timezone_info() -> *mut c_void;
        pub fn isc_get_client_version(_: *mut ISC_SCHAR);
        pub fn lo_close(conn: *mut PGconn, fd: c_int) -> c_int;
        pub fn lo_creat(conn: *mut PGconn, mode: c_int) -> Oid;
        pub fn lo_create(conn: *mut PGconn, lobjId: Oid) -> Oid;
        pub fn lo_export( conn: *mut PGconn, lobjId: Oid, filename: *const c_char, ) -> c_int;
        pub fn lo_import(conn: *mut PGconn, filename: *const c_char) -> Oid;
        pub fn lo_import_with_oid( conn: *mut PGconn, filename: *const c_char, lobjId: Oid, ) -> Oid;
        pub fn lo_lseek( conn: *mut PGconn, fd: c_int, offset: c_int, whence: c_int, ) -> c_int;
        pub fn lo_lseek64( conn: *mut PGconn, fd: c_int, offset: pg_int64, whence: c_int, ) -> pg_int64;
        pub fn lo_open( conn: *mut PGconn, lobjId: Oid, mode: c_int, ) -> c_int;
        pub fn lo_read( conn: *mut PGconn, fd: c_int, buf: *mut c_char, len: size_t, ) -> c_int;
        pub fn lo_tell(conn: *mut PGconn, fd: c_int) -> c_int;
        pub fn lo_truncate( conn: *mut PGconn, fd: c_int, len: size_t, ) -> c_int;
        pub fn lo_unlink(conn: *mut PGconn, lobjId: Oid) -> c_int;
        pub fn lo_write( conn: *mut PGconn, fd: c_int, buf: *const c_char, len: size_t, ) -> c_int;}
}

/// Extension declaration isolation (round 168): canonical
/// declarations defined once; TU copies replaced by `use`.
pub mod decl6 {
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uchar, c_uint, c_void};
    pub type size_t = usize; pub type ssize_t = isize;
    pub type uint8_t = u8; pub type uint16_t = u16; pub type uint32_t = u32; pub type uint64_t = u64; pub type int64_t = i64; pub type int8_t = i8; pub type uintptr_t = usize;
    pub type VaList = ::core::ffi::VaList<'static>;
    pub type OptRustFn0<R> = php_zend_layout::OptRustFn0<R>;
    pub type OptRustFn2<A, B, R> = php_zend_layout::OptRustFn2<A, B, R>;
    pub type UChar = u16;
    pub type UErrorCode = ::core::ffi::c_int;
    pub type bufferevent = php_zend_layout::Bufferevent;
    pub type bufferevent_data_cb = c_void;
    pub type bufferevent_event_cb = c_void;
    pub type bufferevent_ssl_state = ::core::ffi::c_uint;
    pub type c_short = i16;
    pub type c_ulong = u64;
    pub type c_ushort = u16;
    pub type evbuffer = php_zend_layout::Evbuffer;
    pub type evbuffer_eol_style = ::core::ffi::c_uint;
    pub type evbuffer_ptr = c_void;
    pub type evbuffer_ptr_how = ::core::ffi::c_uint;
    pub type evdns_base = php_zend_layout::EvdnsBase;
    pub type event_base = php_zend_layout::EventBase;
    pub type evhttp = c_void;
    pub type evhttp_cmd_type = ::core::ffi::c_uint;
    pub type evhttp_connection = php_zend_layout::EvhttpConnection;
    pub type evhttp_request = php_zend_layout::EvhttpRequest;
    pub type evkeyvalq = c_void;
    pub type fcgi_apply_func = php_zend_layout::FcgiApplyFunc;
    pub type fcgi_request = php_zend_layout::FcgiRequest;
    pub type fcgi_request_type = ::core::ffi::c_uint;
    pub type int32_t = i32;
    pub type iovec = php_zend_layout::Iovec;
    pub type sa_family_t = ::core::ffi::c_ushort;
    pub type sockaddr = php_zend_layout::Sockaddr<sa_family_t>;
    pub type ssl_st = php_zend_layout::SslSt;
    pub type timeval = php_zend_layout::Timeval;
    pub type zval = php_zend_layout::NominalZval;
    unsafe extern "C" {
        pub fn bufferevent_get_input(bufev: *mut bufferevent) -> *mut evbuffer;
        pub fn bufferevent_get_output(bufev: *mut bufferevent) -> *mut evbuffer;
        pub fn bufferevent_getfd(bufev: *mut bufferevent) -> c_int;
        pub fn bufferevent_openssl_get_allow_dirty_shutdown( bev: *mut bufferevent, ) -> c_int;
        pub fn bufferevent_openssl_set_allow_dirty_shutdown( bev: *mut bufferevent, allow_dirty_shutdown: c_int, );
        pub fn bufferevent_priority_set( bufev: *mut bufferevent, pri: c_int, ) -> c_int;
        pub fn evbuffer_get_contiguous_space(buf: *const evbuffer) -> size_t;
        pub fn evbuffer_get_length(buf: *const evbuffer) -> size_t;
        pub safe fn fcgi_accept_request(req: *mut fcgi_request) -> c_int;
        pub safe fn fcgi_close( req: *mut fcgi_request, force: c_int, destroy: c_int, );
        pub safe fn fcgi_destroy_request(req: *mut fcgi_request);
        pub safe fn fcgi_end(req: *mut fcgi_request) -> c_int;
        pub safe fn fcgi_finish_request( req: *mut fcgi_request, force_close: c_int, ) -> c_int;
        pub safe fn fcgi_flush(req: *mut fcgi_request, end: c_int) -> c_int;
        pub safe fn fcgi_getenv( req: *mut fcgi_request, var: *const c_char, var_len: c_int, ) -> *mut c_char;
        pub safe fn fcgi_init_request( listen_socket: c_int, on_accept: php_zend_layout::OptRustFn0<()>, on_read: php_zend_layout::OptRustFn0<()>, on_close: php_zend_layout::OptRustFn0<()>, ) -> *mut fcgi_request;
        pub safe fn fcgi_is_closed(req: *mut fcgi_request) -> c_int;
        pub safe fn fcgi_loadenv( req: *mut fcgi_request, load_func: fcgi_apply_func, array: *mut zval, );
        pub safe fn fcgi_quick_getenv( req: *mut fcgi_request, var: *const c_char, var_len: c_int, hash_value: c_uint, ) -> *mut c_char;
        pub safe fn fcgi_quick_putenv( req: *mut fcgi_request, var: *mut c_char, var_len: c_int, hash_value: c_uint, val: *mut c_char, ) -> *mut c_char;
        pub safe fn fcgi_read( req: *mut fcgi_request, str: *mut c_char, len: c_int, ) -> c_int;
        pub safe fn fcgi_request_set_keep(req: *mut fcgi_request, new_value: c_int);
        pub safe fn fcgi_write( req: *mut fcgi_request, type_0: fcgi_request_type, str: *const c_char, len: c_int, ) -> c_int;
        pub fn u_cleanup_74();
        pub fn u_errorName_74(code: UErrorCode) -> *const c_char;
        pub fn u_strFromUTF8_74( dest: *mut UChar, destCapacity: int32_t, pDestLength: *mut int32_t, src: *const c_char, srcLength: int32_t, pErrorCode: *mut UErrorCode, ) -> *mut UChar;
        pub fn u_strToUTF8_74( dest: *mut c_char, destCapacity: int32_t, pDestLength: *mut int32_t, src: *const UChar, srcLength: int32_t, pErrorCode: *mut UErrorCode, ) -> *mut c_char;
        pub fn uloc_canonicalize_74( localeID: *const c_char, name: *mut c_char, nameCapacity: int32_t, err: *mut UErrorCode, ) -> int32_t;
        pub fn uloc_getDefault_74() -> *const c_char;}
}

/// Extension declaration isolation (round 168): canonical
/// declarations defined once; TU copies replaced by `use`.
pub mod decl7 {
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uchar, c_uint, c_void};
    pub type size_t = usize; pub type ssize_t = isize;
    pub type uint8_t = u8; pub type uint16_t = u16; pub type uint32_t = u32; pub type uint64_t = u64; pub type int64_t = i64; pub type int8_t = i8; pub type uintptr_t = usize;
    pub type VaList = ::core::ffi::VaList<'static>;
    pub type ASN1_INTEGER = php_zend_layout::Asn1StringSt;
    pub type ASN1_OBJECT = php_zend_layout::Asn1ObjectSt;
    pub type ASN1_OCTET_STRING = php_zend_layout::Asn1StringSt;
    pub type ASN1_STRING = php_zend_layout::Asn1StringSt;
    pub type ASN1_TIME = c_void;
    pub type BIGNUM = php_zend_layout::BignumSt;
    pub type BIO = php_zend_layout::BioSt;
    pub type BerElement = c_void;
    pub type CMS_ContentInfo = c_void;
    pub type CURLINFO = c_void;
    pub type CURLMcode = c_void;
    pub type CURLMoption = c_void;
    pub type CURLMsg = c_void;
    pub type CURLSHcode = c_void;
    pub type CURLSHoption = c_void;
    pub type CURLcode = ::core::ffi::c_uint;
    pub type CURLoption = c_void;
    pub type CURLversion = c_void;
    pub type DB = __db;
    pub type DBINT = i32;
    pub type DBPROCESS = php_zend_layout::TdsDblibDbprocess;
    pub type DBTYPE = ::core::ffi::c_uint;
    pub type ENGINE = php_zend_layout::EngineSt;
    pub type EVP_CIPHER = php_zend_layout::EvpCipherSt;
    pub type EVP_CIPHER_CTX = evp_cipher_ctx_st;
    pub type EVP_MD = php_zend_layout::EvpMdSt;
    pub type EVP_MD_CTX = evp_md_ctx_st;
    pub type EVP_PKEY = php_zend_layout::EvpPkeySt;
    pub type EVP_PKEY_CTX = php_zend_layout::EvpPkeyCtxSt;
    pub type EnchantBroker = c_void;
    pub type EnchantBrokerDescribeFn = c_void;
    pub type EnchantDict = c_void;
    pub type EnchantDictDescribeFn = c_void;
    pub type FILE = php_zend_layout::IoFile;
    pub type HashTable = php_zend_layout::NominalArray;
    pub type LDAP = c_void;
    pub type LDAPControl = c_void;
    pub type LDAPMessage = c_void;
    pub type LDAPMod = c_void;
    pub type LDAPPasswordPolicyError = c_void;
    pub type LDAPSortKey = c_void;
    pub type LDAPVLVInfo = c_void;
    pub type MDB_cursor = c_void;
    pub type MDB_cursor_op = c_void;
    pub type MDB_dbi = c_void;
    pub type MDB_env = c_void;
    pub type MDB_txn = c_void;
    pub type MDB_val = c_void;
    pub type MYSQLND = c_void;
    pub type MYSQLND_CHARSET = php_zend_layout::StMysqlndCharset;
    pub type MYSQLND_CONN_DATA = st_mysqlnd_connection_data;
    pub type MYSQLND_ERROR_INFO = php_zend_layout::NominalMysqlndErrorInfo<zend_llist>;
    pub type MYSQLND_MEMORY_POOL = php_zend_layout::NominalMysqlndMemoryPool<zend_arena>;
    pub type MYSQLND_PFC = c_void;
    pub type MYSQLND_PROTOCOL_PAYLOAD_DECODER_FACTORY = st_mysqlnd_protocol_payload_decoder_factory;
    pub type MYSQLND_RES = st_mysqlnd_res;
    pub type MYSQLND_RES_BUFFERED = st_mysqlnd_buffered_result;
    pub type MYSQLND_RES_METADATA = c_void;
    pub type MYSQLND_RES_UNBUFFERED = st_mysqlnd_unbuffered_result;
    pub type MYSQLND_SESSION_OPTIONS = php_zend_layout::StMysqlndSessionOptions<HashTable, enum_mysqlnd_session_protocol_type>;
    pub type MYSQLND_STATS = php_zend_layout::StMysqlndStats;
    pub type MYSQLND_STMT = st_mysqlnd_stmt;
    pub type MYSQLND_STMT_DATA = c_void;
    pub type MYSQLND_STRING = php_zend_layout::StMysqlndString;
    pub type MYSQLND_VIO = php_zend_layout::NominalMysqlndVio<st_mysqlnd_vio_data>;
    pub type OSSL_LIB_CTX = php_zend_layout::OsslLibCtxSt;
    pub type OSSL_PARAM = c_void;
    pub type OnigEncoding = c_void;
    pub type OnigErrorInfo = c_void;
    pub type OnigMatchParam = c_void;
    pub type OnigOptionType = c_void;
    pub type OnigRegex = c_void;
    pub type OnigRegion = c_void;
    pub type OnigSyntaxType = c_void;
    pub type OnigUChar = c_void;
    pub type OptRustFn0<R> = php_zend_layout::OptRustFn0<R>;
    pub type OptRustFn1<A, R> = php_zend_layout::OptRustFn1<A, R>;
    pub type OptRustFn2<A, B, R> = php_zend_layout::OptRustFn2<A, B, R>;
    pub type OptRustFn3<A, B, C, R> = php_zend_layout::OptRustFn3<A, B, C, R>;
    pub type OptRustFn4<A, B, C, D, R> = php_zend_layout::OptRustFn4<A, B, C, D, R>;
    pub type OptRustFn5<A, B, C, D, E, R> = php_zend_layout::OptRustFn5<A, B, C, D, E, R>;
    pub type OptRustFn6<A, B, C, D, E, F, R> = php_zend_layout::OptRustFn6<A, B, C, D, E, F, R>;
    pub type PKCS7 = pkcs7_st;
    pub type REDIS_REPLY_TYPE = ::core::ffi::c_int;
    pub type REDIS_SCAN_TYPE = ::core::ffi::c_uint;
    pub type RedisCmd = php_zend_layout::Rediscmd<RedisSock, smart_string, RedisCmdCtx>;
    pub type RedisCmdCtx = c_void;
    pub type RedisSock = php_zend_layout::NominalRedisSock<zend_string, HashTable, php_stream, zend_execute_data, zval, RedisCmdCtx>;
    pub type RedisSockType = ::core::ffi::c_uint;
    pub type SSL = php_zend_layout::SslSt;
    pub type SSL_CIPHER = ssl_cipher_st;
    pub type SSL_CTX = php_zend_layout::SslCtxSt;
    pub type SSL_CTX_alpn_select_cb_func = c_void;
    pub type SSL_METHOD = php_zend_layout::SslMethodSt;
    pub type SSL_SESSION = ssl_session_st;
    pub type SSL_verify_cb = php_zend_layout::SSLVerifyCb<X509_STORE_CTX>;
    pub type SuccessCallback = php_zend_layout::SuccessCallback<RedisSock>;
    pub type X509 = php_zend_layout::X509St;
    pub type X509_CRL = c_void;
    pub type X509_EXTENSION = c_void;
    pub type X509_INFO = c_void;
    pub type X509_LOOKUP = c_void;
    pub type X509_LOOKUP_METHOD = c_void;
    pub type X509_NAME = php_zend_layout::X509NameSt;
    pub type X509_NAME_ENTRY = c_void;
    pub type X509_PUBKEY = c_void;
    pub type X509_PURPOSE = c_void;
    pub type X509_REQ = php_zend_layout::X509ReqSt;
    pub type X509_STORE = php_zend_layout::X509StoreSt;
    pub type X509_STORE_CTX = php_zend_layout::X509StoreCtxSt;
    pub type __db = c_void;
    pub type __ino_t = ::core::ffi::c_ulong;
    pub type __off_t = ::core::ffi::c_long;
    pub type __pthread_rwlock_arch_t = php_zend_layout::PthreadRwlockArch;
    pub type __res_state = c_void;
    pub type _timelib_abbr_info = c_void;
    pub type _timelib_posix_transitions = c_void;
    pub type _xmlAttr = c_void;
    pub type _xmlDict = c_void;
    pub type _xmlDoc = c_void;
    pub type _zend_call_graph = c_void;
    pub type apc_cache_entry_t = php_zend_layout::ApcCacheEntry<zend_string, zval, uintptr_t, time_t>;
    pub type apc_cache_header_t = php_zend_layout::ApcCacheHeader<apc_lock_t, time_t, apc_cache_slam_key_t, uintptr_t>;
    pub type apc_cache_slam_key_t = php_zend_layout::ApcCacheSlamKey<time_t, pid_t>;
    pub type apc_cache_t = php_zend_layout::ApcCache<apc_cache_header_t, uintptr_t, apc_sma_t, apc_serializer_t>;
    pub type apc_lock_t = php_zend_layout::PthreadRwlock<__pthread_rwlock_arch_t>;
    pub type apc_mutex_t = pthread_mutex_t;
    pub type apc_serialize_t = php_zend_layout::ApcSerializeT<zval>;
    pub type apc_serializer_t = php_zend_layout::ApcSerializer<apc_serialize_t, apc_unserialize_t>;
    pub type apc_sma_expunge_f = php_zend_layout::ApcSmaExpungeF<zend_bool>;
    pub type apc_sma_info_t = c_void;
    pub type apc_sma_t = php_zend_layout::ApcSma<apc_sma_expunge_f>;
    pub type apc_stack_t = c_void;
    pub type apc_unserialize_t = php_zend_layout::ApcUnserializeT<zval>;
    pub type ber_int_t = c_void;
    pub type berval = c_void;
    pub type buffer = php_zend_layout::Buffer<zend_stat_t, zend_off_t>;
    pub type bz_stream = c_void;
    pub type c_longlong = i64;
    pub type c_short = i16;
    pub type c_ulong = u64;
    pub type c_ulonglong = u64;
    pub type c_ushort = u16;
    pub type clusterFoldItem = c_void;
    pub type clusterMultiCmd = c_void;
    pub type clusterReply = php_zend_layout::Clusterreply<REDIS_REPLY_TYPE>;
    pub type crypto_generichash_state = c_void;
    pub type crypto_secretstream_xchacha20poly1305_state = c_void;
    pub type curl_free_callback = c_void;
    pub type curl_mime = c_void;
    pub type curl_mimepart = c_void;
    pub type curl_off_t = c_void;
    pub type curl_pushheaders = c_void;
    pub type curl_read_callback = c_void;
    pub type curl_seek_callback = c_void;
    pub type curl_slist = c_void;
    pub type curl_version_info_data = c_void;
    pub type curl_waitfd = c_void;
    pub type dirent = php_zend_layout::Dirent<__ino_t, __off_t>;
    pub type enum_connection_close_type = ::core::ffi::c_uint;
    pub type enum_func_status = ::core::ffi::c_uint;
    pub type enum_mysqlnd_session_protocol_type = ::core::ffi::c_uint;
    pub type enum_mysqlnd_stmt_state = ::core::ffi::c_uint;
    pub type event = php_zend_layout::Event;
    pub type event_base = php_zend_layout::EventBase;
    pub type event_callback_fn = c_void;
    pub type event_config = php_zend_layout::EventConfig;
    pub type event_fatal_cb = c_void;
    pub type event_log_cb = c_void;
    pub type evp_cipher_ctx_st = c_void;
    pub type evp_md_ctx_st = c_void;
    pub type file_pushbuf_t = c_void;
    pub type file_unichar_t = ::core::ffi::c_ulong;
    pub type fold_item = c_void;
    pub type fpm_address_domain = ::core::ffi::c_uint;
    pub type fpm_child_s = php_zend_layout::NominalFpmChild<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_scoreboard_s, zlog_stream_buffer>;
    pub type fpm_event_s = php_zend_layout::FpmEventS<timeval>;
    pub type fpm_scoreboard_proc_s = c_void;
    pub type fpm_scoreboard_s = php_zend_layout::FpmScoreboardSV2;
    pub type fpm_worker_pool_config_s = php_zend_layout::FpmWorkerPoolConfigS<key_value_s>;
    pub type fpm_worker_pool_s = php_zend_layout::FpmWorkerPoolSV2<fpm_worker_pool_config_s, fpm_address_domain, uid_t, gid_t, fpm_child_s, fpm_scoreboard_s, fpm_event_s>;
    pub type ftpbuf = c_void;
    pub type ftpbuf_t = ftpbuf;
    pub type ftptype_t = ::core::ffi::c_uint;
    pub type gid_t = ::core::ffi::c_uint;
    pub type gmp_randstate_ptr = c_void;
    pub type key_value_s = php_zend_layout::KeyValueS;
    pub type lexbor_action_t = ::core::ffi::c_uint;
    pub type lexbor_array_obj_t = c_void;
    pub type lexbor_array_t = c_void;
    pub type lexbor_dobject_t = c_void;
    pub type lexbor_hash_cmp_f = php_zend_layout::LexborHashCmpF<lxb_char_t>;
    pub type lexbor_hash_copy_f = php_zend_layout::LexborHashCopyF<lexbor_hash_t, lexbor_hash_entry_t, lxb_char_t, lxb_status_t>;
    pub type lexbor_hash_entry_t = c_void;
    pub type lexbor_hash_id_f = php_zend_layout::LexborHashIdF<lxb_char_t>;
    pub type lexbor_hash_insert_t = c_void;
    pub type lexbor_hash_t = c_void;
    pub type lexbor_libxml2_bridge_extracted_observations = c_void;
    pub type lexbor_libxml2_bridge_parse_context = c_void;
    pub type lexbor_libxml2_bridge_status = ::core::ffi::c_uint;
    pub type lexbor_libxml2_bridge_tokenizer_error_reporter = php_zend_layout::LexborLibxml2BridgeTokenizerErrorReporter<lxb_html_tokenizer_error_t>;
    pub type lexbor_libxml2_bridge_tree_error_reporter = php_zend_layout::LexborLibxml2BridgeTreeErrorReporter<lxb_html_tree_error_t>;
    pub type lexbor_mraw_t = c_void;
    pub type lexbor_plog_t = c_void;
    pub type lexbor_sbst_entry_static_t = c_void;
    pub type lexbor_serialize_cb_cp_f = php_zend_layout::LexborSerializeCbCpF<lxb_codepoint_t, lxb_status_t>;
    pub type lexbor_serialize_cb_f = php_zend_layout::LexborSerializeCbF<lxb_char_t, lxb_status_t>;
    pub type lexbor_shs_entry_t = c_void;
    pub type lexbor_str_t = c_void;
    pub type lxb_char_t = ::core::ffi::c_uchar;
    pub type lxb_codepoint_t = u32;
    pub type lxb_css_entry_at_rule_data_t = c_void;
    pub type lxb_css_entry_data_t = c_void;
    pub type lxb_css_log_message_t = c_void;
    pub type lxb_css_log_type_t = ::core::ffi::c_uint;
    pub type lxb_css_memory_t = c_void;
    pub type lxb_css_parser = c_void;
    pub type lxb_css_parser_state_f = php_zend_layout::LxbCssParserStateF<lxb_css_parser_t, lxb_css_syntax_token_t>;
    pub type lxb_css_parser_state_t = c_void;
    pub type lxb_css_parser_t = lxb_css_parser;
    pub type lxb_css_rule_at_t = c_void;
    pub type lxb_css_rule_declaration_list_t = c_void;
    pub type lxb_css_rule_declaration_t = c_void;
    pub type lxb_css_rule_list_t = c_void;
    pub type lxb_css_rule_style = c_void;
    pub type lxb_css_rule_style_t = lxb_css_rule_style;
    pub type lxb_css_rule_t = php_zend_layout::NominalLxbCssRule<lxb_css_memory_t>;
    pub type lxb_css_selector_attribute_t = c_void;
    pub type lxb_css_selector_combinator_t = ::core::ffi::c_uint;
    pub type lxb_css_selector_list_t = c_void;
    pub type lxb_css_selector_match_t = ::core::ffi::c_uint;
    pub type lxb_css_selector_modifier_t = ::core::ffi::c_uint;
    pub type lxb_css_selector_pseudo_t = c_void;
    pub type lxb_css_selector_specificity_t = u32;
    pub type lxb_css_selector_t = c_void;
    pub type lxb_css_selector_u = c_void;
    pub type lxb_css_selectors_pseudo_data_func_t = c_void;
    pub type lxb_css_selectors_t = c_void;
    pub type lxb_css_style_create_f = php_zend_layout::LxbCssStyleCreateF<lxb_css_memory_t>;
    pub type lxb_css_style_destroy_f = php_zend_layout::LxbCssStyleDestroyF<lxb_css_memory_t>;
    pub type lxb_css_style_serialize_f = php_zend_layout::LxbCssStyleSerializeF<lexbor_serialize_cb_f, lxb_status_t>;
    pub type lxb_css_syntax_anb_t = c_void;
    pub type lxb_css_syntax_begin_at_rule_f = php_zend_layout::LxbCssSyntaxBeginAtRuleF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_css_syntax_cb_at_rule_t>;
    pub type lxb_css_syntax_begin_block_f = php_zend_layout::LxbCssSyntaxBeginBlockF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_css_syntax_cb_block_t>;
    pub type lxb_css_syntax_begin_qualified_rule_f = php_zend_layout::LxbCssSyntaxBeginQualifiedRuleF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_css_syntax_cb_qualified_rule_t>;
    pub type lxb_css_syntax_cb_at_rule_t = c_void;
    pub type lxb_css_syntax_cb_base_t = c_void;
    pub type lxb_css_syntax_cb_block = c_void;
    pub type lxb_css_syntax_cb_block_t = lxb_css_syntax_cb_block;
    pub type lxb_css_syntax_cb_components_t = c_void;
    pub type lxb_css_syntax_cb_declarations_t = c_void;
    pub type lxb_css_syntax_cb_done_f = php_zend_layout::LxbCssSyntaxCbDoneF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_status_t>;
    pub type lxb_css_syntax_cb_function_t = c_void;
    pub type lxb_css_syntax_cb_list_rules_t = c_void;
    pub type lxb_css_syntax_cb_pipe_t = c_void;
    pub type lxb_css_syntax_cb_qualified_rule_t = c_void;
    pub type lxb_css_syntax_declaration_end_f = php_zend_layout::LxbCssSyntaxDeclarationEndF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_css_syntax_declaration_offset_t, lxb_status_t>;
    pub type lxb_css_syntax_declaration_name_f = php_zend_layout::LxbCssSyntaxDeclarationNameF<lxb_css_parser_t, lxb_css_syntax_token_t, lxb_css_parser_state_f>;
    pub type lxb_css_syntax_declaration_offset_t = c_void;
    pub type lxb_css_syntax_rule_t = c_void;
    pub type lxb_css_syntax_token_at_keyword_t = c_void;
    pub type lxb_css_syntax_token_bad_string_t = c_void;
    pub type lxb_css_syntax_token_bad_url_t = c_void;
    pub type lxb_css_syntax_token_base_t = c_void;
    pub type lxb_css_syntax_token_cdc_t = c_void;
    pub type lxb_css_syntax_token_comment_t = c_void;
    pub type lxb_css_syntax_token_delim_t = c_void;
    pub type lxb_css_syntax_token_dimension_t = c_void;
    pub type lxb_css_syntax_token_function_t = c_void;
    pub type lxb_css_syntax_token_hash_t = c_void;
    pub type lxb_css_syntax_token_ident_t = c_void;
    pub type lxb_css_syntax_token_l_parenthesis_t = c_void;
    pub type lxb_css_syntax_token_number_t = c_void;
    pub type lxb_css_syntax_token_percentage_t = c_void;
    pub type lxb_css_syntax_token_r_parenthesis_t = c_void;
    pub type lxb_css_syntax_token_string_t = c_void;
    pub type lxb_css_syntax_token_t = c_void;
    pub type lxb_css_syntax_token_terminated_t = c_void;
    pub type lxb_css_syntax_token_type_t = ::core::ffi::c_uint;
    pub type lxb_css_syntax_token_u = c_void;
    pub type lxb_css_syntax_token_unicode_range_t = c_void;
    pub type lxb_css_syntax_token_url_t = c_void;
    pub type lxb_css_syntax_token_whitespace_t = c_void;
    pub type lxb_css_syntax_tokenizer_t = c_void;
    pub type lxb_css_value_color_t = c_void;
    pub type lxb_css_value_integer_t = c_void;
    pub type lxb_css_value_integer_type_t = c_void;
    pub type lxb_css_value_length_percentage_t = c_void;
    pub type lxb_css_value_length_percentage_type_t = c_void;
    pub type lxb_css_value_number_length_percentage_t = c_void;
    pub type lxb_css_value_number_length_t = c_void;
    pub type lxb_css_value_number_percentage_t = c_void;
    pub type lxb_css_value_number_t = c_void;
    pub type lxb_css_value_number_type_t = c_void;
    pub type lxb_css_value_type_t = ::core::ffi::c_uint;
    pub type lxb_dom_attr_data_t = c_void;
    pub type lxb_dom_attr_id_t = usize;
    pub type lxb_dom_attr_t = c_void;
    pub type lxb_dom_cdata_section_t = c_void;
    pub type lxb_dom_character_data_t = c_void;
    pub type lxb_dom_collection_t = c_void;
    pub type lxb_dom_comment_t = c_void;
    pub type lxb_dom_document_css_t = c_void;
    pub type lxb_dom_document_dtype_t = ::core::ffi::c_uint;
    pub type lxb_dom_document_fragment_t = c_void;
    pub type lxb_dom_document_t = c_void;
    pub type lxb_dom_document_type_t = c_void;
    pub type lxb_dom_element_t = c_void;
    pub type lxb_dom_exception_code_t = ::core::ffi::c_int;
    pub type lxb_dom_interface_clone_f = php_zend_layout::LxbDomInterfaceCloneF<lxb_dom_document_t>;
    pub type lxb_dom_interface_create_f = php_zend_layout::LxbDomInterfaceCreateF<lxb_dom_document_t, lxb_tag_id_t, lxb_ns_id_t>;
    pub type lxb_dom_interface_destroy_f = php_zend_layout::LxbDomInterfaceDestroyF;
    pub type lxb_dom_node_simple_walker_f = php_zend_layout::LxbDomNodeSimpleWalkerF<lxb_dom_node_t, lexbor_action_t>;
    pub type lxb_dom_node_t = c_void;
    pub type lxb_dom_processing_instruction_t = c_void;
    pub type lxb_dom_text_t = c_void;
    pub type lxb_encoding_data = c_void;
    pub type lxb_encoding_data_t = lxb_encoding_data;
    pub type lxb_encoding_decode_t = c_void;
    pub type lxb_encoding_encode_t = c_void;
    pub type lxb_encoding_t = ::core::ffi::c_uint;
    pub type lxb_html_anchor_element = c_void;
    pub type lxb_html_anchor_element_t = lxb_html_anchor_element;
    pub type lxb_html_area_element = c_void;
    pub type lxb_html_area_element_t = lxb_html_area_element;
    pub type lxb_html_audio_element = c_void;
    pub type lxb_html_audio_element_t = lxb_html_audio_element;
    pub type lxb_html_base_element = c_void;
    pub type lxb_html_base_element_t = lxb_html_base_element;
    pub type lxb_html_body_element_t = c_void;
    pub type lxb_html_br_element = c_void;
    pub type lxb_html_br_element_t = lxb_html_br_element;
    pub type lxb_html_button_element = c_void;
    pub type lxb_html_button_element_t = lxb_html_button_element;
    pub type lxb_html_canvas_element = c_void;
    pub type lxb_html_canvas_element_t = lxb_html_canvas_element;
    pub type lxb_html_d_list_element = c_void;
    pub type lxb_html_d_list_element_t = lxb_html_d_list_element;
    pub type lxb_html_data_element = c_void;
    pub type lxb_html_data_element_t = lxb_html_data_element;
    pub type lxb_html_data_list_element = c_void;
    pub type lxb_html_data_list_element_t = lxb_html_data_list_element;
    pub type lxb_html_details_element = c_void;
    pub type lxb_html_details_element_t = lxb_html_details_element;
    pub type lxb_html_dialog_element = c_void;
    pub type lxb_html_dialog_element_t = lxb_html_dialog_element;
    pub type lxb_html_directory_element = c_void;
    pub type lxb_html_directory_element_t = lxb_html_directory_element;
    pub type lxb_html_div_element = c_void;
    pub type lxb_html_div_element_t = lxb_html_div_element;
    pub type lxb_html_document_parse_cb_t = c_void;
    pub type lxb_html_document_t = c_void;
    pub type lxb_html_element_t = c_void;
    pub type lxb_html_embed_element = c_void;
    pub type lxb_html_embed_element_t = lxb_html_embed_element;
    pub type lxb_html_encoding_t = c_void;
    pub type lxb_html_field_set_element = c_void;
    pub type lxb_html_field_set_element_t = lxb_html_field_set_element;
    pub type lxb_html_font_element = c_void;
    pub type lxb_html_font_element_t = lxb_html_font_element;
    pub type lxb_html_form_element_t = c_void;
    pub type lxb_html_frame_element = c_void;
    pub type lxb_html_frame_element_t = lxb_html_frame_element;
    pub type lxb_html_frame_set_element = c_void;
    pub type lxb_html_frame_set_element_t = lxb_html_frame_set_element;
    pub type lxb_html_head_element_t = c_void;
    pub type lxb_html_heading_element = c_void;
    pub type lxb_html_heading_element_t = lxb_html_heading_element;
    pub type lxb_html_hr_element = c_void;
    pub type lxb_html_hr_element_t = lxb_html_hr_element;
    pub type lxb_html_html_element_t = c_void;
    pub type lxb_html_iframe_element = c_void;
    pub type lxb_html_iframe_element_t = lxb_html_iframe_element;
    pub type lxb_html_image_element = c_void;
    pub type lxb_html_image_element_t = lxb_html_image_element;
    pub type lxb_html_input_element = c_void;
    pub type lxb_html_input_element_t = lxb_html_input_element;
    pub type lxb_html_label_element = c_void;
    pub type lxb_html_label_element_t = lxb_html_label_element;
    pub type lxb_html_legend_element = c_void;
    pub type lxb_html_legend_element_t = lxb_html_legend_element;
    pub type lxb_html_li_element = c_void;
    pub type lxb_html_li_element_t = lxb_html_li_element;
    pub type lxb_html_link_element = c_void;
    pub type lxb_html_link_element_t = lxb_html_link_element;
    pub type lxb_html_map_element = c_void;
    pub type lxb_html_map_element_t = lxb_html_map_element;
    pub type lxb_html_marquee_element = c_void;
    pub type lxb_html_marquee_element_t = lxb_html_marquee_element;
    pub type lxb_html_menu_element = c_void;
    pub type lxb_html_menu_element_t = lxb_html_menu_element;
    pub type lxb_html_meta_element = c_void;
    pub type lxb_html_meta_element_t = lxb_html_meta_element;
    pub type lxb_html_meter_element = c_void;
    pub type lxb_html_meter_element_t = lxb_html_meter_element;
    pub type lxb_html_mod_element = c_void;
    pub type lxb_html_mod_element_t = lxb_html_mod_element;
    pub type lxb_html_o_list_element = c_void;
    pub type lxb_html_o_list_element_t = lxb_html_o_list_element;
    pub type lxb_html_object_element = c_void;
    pub type lxb_html_object_element_t = lxb_html_object_element;
    pub type lxb_html_opt_group_element = c_void;
    pub type lxb_html_opt_group_element_t = lxb_html_opt_group_element;
    pub type lxb_html_option_element_t = c_void;
    pub type lxb_html_output_element = c_void;
    pub type lxb_html_output_element_t = lxb_html_output_element;
    pub type lxb_html_paragraph_element = c_void;
    pub type lxb_html_paragraph_element_t = lxb_html_paragraph_element;
    pub type lxb_html_param_element = c_void;
    pub type lxb_html_param_element_t = lxb_html_param_element;
    pub type lxb_html_parser_state_t = ::core::ffi::c_uint;
    pub type lxb_html_parser_t = c_void;
    pub type lxb_html_picture_element = c_void;
    pub type lxb_html_picture_element_t = lxb_html_picture_element;
    pub type lxb_html_pre_element = c_void;
    pub type lxb_html_pre_element_t = lxb_html_pre_element;
    pub type lxb_html_progress_element = c_void;
    pub type lxb_html_progress_element_t = lxb_html_progress_element;
    pub type lxb_html_quote_element = c_void;
    pub type lxb_html_quote_element_t = lxb_html_quote_element;
    pub type lxb_html_script_element_t = c_void;
    pub type lxb_html_search_element = c_void;
    pub type lxb_html_search_element_t = lxb_html_search_element;
    pub type lxb_html_select_element_t = c_void;
    pub type lxb_html_selectedcontent_element_t = c_void;
    pub type lxb_html_slot_element = c_void;
    pub type lxb_html_slot_element_t = lxb_html_slot_element;
    pub type lxb_html_source_element = c_void;
    pub type lxb_html_source_element_t = lxb_html_source_element;
    pub type lxb_html_span_element = c_void;
    pub type lxb_html_span_element_t = lxb_html_span_element;
    pub type lxb_html_style_element = c_void;
    pub type lxb_html_style_element_t = lxb_html_style_element;
    pub type lxb_html_table_caption_element = c_void;
    pub type lxb_html_table_caption_element_t = lxb_html_table_caption_element;
    pub type lxb_html_table_cell_element = c_void;
    pub type lxb_html_table_cell_element_t = lxb_html_table_cell_element;
    pub type lxb_html_table_col_element = c_void;
    pub type lxb_html_table_col_element_t = lxb_html_table_col_element;
    pub type lxb_html_table_element = c_void;
    pub type lxb_html_table_element_t = lxb_html_table_element;
    pub type lxb_html_table_row_element = c_void;
    pub type lxb_html_table_row_element_t = lxb_html_table_row_element;
    pub type lxb_html_table_section_element = c_void;
    pub type lxb_html_table_section_element_t = lxb_html_table_section_element;
    pub type lxb_html_tag_category_t = ::core::ffi::c_int;
    pub type lxb_html_tag_fixname_t = c_void;
    pub type lxb_html_template_element_t = c_void;
    pub type lxb_html_text_area_element = c_void;
    pub type lxb_html_text_area_element_t = lxb_html_text_area_element;
    pub type lxb_html_time_element = c_void;
    pub type lxb_html_time_element_t = lxb_html_time_element;
    pub type lxb_html_title_element_t = c_void;
    pub type lxb_html_token_attr_t = c_void;
    pub type lxb_html_token_t = c_void;
    pub type lxb_html_tokenizer_error_id_t = ::core::ffi::c_uint;
    pub type lxb_html_tokenizer_error_t = c_void;
    pub type lxb_html_tokenizer_t = c_void;
    pub type lxb_html_track_element = c_void;
    pub type lxb_html_track_element_t = lxb_html_track_element;
    pub type lxb_html_tree_error_id_t = ::core::ffi::c_uint;
    pub type lxb_html_tree_error_t = c_void;
    pub type lxb_html_tree_insertion_position_t = ::core::ffi::c_uint;
    pub type lxb_html_tree_t = c_void;
    pub type lxb_html_u_list_element = c_void;
    pub type lxb_html_u_list_element_t = lxb_html_u_list_element;
    pub type lxb_html_unknown_element = c_void;
    pub type lxb_html_unknown_element_t = lxb_html_unknown_element;
    pub type lxb_html_video_element = c_void;
    pub type lxb_html_video_element_t = lxb_html_video_element;
    pub type lxb_ns_id_t = usize;
    pub type lxb_ns_prefix_data_t = c_void;
    pub type lxb_ns_prefix_id_t = usize;
    pub type lxb_selectors = c_void;
    pub type lxb_selectors_cb_f = php_zend_layout::LxbSelectorsCbF<xmlNode, lxb_css_selector_specificity_t, lxb_status_t>;
    pub type lxb_selectors_t = lxb_selectors;
    pub type lxb_status_t = ::core::ffi::c_uint;
    pub type lxb_tag_data_t = c_void;
    pub type lxb_tag_id_t = usize;
    pub type lxb_unicode_form_t = ::core::ffi::c_uint;
    pub type lxb_unicode_idna_entry_t = c_void;
    pub type lxb_unicode_idna_flag_t = ::core::ffi::c_uint;
    pub type lxb_unicode_idna_t = c_void;
    pub type lxb_unicode_idna_type_t = u8;
    pub type lxb_unicode_normalizer = c_void;
    pub type lxb_unicode_normalizer_t = lxb_unicode_normalizer;
    pub type lxb_url_host_t = c_void;
    pub type lxb_url_parser_t = c_void;
    pub type lxb_url_t = c_void;
    pub type magic = c_void;
    pub type magic_set = c_void;
    pub type mdb_mode_t = c_void;
    pub type mp_bitcnt_t = c_void;
    pub type mp_size_t = c_void;
    pub type mp_srcptr = c_void;
    pub type mpz_ptr = c_void;
    pub type mpz_srcptr = c_void;
    pub type mysqlnd_stmt_use_or_store_func = php_zend_layout::MysqlndStmtUseOrStoreFunc<MYSQLND_STMT, MYSQLND_RES>;
    pub type pdo_dbh_object_t = php_zend_layout::PdoDbhObject<pdo_dbh_t, zend_object>;
    pub type pdo_dbh_t = c_void;
    pub type pdo_driver_t = php_zend_layout::PdoDriver<zval, pdo_dbh_t>;
    pub type pdo_pgsql_db_handle = c_void;
    pub type pdo_stmt_t = c_void;
    pub type php_crypt_extended_data = c_void;
    pub type php_dom_libxml_ns_mapper = php_zend_layout::PhpDomLibxmlNsMapper<HashTable, xmlNsPtr>;
    pub type php_dom_private_data = php_zend_layout::PhpDomPrivateData<HashTable, php_libxml_private_data_header, php_dom_libxml_ns_mapper>;
    pub type php_glob_t = php_zend_layout::PhpGlob<zend_stat_t, dirent>;
    pub type php_libxml_private_data_header = c_void;
    pub type php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
    pub type phpdbg_btree = php_zend_layout::PhpdbgBtree<phpdbg_btree_branch>;
    pub type phpdbg_btree_branch = php_zend_layout::PhpdbgBtreeBranch<phpdbg_btree_result>;
    pub type phpdbg_btree_position = c_void;
    pub type phpdbg_btree_result = php_zend_layout::PhpdbgBtreeResult;
    pub type phpdbg_param_t = c_void;
    pub type pid_t = ::core::ffi::c_int;
    pub type pkcs7_st = c_void;
    pub type pthread_attr_t = c_void;
    pub type pthread_mutex_t = c_void;
    pub type pthread_mutexattr_t = c_void;
    pub type pthread_rwlock_t = php_zend_layout::PthreadRwlock<__pthread_rwlock_arch_t>;
    pub type pthread_rwlockattr_t = c_void;
    pub type pthread_t = ::core::ffi::c_ulong;
    pub type redisCachedCluster = php_zend_layout::Rediscachedcluster<zend_string, redisCachedMaster>;
    pub type redisCachedHost = php_zend_layout::Rediscachedhost<zend_string>;
    pub type redisCachedMaster = php_zend_layout::Rediscachedmaster<redisCachedHost, redisSlotRange>;
    pub type redisCluster = c_void;
    pub type redisClusterNode = php_zend_layout::Redisclusternode<HashTable, RedisSock, zend_llist>;
    pub type redisSlotRange = php_zend_layout::Redisslotrange;
    pub type res_state = *mut __res_state;
    pub type siginfo_t = c_void;
    pub type smart_string = php_zend_layout::SmartString;
    pub type sqlite3 = php_zend_layout::Sqlite3;
    pub type sqlite3_backup = c_void;
    pub type sqlite3_blob = c_void;
    pub type sqlite3_context = c_void;
    pub type sqlite3_int64 = ::core::ffi::c_longlong;
    pub type sqlite3_stmt = php_zend_layout::Sqlite3Stmt;
    pub type sqlite3_value = c_void;
    pub type ssl_cipher_st = c_void;
    pub type ssl_session_st = c_void;
    pub type ssl_st = php_zend_layout::SslSt;
    pub type st_mysqlnd_buffered_result = c_void;
    pub type st_mysqlnd_connection_data = c_void;
    pub type st_mysqlnd_object_factory_methods = c_void;
    pub type st_mysqlnd_plugin_header = c_void;
    pub type st_mysqlnd_protocol_frame_codec_data = c_void;
    pub type st_mysqlnd_protocol_payload_decoder_factory = c_void;
    pub type st_mysqlnd_res = c_void;
    pub type st_mysqlnd_stmt = c_void;
    pub type st_mysqlnd_unbuffered_result = c_void;
    pub type st_mysqlnd_vio_data = c_void;
    pub type stack_st_X509 = php_zend_layout::StackStX509;
    pub type stack_st_X509_INFO = c_void;
    pub type stack_st_X509_NAME = c_void;
    pub type time_t = ::core::ffi::c_long;
    pub type timelib_abbr_info = _timelib_abbr_info;
    pub type timelib_error_container = php_zend_layout::TimelibErrorContainer<timelib_error_message>;
    pub type timelib_error_message = php_zend_layout::TimelibErrorMessage;
    pub type timelib_long = i64;
    pub type timelib_posix_transitions = _timelib_posix_transitions;
    pub type timelib_rel_time = c_void;
    pub type timelib_sll = ::core::ffi::c_longlong;
    pub type timelib_time = php_zend_layout::TimelibTime<timelib_sll, timelib_tzinfo, timelib_rel_time>;
    pub type timelib_time_offset = php_zend_layout::TimelibTimeOffset<timelib_sll>;
    pub type timelib_tz_get_wrapper = php_zend_layout::TimelibTzGetWrapper<timelib_tzdb, timelib_tzinfo>;
    pub type timelib_tzdb = php_zend_layout::TimelibTzdb<timelib_tzdb_index_entry>;
    pub type timelib_tzdb_index_entry = php_zend_layout::TimelibTzdbIndexEntry;
    pub type timelib_tzinfo = c_void;
    pub type timeval = php_zend_layout::Timeval;
    pub type uid_t = ::core::ffi::c_uint;
    pub type xmlDoc = c_void;
    pub type xmlDocPtr = *mut xmlDoc;
    pub type xmlError = c_void;
    pub type xmlErrorLevel = ::core::ffi::c_uint;
    pub type xmlErrorPtr = *mut xmlError;
    pub type xmlGenericErrorFunc = php_zend_layout::XmlGenericErrorFunc;
    pub type xmlNode = c_void;
    pub type xmlNodePtr = *mut xmlNode;
    pub type xmlNs = c_void;
    pub type xmlNsPtr = *mut xmlNs;
    pub type xmlStructuredErrorFunc = php_zend_layout::XmlStructuredErrorFunc<xmlErrorPtr>;
    pub type zend_arena = php_zend_layout::ZendArena;
    pub type zend_basic_block = php_zend_layout::ZendBasicBlock;
    pub type zend_bool = bool;
    pub type zend_call_graph = _zend_call_graph;
    pub type zend_cfg = php_zend_layout::ZendCfg<zend_basic_block>;
    pub type zend_class_entry = php_zend_layout::NominalClassEntry;
    pub type zend_execute_data = php_zend_layout::NominalExecuteData;
    pub type zend_llist = php_zend_layout::ZendLlist;
    pub type zend_long = i64;
    pub type zend_mm_heap = php_zend_layout::ZendMmHeap;
    pub type zend_object = php_zend_layout::NominalObject;
    pub type zend_off_t = i64;
    pub type zend_op = php_zend_layout::NominalOp;
    pub type zend_op_array = php_zend_layout::NominalOpArray;
    pub type zend_ptr_stack = php_zend_layout::ZendPtrStack;
    pub type zend_resource = php_zend_layout::ZendResource;
    pub type zend_result = ::core::ffi::c_int;
    pub type zend_script = php_zend_layout::ZendScript<zend_string, HashTable, zend_op_array>;
    pub type zend_ssa = php_zend_layout::ZendSsa<zend_cfg, zend_ssa_block, zend_ssa_op, zend_ssa_var, zend_ssa_var_info>;
    pub type zend_ssa_block = php_zend_layout::ZendSsaBlock<zend_ssa_phi>;
    pub type zend_ssa_negative_lat = ::core::ffi::c_uint;
    pub type zend_ssa_op = php_zend_layout::ZendSsaOp;
    pub type zend_ssa_phi = php_zend_layout::ZendSsaPhi<zend_ssa_pi_constraint>;
    pub type zend_ssa_pi_constraint = php_zend_layout::ZendSsaPiConstraint<zend_ssa_range_constraint, zend_ssa_type_constraint>;
    pub type zend_ssa_range = php_zend_layout::ZendSsaRange;
    pub type zend_ssa_range_constraint = php_zend_layout::ZendSsaRangeConstraint<zend_ssa_range, zend_ssa_negative_lat>;
    pub type zend_ssa_type_constraint = php_zend_layout::ZendSsaTypeConstraint<zend_class_entry>;
    pub type zend_ssa_var = php_zend_layout::ZendSsaVar<zend_ssa_phi>;
    pub type zend_ssa_var_info = php_zend_layout::ZendSsaVarInfo<zend_ssa_range, zend_class_entry>;
    pub type zend_stack = php_zend_layout::ZendStack;
    pub type zend_stack_apply_direction = ::core::ffi::c_uint;
    pub type zend_stat_t = php_zend_layout::Stat;
    pub type zend_string = php_zend_layout::ZendString;
    pub type zend_uchar = ::core::ffi::c_uchar;
    pub type zend_ulong = u64;
    pub type zip = c_void;
    pub type zip_cancel_callback = c_void;
    pub type zip_error = c_void;
    pub type zip_error_t = zip_error;
    pub type zip_file = c_void;
    pub type zip_file_t = zip_file;
    pub type zip_flags_t = u32;
    pub type zip_int32_t = c_void;
    pub type zip_int64_t = i64;
    pub type zip_progress_callback = c_void;
    pub type zip_source_t = c_void;
    pub type zip_stat = c_void;
    pub type zip_stat_t = zip_stat;
    pub type zip_t = zip;
    pub type zip_uint16_t = u16;
    pub type zip_uint32_t = u32;
    pub type zip_uint64_t = u64;
    pub type zip_uint8_t = c_void;
    pub type zlog_stream_buffer = php_zend_layout::ZlogStreamBuffer;
    pub type zval = php_zend_layout::NominalZval;
    pub type LDAP_REBIND_PROC = c_void;
    pub type LDAP_SASL_INTERACT_PROC = c_void;
    pub type Sigfunc = c_void;
    pub type d2i_of_void = c_void;
    pub type pem_password_cb = c_void;
    unsafe extern "C" {
        pub safe fn zend_fetch_static_property( ex: *mut c_void, fetch_type: c_int, ) -> *mut zval;
        pub safe fn zend_frameless_observed_call(execute_data: *mut c_void);
        pub safe fn zend_handle_undef_args(call: *mut c_void) -> c_int;

        pub fn _Unwind_Backtrace( trace: php_zend_layout::OptRustFn2<*mut c_void, *mut c_void, c_int>, arg: *mut c_void, ) -> c_int;
        pub fn _Unwind_GetCFA(ctx: *mut c_void) -> usize;
        pub fn __ctype_get_mb_cur_max() -> size_t;
        pub fn __h_errno_location() -> *mut c_int;
        pub safe fn __msan_unpoison(a: *const c_void, size: size_t);
        pub safe fn __msan_unpoison_string(a: *const c_char);
        pub fn __xmlGenericError() -> *mut xmlGenericErrorFunc;
        pub fn __xmlGenericErrorContext() -> *mut *mut c_void;
        pub fn _exit(__status: c_int) -> !;
        pub safe fn _is_numeric_string_ex( str_: *const c_char, length: usize, lval: *mut i64, dval: *mut f64, allow_errors: bool, oflow_info: *mut i32, trailing_data: *mut bool, ) -> u8;
        pub fn crypto_pwhash_str_alg( out: *mut c_char, passwd: *const c_char, passwdlen: c_ulonglong, opslimit: c_ulonglong, memlimit: size_t, alg: c_int, ) -> c_int;
        pub fn event_base_dispatch(_: *mut event_base) -> c_int;
        pub fn event_base_free(_: *mut event_base);
        pub fn event_base_get_features(base: *const event_base) -> c_int;
        pub fn event_base_get_method(_: *const event_base) -> *const c_char;
        pub fn event_base_gettimeofday_cached( base: *mut event_base, tv: *mut timeval, ) -> c_int;
        pub fn event_base_got_break(_: *mut event_base) -> c_int;
        pub fn event_base_got_exit(_: *mut event_base) -> c_int;
        pub fn event_base_loop(_: *mut event_base, _: c_int) -> c_int;
        pub fn event_base_loopcontinue(_: *mut event_base) -> c_int;
        pub fn event_base_loopexit(_: *mut event_base, _: *const timeval) -> c_int;
        pub fn event_base_new() -> *mut event_base;
        pub fn event_base_new_with_config(_: *const event_config) -> *mut event_base;
        pub fn event_base_priority_init( _: *mut event_base, _: c_int, ) -> c_int;
        pub fn event_base_set(_: *mut event_base, _: *mut event) -> c_int;
        pub fn event_base_update_cache_time(base: *mut event_base) -> c_int;
        pub fn event_pending( ev: *const event, events: c_short, tv: *mut timeval, ) -> c_int;
        pub fn event_reinit(base: *mut event_base) -> c_int;
        pub safe fn pdo_dbh_new(ce: *mut zend_class_entry) -> *mut zend_object;
        pub safe fn pdo_dblib_msg_handler( dbproc: *mut DBPROCESS, msgno: DBINT, msgstate: c_int, severity: c_int, msgtext: *mut c_char, srvname: *mut c_char, procname: *mut c_char, line: c_int, ) -> c_int;
        pub safe fn pdo_get_bool_param(bval: *mut bool, value: *const zval) -> bool;
        pub safe fn pdo_get_long_param(lval: *mut zend_long, value: *const zval) -> bool;
        pub safe fn php_glob( _: *const c_char, _: c_int, _: php_zend_layout::OptRustFn2<*const c_char, c_int, c_int>, _: *mut php_glob_t, ) -> c_int;
        pub safe fn zend_cpu_supports(feature: c_int) -> c_int;}
}

/// Extension declaration isolation (round 168): canonical
/// declarations defined once; TU copies replaced by `use`.
pub mod decl8 {
    use ::core::ffi::{c_char, c_double, c_float, c_int, c_long, c_uchar, c_uint, c_void};
    pub type size_t = usize; pub type ssize_t = isize;
    pub type uint8_t = u8; pub type uint16_t = u16; pub type uint32_t = u32; pub type uint64_t = u64; pub type int64_t = i64; pub type int8_t = i8; pub type uintptr_t = usize;
    pub type VaList = ::core::ffi::VaList<'static>;
    pub type BIO = php_zend_layout::BioSt;
    pub type CMS_ContentInfo = c_void;
    pub type ISC_LONG = ::core::ffi::c_int;
    pub type ISC_SCHAR = ::core::ffi::c_char;
    pub type ISC_STATUS = isize;
    pub type PKCS7 = pkcs7_st;
    pub type __pid_t = ::core::ffi::c_int;
    pub type _mbfl_convert_filter = php_zend_layout::NominalMbflConvertFilter<mbfl_no_encoding, mb_to_wchar_fn, mb_from_wchar_fn, mb_check_fn, mb_cut_fn>;
    pub type _scdf_ctx = c_void;
    pub type buffer = php_zend_layout::Buffer<zend_stat_t, zend_off_t>;
    pub type c_ulong = u64;
    pub type cpu_set_t = c_void;
    pub type epoll_event = c_void;
    pub type iconv_t = *mut ::core::ffi::c_void;
    pub type isc_db_handle = ::core::ffi::c_uint;
    pub type magic_set = c_void;
    pub type magic_t = *mut magic_set;
    pub type mb_check_fn = php_zend_layout::MbCheckFn;
    pub type mb_convert_buf = php_zend_layout::MbConvertBuf<zend_string>;
    pub type mb_cut_fn = php_zend_layout::MbCutFn<zend_string>;
    pub type mb_from_wchar_fn = php_zend_layout::MbFromWcharFn<mb_convert_buf>;
    pub type mb_to_wchar_fn = php_zend_layout::MbToWcharFn;
    pub type mbfl_convert_vtbl = php_zend_layout::MbflConvertVtbl<mbfl_no_encoding, _mbfl_convert_filter>;
    pub type mbfl_encoding = php_zend_layout::MbflEncoding<mbfl_no_encoding, mbfl_convert_vtbl, mb_to_wchar_fn, mb_from_wchar_fn, mb_check_fn, mb_cut_fn>;
    pub type mbfl_no_encoding = ::core::ffi::c_int;
    pub type netsnmp_pdu = c_void;
    pub type netsnmp_session = c_void;
    pub type netsnmp_variable_list = c_void;
    pub type oid = c_void;
    pub type php_stream = php_zend_layout::PhpStream<zval, zend_resource, zend_string, ssize_t>;
    pub type pkcs7_st = c_void;
    pub type scdf_ctx = _scdf_ctx;
    pub type u_char = c_void;
    pub type zend_arena = php_zend_layout::ZendArena;
    pub type zend_basic_block = php_zend_layout::ZendBasicBlock;
    pub type zend_cfg = php_zend_layout::ZendCfg<zend_basic_block>;
    pub type zend_class_entry = php_zend_layout::NominalClassEntry;
    pub type zend_compile_position = ::core::ffi::c_uint;
    pub type zend_file_handle = c_void;
    pub type zend_module_entry = php_zend_layout::NominalModuleEntry;
    pub type zend_off_t = i64;
    pub type zend_op_array = php_zend_layout::NominalOpArray;
    pub type zend_optimizer_ctx = c_void;
    pub type zend_resource = php_zend_layout::ZendResource;
    pub type zend_result = ::core::ffi::c_int;
    pub type zend_script = c_void;
    pub type zend_ssa = php_zend_layout::ZendSsa<zend_cfg, zend_ssa_block, zend_ssa_op, zend_ssa_var, zend_ssa_var_info>;
    pub type zend_ssa_block = php_zend_layout::ZendSsaBlock<zend_ssa_phi>;
    pub type zend_ssa_negative_lat = ::core::ffi::c_uint;
    pub type zend_ssa_op = php_zend_layout::ZendSsaOp;
    pub type zend_ssa_phi = php_zend_layout::ZendSsaPhi<zend_ssa_pi_constraint>;
    pub type zend_ssa_pi_constraint = php_zend_layout::ZendSsaPiConstraint<zend_ssa_range_constraint, zend_ssa_type_constraint>;
    pub type zend_ssa_range = php_zend_layout::ZendSsaRange;
    pub type zend_ssa_range_constraint = php_zend_layout::ZendSsaRangeConstraint<zend_ssa_range, zend_ssa_negative_lat>;
    pub type zend_ssa_type_constraint = php_zend_layout::ZendSsaTypeConstraint<zend_class_entry>;
    pub type zend_ssa_var = php_zend_layout::ZendSsaVar<zend_ssa_phi>;
    pub type zend_ssa_var_info = php_zend_layout::ZendSsaVarInfo<zend_ssa_range, zend_class_entry>;
    pub type zend_stat_t = php_zend_layout::Stat;
    pub type zend_string = php_zend_layout::ZendString;
    pub type zval = php_zend_layout::NominalZval;
    unsafe extern "C" {
        pub safe fn compile_file( file_handle: *mut zend_file_handle, type_0: c_int, ) -> *mut zend_op_array;
        pub safe fn compile_string( source_string: *mut zend_string, filename: *const c_char, position: zend_compile_position, ) -> *mut zend_op_array;

        pub fn ERR_error_string( e: c_ulong, buf: *mut c_char, ) -> *mut c_char;
        pub fn ERR_peek_error() -> c_ulong;
        pub fn ERR_pop_to_mark() -> c_int;
        pub fn ERR_set_mark() -> c_int;
        pub fn LZ4_compressBound(inputSize: c_int) -> c_int;
        pub fn LZ4_compress_HC( src: *const c_char, dst: *mut c_char, srcSize: c_int, dstCapacity: c_int, compressionLevel: c_int, ) -> c_int;
        pub fn LZ4_compress_default( src: *const c_char, dst: *mut c_char, srcSize: c_int, dstCapacity: c_int, ) -> c_int;
        pub fn LZ4_decompress_safe( src: *const c_char, dst: *mut c_char, compressedSize: c_int, dstCapacity: c_int, ) -> c_int;
        pub safe fn buffer_fini(_: *mut buffer);
        pub safe fn buffer_init( _: *mut buffer, _: c_int, _: *const zend_stat_t, _: *const c_void, _: size_t, );
        pub fn fb_get_master_interface() -> *mut c_void;
        pub fn fb_interpret( _: *mut ISC_SCHAR, _: c_uint, _: *mut *const ISC_STATUS, ) -> ISC_LONG;
        pub fn fb_ping(_: *mut ISC_STATUS, _: *mut isc_db_handle) -> ISC_STATUS;
        pub fn fb_sqlstate(_: *mut c_char, _: *const ISC_STATUS);
        pub fn iconv( __cd: iconv_t, __inbuf: *mut *mut c_char, __inbytesleft: *mut size_t, __outbuf: *mut *mut c_char, __outbytesleft: *mut size_t, ) -> size_t;
        pub fn iconv_close(__cd: iconv_t) -> c_int;
        pub fn iconv_open( __tocode: *const c_char, __fromcode: *const c_char, ) -> iconv_t;
        pub safe fn mb_convert_kana_codepoint( c: uint32_t, next: uint32_t, consumed: *mut bool, second: *mut uint32_t, mode: c_int, ) -> uint32_t;
        pub safe fn mb_fast_convert( in_0: *mut c_uchar, in_len: size_t, from: *const mbfl_encoding, to: *const mbfl_encoding, replacement_char: uint32_t, error_mode: c_uint, num_errors: *mut c_uint, ) -> *mut zend_string;
        pub safe fn mb_guess_encoding_for_strings( strings: *mut *const c_uchar, str_lengths: *mut size_t, n: size_t, elist: *mut *const mbfl_encoding, elist_size: c_uint, strict: bool, order_significant: bool, ) -> *const mbfl_encoding;
        pub fn sched_yield() -> c_int;
        pub safe fn zm_activate_mb_regex( type_0: c_int, module_number: c_int, ) -> zend_result;
        pub safe fn zm_deactivate_mb_regex( type_0: c_int, module_number: c_int, ) -> zend_result;
        pub safe fn zm_info_mb_regex(zend_module: *mut zend_module_entry);
        pub safe fn zm_startup_base64_intrin( type_0: c_int, module_number: c_int, ) -> zend_result;}
}
