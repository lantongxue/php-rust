// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}

extern "C" {
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
}
pub type size_t = usize;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _opt_struct {
    pub opt_char: ::core::ffi::c_char,
    pub need_param: ::core::ffi::c_int,
    pub opt_name: *mut ::core::ffi::c_char,
}
pub type opt_struct = _opt_struct;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_GETOPT_INVALID_ARG: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const OPTERRCOLON: ::core::ffi::c_int = 1;
pub const OPTERRNF: ::core::ffi::c_int = 2;
pub const OPTERRARG: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
unsafe extern "C" fn php_opt_error(
    mut argc: ::core::ffi::c_int,
    mut argv: *const *mut ::core::ffi::c_char,
    mut optint: ::core::ffi::c_int,
    mut optchr: ::core::ffi::c_int,
    mut err: ::core::ffi::c_int,
    mut show_err: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_nonzero(show_err) {
        fprintf(
            stderr,
            b"Error in argument %d, char %d: \0" as *const u8 as *const ::core::ffi::c_char,
            optint,
            optchr + 1 as ::core::ffi::c_int,
        );
        match err {
            OPTERRCOLON => {
                fprintf(
                    stderr,
                    b": in flags\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            OPTERRNF => {
                fprintf(
                    stderr,
                    b"option not found %c\n\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*argv.offset(optint as isize)).offset(optchr as isize) as ::core::ffi::c_int,
                );
            }
            OPTERRARG => {
                fprintf(
                    stderr,
                    b"no argument for option %c\n\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*argv.offset(optint as isize)).offset(optchr as isize) as ::core::ffi::c_int,
                );
            }
            _ => {
                fprintf(
                    stderr,
                    b"unknown\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    return PHP_GETOPT_INVALID_ARG;
}
#[no_mangle]
pub static mut php_optidx: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub unsafe extern "C" fn php_getopt(
    mut argc: ::core::ffi::c_int,
    mut argv: *const *mut ::core::ffi::c_char,
    mut opts: *const opt_struct,
    mut optarg: *mut *mut ::core::ffi::c_char,
    mut optind: *mut ::core::ffi::c_int,
    mut show_err: ::core::ffi::c_int,
    mut arg_start: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    static mut optchr: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut dash: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut prev_optarg: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    php_optidx = -(1 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_present(optarg.is_null()) {
        *optarg = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(prev_optarg.is_null()) && prev_optarg != optarg {
        optchr = 0 as ::core::ffi::c_int;
        dash = 0 as ::core::ffi::c_int;
    }
    prev_optarg = optarg;
    if *optind >= argc {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::value_is_zero(dash) {
        if *(*argv.offset(*optind as isize)).offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            != '-' as i32
        {
            return -(1 as ::core::ffi::c_int);
        } else if *(*argv.offset(*optind as isize)).offset(1 as ::core::ffi::c_int as isize) == 0 {
            return -(1 as ::core::ffi::c_int);
        }
    }
    if *(*argv.offset(*optind as isize)).offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        == '-' as i32
        && *(*argv.offset(*optind as isize)).offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            == '-' as i32
    {
        let mut pos: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut arg_end: size_t = strlen(*argv.offset(*optind as isize)).wrapping_sub(1 as size_t);
        if *(*argv.offset(*optind as isize)).offset(2 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            == '\0' as i32
        {
            *optind += 1;
            return -(1 as ::core::ffi::c_int);
        }
        arg_start = 2 as ::core::ffi::c_int;
        pos = memchr(
            (*argv.offset(*optind as isize)).offset(arg_start as isize) as *mut ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            '=' as i32,
            arg_end.wrapping_sub(arg_start as size_t),
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(pos.is_null()) {
            arg_end = pos.offset_from((*argv.offset(*optind as isize)).offset(arg_start as isize)
                as *mut ::core::ffi::c_char) as ::core::ffi::c_long as size_t;
            arg_start += 1;
        } else {
            arg_end = arg_end.wrapping_sub(1);
        }
        loop {
            php_optidx += 1;
            if (*opts.offset(php_optidx as isize)).opt_char as ::core::ffi::c_int == '-' as i32 {
                *optind += 1;
                return php_opt_error(
                    argc,
                    argv,
                    *optind - 1 as ::core::ffi::c_int,
                    optchr,
                    OPTERRARG,
                    show_err,
                );
            } else if !(*opts.offset(php_optidx as isize)).opt_name.is_null()
                && strncmp(
                    (*argv.offset(*optind as isize)).offset(2 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                    (*opts.offset(php_optidx as isize)).opt_name,
                    arg_end,
                ) == 0
                && arg_end == strlen((*opts.offset(php_optidx as isize)).opt_name)
            {
                break;
            }
        }
        optchr = 0 as ::core::ffi::c_int;
        dash = 0 as ::core::ffi::c_int;
        arg_start += strlen((*opts.offset(php_optidx as isize)).opt_name) as ::core::ffi::c_int;
    } else {
        if php_zend_type_core::value_is_zero(dash) {
            dash = 1 as ::core::ffi::c_int;
            optchr = 1 as ::core::ffi::c_int;
        }
        if *(*argv.offset(*optind as isize)).offset(optchr as isize) as ::core::ffi::c_int
            == ':' as i32
        {
            dash = 0 as ::core::ffi::c_int;
            *optind += 1;
            return php_opt_error(
                argc,
                argv,
                *optind - 1 as ::core::ffi::c_int,
                optchr,
                OPTERRCOLON,
                show_err,
            );
        }
        arg_start = 1 as ::core::ffi::c_int + optchr;
    }
    if php_optidx < 0 as ::core::ffi::c_int {
        loop {
            php_optidx += 1;
            if (*opts.offset(php_optidx as isize)).opt_char as ::core::ffi::c_int == '-' as i32 {
                let mut errind: ::core::ffi::c_int = *optind;
                let mut errchr: ::core::ffi::c_int = optchr;
                if *(*argv.offset(*optind as isize))
                    .offset((optchr + 1 as ::core::ffi::c_int) as isize)
                    == 0
                {
                    dash = 0 as ::core::ffi::c_int;
                    *optind += 1;
                } else {
                    optchr += 1;
                    arg_start += 1;
                }
                return php_opt_error(argc, argv, errind, errchr, OPTERRNF, show_err);
            } else if *(*argv.offset(*optind as isize)).offset(optchr as isize)
                as ::core::ffi::c_int
                == (*opts.offset(php_optidx as isize)).opt_char as ::core::ffi::c_int
            {
                break;
            }
        }
    }
    if (*opts.offset(php_optidx as isize)).need_param != 0 {
        dash = 0 as ::core::ffi::c_int;
        if *(*argv.offset(*optind as isize)).offset(arg_start as isize) == 0 {
            *optind += 1;
            if *optind == argc {
                if (*opts.offset(php_optidx as isize)).need_param == 1 as ::core::ffi::c_int {
                    return php_opt_error(
                        argc,
                        argv,
                        *optind - 1 as ::core::ffi::c_int,
                        optchr,
                        OPTERRARG,
                        show_err,
                    );
                }
            } else if (*opts.offset(php_optidx as isize)).need_param == 1 as ::core::ffi::c_int {
                let fresh0 = *optind;
                *optind = *optind + 1;
                *optarg = *argv.offset(fresh0 as isize);
            }
        } else if *(*argv.offset(*optind as isize)).offset(arg_start as isize) as ::core::ffi::c_int
            == '=' as i32
        {
            arg_start += 1;
            *optarg = (*argv.offset(*optind as isize)).offset(arg_start as isize)
                as *mut ::core::ffi::c_char;
            *optind += 1;
        } else {
            *optarg = (*argv.offset(*optind as isize)).offset(arg_start as isize)
                as *mut ::core::ffi::c_char;
            *optind += 1;
        }
        return (*opts.offset(php_optidx as isize)).opt_char as ::core::ffi::c_int;
    } else {
        if arg_start >= 2 as ::core::ffi::c_int
            && !(*(*argv.offset(*optind as isize)).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                == '-' as i32
                && *(*argv.offset(*optind as isize)).offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    == '-' as i32)
        {
            if *(*argv.offset(*optind as isize)).offset((optchr + 1 as ::core::ffi::c_int) as isize)
                == 0
            {
                dash = 0 as ::core::ffi::c_int;
                *optind += 1;
            } else {
                optchr += 1;
            }
        } else {
            *optind += 1;
        }
        return (*opts.offset(php_optidx as isize)).opt_char as ::core::ffi::c_int;
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
