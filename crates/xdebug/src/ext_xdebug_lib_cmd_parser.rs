extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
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
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn xdebug_str_create(c: *const ::core::ffi::c_char, len: size_t) -> *mut xdebug_str;
    fn xdebug_str_free(s: *mut xdebug_str);
    fn xdebug_stripcslashes(str: *mut ::core::ffi::c_char, len: *mut ::core::ffi::c_int);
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
pub struct xdebug_dbgp_arg {
    pub value: [*mut xdebug_str; 27],
}
pub const XDEBUG_ERROR_OK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const XDEBUG_ERROR_PARSE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const XDEBUG_ERROR_DUP_ARG: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const STATE_NORMAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const STATE_QUOTED: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const STATE_OPT_FOLLOWS: ::core::ffi::c_int = 2;
pub const STATE_SEP_FOLLOWS: ::core::ffi::c_int = 3;
pub const STATE_VALUE_FOLLOWS_FIRST_CHAR: ::core::ffi::c_int = 4;
pub const STATE_VALUE_FOLLOWS: ::core::ffi::c_int = 5;
pub const STATE_SKIP_CHAR: ::core::ffi::c_int = 6;
pub const STATE_ESCAPED_CHAR_FOLLOWS: ::core::ffi::c_int = 7;
#[no_mangle]
pub unsafe extern "C" fn xdebug_cmd_arg_dtor(mut arg: *mut xdebug_dbgp_arg) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 27 as ::core::ffi::c_int {
        if !(*arg).value[i as usize].is_null() {
            xdebug_str_free((*arg).value[i as usize]);
        }
        i += 1;
    }
    free(arg as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_cmd_parse(
    mut line: *const ::core::ffi::c_char,
    mut cmd: *mut *mut ::core::ffi::c_char,
    mut ret_args: *mut *mut xdebug_dbgp_arg,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut args: *mut xdebug_dbgp_arg = ::core::ptr::null_mut::<xdebug_dbgp_arg>();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut state: ::core::ffi::c_int = 0;
    let mut charescaped: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut opt: ::core::ffi::c_char = ' ' as i32 as ::core::ffi::c_char;
    let mut value_begin: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    args = malloc(::core::mem::size_of::<xdebug_dbgp_arg>() as size_t)
        as *mut xdebug_dbgp_arg;
    memset(
        &raw mut (*args).value as *mut *mut xdebug_str as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[*mut xdebug_str; 27]>() as size_t,
    );
    *cmd = ::core::ptr::null_mut::<::core::ffi::c_char>();
    ptr = strchr(line, ' ' as i32);
    if php_zend_type_core::ptr_is_absent(ptr.is_null()) {
        if strlen(line) != 0 {
            *cmd = strdup(line);
            *ret_args = args;
            return XDEBUG_ERROR_OK;
        }
    } else {
        *cmd = calloc(
            1 as size_t,
            (ptr.offset_from(line) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
                as size_t,
        ) as *mut ::core::ffi::c_char;
        memcpy(
            *cmd as *mut ::core::ffi::c_void,
            line as *const ::core::ffi::c_void,
            ptr.offset_from(line) as ::core::ffi::c_long as size_t,
        );
        state = STATE_NORMAL;
        loop {
            ptr = ptr.offset(1);
            match state {
                STATE_NORMAL => {
                    if *ptr as ::core::ffi::c_int != '-' as i32 {
                        current_block = 1023686743802444372;
                        break;
                    }
                    state = STATE_OPT_FOLLOWS;
                }
                STATE_OPT_FOLLOWS => {
                    opt = *ptr;
                    state = STATE_SEP_FOLLOWS;
                    if ((opt as ::core::ffi::c_int) < 'a' as i32
                        || opt as ::core::ffi::c_int > 'z' as i32)
                        && opt as ::core::ffi::c_int != '-' as i32
                    {
                        current_block = 1023686743802444372;
                        break;
                    }
                }
                STATE_SEP_FOLLOWS => {
                    if *ptr as ::core::ffi::c_int != ' ' as i32 {
                        current_block = 1023686743802444372;
                        break;
                    }
                    state = STATE_VALUE_FOLLOWS_FIRST_CHAR;
                    value_begin = ptr.offset(1 as ::core::ffi::c_int as isize);
                }
                STATE_VALUE_FOLLOWS_FIRST_CHAR => {
                    if *ptr as ::core::ffi::c_int == '"' as i32
                        && opt as ::core::ffi::c_int != '-' as i32
                    {
                        value_begin = ptr.offset(1 as ::core::ffi::c_int as isize);
                        state = STATE_QUOTED;
                    } else {
                        state = STATE_VALUE_FOLLOWS;
                    }
                }
                STATE_VALUE_FOLLOWS => {
                    if *ptr as ::core::ffi::c_int == ' ' as i32
                        && opt as ::core::ffi::c_int != '-' as i32
                        || *ptr as ::core::ffi::c_int == '\0' as i32
                    {
                        let mut opt_index: ::core::ffi::c_int = opt as ::core::ffi::c_int
                            - 'a' as i32;
                        if opt as ::core::ffi::c_int == '-' as i32 {
                            opt_index = 26 as ::core::ffi::c_int;
                        }
                        if !(*args).value[opt_index as usize].is_null() {
                            current_block = 12052673571265725113;
                            break;
                        }
                        (*args).value[opt_index as usize] = xdebug_str_create(
                            value_begin,
                            ptr.offset_from(value_begin) as ::core::ffi::c_long as size_t,
                        );
                        state = STATE_NORMAL;
                    }
                }
                STATE_QUOTED => {
                    if *ptr as ::core::ffi::c_int == '\\' as i32 {
                        state = STATE_ESCAPED_CHAR_FOLLOWS;
                    } else if *ptr as ::core::ffi::c_int == '"' as i32 {
                        let mut opt_index_0: ::core::ffi::c_int = opt
                            as ::core::ffi::c_int - 'a' as i32;
                        if php_zend_type_core::value_is_nonzero(charescaped) {
                            charescaped = 0 as ::core::ffi::c_int;
                        } else {
                            if opt as ::core::ffi::c_int == '-' as i32 {
                                opt_index_0 = 26 as ::core::ffi::c_int;
                            }
                            if !(*args).value[opt_index_0 as usize].is_null() {
                                current_block = 12052673571265725113;
                                break;
                            }
                            let mut len: ::core::ffi::c_int = ptr
                                .offset_from(value_begin) as ::core::ffi::c_long
                                as ::core::ffi::c_int;
                            (*args).value[opt_index_0 as usize] = xdebug_str_create(
                                value_begin,
                                len as size_t,
                            );
                            xdebug_stripcslashes(
                                (*(*args).value[opt_index_0 as usize]).d,
                                &raw mut len,
                            );
                            (*(*args).value[opt_index_0 as usize]).l = len as size_t;
                            state = STATE_SKIP_CHAR;
                        }
                    }
                }
                STATE_SKIP_CHAR => {
                    state = STATE_NORMAL;
                }
                STATE_ESCAPED_CHAR_FOLLOWS => {
                    state = STATE_QUOTED;
                }
                _ => {}
            }
            if !(*ptr != 0) {
                current_block = 6560072651652764009;
                break;
            }
        }
        match current_block {
            1023686743802444372 => {}
            _ => {
                match current_block {
                    12052673571265725113 => {
                        *ret_args = args;
                        return XDEBUG_ERROR_DUP_ARG;
                    }
                    _ => {
                        *ret_args = args;
                        return XDEBUG_ERROR_OK;
                    }
                }
            }
        }
    }
    *ret_args = args;
    return XDEBUG_ERROR_PARSE;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
