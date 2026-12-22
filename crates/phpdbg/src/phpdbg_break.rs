// Round 550: sapi/phpdbg TU translated mechanically with
// c2rust (see NOTES.md); one of 19 modules of crates/phpdbg,
// linked into the phpdbg bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn phpdbg_set_breakpoint_at(param: *const phpdbg_param_t);
    fn phpdbg_delete_breakpoint(num: zend_ulong);
    static phpdbg_prompt_commands: [phpdbg_command_t; 0];
}
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint64_t = __uint64_t;
pub type size_t = usize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type C2RustUnnamed = ::core::ffi::c_int;
pub const FAILURE: C2RustUnnamed = -1;
pub const SUCCESS: C2RustUnnamed = 0;
pub type phpdbg_param_type = ::core::ffi::c_uint;
pub const RUN_PARAM: phpdbg_param_type = 15;
pub const ORIG_PARAM: phpdbg_param_type = 14;
pub const OP_PARAM: phpdbg_param_type = 13;
pub const COND_PARAM: phpdbg_param_type = 12;
pub const SHELL_PARAM: phpdbg_param_type = 11;
pub const EVAL_PARAM: phpdbg_param_type = 10;
pub const STACK_PARAM: phpdbg_param_type = 9;
pub const NUMERIC_METHOD_PARAM: phpdbg_param_type = 8;
pub const NUMERIC_FUNCTION_PARAM: phpdbg_param_type = 7;
pub const NUMERIC_PARAM: phpdbg_param_type = 6;
pub const STR_PARAM: phpdbg_param_type = 5;
pub const METHOD_PARAM: phpdbg_param_type = 4;
pub const NUMERIC_FILE_PARAM: phpdbg_param_type = 3;
pub const FILE_PARAM: phpdbg_param_type = 2;
pub const ADDR_PARAM: phpdbg_param_type = 1;
pub const EMPTY_PARAM: phpdbg_param_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_param {
    pub type_0: phpdbg_param_type,
    pub num: zend_long,
    pub addr: zend_ulong,
    pub file: C2RustUnnamed_1,
    pub method: C2RustUnnamed_0,
    pub str_0: *mut ::core::ffi::c_char,
    pub len: size_t,
    pub next: *mut phpdbg_param_t,
    pub top: *mut phpdbg_param_t,
}
pub type phpdbg_param_t = _phpdbg_param;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub class: *mut ::core::ffi::c_char,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub name: *mut ::core::ffi::c_char,
    pub line: zend_ulong,
}
pub type phpdbg_command_handler_t = Option<
    unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _phpdbg_command_t {
    pub name: *const ::core::ffi::c_char,
    pub name_len: size_t,
    pub tip: *const ::core::ffi::c_char,
    pub tip_len: size_t,
    pub alias: ::core::ffi::c_char,
    pub handler: phpdbg_command_handler_t,
    pub subs: *const phpdbg_command_t,
    pub args: *mut ::core::ffi::c_char,
    pub parent: *const phpdbg_command_t,
    pub flags: bool,
}
pub type phpdbg_command_t = _phpdbg_command_t;
#[no_mangle]
pub static mut phpdbg_break_commands: [phpdbg_command_t; 3] = [_phpdbg_command_t {
    name: ::core::ptr::null::<::core::ffi::c_char>(),
    name_len: 0,
    tip: ::core::ptr::null::<::core::ffi::c_char>(),
    tip_len: 0,
    alias: 0,
    handler: None,
    subs: ::core::ptr::null::<phpdbg_command_t>(),
    args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    parent: ::core::ptr::null::<phpdbg_command_t>(),
    flags: false,
}; 3];
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_break_at(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    phpdbg_set_breakpoint_at(param);
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_do_break_del(
    mut param: *const phpdbg_param_t,
) -> ::core::ffi::c_int {
    phpdbg_delete_breakpoint((*param).num as zend_ulong);
    return SUCCESS as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
unsafe extern "C" fn run_static_initializers() {
    phpdbg_break_commands = [
        _phpdbg_command_t {
            name: b"at\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"specify breakpoint by location and condition\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 45]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: '@' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_break_at
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"*c\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(11 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: b"del\0" as *const u8 as *const ::core::ffi::c_char,
            name_len: (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
            tip: b"delete breakpoint by identifier number\0" as *const u8
                as *const ::core::ffi::c_char,
            tip_len: (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as size_t)
                .wrapping_sub(1 as size_t),
            alias: '~' as i32 as ::core::ffi::c_char,
            handler: Some(
                phpdbg_do_break_del
                    as unsafe extern "C" fn(*const phpdbg_param_t) -> ::core::ffi::c_int,
            ),
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: b"n\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            parent: (&raw const phpdbg_prompt_commands as *const phpdbg_command_t)
                .offset(11 as ::core::ffi::c_int as isize) as *const phpdbg_command_t,
            flags: 0 as ::core::ffi::c_int != 0,
        },
        _phpdbg_command_t {
            name: ::core::ptr::null::<::core::ffi::c_char>(),
            name_len: 0 as size_t,
            tip: ::core::ptr::null::<::core::ffi::c_char>(),
            tip_len: 0 as size_t,
            alias: '\0' as i32 as ::core::ffi::c_char,
            handler: None,
            subs: ::core::ptr::null::<phpdbg_command_t>(),
            args: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            parent: ::core::ptr::null::<phpdbg_command_t>(),
            flags: 0 as ::core::ffi::c_int != 0,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
