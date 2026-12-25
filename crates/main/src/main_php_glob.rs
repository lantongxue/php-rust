// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct __dirstream {
    _private: [u8; 0],
}

extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn reallocarray(
        __ptr: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strnlen(__string: *const ::core::ffi::c_char, __maxlen: size_t) -> size_t;
    fn strlcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> size_t;
    fn getuid() -> __uid_t;
    fn stat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn lstat(__file: *const ::core::ffi::c_char, __buf: *mut stat) -> ::core::ffi::c_int;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn isalnum(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn isalpha(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn iscntrl(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn isdigit(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn islower(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn isgraph(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn isprint(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn ispunct(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn isspace(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn isupper(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn isxdigit(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn isblank(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn getpwuid_r(
        __uid: __uid_t,
        __resultbuf: *mut passwd,
        __buffer: *mut ::core::ffi::c_char,
        __buflen: size_t,
        __result: *mut *mut passwd,
    ) -> ::core::ffi::c_int;
    fn getpwnam_r(
        __name: *const ::core::ffi::c_char,
        __resultbuf: *mut passwd,
        __buffer: *mut ::core::ffi::c_char,
        __buflen: size_t,
        __result: *mut *mut passwd,
    ) -> ::core::ffi::c_int;
    fn closedir(__dirp: *mut DIR) -> ::core::ffi::c_int;
    fn opendir(__name: *const ::core::ffi::c_char) -> *mut DIR;
    fn readdir(__dirp: *mut DIR) -> *mut dirent;
}
pub type size_t = usize;
pub type __u_short = ::core::ffi::c_ushort;
pub type __uint8_t = u8;
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_ulong;
pub type __off_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type u_short = __u_short;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type uint8_t = __uint8_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_nlink: __nlink_t,
    pub st_mode: __mode_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub __pad0: ::core::ffi::c_int,
    pub st_rdev: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [__syscall_slong_t; 3],
}
pub type zend_stat_t = stat;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct passwd {
    pub pw_name: *mut ::core::ffi::c_char,
    pub pw_passwd: *mut ::core::ffi::c_char,
    pub pw_uid: __uid_t,
    pub pw_gid: __gid_t,
    pub pw_gecos: *mut ::core::ffi::c_char,
    pub pw_dir: *mut ::core::ffi::c_char,
    pub pw_shell: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dirent {
    pub d_ino: __ino_t,
    pub d_off: __off_t,
    pub d_reclen: ::core::ffi::c_ushort,
    pub d_type: ::core::ffi::c_uchar,
    pub d_name: [::core::ffi::c_char; 256],
}
pub type DIR = __dirstream;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_glob_t {
    pub gl_pathc: size_t,
    pub gl_matchc: size_t,
    pub gl_offs: size_t,
    pub gl_flags: ::core::ffi::c_int,
    pub gl_pathv: *mut *mut ::core::ffi::c_char,
    pub gl_statv: *mut *mut zend_stat_t,
    pub gl_errfunc: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    pub gl_closedir: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub gl_readdir: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut dirent>,
    pub gl_opendir:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_void>,
    pub gl_lstat: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, *mut zend_stat_t) -> ::core::ffi::c_int,
    >,
    pub gl_stat: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, *mut zend_stat_t) -> ::core::ffi::c_int,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct glob_lim {
    pub glim_malloc: size_t,
    pub glim_stat: size_t,
    pub glim_readdir: size_t,
}
pub type Char = u_short;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct glob_path_stat {
    pub gps_path: *mut ::core::ffi::c_char,
    pub gps_stat: *mut zend_stat_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cclass {
    pub name: *const ::core::ffi::c_char,
    pub isctype: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int>,
}
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
#[inline(always)]
unsafe extern "C" fn zend_strnlen(mut s: *const ::core::ffi::c_char, mut maxlen: size_t) -> size_t {
    return strnlen(s, maxlen);
}
pub const DEFAULT_SLASH: ::core::ffi::c_int = '/' as i32;
pub const PHP_GLOB_APPEND: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PHP_GLOB_DOOFFS: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const PHP_GLOB_ERR: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const PHP_GLOB_MARK: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const PHP_GLOB_NOCHECK: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const PHP_GLOB_NOSORT: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const PHP_GLOB_NOESCAPE: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const PHP_GLOB_NOSPACE: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const PHP_GLOB_ABORTED: ::core::ffi::c_int = -(2 as ::core::ffi::c_int);
pub const PHP_GLOB_NOMATCH: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
pub const PHP_GLOB_ALTDIRFUNC: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const PHP_GLOB_BRACE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const PHP_GLOB_MAGCHAR: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const PHP_GLOB_NOMAGIC: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const PHP_GLOB_TILDE: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const PHP_GLOB_LIMIT: ::core::ffi::c_int = 0x2000 as ::core::ffi::c_int;
pub const PHP_GLOB_KEEPSTAT: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const CIRCUMFLEX: ::core::ffi::c_int = '^' as i32;
pub const DOT: ::core::ffi::c_int = '.' as i32;
pub const EOS: ::core::ffi::c_int = '\0' as i32;
pub const LBRACKET: ::core::ffi::c_int = '[' as i32;
pub const NOT: ::core::ffi::c_int = '!' as i32;
pub const QUESTION: ::core::ffi::c_int = 63;
pub const QUOTE: ::core::ffi::c_int = '\\' as i32;
pub const RANGE: ::core::ffi::c_int = '-' as i32;
pub const RBRACKET: ::core::ffi::c_int = ']' as i32;
pub const SEP: ::core::ffi::c_int = DEFAULT_SLASH;
pub const STAR: ::core::ffi::c_int = 42;
pub const TILDE: ::core::ffi::c_int = '~' as i32;
pub const LBRACE: ::core::ffi::c_int = 123;
pub const RBRACE: ::core::ffi::c_int = 125;
pub const SLASH: ::core::ffi::c_int = '/' as i32;
pub const COMMA: ::core::ffi::c_int = ',' as i32;
pub const M_QUOTE: ::core::ffi::c_int = 0x8000 as ::core::ffi::c_int;
pub const M_PROTECT: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const M_MASK: ::core::ffi::c_int = 0xffff as ::core::ffi::c_int;
pub const M_ASCII: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
pub const M_ALL: Char = ('*' as i32 | M_QUOTE) as Char;
pub const M_END: Char = (']' as i32 | M_QUOTE) as Char;
pub const M_NOT: Char = ('!' as i32 | M_QUOTE) as Char;
pub const M_ONE: Char = ('?' as i32 | M_QUOTE) as Char;
pub const M_RNG: Char = ('-' as i32 | M_QUOTE) as Char;
pub const M_SET: Char = ('[' as i32 | M_QUOTE) as Char;
pub const M_CLASS: Char = (':' as i32 | M_QUOTE) as Char;
pub const PHP_GLOB_LIMIT_MALLOC: ::core::ffi::c_int = 65536 as ::core::ffi::c_int;
pub const PHP_GLOB_LIMIT_STAT: ::core::ffi::c_int = 2048 as ::core::ffi::c_int;
pub const PHP_GLOB_LIMIT_READDIR: ::core::ffi::c_int = 16384 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn php_glob(
    mut pattern: *const ::core::ffi::c_char,
    mut flags: ::core::ffi::c_int,
    mut errfunc: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, ::core::ffi::c_int) -> ::core::ffi::c_int,
    >,
    mut pglob: *mut php_glob_t,
) -> ::core::ffi::c_int {
    let mut patnext: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let mut c: ::core::ffi::c_int = 0;
    let mut bufnext: *mut Char = ::core::ptr::null_mut::<Char>();
    let mut bufend: *mut Char = ::core::ptr::null_mut::<Char>();
    let mut patbuf: [Char; 4096] = [0; 4096];
    let mut limit: glob_lim = glob_lim {
        glim_malloc: 0 as size_t,
        glim_stat: 0 as size_t,
        glim_readdir: 0 as size_t,
    };
    patnext = pattern as *mut uint8_t;
    if php_zend_type_core::flags_are_clear(flags, PHP_GLOB_APPEND) {
        (*pglob).gl_pathc = 0 as size_t;
        (*pglob).gl_pathv = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
        (*pglob).gl_statv = ::core::ptr::null_mut::<*mut zend_stat_t>();
        if php_zend_type_core::flags_are_clear(flags, PHP_GLOB_DOOFFS) {
            (*pglob).gl_offs = 0 as size_t;
        }
    }
    (*pglob).gl_flags = flags & !PHP_GLOB_MAGCHAR;
    (*pglob).gl_errfunc = errfunc;
    (*pglob).gl_matchc = 0 as size_t;
    if zend_strnlen(pattern, PATH_MAX as size_t) == PATH_MAX as size_t {
        return -(3 as ::core::ffi::c_int);
    }
    if (*pglob).gl_offs >= SSIZE_MAX as size_t
        || (*pglob).gl_pathc >= SSIZE_MAX as size_t
        || (*pglob).gl_pathc
            >= (SSIZE_MAX as size_t)
                .wrapping_sub((*pglob).gl_offs)
                .wrapping_sub(1 as size_t)
    {
        return PHP_GLOB_NOSPACE;
    }
    bufnext = &raw mut patbuf as *mut Char;
    bufend = bufnext
        .offset(PATH_MAX as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    if php_zend_type_core::flags_any_set(flags, PHP_GLOB_NOESCAPE) {
        while bufnext < bufend && {
            let fresh0 = patnext;
            patnext = patnext.offset(1);
            c = *fresh0 as ::core::ffi::c_int;
            c != EOS
        } {
            let fresh1 = bufnext;
            bufnext = bufnext.offset(1);
            *fresh1 = c as Char;
        }
    } else {
        while bufnext < bufend && {
            let fresh2 = patnext;
            patnext = patnext.offset(1);
            c = *fresh2 as ::core::ffi::c_int;
            c != EOS
        } {
            if c == QUOTE {
                let fresh3 = patnext;
                patnext = patnext.offset(1);
                c = *fresh3 as ::core::ffi::c_int;
                if c == EOS {
                    c = QUOTE;
                    patnext = patnext.offset(-1);
                }
                let fresh4 = bufnext;
                bufnext = bufnext.offset(1);
                *fresh4 = (c | M_PROTECT) as Char;
            } else {
                let fresh5 = bufnext;
                bufnext = bufnext.offset(1);
                *fresh5 = c as Char;
            }
        }
    }
    *bufnext = EOS as Char;
    if php_zend_type_core::flags_any_set(flags, PHP_GLOB_BRACE) {
        return globexp1(&raw mut patbuf as *mut Char, pglob, &raw mut limit);
    } else {
        return glob0(&raw mut patbuf as *mut Char, pglob, &raw mut limit);
    };
}
unsafe extern "C" fn globexp1(
    mut pattern: *const Char,
    mut pglob: *mut php_glob_t,
    mut limitp: *mut glob_lim,
) -> ::core::ffi::c_int {
    let mut ptr: *const Char = pattern;
    if *pattern.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == LBRACE
        && *pattern.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == RBRACE
        && *pattern.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == EOS
    {
        return glob0(pattern, pglob, limitp);
    }
    ptr = g_strchr(ptr, LBRACE) as *const Char;
    if php_zend_type_core::ptr_is_present(ptr.is_null()) {
        return globexp2(ptr, pattern, pglob, limitp);
    }
    return glob0(pattern, pglob, limitp);
}
unsafe extern "C" fn globexp2(
    mut ptr: *const Char,
    mut pattern: *const Char,
    mut pglob: *mut php_glob_t,
    mut limitp: *mut glob_lim,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut rv: ::core::ffi::c_int = 0;
    let mut lm: *mut Char = ::core::ptr::null_mut::<Char>();
    let mut ls: *mut Char = ::core::ptr::null_mut::<Char>();
    let mut pe: *const Char = ::core::ptr::null::<Char>();
    let mut pm: *const Char = ::core::ptr::null::<Char>();
    let mut pl: *const Char = ::core::ptr::null::<Char>();
    let mut patbuf: [Char; 4096] = [0; 4096];
    lm = &raw mut patbuf as *mut Char;
    pm = pattern;
    while pm != ptr {
        let fresh62 = pm;
        pm = pm.offset(1);
        let fresh63 = lm;
        lm = lm.offset(1);
        *fresh63 = *fresh62;
    }
    *lm = EOS as Char;
    ls = lm;
    i = 0 as ::core::ffi::c_int;
    ptr = ptr.offset(1);
    pe = ptr;
    while *pe != 0 {
        if *pe as ::core::ffi::c_int == LBRACKET {
            let fresh64 = pe;
            pe = pe.offset(1);
            pm = fresh64;
            while *pe as ::core::ffi::c_int != RBRACKET && *pe as ::core::ffi::c_int != EOS {
                pe = pe.offset(1);
            }
            if *pe as ::core::ffi::c_int == EOS {
                pe = pm;
            }
        } else if *pe as ::core::ffi::c_int == LBRACE {
            i += 1;
        } else if *pe as ::core::ffi::c_int == RBRACE {
            if i == 0 as ::core::ffi::c_int {
                break;
            }
            i -= 1;
        }
        pe = pe.offset(1);
    }
    if i != 0 as ::core::ffi::c_int || *pe as ::core::ffi::c_int == EOS {
        return glob0(&raw mut patbuf as *mut Char, pglob, limitp);
    }
    i = 0 as ::core::ffi::c_int;
    pm = ptr;
    pl = pm;
    while pm <= pe {
        let mut pb: *const Char = ::core::ptr::null::<Char>();
        let mut current_block_37: u64;
        match *pm as ::core::ffi::c_int {
            LBRACKET => {
                let fresh65 = pm;
                pm = pm.offset(1);
                pb = fresh65;
                while *pm as ::core::ffi::c_int != RBRACKET && *pm as ::core::ffi::c_int != EOS {
                    pm = pm.offset(1);
                }
                if *pm as ::core::ffi::c_int == EOS {
                    pm = pb;
                }
                current_block_37 = 9441801433784995173;
            }
            LBRACE => {
                i += 1;
                current_block_37 = 9441801433784995173;
            }
            RBRACE => {
                if php_zend_type_core::value_is_nonzero(i) {
                    i -= 1;
                    current_block_37 = 9441801433784995173;
                } else {
                    current_block_37 = 16432913894821498969;
                }
            }
            COMMA => {
                current_block_37 = 16432913894821498969;
            }
            _ => {
                current_block_37 = 9441801433784995173;
            }
        }
        match current_block_37 {
            16432913894821498969 => {
                if !(php_zend_type_core::value_is_nonzero(i) && *pm as ::core::ffi::c_int == COMMA) {
                    lm = ls;
                    while pl < pm {
                        let fresh66 = pl;
                        pl = pl.offset(1);
                        let fresh67 = lm;
                        lm = lm.offset(1);
                        *fresh67 = *fresh66;
                    }
                    pl = pe.offset(1 as ::core::ffi::c_int as isize);
                    loop {
                        let fresh68 = pl;
                        pl = pl.offset(1);
                        let fresh69 = lm;
                        lm = lm.offset(1);
                        *fresh69 = *fresh68;
                        if !(*fresh69 as ::core::ffi::c_int != EOS) {
                            break;
                        }
                    }
                    rv = globexp1(&raw mut patbuf as *mut Char, pglob, limitp);
                    if php_zend_type_core::value_is_nonzero(rv) && rv != PHP_GLOB_NOMATCH {
                        return rv;
                    }
                    pl = pm.offset(1 as ::core::ffi::c_int as isize);
                }
            }
            _ => {}
        }
        pm = pm.offset(1);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn globtilde(
    mut pattern: *const Char,
    mut patbuf: *mut Char,
    mut patbuf_len: size_t,
    mut pglob: *mut php_glob_t,
) -> *const Char {
    let mut pwstore: passwd = passwd {
        pw_name: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        pw_passwd: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        pw_uid: 0,
        pw_gid: 0,
        pw_gecos: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        pw_dir: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        pw_shell: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut pwd: *mut passwd = ::core::ptr::null_mut::<passwd>();
    let mut pwbuf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut h: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut p: *const Char = ::core::ptr::null::<Char>();
    let mut b: *mut Char = ::core::ptr::null_mut::<Char>();
    let mut eb: *mut Char = ::core::ptr::null_mut::<Char>();
    if *pattern as ::core::ffi::c_int != TILDE || php_zend_type_core::flags_are_clear((*pglob).gl_flags, PHP_GLOB_TILDE) {
        return pattern;
    }
    eb = patbuf.offset(patbuf_len.wrapping_sub(1 as size_t) as isize) as *mut Char;
    p = pattern.offset(1 as ::core::ffi::c_int as isize);
    h = patbuf as *mut ::core::ffi::c_char;
    while h < eb as *mut ::core::ffi::c_char
        && php_zend_type_core::value_is_nonzero(*p as ::core::ffi::c_int)
        && *p as ::core::ffi::c_int != SLASH
    {
        let fresh56 = p;
        p = p.offset(1);
        let fresh57 = h;
        h = h.offset(1);
        *fresh57 = *fresh56 as ::core::ffi::c_char;
    }
    *h = EOS as ::core::ffi::c_char;
    if *(patbuf as *mut ::core::ffi::c_char).offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        == EOS
    {
        h = getenv(b"HOME\0" as *const u8 as *const ::core::ffi::c_char);
        if php_zend_type_core::ptr_is_absent(h.is_null()) {
            getpwuid_r(
                getuid(),
                &raw mut pwstore,
                &raw mut pwbuf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
                &raw mut pwd,
            );
            if php_zend_type_core::ptr_is_absent(pwd.is_null()) {
                return pattern;
            } else {
                h = (*pwd).pw_dir;
            }
        }
    } else {
        getpwnam_r(
            patbuf as *mut ::core::ffi::c_char,
            &raw mut pwstore,
            &raw mut pwbuf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
            &raw mut pwd,
        );
        if php_zend_type_core::ptr_is_absent(pwd.is_null()) {
            return pattern;
        } else {
            h = (*pwd).pw_dir;
        }
    }
    b = patbuf;
    while b < eb && php_zend_type_core::value_is_nonzero(*h as ::core::ffi::c_int) {
        let fresh58 = h;
        h = h.offset(1);
        let fresh59 = b;
        b = b.offset(1);
        *fresh59 = *fresh58 as Char;
    }
    while b < eb && {
        let fresh60 = p;
        p = p.offset(1);
        let fresh61 = b;
        b = b.offset(1);
        *fresh61 = *fresh60;
        *fresh61 as ::core::ffi::c_int != EOS
    } {}
    *b = EOS as Char;
    return patbuf;
}
unsafe extern "C" fn g_strncmp(
    mut s1: *const Char,
    mut s2: *const ::core::ffi::c_char,
    mut n: size_t,
) -> ::core::ffi::c_int {
    let mut rv: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        let fresh52 = n;
        n = n.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh52)) {
            break;
        }
        let fresh53 = s2;
        s2 = s2.offset(1);
        rv = *(s1 as *mut Char) as ::core::ffi::c_int
            - *(fresh53 as *const ::core::ffi::c_uchar) as ::core::ffi::c_int;
        if php_zend_type_core::value_is_nonzero(rv) {
            break;
        }
        let fresh54 = s1;
        s1 = s1.offset(1);
        if *fresh54 as ::core::ffi::c_int == '\0' as i32 {
            break;
        }
    }
    return rv;
}
unsafe extern "C" fn g_charclass(
    mut patternp: *mut *const Char,
    mut bufnextp: *mut *mut Char,
) -> ::core::ffi::c_int {
    let mut pattern: *const Char = (*patternp).offset(1 as ::core::ffi::c_int as isize);
    let mut bufnext: *mut Char = *bufnextp;
    let mut colon: *const Char = ::core::ptr::null::<Char>();
    let mut cc: *const cclass = ::core::ptr::null::<cclass>();
    let mut len: size_t = 0;
    colon = g_strchr(pattern, ':' as i32);
    if php_zend_type_core::ptr_is_absent(colon.is_null())
        || *colon.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != ']' as i32
    {
        return 1 as ::core::ffi::c_int;
    }
    len = colon.offset_from(pattern) as ::core::ffi::c_long as size_t;
    cc = &raw const cclasses as *const cclass as *const cclass;
    while php_zend_type_core::ptr_is_present((*cc).name.is_null()) {
        if g_strncmp(pattern, (*cc).name, len) == 0
            && *(*cc).name.offset(len as isize) as ::core::ffi::c_int == '\0' as i32
        {
            break;
        }
        cc = cc.offset(1);
    }
    if php_zend_type_core::ptr_is_absent((*cc).name.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    let fresh50 = bufnext;
    bufnext = bufnext.offset(1);
    *fresh50 = M_CLASS;
    let fresh51 = bufnext;
    bufnext = bufnext.offset(1);
    *fresh51 = cc.offset_from(
        (&raw const cclasses as *const cclass).offset(0 as ::core::ffi::c_int as isize)
            as *const cclass,
    ) as ::core::ffi::c_long as Char;
    *bufnextp = bufnext;
    *patternp = (*patternp).offset(len.wrapping_add(3 as size_t) as isize);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn glob0(
    mut pattern: *const Char,
    mut pglob: *mut php_glob_t,
    mut limitp: *mut glob_lim,
) -> ::core::ffi::c_int {
    let mut qpatnext: *const Char = ::core::ptr::null::<Char>();
    let mut c: ::core::ffi::c_int = 0;
    let mut err: ::core::ffi::c_int = 0;
    let mut oldpathc: size_t = 0;
    let mut bufnext: *mut Char = ::core::ptr::null_mut::<Char>();
    let mut patbuf: [Char; 4096] = [0; 4096];
    qpatnext = globtilde(
        pattern,
        &raw mut patbuf as *mut Char,
        PATH_MAX as size_t,
        pglob,
    );
    oldpathc = (*pglob).gl_pathc;
    bufnext = &raw mut patbuf as *mut Char;
    loop {
        let fresh6 = qpatnext;
        qpatnext = qpatnext.offset(1);
        c = *fresh6 as ::core::ffi::c_int;
        if !(c != EOS) {
            break;
        }
        match c {
            LBRACKET => {
                c = *qpatnext as ::core::ffi::c_int;
                if c == CIRCUMFLEX {
                    c = NOT;
                }
                if c == NOT {
                    qpatnext = qpatnext.offset(1);
                }
                if *qpatnext as ::core::ffi::c_int == EOS
                    || g_strchr(qpatnext.offset(1 as ::core::ffi::c_int as isize), RBRACKET)
                        .is_null()
                {
                    let fresh7 = bufnext;
                    bufnext = bufnext.offset(1);
                    *fresh7 = LBRACKET as Char;
                    if c == NOT {
                        qpatnext = qpatnext.offset(-1);
                    }
                } else {
                    let fresh8 = bufnext;
                    bufnext = bufnext.offset(1);
                    *fresh8 = M_SET;
                    if c == NOT {
                        let fresh9 = bufnext;
                        bufnext = bufnext.offset(1);
                        *fresh9 = M_NOT;
                    }
                    let fresh10 = qpatnext;
                    qpatnext = qpatnext.offset(1);
                    c = *fresh10 as ::core::ffi::c_int;
                    loop {
                        if c == LBRACKET && *qpatnext as ::core::ffi::c_int == ':' as i32 {
                            loop {
                                err = g_charclass(&raw mut qpatnext, &raw mut bufnext);
                                if php_zend_type_core::value_is_nonzero(err) {
                                    break;
                                }
                                let fresh11 = qpatnext;
                                qpatnext = qpatnext.offset(1);
                                c = *fresh11 as ::core::ffi::c_int;
                                if !(c == LBRACKET && *qpatnext as ::core::ffi::c_int == ':' as i32)
                                {
                                    break;
                                }
                            }
                            if err == -(1 as ::core::ffi::c_int)
                                && php_zend_type_core::flags_are_clear((*pglob).gl_flags, PHP_GLOB_NOCHECK)
                            {
                                return PHP_GLOB_NOMATCH;
                            }
                            if c == RBRACKET {
                                break;
                            }
                        }
                        let fresh12 = bufnext;
                        bufnext = bufnext.offset(1);
                        *fresh12 = (c & M_ASCII) as Char;
                        if *qpatnext as ::core::ffi::c_int == RANGE && {
                            c = *qpatnext.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int;
                            c != RBRACKET
                        } {
                            let fresh13 = bufnext;
                            bufnext = bufnext.offset(1);
                            *fresh13 = M_RNG;
                            let fresh14 = bufnext;
                            bufnext = bufnext.offset(1);
                            *fresh14 = (c & M_ASCII) as Char;
                            qpatnext = qpatnext.offset(2 as ::core::ffi::c_int as isize);
                        }
                        let fresh15 = qpatnext;
                        qpatnext = qpatnext.offset(1);
                        c = *fresh15 as ::core::ffi::c_int;
                        if !(c != RBRACKET) {
                            break;
                        }
                    }
                    (*pglob).gl_flags |= PHP_GLOB_MAGCHAR;
                    let fresh16 = bufnext;
                    bufnext = bufnext.offset(1);
                    *fresh16 = M_END;
                }
            }
            QUESTION => {
                (*pglob).gl_flags |= PHP_GLOB_MAGCHAR;
                let fresh17 = bufnext;
                bufnext = bufnext.offset(1);
                *fresh17 = M_ONE;
            }
            STAR => {
                (*pglob).gl_flags |= PHP_GLOB_MAGCHAR;
                if bufnext == &raw mut patbuf as *mut Char
                    || *bufnext.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                        != M_ALL as ::core::ffi::c_int
                {
                    let fresh18 = bufnext;
                    bufnext = bufnext.offset(1);
                    *fresh18 = M_ALL;
                }
            }
            _ => {
                let fresh19 = bufnext;
                bufnext = bufnext.offset(1);
                *fresh19 = (c & M_ASCII) as Char;
            }
        }
    }
    *bufnext = EOS as Char;
    err = glob1(
        &raw mut patbuf as *mut Char,
        (&raw mut patbuf as *mut Char)
            .offset(PATH_MAX as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)),
        pglob,
        limitp,
    );
    if err != 0 as ::core::ffi::c_int {
        return err;
    }
    if (*pglob).gl_pathc == oldpathc {
        if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_NOCHECK)
            || php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_NOMAGIC)
                && php_zend_type_core::flags_are_clear((*pglob).gl_flags, PHP_GLOB_MAGCHAR)
        {
            return globextend(
                pattern,
                pglob,
                limitp,
                ::core::ptr::null_mut::<zend_stat_t>(),
            );
        } else {
            return -(3 as ::core::ffi::c_int);
        }
    }
    if php_zend_type_core::flags_are_clear((*pglob).gl_flags, PHP_GLOB_NOSORT) {
        if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_KEEPSTAT) {
            let mut path_stat: *mut glob_path_stat = ::core::ptr::null_mut::<glob_path_stat>();
            let mut i: size_t = 0;
            let mut n: size_t = (*pglob).gl_pathc.wrapping_sub(oldpathc);
            let mut o: size_t = (*pglob).gl_offs.wrapping_add(oldpathc);
            path_stat = calloc(n, ::core::mem::size_of::<glob_path_stat>() as size_t)
                as *mut glob_path_stat;
            if php_zend_type_core::ptr_is_absent(path_stat.is_null()) {
                return PHP_GLOB_NOSPACE;
            }
            i = 0 as size_t;
            while i < n {
                let ref mut fresh20 = (*path_stat.offset(i as isize)).gps_path;
                *fresh20 = *(*pglob).gl_pathv.offset(o.wrapping_add(i) as isize);
                let ref mut fresh21 = (*path_stat.offset(i as isize)).gps_stat;
                *fresh21 = *(*pglob).gl_statv.offset(o.wrapping_add(i) as isize);
                i = i.wrapping_add(1);
            }
            qsort(
                path_stat as *mut ::core::ffi::c_void,
                n,
                ::core::mem::size_of::<glob_path_stat>() as size_t,
                Some(
                    compare_gps
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
            );
            i = 0 as size_t;
            while i < n {
                let ref mut fresh22 = *(*pglob).gl_pathv.offset(o.wrapping_add(i) as isize);
                *fresh22 = (*path_stat.offset(i as isize)).gps_path;
                let ref mut fresh23 = *(*pglob).gl_statv.offset(o.wrapping_add(i) as isize);
                *fresh23 = (*path_stat.offset(i as isize)).gps_stat;
                i = i.wrapping_add(1);
            }
            free(path_stat as *mut ::core::ffi::c_void);
        } else {
            qsort(
                (*pglob)
                    .gl_pathv
                    .offset((*pglob).gl_offs as isize)
                    .offset(oldpathc as isize) as *mut ::core::ffi::c_void,
                (*pglob).gl_pathc.wrapping_sub(oldpathc),
                ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
                Some(
                    compare
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
            );
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn compare(
    mut p: *const ::core::ffi::c_void,
    mut q: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return strcmp(
        *(p as *mut *mut ::core::ffi::c_char),
        *(q as *mut *mut ::core::ffi::c_char),
    );
}
unsafe extern "C" fn compare_gps(
    mut _p: *const ::core::ffi::c_void,
    mut _q: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut p: *const glob_path_stat = _p as *const glob_path_stat;
    let mut q: *const glob_path_stat = _q as *const glob_path_stat;
    return strcmp((*p).gps_path, (*q).gps_path);
}
unsafe extern "C" fn glob1(
    mut pattern: *mut Char,
    mut pattern_last: *mut Char,
    mut pglob: *mut php_glob_t,
    mut limitp: *mut glob_lim,
) -> ::core::ffi::c_int {
    let mut pathbuf: [Char; 4096] = [0; 4096];
    if *pattern as ::core::ffi::c_int == EOS {
        return 0 as ::core::ffi::c_int;
    }
    return glob2(
        &raw mut pathbuf as *mut Char,
        (&raw mut pathbuf as *mut Char)
            .offset(PATH_MAX as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)),
        &raw mut pathbuf as *mut Char,
        (&raw mut pathbuf as *mut Char)
            .offset(PATH_MAX as isize)
            .offset(-(1 as ::core::ffi::c_int as isize)),
        pattern,
        pattern_last,
        pglob,
        limitp,
    );
}
unsafe extern "C" fn glob2(
    mut pathbuf: *mut Char,
    mut pathbuf_last: *mut Char,
    mut pathend: *mut Char,
    mut pathend_last: *mut Char,
    mut pattern: *mut Char,
    mut pattern_last: *mut Char,
    mut pglob: *mut php_glob_t,
    mut limitp: *mut glob_lim,
) -> ::core::ffi::c_int {
    let mut sb: zend_stat_t = stat {
        st_dev: 0,
        st_ino: 0,
        st_nlink: 0,
        st_mode: 0,
        st_uid: 0,
        st_gid: 0,
        __pad0: 0,
        st_rdev: 0,
        st_size: 0,
        st_blksize: 0,
        st_blocks: 0,
        st_atim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_mtim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_ctim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        __glibc_reserved: [0; 3],
    };
    let mut p: *mut Char = ::core::ptr::null_mut::<Char>();
    let mut q: *mut Char = ::core::ptr::null_mut::<Char>();
    let mut anymeta: ::core::ffi::c_int = 0;
    anymeta = 0 as ::core::ffi::c_int;
    loop {
        if *pattern as ::core::ffi::c_int == EOS {
            *pathend = EOS as Char;
            if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_LIMIT) && {
                let fresh34 = (*limitp).glim_stat;
                (*limitp).glim_stat = (*limitp).glim_stat.wrapping_add(1);
                fresh34 >= PHP_GLOB_LIMIT_STAT as size_t
            } {
                *__errno_location() = 0 as ::core::ffi::c_int;
                let fresh35 = pathend;
                pathend = pathend.offset(1);
                *fresh35 = SEP as Char;
                *pathend = EOS as Char;
                return -(1 as ::core::ffi::c_int);
            }
            if g_lstat(pathbuf, &raw mut sb, pglob) != 0 {
                return 0 as ::core::ffi::c_int;
            }
            if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_MARK)
                && *pathend.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int != SEP
                && (sb.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t
                    || sb.st_mode & __S_IFMT as __mode_t == 0o120000 as __mode_t
                        && g_stat(pathbuf, &raw mut sb, pglob) == 0 as ::core::ffi::c_int
                        && sb.st_mode & __S_IFMT as __mode_t == 0o40000 as __mode_t)
            {
                if pathend.offset(1 as ::core::ffi::c_int as isize) > pathend_last {
                    return 1 as ::core::ffi::c_int;
                }
                let fresh36 = pathend;
                pathend = pathend.offset(1);
                *fresh36 = SEP as Char;
                *pathend = EOS as Char;
            }
            (*pglob).gl_matchc = (*pglob).gl_matchc.wrapping_add(1);
            return globextend(pathbuf, pglob, limitp, &raw mut sb);
        }
        q = pathend;
        p = pattern;
        while *p as ::core::ffi::c_int != EOS && !(*p as ::core::ffi::c_int == '/' as i32) {
            if php_zend_type_core::flags_any_set(*p as ::core::ffi::c_int, M_QUOTE) {
                anymeta = 1 as ::core::ffi::c_int;
            }
            if q.offset(1 as ::core::ffi::c_int as isize) > pathend_last {
                return 1 as ::core::ffi::c_int;
            }
            let fresh37 = p;
            p = p.offset(1);
            let fresh38 = q;
            q = q.offset(1);
            *fresh38 = *fresh37;
        }
        if php_zend_type_core::value_is_zero(anymeta) {
            pathend = q;
            pattern = p;
            while *pattern as ::core::ffi::c_int == '/' as i32 {
                if pathend.offset(1 as ::core::ffi::c_int as isize) > pathend_last {
                    return 1 as ::core::ffi::c_int;
                }
                let fresh39 = pattern;
                pattern = pattern.offset(1);
                let fresh40 = pathend;
                pathend = pathend.offset(1);
                *fresh40 = *fresh39;
            }
        } else {
            return glob3(
                pathbuf,
                pathbuf_last,
                pathend,
                pathend_last,
                pattern,
                p,
                pattern_last,
                pglob,
                limitp,
            );
        }
    }
}
unsafe extern "C" fn glob3(
    mut pathbuf: *mut Char,
    mut pathbuf_last: *mut Char,
    mut pathend: *mut Char,
    mut pathend_last: *mut Char,
    mut pattern: *mut Char,
    mut restpattern: *mut Char,
    mut restpattern_last: *mut Char,
    mut pglob: *mut php_glob_t,
    mut limitp: *mut glob_lim,
) -> ::core::ffi::c_int {
    let mut dp: *mut dirent = ::core::ptr::null_mut::<dirent>();
    let mut dirp: *mut DIR = ::core::ptr::null_mut::<DIR>();
    let mut err: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut readdirfunc: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut dirent> =
        None;
    if pathend > pathend_last {
        return 1 as ::core::ffi::c_int;
    }
    *pathend = EOS as Char;
    *__errno_location() = 0 as ::core::ffi::c_int;
    dirp = g_opendir(pathbuf, pglob);
    if php_zend_type_core::ptr_is_absent(dirp.is_null()) {
        if (*pglob).gl_errfunc.is_some() {
            if g_Ctoc(
                pathbuf,
                &raw mut buf as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
            ) != 0
            {
                return -(2 as ::core::ffi::c_int);
            }
            if (*pglob).gl_errfunc.expect("non-null function pointer")(
                &raw mut buf as *mut ::core::ffi::c_char,
                *__errno_location(),
            ) != 0
                || php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_ERR)
            {
                return -(2 as ::core::ffi::c_int);
            }
        }
        return 0 as ::core::ffi::c_int;
    }
    err = 0 as ::core::ffi::c_int;
    if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_ALTDIRFUNC) {
        readdirfunc = (*pglob).gl_readdir;
    } else {
        readdirfunc = ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut DIR) -> *mut dirent>,
            Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut dirent>,
        >(Some(
            readdir as unsafe extern "C" fn(*mut DIR) -> *mut dirent,
        ));
    }
    loop {
        dp = Some(readdirfunc.expect("non-null function pointer"))
            .expect("non-null function pointer")(dirp as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_absent(dp.is_null()) {
            break;
        }
        let mut sc: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
        let mut dc: *mut Char = ::core::ptr::null_mut::<Char>();
        if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_LIMIT) && {
            let fresh41 = (*limitp).glim_readdir;
            (*limitp).glim_readdir = (*limitp).glim_readdir.wrapping_add(1);
            fresh41 >= PHP_GLOB_LIMIT_READDIR as size_t
        } {
            *__errno_location() = 0 as ::core::ffi::c_int;
            let fresh42 = pathend;
            pathend = pathend.offset(1);
            *fresh42 = SEP as Char;
            *pathend = EOS as Char;
            err = PHP_GLOB_NOSPACE;
            break;
        } else {
            if (*dp).d_name[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == DOT
                && *pattern as ::core::ffi::c_int != DOT
            {
                continue;
            }
            dc = pathend;
            sc = &raw mut (*dp).d_name as *mut ::core::ffi::c_char as *mut uint8_t;
            while dc < pathend_last && {
                let fresh43 = sc;
                sc = sc.offset(1);
                let fresh44 = dc;
                dc = dc.offset(1);
                *fresh44 = *fresh43 as Char;
                *fresh44 as ::core::ffi::c_int != EOS
            } {}
            if dc >= pathend_last {
                *dc = EOS as Char;
                err = 1 as ::core::ffi::c_int;
                break;
            } else if match_0(pathend, pattern, restpattern) == 0 {
                *pathend = EOS as Char;
            } else {
                dc = dc.offset(-1);
                err = glob2(
                    pathbuf,
                    pathbuf_last,
                    dc,
                    pathend_last,
                    restpattern,
                    restpattern_last,
                    pglob,
                    limitp,
                );
                if php_zend_type_core::value_is_nonzero(err) {
                    break;
                }
            }
        }
    }
    if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_ALTDIRFUNC) {
        Some((*pglob).gl_closedir.expect("non-null function pointer"))
            .expect("non-null function pointer")(dirp as *mut ::core::ffi::c_void);
    } else {
        closedir(dirp);
    }
    return err;
}
unsafe extern "C" fn globextend(
    mut path: *const Char,
    mut pglob: *mut php_glob_t,
    mut limitp: *mut glob_lim,
    mut sb: *mut zend_stat_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut pathv: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut i: size_t = 0;
    let mut newn: size_t = 0;
    let mut len: size_t = 0;
    let mut copy: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut p: *const Char = ::core::ptr::null::<Char>();
    let mut statv: *mut *mut zend_stat_t = ::core::ptr::null_mut::<*mut zend_stat_t>();
    newn = (2 as size_t)
        .wrapping_add((*pglob).gl_pathc)
        .wrapping_add((*pglob).gl_offs);
    if !((*pglob).gl_offs >= SSIZE_MAX as size_t
        || (*pglob).gl_pathc >= SSIZE_MAX as size_t
        || newn >= SSIZE_MAX as size_t
        || (SIZE_MAX as usize)
            .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            <= newn
        || (SIZE_MAX as usize).wrapping_div(::core::mem::size_of::<*mut zend_stat_t>() as usize)
            <= newn)
    {
        pathv = reallocarray(
            (*pglob).gl_pathv as *mut ::core::ffi::c_void,
            newn,
            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t,
        ) as *mut *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(pathv.is_null()) {
            if php_zend_type_core::ptr_is_absent((*pglob).gl_pathv.is_null()) && php_zend_type_core::value_is_positive((*pglob).gl_offs) {
                pathv = pathv.offset((*pglob).gl_offs as isize);
                i = (*pglob).gl_offs;
                while php_zend_type_core::value_is_positive(i) {
                    pathv = pathv.offset(-1);
                    *pathv = ::core::ptr::null_mut::<::core::ffi::c_char>();
                    i = i.wrapping_sub(1);
                }
            }
            (*pglob).gl_pathv = pathv;
            if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_KEEPSTAT) {
                statv = reallocarray(
                    (*pglob).gl_statv as *mut ::core::ffi::c_void,
                    newn,
                    ::core::mem::size_of::<*mut zend_stat_t>() as size_t,
                ) as *mut *mut zend_stat_t;
                if php_zend_type_core::ptr_is_absent(statv.is_null()) {
                    current_block = 380327443590927477;
                } else {
                    if php_zend_type_core::ptr_is_absent((*pglob).gl_statv.is_null()) && php_zend_type_core::value_is_positive((*pglob).gl_offs) {
                        statv = statv.offset((*pglob).gl_offs as isize);
                        i = (*pglob).gl_offs;
                        while php_zend_type_core::value_is_positive(i) {
                            statv = statv.offset(-1);
                            *statv = ::core::ptr::null_mut::<zend_stat_t>();
                            i = i.wrapping_sub(1);
                        }
                    }
                    (*pglob).gl_statv = statv;
                    if php_zend_type_core::ptr_is_absent(sb.is_null()) {
                        let ref mut fresh24 = *statv
                            .offset((*pglob).gl_offs.wrapping_add((*pglob).gl_pathc) as isize);
                        *fresh24 = ::core::ptr::null_mut::<zend_stat_t>();
                        current_block = 7245201122033322888;
                    } else {
                        (*limitp).glim_malloc = ((*limitp).glim_malloc as ::core::ffi::c_ulong)
                            .wrapping_add(::core::mem::size_of::<zend_stat_t>() as usize
                                as ::core::ffi::c_ulong)
                            as size_t as size_t;
                        if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_LIMIT)
                            && (*limitp).glim_malloc >= PHP_GLOB_LIMIT_MALLOC as size_t
                        {
                            *__errno_location() = 0 as ::core::ffi::c_int;
                            return -(1 as ::core::ffi::c_int);
                        }
                        let ref mut fresh25 = *statv
                            .offset((*pglob).gl_offs.wrapping_add((*pglob).gl_pathc) as isize);
                        *fresh25 = malloc(::core::mem::size_of::<zend_stat_t>() as size_t)
                            as *mut zend_stat_t;
                        if php_zend_type_core::ptr_is_absent((*fresh25).is_null()) {
                            current_block = 3791928179738306509;
                        } else {
                            memcpy(
                                *statv.offset(
                                    (*pglob).gl_offs.wrapping_add((*pglob).gl_pathc) as isize
                                ) as *mut ::core::ffi::c_void,
                                sb as *const ::core::ffi::c_void,
                                ::core::mem::size_of::<zend_stat_t>() as size_t,
                            );
                            current_block = 7245201122033322888;
                        }
                    }
                    match current_block {
                        3791928179738306509 => {}
                        _ => {
                            let ref mut fresh26 = *statv.offset(
                                (*pglob)
                                    .gl_offs
                                    .wrapping_add((*pglob).gl_pathc)
                                    .wrapping_add(1 as size_t)
                                    as isize,
                            );
                            *fresh26 = ::core::ptr::null_mut::<zend_stat_t>();
                            current_block = 11048769245176032998;
                        }
                    }
                }
            } else {
                current_block = 11048769245176032998;
            }
            match current_block {
                380327443590927477 => {}
                _ => {
                    match current_block {
                        11048769245176032998 => {
                            p = path;
                            loop {
                                let fresh27 = p;
                                p = p.offset(1);
                                if !(*fresh27 != 0) {
                                    break;
                                }
                            }
                            len = p.offset_from(path) as ::core::ffi::c_long as size_t;
                            (*limitp).glim_malloc = (*limitp).glim_malloc.wrapping_add(len);
                            copy = malloc(len) as *mut ::core::ffi::c_char;
                            if php_zend_type_core::ptr_is_present(copy.is_null()) {
                                if g_Ctoc(path, copy, len) != 0 {
                                    free(copy as *mut ::core::ffi::c_void);
                                    return -(1 as ::core::ffi::c_int);
                                }
                                let fresh28 = (*pglob).gl_pathc;
                                (*pglob).gl_pathc = (*pglob).gl_pathc.wrapping_add(1);
                                let ref mut fresh29 =
                                    *pathv.offset((*pglob).gl_offs.wrapping_add(fresh28) as isize);
                                *fresh29 = copy;
                            }
                            let ref mut fresh30 = *pathv
                                .offset((*pglob).gl_offs.wrapping_add((*pglob).gl_pathc) as isize);
                            *fresh30 = ::core::ptr::null_mut::<::core::ffi::c_char>();
                            if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_LIMIT)
                                && newn
                                    .wrapping_mul(
                                        ::core::mem::size_of::<*mut ::core::ffi::c_char>()
                                            as size_t,
                                    )
                                    .wrapping_add((*limitp).glim_malloc)
                                    > PHP_GLOB_LIMIT_MALLOC as size_t
                            {
                                *__errno_location() = 0 as ::core::ffi::c_int;
                                return -(1 as ::core::ffi::c_int);
                            }
                        }
                        _ => {}
                    }
                    return if php_zend_type_core::ptr_is_absent(copy.is_null()) {
                        PHP_GLOB_NOSPACE
                    } else {
                        0 as ::core::ffi::c_int
                    };
                }
            }
        }
    }
    i = (*pglob).gl_offs;
    while i < newn.wrapping_sub(2 as size_t) {
        if php_zend_type_core::ptr_is_present((*pglob).gl_pathv.is_null()) && !(*(*pglob).gl_pathv.offset(i as isize)).is_null() {
            free(*(*pglob).gl_pathv.offset(i as isize) as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_KEEPSTAT)
            && php_zend_type_core::ptr_is_present((*pglob).gl_pathv.is_null())
            && !(*(*pglob).gl_pathv.offset(i as isize)).is_null()
        {
            free(*(*pglob).gl_statv.offset(i as isize) as *mut ::core::ffi::c_void);
        }
        i = i.wrapping_add(1);
    }
    free((*pglob).gl_pathv as *mut ::core::ffi::c_void);
    (*pglob).gl_pathv = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    free((*pglob).gl_statv as *mut ::core::ffi::c_void);
    (*pglob).gl_statv = ::core::ptr::null_mut::<*mut zend_stat_t>();
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn match_0(
    mut name: *mut Char,
    mut pat: *mut Char,
    mut patend: *mut Char,
) -> ::core::ffi::c_int {
    let mut ok: ::core::ffi::c_int = 0;
    let mut negate_range: ::core::ffi::c_int = 0;
    let mut c: Char = 0;
    let mut k: Char = 0;
    let mut nextp: *mut Char = ::core::ptr::null_mut::<Char>();
    let mut nextn: *mut Char = ::core::ptr::null_mut::<Char>();
    loop {
        if pat < patend {
            let fresh45 = pat;
            pat = pat.offset(1);
            c = *fresh45;
            match c as ::core::ffi::c_int & M_MASK {
                32810 => {
                    while pat < patend
                        && *pat as ::core::ffi::c_int & M_MASK == M_ALL as ::core::ffi::c_int
                    {
                        pat = pat.offset(1);
                    }
                    if pat == patend {
                        return 1 as ::core::ffi::c_int;
                    }
                    if *name as ::core::ffi::c_int == EOS {
                        return 0 as ::core::ffi::c_int;
                    }
                    nextn = name.offset(1 as ::core::ffi::c_int as isize);
                    nextp = pat.offset(-(1 as ::core::ffi::c_int as isize));
                    continue;
                }
                32831 => {
                    let fresh46 = name;
                    name = name.offset(1);
                    if !(*fresh46 as ::core::ffi::c_int == EOS) {
                        continue;
                    }
                }
                32859 => {
                    ok = 0 as ::core::ffi::c_int;
                    let fresh47 = name;
                    name = name.offset(1);
                    k = *fresh47;
                    if !(k as ::core::ffi::c_int == EOS) {
                        negate_range = (*pat as ::core::ffi::c_int & M_MASK
                            == M_NOT as ::core::ffi::c_int)
                            as ::core::ffi::c_int;
                        if negate_range != EOS {
                            pat = pat.offset(1);
                        }
                        loop {
                            let fresh48 = pat;
                            pat = pat.offset(1);
                            c = *fresh48;
                            if !(c as ::core::ffi::c_int & M_MASK != M_END as ::core::ffi::c_int) {
                                break;
                            }
                            if c as ::core::ffi::c_int & M_MASK == M_CLASS as ::core::ffi::c_int {
                                let mut idx: Char = (*pat as ::core::ffi::c_int & M_MASK) as Char;
                                if (idx as usize) < NCCLASSES
                                    && cclasses[idx as usize]
                                        .isctype
                                        .expect("non-null function pointer")(
                                        k as ::core::ffi::c_int,
                                    ) != 0
                                {
                                    ok = 1 as ::core::ffi::c_int;
                                }
                                pat = pat.offset(1);
                            }
                            if *pat as ::core::ffi::c_int & M_MASK == M_RNG as ::core::ffi::c_int {
                                if c as ::core::ffi::c_int <= k as ::core::ffi::c_int
                                    && k as ::core::ffi::c_int
                                        <= *pat.offset(1 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_int
                                {
                                    ok = 1 as ::core::ffi::c_int;
                                }
                                pat = pat.offset(2 as ::core::ffi::c_int as isize);
                            } else if c as ::core::ffi::c_int == k as ::core::ffi::c_int {
                                ok = 1 as ::core::ffi::c_int;
                            }
                        }
                        if !(ok == negate_range) {
                            continue;
                        }
                    }
                }
                _ => {
                    let fresh49 = name;
                    name = name.offset(1);
                    if !(*fresh49 as ::core::ffi::c_int != c as ::core::ffi::c_int) {
                        continue;
                    }
                }
            }
        } else if *name as ::core::ffi::c_int == EOS {
            return 1 as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_absent(nextn.is_null()) {
            break;
        }
        pat = nextp;
        name = nextn;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_globfree(mut pglob: *mut php_glob_t) {
    let mut i: size_t = 0;
    let mut pp: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_present((*pglob).gl_pathv.is_null()) {
        pp = (*pglob).gl_pathv.offset((*pglob).gl_offs as isize);
        i = (*pglob).gl_pathc;
        loop {
            let fresh70 = i;
            i = i.wrapping_sub(1);
            if !(php_zend_type_core::value_is_nonzero(fresh70)) {
                break;
            }
            free(*pp as *mut ::core::ffi::c_void);
            pp = pp.offset(1);
        }
        free((*pglob).gl_pathv as *mut ::core::ffi::c_void);
        (*pglob).gl_pathv = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present((*pglob).gl_statv.is_null()) {
        i = 0 as size_t;
        while i < (*pglob).gl_pathc {
            free(*(*pglob).gl_statv.offset(i as isize) as *mut ::core::ffi::c_void);
            i = i.wrapping_add(1);
        }
        free((*pglob).gl_statv as *mut ::core::ffi::c_void);
        (*pglob).gl_statv = ::core::ptr::null_mut::<*mut zend_stat_t>();
    }
}
unsafe extern "C" fn g_opendir(mut str: *mut Char, mut pglob: *mut php_glob_t) -> *mut DIR {
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    if *str == 0 {
        strlcpy(
            &raw mut buf as *mut ::core::ffi::c_char,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
        );
    } else if g_Ctoc(
        str,
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
    ) != 0
    {
        return ::core::ptr::null_mut::<DIR>();
    }
    if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_ALTDIRFUNC) {
        return Some((*pglob).gl_opendir.expect("non-null function pointer"))
            .expect("non-null function pointer")(
            &raw mut buf as *mut ::core::ffi::c_char
        ) as *mut DIR;
    }
    return opendir(&raw mut buf as *mut ::core::ffi::c_char);
}
unsafe extern "C" fn g_lstat(
    mut fn_0: *mut Char,
    mut sb: *mut zend_stat_t,
    mut pglob: *mut php_glob_t,
) -> ::core::ffi::c_int {
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    if g_Ctoc(
        fn_0,
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_ALTDIRFUNC) {
        return Some((*pglob).gl_lstat.expect("non-null function pointer"))
            .expect("non-null function pointer")(
            &raw mut buf as *mut ::core::ffi::c_char, sb
        );
    }
    return lstat(&raw mut buf as *mut ::core::ffi::c_char, sb as *mut stat);
}
unsafe extern "C" fn g_stat(
    mut fn_0: *mut Char,
    mut sb: *mut zend_stat_t,
    mut pglob: *mut php_glob_t,
) -> ::core::ffi::c_int {
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    if g_Ctoc(
        fn_0,
        &raw mut buf as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if php_zend_type_core::flags_any_set((*pglob).gl_flags, PHP_GLOB_ALTDIRFUNC) {
        return Some((*pglob).gl_stat.expect("non-null function pointer"))
            .expect("non-null function pointer")(
            &raw mut buf as *mut ::core::ffi::c_char, sb
        );
    }
    return stat(&raw mut buf as *mut ::core::ffi::c_char, sb as *mut stat);
}
unsafe extern "C" fn g_strchr(mut str: *const Char, mut ch: ::core::ffi::c_int) -> *mut Char {
    loop {
        if *str as ::core::ffi::c_int == ch {
            return str as *mut Char;
        }
        let fresh55 = str;
        str = str.offset(1);
        if !(*fresh55 != 0) {
            break;
        }
    }
    return ::core::ptr::null_mut::<Char>();
}
unsafe extern "C" fn g_Ctoc(
    mut str: *const Char,
    mut buf: *mut ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    loop {
        let fresh31 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh31)) {
            break;
        }
        let fresh32 = str;
        str = str.offset(1);
        let fresh33 = buf;
        buf = buf.offset(1);
        *fresh33 = *fresh32 as ::core::ffi::c_char;
        if *fresh33 as ::core::ffi::c_int == EOS {
            return 0 as ::core::ffi::c_int;
        }
    }
    return 1 as ::core::ffi::c_int;
}
static mut cclasses: [cclass; 13] = unsafe {
    [
        cclass {
            name: b"alnum\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                isalnum as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"alpha\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                isalpha as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"blank\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                isblank as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"cntrl\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                iscntrl as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"digit\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                isdigit as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"graph\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                isgraph as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"lower\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                islower as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"print\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                isprint as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"punct\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                ispunct as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"space\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                isspace as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"upper\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                isupper as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: b"xdigit\0" as *const u8 as *const ::core::ffi::c_char,
            isctype: Some(
                isxdigit as unsafe extern "C" fn(::core::ffi::c_int) -> ::core::ffi::c_int,
            ),
        },
        cclass {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            isctype: None,
        },
    ]
};
pub const NCCLASSES: usize = (::core::mem::size_of::<[cclass; 13]>() as usize)
    .wrapping_div(::core::mem::size_of::<cclass>() as usize)
    .wrapping_sub(1 as usize);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const LONG_MAX: ::core::ffi::c_long = __LONG_MAX__;
pub const SSIZE_MAX: ::core::ffi::c_long = LONG_MAX;
pub const PATH_MAX: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
pub const __LONG_MAX__: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
