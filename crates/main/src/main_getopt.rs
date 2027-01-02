use php_zend_helpers::OffsetFromExt as _;
use php_zend_helpers::sys::{memchr, strlen, strncmp};
use php_zend_helpers::sys::{stderr};
use php_zend_helpers::sys::{fprintf};
// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_wide_data = php_zend_layout::IoWideData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_codecvt = php_zend_layout::IoCodecvt;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_marker = php_zend_layout::IoMarker;

unsafe extern "C" {
}
pub type size_t = usize;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type _opt_struct = php_zend_layout::OptStruct;
pub type opt_struct = _opt_struct;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_GETOPT_INVALID_ARG: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const OPTERRCOLON: ::core::ffi::c_int = 1;
pub const OPTERRNF: ::core::ffi::c_int = 2;
pub const OPTERRARG: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
fn php_opt_error(
    mut argc: ::core::ffi::c_int,
    mut argv: *const *mut ::core::ffi::c_char,
    mut optint: ::core::ffi::c_int,
    mut optchr: ::core::ffi::c_int,
    mut err: ::core::ffi::c_int,
    mut show_err: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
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
}
pub static php_optidx: php_zend_helpers::SyncCell<::core::ffi::c_int> = php_zend_helpers::SyncCell::new(-(1 as ::core::ffi::c_int));
pub fn php_getopt(
    mut argc: ::core::ffi::c_int,
    mut argv: *const *mut ::core::ffi::c_char,
    mut opts: *const opt_struct,
    mut optarg: *mut *mut ::core::ffi::c_char,
    mut optind: *mut ::core::ffi::c_int,
    mut show_err: ::core::ffi::c_int,
    mut arg_start: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    unsafe {
    static optchr: php_zend_helpers::SyncCell<::core::ffi::c_int> = php_zend_helpers::SyncCell::new(0 as ::core::ffi::c_int);
    static dash: php_zend_helpers::SyncCell<::core::ffi::c_int> = php_zend_helpers::SyncCell::new(0 as ::core::ffi::c_int);
    static prev_optarg: php_zend_helpers::SyncCell<*mut *mut ::core::ffi::c_char> = php_zend_helpers::SyncCell::new(::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char);
    php_optidx.set(-(1 as ::core::ffi::c_int));
    if php_zend_type_core::ptr_is_present(optarg.is_null()) {
        *optarg = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*prev_optarg.as_ptr()).is_null()) && prev_optarg.get() != optarg {
        optchr.set(0 as ::core::ffi::c_int);
        dash.set(0 as ::core::ffi::c_int);
    }
    prev_optarg.set(optarg);
    if *optind >= argc {
        return -(1 as ::core::ffi::c_int);
    }
    let arg_first: u8 =
        *(*argv.offset(*optind as isize)).offset(0 as ::core::ffi::c_int as isize) as u8;
    let arg_kind: crate::main_core::ArgKind = crate::main_core::classify_arg(
        arg_first,
        if arg_first == b'-' {
            *(*argv.offset(*optind as isize)).offset(1 as ::core::ffi::c_int as isize) as u8
        } else {
            0
        },
    );
    if php_zend_type_core::value_is_zero(dash.get())
        && arg_kind == crate::main_core::ArgKind::Stop
    {
        return -(1 as ::core::ffi::c_int);
    }
    if arg_kind == crate::main_core::ArgKind::Long {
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
            arg_end = pos.c_offset_from((*argv.offset(*optind as isize)).offset(arg_start as isize)
                as *mut ::core::ffi::c_char) as ::core::ffi::c_long as size_t;
            arg_start += 1;
        } else {
            arg_end = arg_end.wrapping_sub(1);
        }
        loop {
            php_optidx.set(php_optidx.get() + (1));
            if (*opts.offset(php_optidx.get() as isize)).opt_char as ::core::ffi::c_int == '-' as i32 {
                *optind += 1;
                return php_opt_error(
                    argc,
                    argv,
                    *optind - 1 as ::core::ffi::c_int,
                    optchr.get(),
                    OPTERRARG,
                    show_err,
                );
            } else if !(*opts.offset(php_optidx.get() as isize)).opt_name.is_null()
                && strncmp(
                    (*argv.offset(*optind as isize)).offset(2 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                    (*opts.offset(php_optidx.get() as isize)).opt_name,
                    arg_end,
                ) == 0
                && arg_end == strlen((*opts.offset(php_optidx.get() as isize)).opt_name)
            {
                break;
            }
        }
        optchr.set(0 as ::core::ffi::c_int);
        dash.set(0 as ::core::ffi::c_int);
        arg_start += strlen((*opts.offset(php_optidx.get() as isize)).opt_name) as ::core::ffi::c_int;
    } else {
        if php_zend_type_core::value_is_zero(dash.get()) {
            dash.set(1 as ::core::ffi::c_int);
            optchr.set(1 as ::core::ffi::c_int);
        }
        if *(*argv.offset(*optind as isize)).offset(optchr.get() as isize) as ::core::ffi::c_int
            == ':' as i32
        {
            dash.set(0 as ::core::ffi::c_int);
            *optind += 1;
            return php_opt_error(
                argc,
                argv,
                *optind - 1 as ::core::ffi::c_int,
                optchr.get(),
                OPTERRCOLON,
                show_err,
            );
        }
        arg_start = 1 as ::core::ffi::c_int + optchr.get();
    }
    if php_optidx.get() < 0 as ::core::ffi::c_int {
        loop {
            php_optidx.set(php_optidx.get() + (1));
            if (*opts.offset(php_optidx.get() as isize)).opt_char as ::core::ffi::c_int == '-' as i32 {
                let mut errind: ::core::ffi::c_int = *optind;
                let mut errchr: ::core::ffi::c_int = optchr.get();
                if *(*argv.offset(*optind as isize))
                    .offset((optchr.get() + 1 as ::core::ffi::c_int) as isize)
                    == 0
                {
                    dash.set(0 as ::core::ffi::c_int);
                    *optind += 1;
                } else {
                    optchr.set(optchr.get() + (1));
                    arg_start += 1;
                }
                return php_opt_error(argc, argv, errind, errchr, OPTERRNF, show_err);
            } else if *(*argv.offset(*optind as isize)).offset(optchr.get() as isize)
                as ::core::ffi::c_int
                == (*opts.offset(php_optidx.get() as isize)).opt_char as ::core::ffi::c_int
            {
                break;
            }
        }
    }
    if (*opts.offset(php_optidx.get() as isize)).need_param != 0 {
        dash.set(0 as ::core::ffi::c_int);
        if *(*argv.offset(*optind as isize)).offset(arg_start as isize) == 0 {
            *optind += 1;
            if *optind == argc {
                if (*opts.offset(php_optidx.get() as isize)).need_param == 1 as ::core::ffi::c_int {
                    return php_opt_error(
                        argc,
                        argv,
                        *optind - 1 as ::core::ffi::c_int,
                        optchr.get(),
                        OPTERRARG,
                        show_err,
                    );
                }
            } else if (*opts.offset(php_optidx.get() as isize)).need_param == 1 as ::core::ffi::c_int {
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
        return (*opts.offset(php_optidx.get() as isize)).opt_char as ::core::ffi::c_int;
    } else {
        if arg_start >= 2 as ::core::ffi::c_int
            && !(*(*argv.offset(*optind as isize)).offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                == '-' as i32
                && *(*argv.offset(*optind as isize)).offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    == '-' as i32)
        {
            if *(*argv.offset(*optind as isize)).offset((optchr.get() + 1 as ::core::ffi::c_int) as isize)
                == 0
            {
                dash.set(0 as ::core::ffi::c_int);
                *optind += 1;
            } else {
                optchr.set(optchr.get() + (1));
            }
        } else {
            *optind += 1;
        }
        return (*opts.offset(php_optidx.get() as isize)).opt_char as ::core::ffi::c_int;
    };
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
