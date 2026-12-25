extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
}
pub type size_t = usize;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub unsafe extern "C" fn xdebug_trim(
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut trimmed: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut begin: *mut ::core::ffi::c_char = str as *mut ::core::ffi::c_char;
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    while *(*__ctype_b_loc())
        .offset(*begin as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        begin = begin.offset(1);
    }
    if *begin as ::core::ffi::c_int == '\0' as i32 {
        return strdup(b"\0" as *const u8 as *const ::core::ffi::c_char);
    }
    end = begin
        .offset(strlen(begin) as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while end > begin
        && *(*__ctype_b_loc())
            .offset(*end as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
    {
        end = end.offset(-1);
    }
    end = end.offset(1);
    trimmed = malloc(
        (end.offset_from(begin) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
            as size_t,
    ) as *mut ::core::ffi::c_char;
    memcpy(
        trimmed as *mut ::core::ffi::c_void,
        begin as *const ::core::ffi::c_void,
        end.offset_from(begin) as ::core::ffi::c_long as size_t,
    );
    *trimmed.offset(end.offset_from(begin) as ::core::ffi::c_long as isize) = '\0' as i32
        as ::core::ffi::c_char;
    return trimmed;
}
