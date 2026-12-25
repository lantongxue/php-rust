extern "C" {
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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn xdebug_str_add(
        xs: *mut xdebug_str,
        str: *const ::core::ffi::c_char,
        f: ::core::ffi::c_int,
    );
    fn xdebug_str_new() -> *mut xdebug_str;
}
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_str {
    pub l: size_t,
    pub a: size_t,
    pub d: *mut ::core::ffi::c_char,
    pub rc: size_t,
    pub is_static: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct xdebug_arg {
    pub c: ::core::ffi::c_int,
    pub args: *mut *mut ::core::ffi::c_char,
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_arg_ctor() -> *mut xdebug_arg {
    let mut tmp: *mut xdebug_arg = malloc(::core::mem::size_of::<xdebug_arg>() as size_t)
        as *mut xdebug_arg;
    (*tmp).args = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    (*tmp).c = 0 as ::core::ffi::c_int;
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_arg_dtor(mut arg: *mut xdebug_arg) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < (*arg).c {
        free(*(*arg).args.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    if php_zend_type_core::ptr_is_present((*arg).args.is_null()) {
        free((*arg).args as *mut ::core::ffi::c_void);
    }
    free(arg as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_join(
    mut delim: *const ::core::ffi::c_char,
    mut args: *mut xdebug_arg,
    mut begin: ::core::ffi::c_int,
    mut end: ::core::ffi::c_int,
) -> *mut xdebug_str {
    let mut i: ::core::ffi::c_int = 0;
    let mut ret: *mut xdebug_str = xdebug_str_new();
    if begin < 0 as ::core::ffi::c_int {
        begin = 0 as ::core::ffi::c_int;
    }
    if end > (*args).c - 1 as ::core::ffi::c_int {
        end = (*args).c - 1 as ::core::ffi::c_int;
    }
    i = begin;
    while i < end {
        xdebug_str_add(ret, *(*args).args.offset(i as isize), 0 as ::core::ffi::c_int);
        xdebug_str_add(ret, delim, 0 as ::core::ffi::c_int);
        i += 1;
    }
    xdebug_str_add(ret, *(*args).args.offset(end as isize), 0 as ::core::ffi::c_int);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_explode(
    mut delim: *const ::core::ffi::c_char,
    mut str: *const ::core::ffi::c_char,
    mut args: *mut xdebug_arg,
    mut limit: ::core::ffi::c_int,
) {
    let mut p1: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut p2: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut endp: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    endp = str.offset(strlen(str) as isize);
    p1 = str;
    p2 = xdebug_memnstr(str, delim, strlen(delim) as ::core::ffi::c_int, endp);
    if php_zend_type_core::ptr_is_absent(p2.is_null()) {
        (*args).c += 1;
        (*args).args = realloc(
            (*args).args as *mut ::core::ffi::c_void,
            (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                .wrapping_mul((*args).c as size_t),
        ) as *mut *mut ::core::ffi::c_char;
        let ref mut fresh0 = *(*args)
            .args
            .offset(((*args).c - 1 as ::core::ffi::c_int) as isize);
        *fresh0 = malloc(strlen(str).wrapping_add(1 as size_t))
            as *mut ::core::ffi::c_char;
        memcpy(
            *(*args).args.offset(((*args).c - 1 as ::core::ffi::c_int) as isize)
                as *mut ::core::ffi::c_void,
            p1 as *const ::core::ffi::c_void,
            strlen(str),
        );
        *(*(*args).args.offset(((*args).c - 1 as ::core::ffi::c_int) as isize))
            .offset(strlen(str) as isize) = '\0' as i32 as ::core::ffi::c_char;
    } else {
        loop {
            (*args).c += 1;
            (*args).args = realloc(
                (*args).args as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul((*args).c as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            let ref mut fresh1 = *(*args)
                .args
                .offset(((*args).c - 1 as ::core::ffi::c_int) as isize);
            *fresh1 = malloc(
                (p2.offset_from(p1) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                    as size_t,
            ) as *mut ::core::ffi::c_char;
            memcpy(
                *(*args).args.offset(((*args).c - 1 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_void,
                p1 as *const ::core::ffi::c_void,
                p2.offset_from(p1) as ::core::ffi::c_long as size_t,
            );
            *(*(*args).args.offset(((*args).c - 1 as ::core::ffi::c_int) as isize))
                .offset(p2.offset_from(p1) as ::core::ffi::c_long as isize) = '\0' as i32
                as ::core::ffi::c_char;
            p1 = p2.offset(strlen(delim) as isize);
            p2 = xdebug_memnstr(p1, delim, strlen(delim) as ::core::ffi::c_int, endp);
            if !(php_zend_type_core::ptr_is_present(p2.is_null())
                && (limit == -(1 as ::core::ffi::c_int)
                    || {
                        limit -= 1;
                        limit > 1 as ::core::ffi::c_int
                    }))
            {
                break;
            }
        }
        if p1 <= endp {
            (*args).c += 1;
            (*args).args = realloc(
                (*args).args as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul((*args).c as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            let ref mut fresh2 = *(*args)
                .args
                .offset(((*args).c - 1 as ::core::ffi::c_int) as isize);
            *fresh2 = malloc(
                (endp.offset_from(p1) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                    as size_t,
            ) as *mut ::core::ffi::c_char;
            memcpy(
                *(*args).args.offset(((*args).c - 1 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_void,
                p1 as *const ::core::ffi::c_void,
                endp.offset_from(p1) as ::core::ffi::c_long as size_t,
            );
            *(*(*args).args.offset(((*args).c - 1 as ::core::ffi::c_int) as isize))
                .offset(endp.offset_from(p1) as ::core::ffi::c_long as isize) = '\0'
                as i32 as ::core::ffi::c_char;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_memnstr(
    mut haystack: *const ::core::ffi::c_char,
    mut needle: *const ::core::ffi::c_char,
    mut needle_len: ::core::ffi::c_int,
    mut end: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut p: *const ::core::ffi::c_char = haystack;
    let mut first: ::core::ffi::c_char = *needle;
    end = end.offset(-(needle_len as isize));
    while p <= end {
        while *p as ::core::ffi::c_int != first as ::core::ffi::c_int {
            p = p.offset(1);
            if p > end {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
        }
        if memcmp(
            p as *const ::core::ffi::c_void,
            needle as *const ::core::ffi::c_void,
            needle_len as size_t,
        ) == 0 as ::core::ffi::c_int
        {
            return p;
        }
        p = p.offset(1);
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
