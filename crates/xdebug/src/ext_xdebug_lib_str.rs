extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    fn ap_php_vsnprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ap: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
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
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub type_info: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
pub const XDEBUG_STR_PREALLOC: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn realloc_if_needed(
    mut xs: *mut xdebug_str,
    mut size_to_fit: ::core::ffi::c_int,
) {
    if php_zend_type_core::value_is_zero((*xs).a) || php_zend_type_core::value_is_zero((*xs).l)
        || (*xs).l.wrapping_add(size_to_fit as size_t)
            > (*xs).a.wrapping_sub(1 as size_t)
    {
        (*xs).d = realloc(
            (*xs).d as *mut ::core::ffi::c_void,
            (*xs)
                .a
                .wrapping_add(size_to_fit as size_t)
                .wrapping_add(XDEBUG_STR_PREALLOC as size_t),
        ) as *mut ::core::ffi::c_char;
        (*xs).a = (*xs)
            .a
            .wrapping_add(size_to_fit as size_t)
            .wrapping_add(XDEBUG_STR_PREALLOC as size_t);
    }
    if php_zend_type_core::value_is_zero((*xs).l) {
        *(*xs).d.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
            as ::core::ffi::c_char;
    }
}
#[inline]
unsafe extern "C" fn xdebug_str_internal_addl(
    mut xs: *mut xdebug_str,
    mut str: *const ::core::ffi::c_char,
    mut le: ::core::ffi::c_int,
    mut f: ::core::ffi::c_int,
) {
    realloc_if_needed(xs, le);
    memcpy(
        (*xs).d.offset((*xs).l as isize) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        le as size_t,
    );
    *(*xs).d.offset((*xs).l.wrapping_add(le as size_t) as isize) = '\0' as i32
        as ::core::ffi::c_char;
    (*xs).l = (*xs).l.wrapping_add(le as size_t);
    if php_zend_type_core::value_is_nonzero(f) {
        free(str as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_add(
    mut xs: *mut xdebug_str,
    mut str: *const ::core::ffi::c_char,
    mut f: ::core::ffi::c_int,
) {
    xdebug_str_internal_addl(xs, str, strlen(str) as ::core::ffi::c_int, f);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_addl(
    mut xs: *mut xdebug_str,
    mut str: *const ::core::ffi::c_char,
    mut le: ::core::ffi::c_int,
    mut f: ::core::ffi::c_int,
) {
    xdebug_str_internal_addl(xs, str, le, f);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_add_str(
    mut xs: *mut xdebug_str,
    mut str: *const xdebug_str,
) {
    xdebug_str_internal_addl(
        xs,
        (*str).d,
        (*str).l as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_add_zstr(
    mut xs: *mut xdebug_str,
    mut str: *const zend_string,
) {
    xdebug_str_internal_addl(
        xs,
        &raw const (*str).val as *const ::core::ffi::c_char,
        (*str).len as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_addc(
    mut xs: *mut xdebug_str,
    mut letter: ::core::ffi::c_char,
) {
    realloc_if_needed(xs, 1 as ::core::ffi::c_int);
    *(*xs).d.offset((*xs).l as isize) = letter;
    *(*xs).d.offset((*xs).l.wrapping_add(1 as size_t) as isize) = '\0' as i32
        as ::core::ffi::c_char;
    (*xs).l = (*xs).l.wrapping_add(1 as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_add_uint64(
    mut xs: *mut xdebug_str,
    mut num: uint64_t,
) {
    let mut buffer: [::core::ffi::c_char; 21] = [0; 21];
    let mut pos: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut digit: ::core::ffi::c_int = 0;
    pos = (&raw mut buffer as *mut ::core::ffi::c_char)
        .offset(20 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char;
    *pos = '\0' as i32 as ::core::ffi::c_char;
    loop {
        digit = num.wrapping_rem(10 as uint64_t) as ::core::ffi::c_int;
        num = num.wrapping_div(10 as uint64_t);
        if digit < 10 as ::core::ffi::c_int {
            pos = pos.offset(-1);
            *pos = ('0' as i32 + digit) as ::core::ffi::c_char;
        } else {
            pos = pos.offset(-1);
            *pos = ('a' as i32 + digit - 10 as ::core::ffi::c_int)
                as ::core::ffi::c_char;
        }
        if !(php_zend_type_core::value_is_nonzero(num)) {
            break;
        }
    }
    xdebug_str_internal_addl(
        xs,
        pos,
        ((&raw mut buffer as *mut ::core::ffi::c_char)
            .offset(20 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char)
            .offset_from(pos) as ::core::ffi::c_long as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_add_va_fmt(
    mut xs: *mut xdebug_str,
    mut fmt: *const ::core::ffi::c_char,
    mut argv: ::core::ffi::VaList,
) {
    let mut size: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut argv_size: crate::valist::VaListImpl;
    let mut argv_copy: crate::valist::VaListImpl;
    realloc_if_needed(xs, 1 as ::core::ffi::c_int);
    size = (*xs).a.wrapping_sub((*xs).l) as ::core::ffi::c_int;
    argv_size = crate::valist::VaListImpl::from_va_list(argv.clone());
    n = ap_php_vsnprintf(
        (*xs).d.offset((*xs).l as isize),
        size as size_t,
        fmt,
        argv_size.as_va_list(),
    );
    if n > -(1 as ::core::ffi::c_int) && n < size {
        (*xs).l = (*xs).l.wrapping_add(n as size_t);
        return;
    }
    realloc_if_needed(xs, n + 1 as ::core::ffi::c_int);
    size = (*xs).a.wrapping_sub((*xs).l) as ::core::ffi::c_int;
    argv_copy = crate::valist::VaListImpl::from_va_list(argv.clone());
    n = ap_php_vsnprintf(
        (*xs).d.offset((*xs).l as isize),
        size as size_t,
        fmt,
        argv_copy.as_va_list(),
    );
    if n > -(1 as ::core::ffi::c_int) && n < size {
        (*xs).l = (*xs).l.wrapping_add(n as size_t);
        return;
    }
    '_c2rust_label: {
        __assert_fail(
            b"0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/hatch/workspace/php-rust/tmp/r607/build/src/lib/str.c\0" as *const u8
                as *const ::core::ffi::c_char,
            147 as ::core::ffi::c_uint,
            b"void xdebug_str_add_va_fmt(xdebug_str *, const char *, struct __va_list_tag *)\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_add_fmt(
    mut xs: *mut xdebug_str,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: crate::valist::VaListImpl;
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    xdebug_str_add_va_fmt(xs, fmt, args_0.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_sprintf(
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut ::core::ffi::c_char {
    let mut args_0: crate::valist::VaListImpl;
    let mut tmp_str: xdebug_str = xdebug_str {
        l: 0 as size_t,
        a: 0,
        d: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        rc: 0,
        is_static: false,
    };
    args_0 = crate::valist::VaListImpl::from_va_list(args.clone());
    xdebug_str_add_va_fmt(&raw mut tmp_str, fmt, args_0.as_va_list());
    return tmp_str.d;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_chop(mut xs: *mut xdebug_str, mut c: size_t) {
    if !(c > (*xs).l) {
        (*xs).l = (*xs).l.wrapping_sub(c);
        *(*xs).d.offset((*xs).l as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_new() -> *mut xdebug_str {
    let mut tmp: *mut xdebug_str = malloc(::core::mem::size_of::<xdebug_str>() as size_t)
        as *mut xdebug_str;
    (*tmp).l = 0 as size_t;
    (*tmp).a = 0 as size_t;
    (*tmp).d = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*tmp).rc = 1 as size_t;
    (*tmp).is_static = false_0 != 0;
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_create(
    mut c: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut xdebug_str {
    let mut tmp: *mut xdebug_str = xdebug_str_new();
    (*tmp).a = len;
    (*tmp).l = (*tmp).a;
    (*tmp).a = (*tmp).a.wrapping_add(1);
    (*tmp).d = malloc((*tmp).a) as *mut ::core::ffi::c_char;
    memcpy(
        (*tmp).d as *mut ::core::ffi::c_void,
        c as *const ::core::ffi::c_void,
        (*tmp).l,
    );
    *(*tmp).d.offset((*tmp).l as isize) = '\0' as i32 as ::core::ffi::c_char;
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_create_from_char(
    mut c: *mut ::core::ffi::c_char,
) -> *mut xdebug_str {
    return xdebug_str_create(c, strlen(c));
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_clone(mut orig: *mut xdebug_str) -> *mut xdebug_str {
    let mut tmp: *mut xdebug_str = ::core::ptr::null_mut::<xdebug_str>();
    tmp = xdebug_str_new();
    (*tmp).a = (*orig).l;
    (*tmp).l = (*tmp).a;
    (*tmp).a = (*tmp).a.wrapping_add(1);
    (*tmp).d = malloc((*tmp).a) as *mut ::core::ffi::c_char;
    memcpy(
        (*tmp).d as *mut ::core::ffi::c_void,
        (*orig).d as *const ::core::ffi::c_void,
        (*tmp).l,
    );
    *(*tmp).d.offset((*orig).l as isize) = '\0' as i32 as ::core::ffi::c_char;
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_copy(mut orig: *mut xdebug_str) -> *mut xdebug_str {
    (*orig).rc = (*orig).rc.wrapping_add(1);
    return orig;
}
unsafe extern "C" fn xdebug_str_free_storage(mut s: *mut xdebug_str) {
    if php_zend_type_core::ptr_is_present((*s).d.is_null()) {
        free((*s).d as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_destroy(mut s: *mut xdebug_str) {
    '_c2rust_label: {
        if (*s).is_static {} else {
            __assert_fail(
                b"s->is_static\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r607/build/src/lib/str.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                259 as ::core::ffi::c_uint,
                b"void xdebug_str_destroy(xdebug_str *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    xdebug_str_free_storage(s);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_free(mut s: *mut xdebug_str) {
    '_c2rust_label: {
        if !(*s).is_static {} else {
            __assert_fail(
                b"!s->is_static\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r607/build/src/lib/str.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                265 as ::core::ffi::c_uint,
                b"void xdebug_str_free(xdebug_str *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*s).rc = (*s).rc.wrapping_sub(1);
    if php_zend_type_core::value_is_positive((*s).rc) {
        return;
    }
    xdebug_str_free_storage(s);
    free(s as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_str_is_equal(
    mut s1: *mut xdebug_str,
    mut s2: *mut xdebug_str,
) -> bool {
    if (*s1).l != (*s2).l {
        return false_0 != 0;
    }
    if memcmp(
        (*s1).d as *const ::core::ffi::c_void,
        (*s2).d as *const ::core::ffi::c_void,
        (*s1).l,
    ) != 0 as ::core::ffi::c_int
    {
        return false_0 != 0;
    }
    return true_0 != 0;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
