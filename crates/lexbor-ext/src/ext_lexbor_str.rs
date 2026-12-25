extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_calloc(num: size_t, size: size_t) -> *mut ::core::ffi::c_void;
    fn lexbor_free(dst: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_alloc(
        mraw: *mut lexbor_mraw_t,
        size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_realloc(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
        new_size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_mraw_free(
        mraw: *mut lexbor_mraw_t,
        data: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem_chunk {
    pub data: *mut uint8_t,
    pub length: size_t,
    pub size: size_t,
    pub next: *mut lexbor_mem_chunk_t,
    pub prev: *mut lexbor_mem_chunk_t,
}
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mem {
    pub chunk: *mut lexbor_mem_chunk_t,
    pub chunk_first: *mut lexbor_mem_chunk_t,
    pub chunk_min_size: size_t,
    pub chunk_length: size_t,
}
pub type lexbor_mem_t = lexbor_mem;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_array_t {
    pub list: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub length: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_dobject_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_array_t,
    pub allocated: size_t,
    pub struct_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst_entry {
    pub value: *mut ::core::ffi::c_void,
    pub right: *mut lexbor_bst_entry_t,
    pub left: *mut lexbor_bst_entry_t,
    pub next: *mut lexbor_bst_entry_t,
    pub parent: *mut lexbor_bst_entry_t,
    pub size: size_t,
}
pub type lexbor_bst_entry_t = lexbor_bst_entry;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_bst {
    pub dobject: *mut lexbor_dobject_t,
    pub root: *mut lexbor_bst_entry_t,
    pub tree_length: size_t,
}
pub type lexbor_bst_t = lexbor_bst;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_mraw_t {
    pub mem: *mut lexbor_mem_t,
    pub cache: *mut lexbor_bst_t,
    pub ref_count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const LEXBOR_MEM_ALIGN_STEP: ::core::ffi::c_ulong = ::core::mem::size_of::<
    *mut ::core::ffi::c_void,
>() as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SIZE_MAX: size_t = size_t::MAX;
#[inline]
unsafe extern "C" fn lexbor_mraw_data_size(
    mut data: *mut ::core::ffi::c_void,
) -> size_t {
    return *((data as *mut uint8_t)
        .offset(
            -((if (::core::mem::size_of::<size_t>() as usize)
                .wrapping_rem(LEXBOR_MEM_ALIGN_STEP as usize) != 0 as usize
            {
                (::core::mem::size_of::<size_t>() as usize)
                    .wrapping_add(
                        (LEXBOR_MEM_ALIGN_STEP as usize)
                            .wrapping_sub(
                                (::core::mem::size_of::<size_t>() as usize)
                                    .wrapping_rem(LEXBOR_MEM_ALIGN_STEP as usize),
                            ),
                    )
            } else {
                ::core::mem::size_of::<size_t>() as usize
            }) as isize),
        ) as *mut size_t);
}
#[inline]
unsafe extern "C" fn lexbor_str_data(mut str: *mut lexbor_str_t) -> *mut lxb_char_t {
    return (*str).data;
}
#[inline]
unsafe extern "C" fn lexbor_str_length(mut str: *mut lexbor_str_t) -> size_t {
    return (*str).length;
}
#[inline]
unsafe extern "C" fn lexbor_str_size(mut str: *mut lexbor_str_t) -> size_t {
    return lexbor_mraw_data_size((*str).data as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn lexbor_str_data_set(
    mut str: *mut lexbor_str_t,
    mut data: *mut lxb_char_t,
) {
    (*str).data = data;
}
#[inline]
unsafe extern "C" fn lexbor_str_length_set(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut length: size_t,
) -> *mut lxb_char_t {
    if length >= lexbor_str_size(str) {
        let mut tmp: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
        tmp = lexbor_str_realloc(str, mraw, length.wrapping_add(1 as size_t));
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
    }
    (*str).length = length;
    *(*str).data.offset(length as isize) = 0 as lxb_char_t;
    return (*str).data;
}
#[no_mangle]
pub static mut lexbor_str_res_ansi_replacement_character: [lxb_char_t; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [lxb_char_t; 4]>(*b"\xEF\xBF\xBD\0")
};
#[no_mangle]
pub static mut lexbor_str_res_map_num: [lxb_char_t; 256] = [
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x3 as ::core::ffi::c_int as lxb_char_t,
    0x4 as ::core::ffi::c_int as lxb_char_t,
    0x5 as ::core::ffi::c_int as lxb_char_t,
    0x6 as ::core::ffi::c_int as lxb_char_t,
    0x7 as ::core::ffi::c_int as lxb_char_t,
    0x8 as ::core::ffi::c_int as lxb_char_t,
    0x9 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
];
#[no_mangle]
pub static mut lexbor_str_res_map_hex: [lxb_char_t; 256] = [
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x3 as ::core::ffi::c_int as lxb_char_t,
    0x4 as ::core::ffi::c_int as lxb_char_t,
    0x5 as ::core::ffi::c_int as lxb_char_t,
    0x6 as ::core::ffi::c_int as lxb_char_t,
    0x7 as ::core::ffi::c_int as lxb_char_t,
    0x8 as ::core::ffi::c_int as lxb_char_t,
    0x9 as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xa as ::core::ffi::c_int as lxb_char_t,
    0xb as ::core::ffi::c_int as lxb_char_t,
    0xc as ::core::ffi::c_int as lxb_char_t,
    0xd as ::core::ffi::c_int as lxb_char_t,
    0xe as ::core::ffi::c_int as lxb_char_t,
    0xf as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xa as ::core::ffi::c_int as lxb_char_t,
    0xb as ::core::ffi::c_int as lxb_char_t,
    0xc as ::core::ffi::c_int as lxb_char_t,
    0xd as ::core::ffi::c_int as lxb_char_t,
    0xe as ::core::ffi::c_int as lxb_char_t,
    0xf as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
];
#[no_mangle]
pub static mut lexbor_str_res_map_lowercase: [lxb_char_t; 256] = [
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x3 as ::core::ffi::c_int as lxb_char_t,
    0x4 as ::core::ffi::c_int as lxb_char_t,
    0x5 as ::core::ffi::c_int as lxb_char_t,
    0x6 as ::core::ffi::c_int as lxb_char_t,
    0x7 as ::core::ffi::c_int as lxb_char_t,
    0x8 as ::core::ffi::c_int as lxb_char_t,
    0x9 as ::core::ffi::c_int as lxb_char_t,
    0xa as ::core::ffi::c_int as lxb_char_t,
    0xb as ::core::ffi::c_int as lxb_char_t,
    0xc as ::core::ffi::c_int as lxb_char_t,
    0xd as ::core::ffi::c_int as lxb_char_t,
    0xe as ::core::ffi::c_int as lxb_char_t,
    0xf as ::core::ffi::c_int as lxb_char_t,
    0x10 as ::core::ffi::c_int as lxb_char_t,
    0x11 as ::core::ffi::c_int as lxb_char_t,
    0x12 as ::core::ffi::c_int as lxb_char_t,
    0x13 as ::core::ffi::c_int as lxb_char_t,
    0x14 as ::core::ffi::c_int as lxb_char_t,
    0x15 as ::core::ffi::c_int as lxb_char_t,
    0x16 as ::core::ffi::c_int as lxb_char_t,
    0x17 as ::core::ffi::c_int as lxb_char_t,
    0x18 as ::core::ffi::c_int as lxb_char_t,
    0x19 as ::core::ffi::c_int as lxb_char_t,
    0x1a as ::core::ffi::c_int as lxb_char_t,
    0x1b as ::core::ffi::c_int as lxb_char_t,
    0x1c as ::core::ffi::c_int as lxb_char_t,
    0x1d as ::core::ffi::c_int as lxb_char_t,
    0x1e as ::core::ffi::c_int as lxb_char_t,
    0x1f as ::core::ffi::c_int as lxb_char_t,
    0x20 as ::core::ffi::c_int as lxb_char_t,
    0x21 as ::core::ffi::c_int as lxb_char_t,
    0x22 as ::core::ffi::c_int as lxb_char_t,
    0x23 as ::core::ffi::c_int as lxb_char_t,
    0x24 as ::core::ffi::c_int as lxb_char_t,
    0x25 as ::core::ffi::c_int as lxb_char_t,
    0x26 as ::core::ffi::c_int as lxb_char_t,
    0x27 as ::core::ffi::c_int as lxb_char_t,
    0x28 as ::core::ffi::c_int as lxb_char_t,
    0x29 as ::core::ffi::c_int as lxb_char_t,
    0x2a as ::core::ffi::c_int as lxb_char_t,
    0x2b as ::core::ffi::c_int as lxb_char_t,
    0x2c as ::core::ffi::c_int as lxb_char_t,
    0x2d as ::core::ffi::c_int as lxb_char_t,
    0x2e as ::core::ffi::c_int as lxb_char_t,
    0x2f as ::core::ffi::c_int as lxb_char_t,
    0x30 as ::core::ffi::c_int as lxb_char_t,
    0x31 as ::core::ffi::c_int as lxb_char_t,
    0x32 as ::core::ffi::c_int as lxb_char_t,
    0x33 as ::core::ffi::c_int as lxb_char_t,
    0x34 as ::core::ffi::c_int as lxb_char_t,
    0x35 as ::core::ffi::c_int as lxb_char_t,
    0x36 as ::core::ffi::c_int as lxb_char_t,
    0x37 as ::core::ffi::c_int as lxb_char_t,
    0x38 as ::core::ffi::c_int as lxb_char_t,
    0x39 as ::core::ffi::c_int as lxb_char_t,
    0x3a as ::core::ffi::c_int as lxb_char_t,
    0x3b as ::core::ffi::c_int as lxb_char_t,
    0x3c as ::core::ffi::c_int as lxb_char_t,
    0x3d as ::core::ffi::c_int as lxb_char_t,
    0x3e as ::core::ffi::c_int as lxb_char_t,
    0x3f as ::core::ffi::c_int as lxb_char_t,
    0x40 as ::core::ffi::c_int as lxb_char_t,
    0x61 as ::core::ffi::c_int as lxb_char_t,
    0x62 as ::core::ffi::c_int as lxb_char_t,
    0x63 as ::core::ffi::c_int as lxb_char_t,
    0x64 as ::core::ffi::c_int as lxb_char_t,
    0x65 as ::core::ffi::c_int as lxb_char_t,
    0x66 as ::core::ffi::c_int as lxb_char_t,
    0x67 as ::core::ffi::c_int as lxb_char_t,
    0x68 as ::core::ffi::c_int as lxb_char_t,
    0x69 as ::core::ffi::c_int as lxb_char_t,
    0x6a as ::core::ffi::c_int as lxb_char_t,
    0x6b as ::core::ffi::c_int as lxb_char_t,
    0x6c as ::core::ffi::c_int as lxb_char_t,
    0x6d as ::core::ffi::c_int as lxb_char_t,
    0x6e as ::core::ffi::c_int as lxb_char_t,
    0x6f as ::core::ffi::c_int as lxb_char_t,
    0x70 as ::core::ffi::c_int as lxb_char_t,
    0x71 as ::core::ffi::c_int as lxb_char_t,
    0x72 as ::core::ffi::c_int as lxb_char_t,
    0x73 as ::core::ffi::c_int as lxb_char_t,
    0x74 as ::core::ffi::c_int as lxb_char_t,
    0x75 as ::core::ffi::c_int as lxb_char_t,
    0x76 as ::core::ffi::c_int as lxb_char_t,
    0x77 as ::core::ffi::c_int as lxb_char_t,
    0x78 as ::core::ffi::c_int as lxb_char_t,
    0x79 as ::core::ffi::c_int as lxb_char_t,
    0x7a as ::core::ffi::c_int as lxb_char_t,
    0x5b as ::core::ffi::c_int as lxb_char_t,
    0x5c as ::core::ffi::c_int as lxb_char_t,
    0x5d as ::core::ffi::c_int as lxb_char_t,
    0x5e as ::core::ffi::c_int as lxb_char_t,
    0x5f as ::core::ffi::c_int as lxb_char_t,
    0x60 as ::core::ffi::c_int as lxb_char_t,
    0x61 as ::core::ffi::c_int as lxb_char_t,
    0x62 as ::core::ffi::c_int as lxb_char_t,
    0x63 as ::core::ffi::c_int as lxb_char_t,
    0x64 as ::core::ffi::c_int as lxb_char_t,
    0x65 as ::core::ffi::c_int as lxb_char_t,
    0x66 as ::core::ffi::c_int as lxb_char_t,
    0x67 as ::core::ffi::c_int as lxb_char_t,
    0x68 as ::core::ffi::c_int as lxb_char_t,
    0x69 as ::core::ffi::c_int as lxb_char_t,
    0x6a as ::core::ffi::c_int as lxb_char_t,
    0x6b as ::core::ffi::c_int as lxb_char_t,
    0x6c as ::core::ffi::c_int as lxb_char_t,
    0x6d as ::core::ffi::c_int as lxb_char_t,
    0x6e as ::core::ffi::c_int as lxb_char_t,
    0x6f as ::core::ffi::c_int as lxb_char_t,
    0x70 as ::core::ffi::c_int as lxb_char_t,
    0x71 as ::core::ffi::c_int as lxb_char_t,
    0x72 as ::core::ffi::c_int as lxb_char_t,
    0x73 as ::core::ffi::c_int as lxb_char_t,
    0x74 as ::core::ffi::c_int as lxb_char_t,
    0x75 as ::core::ffi::c_int as lxb_char_t,
    0x76 as ::core::ffi::c_int as lxb_char_t,
    0x77 as ::core::ffi::c_int as lxb_char_t,
    0x78 as ::core::ffi::c_int as lxb_char_t,
    0x79 as ::core::ffi::c_int as lxb_char_t,
    0x7a as ::core::ffi::c_int as lxb_char_t,
    0x7b as ::core::ffi::c_int as lxb_char_t,
    0x7c as ::core::ffi::c_int as lxb_char_t,
    0x7d as ::core::ffi::c_int as lxb_char_t,
    0x7e as ::core::ffi::c_int as lxb_char_t,
    0x7f as ::core::ffi::c_int as lxb_char_t,
    0x80 as ::core::ffi::c_int as lxb_char_t,
    0x81 as ::core::ffi::c_int as lxb_char_t,
    0x82 as ::core::ffi::c_int as lxb_char_t,
    0x83 as ::core::ffi::c_int as lxb_char_t,
    0x84 as ::core::ffi::c_int as lxb_char_t,
    0x85 as ::core::ffi::c_int as lxb_char_t,
    0x86 as ::core::ffi::c_int as lxb_char_t,
    0x87 as ::core::ffi::c_int as lxb_char_t,
    0x88 as ::core::ffi::c_int as lxb_char_t,
    0x89 as ::core::ffi::c_int as lxb_char_t,
    0x8a as ::core::ffi::c_int as lxb_char_t,
    0x8b as ::core::ffi::c_int as lxb_char_t,
    0x8c as ::core::ffi::c_int as lxb_char_t,
    0x8d as ::core::ffi::c_int as lxb_char_t,
    0x8e as ::core::ffi::c_int as lxb_char_t,
    0x8f as ::core::ffi::c_int as lxb_char_t,
    0x90 as ::core::ffi::c_int as lxb_char_t,
    0x91 as ::core::ffi::c_int as lxb_char_t,
    0x92 as ::core::ffi::c_int as lxb_char_t,
    0x93 as ::core::ffi::c_int as lxb_char_t,
    0x94 as ::core::ffi::c_int as lxb_char_t,
    0x95 as ::core::ffi::c_int as lxb_char_t,
    0x96 as ::core::ffi::c_int as lxb_char_t,
    0x97 as ::core::ffi::c_int as lxb_char_t,
    0x98 as ::core::ffi::c_int as lxb_char_t,
    0x99 as ::core::ffi::c_int as lxb_char_t,
    0x9a as ::core::ffi::c_int as lxb_char_t,
    0x9b as ::core::ffi::c_int as lxb_char_t,
    0x9c as ::core::ffi::c_int as lxb_char_t,
    0x9d as ::core::ffi::c_int as lxb_char_t,
    0x9e as ::core::ffi::c_int as lxb_char_t,
    0x9f as ::core::ffi::c_int as lxb_char_t,
    0xa0 as ::core::ffi::c_int as lxb_char_t,
    0xa1 as ::core::ffi::c_int as lxb_char_t,
    0xa2 as ::core::ffi::c_int as lxb_char_t,
    0xa3 as ::core::ffi::c_int as lxb_char_t,
    0xa4 as ::core::ffi::c_int as lxb_char_t,
    0xa5 as ::core::ffi::c_int as lxb_char_t,
    0xa6 as ::core::ffi::c_int as lxb_char_t,
    0xa7 as ::core::ffi::c_int as lxb_char_t,
    0xa8 as ::core::ffi::c_int as lxb_char_t,
    0xa9 as ::core::ffi::c_int as lxb_char_t,
    0xaa as ::core::ffi::c_int as lxb_char_t,
    0xab as ::core::ffi::c_int as lxb_char_t,
    0xac as ::core::ffi::c_int as lxb_char_t,
    0xad as ::core::ffi::c_int as lxb_char_t,
    0xae as ::core::ffi::c_int as lxb_char_t,
    0xaf as ::core::ffi::c_int as lxb_char_t,
    0xb0 as ::core::ffi::c_int as lxb_char_t,
    0xb1 as ::core::ffi::c_int as lxb_char_t,
    0xb2 as ::core::ffi::c_int as lxb_char_t,
    0xb3 as ::core::ffi::c_int as lxb_char_t,
    0xb4 as ::core::ffi::c_int as lxb_char_t,
    0xb5 as ::core::ffi::c_int as lxb_char_t,
    0xb6 as ::core::ffi::c_int as lxb_char_t,
    0xb7 as ::core::ffi::c_int as lxb_char_t,
    0xb8 as ::core::ffi::c_int as lxb_char_t,
    0xb9 as ::core::ffi::c_int as lxb_char_t,
    0xba as ::core::ffi::c_int as lxb_char_t,
    0xbb as ::core::ffi::c_int as lxb_char_t,
    0xbc as ::core::ffi::c_int as lxb_char_t,
    0xbd as ::core::ffi::c_int as lxb_char_t,
    0xbe as ::core::ffi::c_int as lxb_char_t,
    0xbf as ::core::ffi::c_int as lxb_char_t,
    0xc0 as ::core::ffi::c_int as lxb_char_t,
    0xc1 as ::core::ffi::c_int as lxb_char_t,
    0xc2 as ::core::ffi::c_int as lxb_char_t,
    0xc3 as ::core::ffi::c_int as lxb_char_t,
    0xc4 as ::core::ffi::c_int as lxb_char_t,
    0xc5 as ::core::ffi::c_int as lxb_char_t,
    0xc6 as ::core::ffi::c_int as lxb_char_t,
    0xc7 as ::core::ffi::c_int as lxb_char_t,
    0xc8 as ::core::ffi::c_int as lxb_char_t,
    0xc9 as ::core::ffi::c_int as lxb_char_t,
    0xca as ::core::ffi::c_int as lxb_char_t,
    0xcb as ::core::ffi::c_int as lxb_char_t,
    0xcc as ::core::ffi::c_int as lxb_char_t,
    0xcd as ::core::ffi::c_int as lxb_char_t,
    0xce as ::core::ffi::c_int as lxb_char_t,
    0xcf as ::core::ffi::c_int as lxb_char_t,
    0xd0 as ::core::ffi::c_int as lxb_char_t,
    0xd1 as ::core::ffi::c_int as lxb_char_t,
    0xd2 as ::core::ffi::c_int as lxb_char_t,
    0xd3 as ::core::ffi::c_int as lxb_char_t,
    0xd4 as ::core::ffi::c_int as lxb_char_t,
    0xd5 as ::core::ffi::c_int as lxb_char_t,
    0xd6 as ::core::ffi::c_int as lxb_char_t,
    0xd7 as ::core::ffi::c_int as lxb_char_t,
    0xd8 as ::core::ffi::c_int as lxb_char_t,
    0xd9 as ::core::ffi::c_int as lxb_char_t,
    0xda as ::core::ffi::c_int as lxb_char_t,
    0xdb as ::core::ffi::c_int as lxb_char_t,
    0xdc as ::core::ffi::c_int as lxb_char_t,
    0xdd as ::core::ffi::c_int as lxb_char_t,
    0xde as ::core::ffi::c_int as lxb_char_t,
    0xdf as ::core::ffi::c_int as lxb_char_t,
    0xe0 as ::core::ffi::c_int as lxb_char_t,
    0xe1 as ::core::ffi::c_int as lxb_char_t,
    0xe2 as ::core::ffi::c_int as lxb_char_t,
    0xe3 as ::core::ffi::c_int as lxb_char_t,
    0xe4 as ::core::ffi::c_int as lxb_char_t,
    0xe5 as ::core::ffi::c_int as lxb_char_t,
    0xe6 as ::core::ffi::c_int as lxb_char_t,
    0xe7 as ::core::ffi::c_int as lxb_char_t,
    0xe8 as ::core::ffi::c_int as lxb_char_t,
    0xe9 as ::core::ffi::c_int as lxb_char_t,
    0xea as ::core::ffi::c_int as lxb_char_t,
    0xeb as ::core::ffi::c_int as lxb_char_t,
    0xec as ::core::ffi::c_int as lxb_char_t,
    0xed as ::core::ffi::c_int as lxb_char_t,
    0xee as ::core::ffi::c_int as lxb_char_t,
    0xef as ::core::ffi::c_int as lxb_char_t,
    0xf0 as ::core::ffi::c_int as lxb_char_t,
    0xf1 as ::core::ffi::c_int as lxb_char_t,
    0xf2 as ::core::ffi::c_int as lxb_char_t,
    0xf3 as ::core::ffi::c_int as lxb_char_t,
    0xf4 as ::core::ffi::c_int as lxb_char_t,
    0xf5 as ::core::ffi::c_int as lxb_char_t,
    0xf6 as ::core::ffi::c_int as lxb_char_t,
    0xf7 as ::core::ffi::c_int as lxb_char_t,
    0xf8 as ::core::ffi::c_int as lxb_char_t,
    0xf9 as ::core::ffi::c_int as lxb_char_t,
    0xfa as ::core::ffi::c_int as lxb_char_t,
    0xfb as ::core::ffi::c_int as lxb_char_t,
    0xfc as ::core::ffi::c_int as lxb_char_t,
    0xfd as ::core::ffi::c_int as lxb_char_t,
    0xfe as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
];
#[no_mangle]
pub static mut lexbor_str_res_map_uppercase: [lxb_char_t; 256] = [
    0 as ::core::ffi::c_int as lxb_char_t,
    0x1 as ::core::ffi::c_int as lxb_char_t,
    0x2 as ::core::ffi::c_int as lxb_char_t,
    0x3 as ::core::ffi::c_int as lxb_char_t,
    0x4 as ::core::ffi::c_int as lxb_char_t,
    0x5 as ::core::ffi::c_int as lxb_char_t,
    0x6 as ::core::ffi::c_int as lxb_char_t,
    0x7 as ::core::ffi::c_int as lxb_char_t,
    0x8 as ::core::ffi::c_int as lxb_char_t,
    0x9 as ::core::ffi::c_int as lxb_char_t,
    0xa as ::core::ffi::c_int as lxb_char_t,
    0xb as ::core::ffi::c_int as lxb_char_t,
    0xc as ::core::ffi::c_int as lxb_char_t,
    0xd as ::core::ffi::c_int as lxb_char_t,
    0xe as ::core::ffi::c_int as lxb_char_t,
    0xf as ::core::ffi::c_int as lxb_char_t,
    0x10 as ::core::ffi::c_int as lxb_char_t,
    0x11 as ::core::ffi::c_int as lxb_char_t,
    0x12 as ::core::ffi::c_int as lxb_char_t,
    0x13 as ::core::ffi::c_int as lxb_char_t,
    0x14 as ::core::ffi::c_int as lxb_char_t,
    0x15 as ::core::ffi::c_int as lxb_char_t,
    0x16 as ::core::ffi::c_int as lxb_char_t,
    0x17 as ::core::ffi::c_int as lxb_char_t,
    0x18 as ::core::ffi::c_int as lxb_char_t,
    0x19 as ::core::ffi::c_int as lxb_char_t,
    0x1a as ::core::ffi::c_int as lxb_char_t,
    0x1b as ::core::ffi::c_int as lxb_char_t,
    0x1c as ::core::ffi::c_int as lxb_char_t,
    0x1d as ::core::ffi::c_int as lxb_char_t,
    0x1e as ::core::ffi::c_int as lxb_char_t,
    0x1f as ::core::ffi::c_int as lxb_char_t,
    0x20 as ::core::ffi::c_int as lxb_char_t,
    0x21 as ::core::ffi::c_int as lxb_char_t,
    0x22 as ::core::ffi::c_int as lxb_char_t,
    0x23 as ::core::ffi::c_int as lxb_char_t,
    0x24 as ::core::ffi::c_int as lxb_char_t,
    0x25 as ::core::ffi::c_int as lxb_char_t,
    0x26 as ::core::ffi::c_int as lxb_char_t,
    0x27 as ::core::ffi::c_int as lxb_char_t,
    0x28 as ::core::ffi::c_int as lxb_char_t,
    0x29 as ::core::ffi::c_int as lxb_char_t,
    0x2a as ::core::ffi::c_int as lxb_char_t,
    0x2b as ::core::ffi::c_int as lxb_char_t,
    0x2c as ::core::ffi::c_int as lxb_char_t,
    0x2d as ::core::ffi::c_int as lxb_char_t,
    0x2e as ::core::ffi::c_int as lxb_char_t,
    0x2f as ::core::ffi::c_int as lxb_char_t,
    0x30 as ::core::ffi::c_int as lxb_char_t,
    0x31 as ::core::ffi::c_int as lxb_char_t,
    0x32 as ::core::ffi::c_int as lxb_char_t,
    0x33 as ::core::ffi::c_int as lxb_char_t,
    0x34 as ::core::ffi::c_int as lxb_char_t,
    0x35 as ::core::ffi::c_int as lxb_char_t,
    0x36 as ::core::ffi::c_int as lxb_char_t,
    0x37 as ::core::ffi::c_int as lxb_char_t,
    0x38 as ::core::ffi::c_int as lxb_char_t,
    0x39 as ::core::ffi::c_int as lxb_char_t,
    0x3a as ::core::ffi::c_int as lxb_char_t,
    0x3b as ::core::ffi::c_int as lxb_char_t,
    0x3c as ::core::ffi::c_int as lxb_char_t,
    0x3d as ::core::ffi::c_int as lxb_char_t,
    0x3e as ::core::ffi::c_int as lxb_char_t,
    0x3f as ::core::ffi::c_int as lxb_char_t,
    0x40 as ::core::ffi::c_int as lxb_char_t,
    0x41 as ::core::ffi::c_int as lxb_char_t,
    0x42 as ::core::ffi::c_int as lxb_char_t,
    0x43 as ::core::ffi::c_int as lxb_char_t,
    0x44 as ::core::ffi::c_int as lxb_char_t,
    0x45 as ::core::ffi::c_int as lxb_char_t,
    0x46 as ::core::ffi::c_int as lxb_char_t,
    0x47 as ::core::ffi::c_int as lxb_char_t,
    0x48 as ::core::ffi::c_int as lxb_char_t,
    0x49 as ::core::ffi::c_int as lxb_char_t,
    0x4a as ::core::ffi::c_int as lxb_char_t,
    0x4b as ::core::ffi::c_int as lxb_char_t,
    0x4c as ::core::ffi::c_int as lxb_char_t,
    0x4d as ::core::ffi::c_int as lxb_char_t,
    0x4e as ::core::ffi::c_int as lxb_char_t,
    0x4f as ::core::ffi::c_int as lxb_char_t,
    0x50 as ::core::ffi::c_int as lxb_char_t,
    0x51 as ::core::ffi::c_int as lxb_char_t,
    0x52 as ::core::ffi::c_int as lxb_char_t,
    0x53 as ::core::ffi::c_int as lxb_char_t,
    0x54 as ::core::ffi::c_int as lxb_char_t,
    0x55 as ::core::ffi::c_int as lxb_char_t,
    0x56 as ::core::ffi::c_int as lxb_char_t,
    0x57 as ::core::ffi::c_int as lxb_char_t,
    0x58 as ::core::ffi::c_int as lxb_char_t,
    0x59 as ::core::ffi::c_int as lxb_char_t,
    0x5a as ::core::ffi::c_int as lxb_char_t,
    0x5b as ::core::ffi::c_int as lxb_char_t,
    0x5c as ::core::ffi::c_int as lxb_char_t,
    0x5d as ::core::ffi::c_int as lxb_char_t,
    0x5e as ::core::ffi::c_int as lxb_char_t,
    0x5f as ::core::ffi::c_int as lxb_char_t,
    0x60 as ::core::ffi::c_int as lxb_char_t,
    0x41 as ::core::ffi::c_int as lxb_char_t,
    0x42 as ::core::ffi::c_int as lxb_char_t,
    0x43 as ::core::ffi::c_int as lxb_char_t,
    0x44 as ::core::ffi::c_int as lxb_char_t,
    0x45 as ::core::ffi::c_int as lxb_char_t,
    0x46 as ::core::ffi::c_int as lxb_char_t,
    0x47 as ::core::ffi::c_int as lxb_char_t,
    0x48 as ::core::ffi::c_int as lxb_char_t,
    0x49 as ::core::ffi::c_int as lxb_char_t,
    0x4a as ::core::ffi::c_int as lxb_char_t,
    0x4b as ::core::ffi::c_int as lxb_char_t,
    0x4c as ::core::ffi::c_int as lxb_char_t,
    0x4d as ::core::ffi::c_int as lxb_char_t,
    0x4e as ::core::ffi::c_int as lxb_char_t,
    0x4f as ::core::ffi::c_int as lxb_char_t,
    0x50 as ::core::ffi::c_int as lxb_char_t,
    0x51 as ::core::ffi::c_int as lxb_char_t,
    0x52 as ::core::ffi::c_int as lxb_char_t,
    0x53 as ::core::ffi::c_int as lxb_char_t,
    0x54 as ::core::ffi::c_int as lxb_char_t,
    0x55 as ::core::ffi::c_int as lxb_char_t,
    0x56 as ::core::ffi::c_int as lxb_char_t,
    0x57 as ::core::ffi::c_int as lxb_char_t,
    0x58 as ::core::ffi::c_int as lxb_char_t,
    0x59 as ::core::ffi::c_int as lxb_char_t,
    0x5a as ::core::ffi::c_int as lxb_char_t,
    0x7b as ::core::ffi::c_int as lxb_char_t,
    0x7c as ::core::ffi::c_int as lxb_char_t,
    0x7d as ::core::ffi::c_int as lxb_char_t,
    0x7e as ::core::ffi::c_int as lxb_char_t,
    0x7f as ::core::ffi::c_int as lxb_char_t,
    0x80 as ::core::ffi::c_int as lxb_char_t,
    0x81 as ::core::ffi::c_int as lxb_char_t,
    0x82 as ::core::ffi::c_int as lxb_char_t,
    0x83 as ::core::ffi::c_int as lxb_char_t,
    0x84 as ::core::ffi::c_int as lxb_char_t,
    0x85 as ::core::ffi::c_int as lxb_char_t,
    0x86 as ::core::ffi::c_int as lxb_char_t,
    0x87 as ::core::ffi::c_int as lxb_char_t,
    0x88 as ::core::ffi::c_int as lxb_char_t,
    0x89 as ::core::ffi::c_int as lxb_char_t,
    0x8a as ::core::ffi::c_int as lxb_char_t,
    0x8b as ::core::ffi::c_int as lxb_char_t,
    0x8c as ::core::ffi::c_int as lxb_char_t,
    0x8d as ::core::ffi::c_int as lxb_char_t,
    0x8e as ::core::ffi::c_int as lxb_char_t,
    0x8f as ::core::ffi::c_int as lxb_char_t,
    0x90 as ::core::ffi::c_int as lxb_char_t,
    0x91 as ::core::ffi::c_int as lxb_char_t,
    0x92 as ::core::ffi::c_int as lxb_char_t,
    0x93 as ::core::ffi::c_int as lxb_char_t,
    0x94 as ::core::ffi::c_int as lxb_char_t,
    0x95 as ::core::ffi::c_int as lxb_char_t,
    0x96 as ::core::ffi::c_int as lxb_char_t,
    0x97 as ::core::ffi::c_int as lxb_char_t,
    0x98 as ::core::ffi::c_int as lxb_char_t,
    0x99 as ::core::ffi::c_int as lxb_char_t,
    0x9a as ::core::ffi::c_int as lxb_char_t,
    0x9b as ::core::ffi::c_int as lxb_char_t,
    0x9c as ::core::ffi::c_int as lxb_char_t,
    0x9d as ::core::ffi::c_int as lxb_char_t,
    0x9e as ::core::ffi::c_int as lxb_char_t,
    0x9f as ::core::ffi::c_int as lxb_char_t,
    0xa0 as ::core::ffi::c_int as lxb_char_t,
    0xa1 as ::core::ffi::c_int as lxb_char_t,
    0xa2 as ::core::ffi::c_int as lxb_char_t,
    0xa3 as ::core::ffi::c_int as lxb_char_t,
    0xa4 as ::core::ffi::c_int as lxb_char_t,
    0xa5 as ::core::ffi::c_int as lxb_char_t,
    0xa6 as ::core::ffi::c_int as lxb_char_t,
    0xa7 as ::core::ffi::c_int as lxb_char_t,
    0xa8 as ::core::ffi::c_int as lxb_char_t,
    0xa9 as ::core::ffi::c_int as lxb_char_t,
    0xaa as ::core::ffi::c_int as lxb_char_t,
    0xab as ::core::ffi::c_int as lxb_char_t,
    0xac as ::core::ffi::c_int as lxb_char_t,
    0xad as ::core::ffi::c_int as lxb_char_t,
    0xae as ::core::ffi::c_int as lxb_char_t,
    0xaf as ::core::ffi::c_int as lxb_char_t,
    0xb0 as ::core::ffi::c_int as lxb_char_t,
    0xb1 as ::core::ffi::c_int as lxb_char_t,
    0xb2 as ::core::ffi::c_int as lxb_char_t,
    0xb3 as ::core::ffi::c_int as lxb_char_t,
    0xb4 as ::core::ffi::c_int as lxb_char_t,
    0xb5 as ::core::ffi::c_int as lxb_char_t,
    0xb6 as ::core::ffi::c_int as lxb_char_t,
    0xb7 as ::core::ffi::c_int as lxb_char_t,
    0xb8 as ::core::ffi::c_int as lxb_char_t,
    0xb9 as ::core::ffi::c_int as lxb_char_t,
    0xba as ::core::ffi::c_int as lxb_char_t,
    0xbb as ::core::ffi::c_int as lxb_char_t,
    0xbc as ::core::ffi::c_int as lxb_char_t,
    0xbd as ::core::ffi::c_int as lxb_char_t,
    0xbe as ::core::ffi::c_int as lxb_char_t,
    0xbf as ::core::ffi::c_int as lxb_char_t,
    0xc0 as ::core::ffi::c_int as lxb_char_t,
    0xc1 as ::core::ffi::c_int as lxb_char_t,
    0xc2 as ::core::ffi::c_int as lxb_char_t,
    0xc3 as ::core::ffi::c_int as lxb_char_t,
    0xc4 as ::core::ffi::c_int as lxb_char_t,
    0xc5 as ::core::ffi::c_int as lxb_char_t,
    0xc6 as ::core::ffi::c_int as lxb_char_t,
    0xc7 as ::core::ffi::c_int as lxb_char_t,
    0xc8 as ::core::ffi::c_int as lxb_char_t,
    0xc9 as ::core::ffi::c_int as lxb_char_t,
    0xca as ::core::ffi::c_int as lxb_char_t,
    0xcb as ::core::ffi::c_int as lxb_char_t,
    0xcc as ::core::ffi::c_int as lxb_char_t,
    0xcd as ::core::ffi::c_int as lxb_char_t,
    0xce as ::core::ffi::c_int as lxb_char_t,
    0xcf as ::core::ffi::c_int as lxb_char_t,
    0xd0 as ::core::ffi::c_int as lxb_char_t,
    0xd1 as ::core::ffi::c_int as lxb_char_t,
    0xd2 as ::core::ffi::c_int as lxb_char_t,
    0xd3 as ::core::ffi::c_int as lxb_char_t,
    0xd4 as ::core::ffi::c_int as lxb_char_t,
    0xd5 as ::core::ffi::c_int as lxb_char_t,
    0xd6 as ::core::ffi::c_int as lxb_char_t,
    0xd7 as ::core::ffi::c_int as lxb_char_t,
    0xd8 as ::core::ffi::c_int as lxb_char_t,
    0xd9 as ::core::ffi::c_int as lxb_char_t,
    0xda as ::core::ffi::c_int as lxb_char_t,
    0xdb as ::core::ffi::c_int as lxb_char_t,
    0xdc as ::core::ffi::c_int as lxb_char_t,
    0xdd as ::core::ffi::c_int as lxb_char_t,
    0xde as ::core::ffi::c_int as lxb_char_t,
    0xdf as ::core::ffi::c_int as lxb_char_t,
    0xe0 as ::core::ffi::c_int as lxb_char_t,
    0xe1 as ::core::ffi::c_int as lxb_char_t,
    0xe2 as ::core::ffi::c_int as lxb_char_t,
    0xe3 as ::core::ffi::c_int as lxb_char_t,
    0xe4 as ::core::ffi::c_int as lxb_char_t,
    0xe5 as ::core::ffi::c_int as lxb_char_t,
    0xe6 as ::core::ffi::c_int as lxb_char_t,
    0xe7 as ::core::ffi::c_int as lxb_char_t,
    0xe8 as ::core::ffi::c_int as lxb_char_t,
    0xe9 as ::core::ffi::c_int as lxb_char_t,
    0xea as ::core::ffi::c_int as lxb_char_t,
    0xeb as ::core::ffi::c_int as lxb_char_t,
    0xec as ::core::ffi::c_int as lxb_char_t,
    0xed as ::core::ffi::c_int as lxb_char_t,
    0xee as ::core::ffi::c_int as lxb_char_t,
    0xef as ::core::ffi::c_int as lxb_char_t,
    0xf0 as ::core::ffi::c_int as lxb_char_t,
    0xf1 as ::core::ffi::c_int as lxb_char_t,
    0xf2 as ::core::ffi::c_int as lxb_char_t,
    0xf3 as ::core::ffi::c_int as lxb_char_t,
    0xf4 as ::core::ffi::c_int as lxb_char_t,
    0xf5 as ::core::ffi::c_int as lxb_char_t,
    0xf6 as ::core::ffi::c_int as lxb_char_t,
    0xf7 as ::core::ffi::c_int as lxb_char_t,
    0xf8 as ::core::ffi::c_int as lxb_char_t,
    0xf9 as ::core::ffi::c_int as lxb_char_t,
    0xfa as ::core::ffi::c_int as lxb_char_t,
    0xfb as ::core::ffi::c_int as lxb_char_t,
    0xfc as ::core::ffi::c_int as lxb_char_t,
    0xfd as ::core::ffi::c_int as lxb_char_t,
    0xfe as ::core::ffi::c_int as lxb_char_t,
    0xff as ::core::ffi::c_int as lxb_char_t,
];
#[no_mangle]
pub static mut lexbor_str_res_replacement_character: [size_t; 160] = [
    65533 as ::core::ffi::c_int as size_t,
    1 as ::core::ffi::c_int as size_t,
    2 as ::core::ffi::c_int as size_t,
    3 as ::core::ffi::c_int as size_t,
    4 as ::core::ffi::c_int as size_t,
    5 as ::core::ffi::c_int as size_t,
    6 as ::core::ffi::c_int as size_t,
    7 as ::core::ffi::c_int as size_t,
    8 as ::core::ffi::c_int as size_t,
    9 as ::core::ffi::c_int as size_t,
    10 as ::core::ffi::c_int as size_t,
    11 as ::core::ffi::c_int as size_t,
    12 as ::core::ffi::c_int as size_t,
    13 as ::core::ffi::c_int as size_t,
    14 as ::core::ffi::c_int as size_t,
    15 as ::core::ffi::c_int as size_t,
    16 as ::core::ffi::c_int as size_t,
    17 as ::core::ffi::c_int as size_t,
    18 as ::core::ffi::c_int as size_t,
    19 as ::core::ffi::c_int as size_t,
    20 as ::core::ffi::c_int as size_t,
    21 as ::core::ffi::c_int as size_t,
    22 as ::core::ffi::c_int as size_t,
    23 as ::core::ffi::c_int as size_t,
    24 as ::core::ffi::c_int as size_t,
    25 as ::core::ffi::c_int as size_t,
    26 as ::core::ffi::c_int as size_t,
    27 as ::core::ffi::c_int as size_t,
    28 as ::core::ffi::c_int as size_t,
    29 as ::core::ffi::c_int as size_t,
    30 as ::core::ffi::c_int as size_t,
    31 as ::core::ffi::c_int as size_t,
    32 as ::core::ffi::c_int as size_t,
    33 as ::core::ffi::c_int as size_t,
    34 as ::core::ffi::c_int as size_t,
    35 as ::core::ffi::c_int as size_t,
    36 as ::core::ffi::c_int as size_t,
    37 as ::core::ffi::c_int as size_t,
    38 as ::core::ffi::c_int as size_t,
    39 as ::core::ffi::c_int as size_t,
    40 as ::core::ffi::c_int as size_t,
    41 as ::core::ffi::c_int as size_t,
    42 as ::core::ffi::c_int as size_t,
    43 as ::core::ffi::c_int as size_t,
    44 as ::core::ffi::c_int as size_t,
    45 as ::core::ffi::c_int as size_t,
    46 as ::core::ffi::c_int as size_t,
    47 as ::core::ffi::c_int as size_t,
    48 as ::core::ffi::c_int as size_t,
    49 as ::core::ffi::c_int as size_t,
    50 as ::core::ffi::c_int as size_t,
    51 as ::core::ffi::c_int as size_t,
    52 as ::core::ffi::c_int as size_t,
    53 as ::core::ffi::c_int as size_t,
    54 as ::core::ffi::c_int as size_t,
    55 as ::core::ffi::c_int as size_t,
    56 as ::core::ffi::c_int as size_t,
    57 as ::core::ffi::c_int as size_t,
    58 as ::core::ffi::c_int as size_t,
    59 as ::core::ffi::c_int as size_t,
    60 as ::core::ffi::c_int as size_t,
    61 as ::core::ffi::c_int as size_t,
    62 as ::core::ffi::c_int as size_t,
    63 as ::core::ffi::c_int as size_t,
    64 as ::core::ffi::c_int as size_t,
    65 as ::core::ffi::c_int as size_t,
    66 as ::core::ffi::c_int as size_t,
    67 as ::core::ffi::c_int as size_t,
    68 as ::core::ffi::c_int as size_t,
    69 as ::core::ffi::c_int as size_t,
    70 as ::core::ffi::c_int as size_t,
    71 as ::core::ffi::c_int as size_t,
    72 as ::core::ffi::c_int as size_t,
    73 as ::core::ffi::c_int as size_t,
    74 as ::core::ffi::c_int as size_t,
    75 as ::core::ffi::c_int as size_t,
    76 as ::core::ffi::c_int as size_t,
    77 as ::core::ffi::c_int as size_t,
    78 as ::core::ffi::c_int as size_t,
    79 as ::core::ffi::c_int as size_t,
    80 as ::core::ffi::c_int as size_t,
    81 as ::core::ffi::c_int as size_t,
    82 as ::core::ffi::c_int as size_t,
    83 as ::core::ffi::c_int as size_t,
    84 as ::core::ffi::c_int as size_t,
    85 as ::core::ffi::c_int as size_t,
    86 as ::core::ffi::c_int as size_t,
    87 as ::core::ffi::c_int as size_t,
    88 as ::core::ffi::c_int as size_t,
    89 as ::core::ffi::c_int as size_t,
    90 as ::core::ffi::c_int as size_t,
    91 as ::core::ffi::c_int as size_t,
    92 as ::core::ffi::c_int as size_t,
    93 as ::core::ffi::c_int as size_t,
    94 as ::core::ffi::c_int as size_t,
    95 as ::core::ffi::c_int as size_t,
    96 as ::core::ffi::c_int as size_t,
    97 as ::core::ffi::c_int as size_t,
    98 as ::core::ffi::c_int as size_t,
    99 as ::core::ffi::c_int as size_t,
    100 as ::core::ffi::c_int as size_t,
    101 as ::core::ffi::c_int as size_t,
    102 as ::core::ffi::c_int as size_t,
    103 as ::core::ffi::c_int as size_t,
    104 as ::core::ffi::c_int as size_t,
    105 as ::core::ffi::c_int as size_t,
    106 as ::core::ffi::c_int as size_t,
    107 as ::core::ffi::c_int as size_t,
    108 as ::core::ffi::c_int as size_t,
    109 as ::core::ffi::c_int as size_t,
    110 as ::core::ffi::c_int as size_t,
    111 as ::core::ffi::c_int as size_t,
    112 as ::core::ffi::c_int as size_t,
    113 as ::core::ffi::c_int as size_t,
    114 as ::core::ffi::c_int as size_t,
    115 as ::core::ffi::c_int as size_t,
    116 as ::core::ffi::c_int as size_t,
    117 as ::core::ffi::c_int as size_t,
    118 as ::core::ffi::c_int as size_t,
    119 as ::core::ffi::c_int as size_t,
    120 as ::core::ffi::c_int as size_t,
    121 as ::core::ffi::c_int as size_t,
    122 as ::core::ffi::c_int as size_t,
    123 as ::core::ffi::c_int as size_t,
    124 as ::core::ffi::c_int as size_t,
    125 as ::core::ffi::c_int as size_t,
    126 as ::core::ffi::c_int as size_t,
    127 as ::core::ffi::c_int as size_t,
    8364 as ::core::ffi::c_int as size_t,
    129 as ::core::ffi::c_int as size_t,
    8218 as ::core::ffi::c_int as size_t,
    402 as ::core::ffi::c_int as size_t,
    8222 as ::core::ffi::c_int as size_t,
    8230 as ::core::ffi::c_int as size_t,
    8224 as ::core::ffi::c_int as size_t,
    8225 as ::core::ffi::c_int as size_t,
    710 as ::core::ffi::c_int as size_t,
    8240 as ::core::ffi::c_int as size_t,
    352 as ::core::ffi::c_int as size_t,
    8249 as ::core::ffi::c_int as size_t,
    338 as ::core::ffi::c_int as size_t,
    141 as ::core::ffi::c_int as size_t,
    381 as ::core::ffi::c_int as size_t,
    143 as ::core::ffi::c_int as size_t,
    144 as ::core::ffi::c_int as size_t,
    8216 as ::core::ffi::c_int as size_t,
    8217 as ::core::ffi::c_int as size_t,
    8220 as ::core::ffi::c_int as size_t,
    8221 as ::core::ffi::c_int as size_t,
    8226 as ::core::ffi::c_int as size_t,
    8211 as ::core::ffi::c_int as size_t,
    8212 as ::core::ffi::c_int as size_t,
    732 as ::core::ffi::c_int as size_t,
    8482 as ::core::ffi::c_int as size_t,
    353 as ::core::ffi::c_int as size_t,
    8250 as ::core::ffi::c_int as size_t,
    339 as ::core::ffi::c_int as size_t,
    157 as ::core::ffi::c_int as size_t,
    382 as ::core::ffi::c_int as size_t,
    376 as ::core::ffi::c_int as size_t,
];
#[no_mangle]
pub static mut lexbor_str_res_alphanumeric_character: [size_t; 256] = [
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0 as ::core::ffi::c_int as size_t,
    0x1 as ::core::ffi::c_int as size_t,
    0x2 as ::core::ffi::c_int as size_t,
    0x3 as ::core::ffi::c_int as size_t,
    0x4 as ::core::ffi::c_int as size_t,
    0x5 as ::core::ffi::c_int as size_t,
    0x6 as ::core::ffi::c_int as size_t,
    0x7 as ::core::ffi::c_int as size_t,
    0x8 as ::core::ffi::c_int as size_t,
    0x9 as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
];
#[no_mangle]
pub static mut lexbor_str_res_alpha_character: [size_t; 256] = [
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xe as ::core::ffi::c_int as size_t,
    0xf as ::core::ffi::c_int as size_t,
    0xa as ::core::ffi::c_int as size_t,
    0xb as ::core::ffi::c_int as size_t,
    0xc as ::core::ffi::c_int as size_t,
    0xd as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
    0xff as ::core::ffi::c_int as size_t,
];
#[no_mangle]
pub static mut lexbor_tokenizer_chars_map: [::core::ffi::c_uchar; 256] = [
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
#[no_mangle]
pub static mut lexbor_str_res_map_hex_to_char: [lxb_char_t; 17] = [
    0x30 as ::core::ffi::c_int as lxb_char_t,
    0x31 as ::core::ffi::c_int as lxb_char_t,
    0x32 as ::core::ffi::c_int as lxb_char_t,
    0x33 as ::core::ffi::c_int as lxb_char_t,
    0x34 as ::core::ffi::c_int as lxb_char_t,
    0x35 as ::core::ffi::c_int as lxb_char_t,
    0x36 as ::core::ffi::c_int as lxb_char_t,
    0x37 as ::core::ffi::c_int as lxb_char_t,
    0x38 as ::core::ffi::c_int as lxb_char_t,
    0x39 as ::core::ffi::c_int as lxb_char_t,
    0x41 as ::core::ffi::c_int as lxb_char_t,
    0x42 as ::core::ffi::c_int as lxb_char_t,
    0x43 as ::core::ffi::c_int as lxb_char_t,
    0x44 as ::core::ffi::c_int as lxb_char_t,
    0x45 as ::core::ffi::c_int as lxb_char_t,
    0x46 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
];
#[no_mangle]
pub static mut lexbor_str_res_map_hex_to_char_lowercase: [lxb_char_t; 17] = [
    0x30 as ::core::ffi::c_int as lxb_char_t,
    0x31 as ::core::ffi::c_int as lxb_char_t,
    0x32 as ::core::ffi::c_int as lxb_char_t,
    0x33 as ::core::ffi::c_int as lxb_char_t,
    0x34 as ::core::ffi::c_int as lxb_char_t,
    0x35 as ::core::ffi::c_int as lxb_char_t,
    0x36 as ::core::ffi::c_int as lxb_char_t,
    0x37 as ::core::ffi::c_int as lxb_char_t,
    0x38 as ::core::ffi::c_int as lxb_char_t,
    0x39 as ::core::ffi::c_int as lxb_char_t,
    0x61 as ::core::ffi::c_int as lxb_char_t,
    0x62 as ::core::ffi::c_int as lxb_char_t,
    0x63 as ::core::ffi::c_int as lxb_char_t,
    0x64 as ::core::ffi::c_int as lxb_char_t,
    0x65 as ::core::ffi::c_int as lxb_char_t,
    0x66 as ::core::ffi::c_int as lxb_char_t,
    0 as ::core::ffi::c_int as lxb_char_t,
];
#[no_mangle]
pub static mut lexbor_str_res_char_to_two_hex_value: [*const ::core::ffi::c_char; 257] = [
    b"00\0" as *const u8 as *const ::core::ffi::c_char,
    b"01\0" as *const u8 as *const ::core::ffi::c_char,
    b"02\0" as *const u8 as *const ::core::ffi::c_char,
    b"03\0" as *const u8 as *const ::core::ffi::c_char,
    b"04\0" as *const u8 as *const ::core::ffi::c_char,
    b"05\0" as *const u8 as *const ::core::ffi::c_char,
    b"06\0" as *const u8 as *const ::core::ffi::c_char,
    b"07\0" as *const u8 as *const ::core::ffi::c_char,
    b"08\0" as *const u8 as *const ::core::ffi::c_char,
    b"09\0" as *const u8 as *const ::core::ffi::c_char,
    b"0A\0" as *const u8 as *const ::core::ffi::c_char,
    b"0B\0" as *const u8 as *const ::core::ffi::c_char,
    b"0C\0" as *const u8 as *const ::core::ffi::c_char,
    b"0D\0" as *const u8 as *const ::core::ffi::c_char,
    b"0E\0" as *const u8 as *const ::core::ffi::c_char,
    b"0F\0" as *const u8 as *const ::core::ffi::c_char,
    b"10\0" as *const u8 as *const ::core::ffi::c_char,
    b"11\0" as *const u8 as *const ::core::ffi::c_char,
    b"12\0" as *const u8 as *const ::core::ffi::c_char,
    b"13\0" as *const u8 as *const ::core::ffi::c_char,
    b"14\0" as *const u8 as *const ::core::ffi::c_char,
    b"15\0" as *const u8 as *const ::core::ffi::c_char,
    b"16\0" as *const u8 as *const ::core::ffi::c_char,
    b"17\0" as *const u8 as *const ::core::ffi::c_char,
    b"18\0" as *const u8 as *const ::core::ffi::c_char,
    b"19\0" as *const u8 as *const ::core::ffi::c_char,
    b"1A\0" as *const u8 as *const ::core::ffi::c_char,
    b"1B\0" as *const u8 as *const ::core::ffi::c_char,
    b"1C\0" as *const u8 as *const ::core::ffi::c_char,
    b"1D\0" as *const u8 as *const ::core::ffi::c_char,
    b"1E\0" as *const u8 as *const ::core::ffi::c_char,
    b"1F\0" as *const u8 as *const ::core::ffi::c_char,
    b"20\0" as *const u8 as *const ::core::ffi::c_char,
    b"21\0" as *const u8 as *const ::core::ffi::c_char,
    b"22\0" as *const u8 as *const ::core::ffi::c_char,
    b"23\0" as *const u8 as *const ::core::ffi::c_char,
    b"24\0" as *const u8 as *const ::core::ffi::c_char,
    b"25\0" as *const u8 as *const ::core::ffi::c_char,
    b"26\0" as *const u8 as *const ::core::ffi::c_char,
    b"27\0" as *const u8 as *const ::core::ffi::c_char,
    b"28\0" as *const u8 as *const ::core::ffi::c_char,
    b"29\0" as *const u8 as *const ::core::ffi::c_char,
    b"2A\0" as *const u8 as *const ::core::ffi::c_char,
    b"2B\0" as *const u8 as *const ::core::ffi::c_char,
    b"2C\0" as *const u8 as *const ::core::ffi::c_char,
    b"2D\0" as *const u8 as *const ::core::ffi::c_char,
    b"2E\0" as *const u8 as *const ::core::ffi::c_char,
    b"2F\0" as *const u8 as *const ::core::ffi::c_char,
    b"30\0" as *const u8 as *const ::core::ffi::c_char,
    b"31\0" as *const u8 as *const ::core::ffi::c_char,
    b"32\0" as *const u8 as *const ::core::ffi::c_char,
    b"33\0" as *const u8 as *const ::core::ffi::c_char,
    b"34\0" as *const u8 as *const ::core::ffi::c_char,
    b"35\0" as *const u8 as *const ::core::ffi::c_char,
    b"36\0" as *const u8 as *const ::core::ffi::c_char,
    b"37\0" as *const u8 as *const ::core::ffi::c_char,
    b"38\0" as *const u8 as *const ::core::ffi::c_char,
    b"39\0" as *const u8 as *const ::core::ffi::c_char,
    b"3A\0" as *const u8 as *const ::core::ffi::c_char,
    b"3B\0" as *const u8 as *const ::core::ffi::c_char,
    b"3C\0" as *const u8 as *const ::core::ffi::c_char,
    b"3D\0" as *const u8 as *const ::core::ffi::c_char,
    b"3E\0" as *const u8 as *const ::core::ffi::c_char,
    b"3F\0" as *const u8 as *const ::core::ffi::c_char,
    b"40\0" as *const u8 as *const ::core::ffi::c_char,
    b"41\0" as *const u8 as *const ::core::ffi::c_char,
    b"42\0" as *const u8 as *const ::core::ffi::c_char,
    b"43\0" as *const u8 as *const ::core::ffi::c_char,
    b"44\0" as *const u8 as *const ::core::ffi::c_char,
    b"45\0" as *const u8 as *const ::core::ffi::c_char,
    b"46\0" as *const u8 as *const ::core::ffi::c_char,
    b"47\0" as *const u8 as *const ::core::ffi::c_char,
    b"48\0" as *const u8 as *const ::core::ffi::c_char,
    b"49\0" as *const u8 as *const ::core::ffi::c_char,
    b"4A\0" as *const u8 as *const ::core::ffi::c_char,
    b"4B\0" as *const u8 as *const ::core::ffi::c_char,
    b"4C\0" as *const u8 as *const ::core::ffi::c_char,
    b"4D\0" as *const u8 as *const ::core::ffi::c_char,
    b"4E\0" as *const u8 as *const ::core::ffi::c_char,
    b"4F\0" as *const u8 as *const ::core::ffi::c_char,
    b"50\0" as *const u8 as *const ::core::ffi::c_char,
    b"51\0" as *const u8 as *const ::core::ffi::c_char,
    b"52\0" as *const u8 as *const ::core::ffi::c_char,
    b"53\0" as *const u8 as *const ::core::ffi::c_char,
    b"54\0" as *const u8 as *const ::core::ffi::c_char,
    b"55\0" as *const u8 as *const ::core::ffi::c_char,
    b"56\0" as *const u8 as *const ::core::ffi::c_char,
    b"57\0" as *const u8 as *const ::core::ffi::c_char,
    b"58\0" as *const u8 as *const ::core::ffi::c_char,
    b"59\0" as *const u8 as *const ::core::ffi::c_char,
    b"5A\0" as *const u8 as *const ::core::ffi::c_char,
    b"5B\0" as *const u8 as *const ::core::ffi::c_char,
    b"5C\0" as *const u8 as *const ::core::ffi::c_char,
    b"5D\0" as *const u8 as *const ::core::ffi::c_char,
    b"5E\0" as *const u8 as *const ::core::ffi::c_char,
    b"5F\0" as *const u8 as *const ::core::ffi::c_char,
    b"60\0" as *const u8 as *const ::core::ffi::c_char,
    b"61\0" as *const u8 as *const ::core::ffi::c_char,
    b"62\0" as *const u8 as *const ::core::ffi::c_char,
    b"63\0" as *const u8 as *const ::core::ffi::c_char,
    b"64\0" as *const u8 as *const ::core::ffi::c_char,
    b"65\0" as *const u8 as *const ::core::ffi::c_char,
    b"66\0" as *const u8 as *const ::core::ffi::c_char,
    b"67\0" as *const u8 as *const ::core::ffi::c_char,
    b"68\0" as *const u8 as *const ::core::ffi::c_char,
    b"69\0" as *const u8 as *const ::core::ffi::c_char,
    b"6A\0" as *const u8 as *const ::core::ffi::c_char,
    b"6B\0" as *const u8 as *const ::core::ffi::c_char,
    b"6C\0" as *const u8 as *const ::core::ffi::c_char,
    b"6D\0" as *const u8 as *const ::core::ffi::c_char,
    b"6E\0" as *const u8 as *const ::core::ffi::c_char,
    b"6F\0" as *const u8 as *const ::core::ffi::c_char,
    b"70\0" as *const u8 as *const ::core::ffi::c_char,
    b"71\0" as *const u8 as *const ::core::ffi::c_char,
    b"72\0" as *const u8 as *const ::core::ffi::c_char,
    b"73\0" as *const u8 as *const ::core::ffi::c_char,
    b"74\0" as *const u8 as *const ::core::ffi::c_char,
    b"75\0" as *const u8 as *const ::core::ffi::c_char,
    b"76\0" as *const u8 as *const ::core::ffi::c_char,
    b"77\0" as *const u8 as *const ::core::ffi::c_char,
    b"78\0" as *const u8 as *const ::core::ffi::c_char,
    b"79\0" as *const u8 as *const ::core::ffi::c_char,
    b"7A\0" as *const u8 as *const ::core::ffi::c_char,
    b"7B\0" as *const u8 as *const ::core::ffi::c_char,
    b"7C\0" as *const u8 as *const ::core::ffi::c_char,
    b"7D\0" as *const u8 as *const ::core::ffi::c_char,
    b"7E\0" as *const u8 as *const ::core::ffi::c_char,
    b"7F\0" as *const u8 as *const ::core::ffi::c_char,
    b"80\0" as *const u8 as *const ::core::ffi::c_char,
    b"81\0" as *const u8 as *const ::core::ffi::c_char,
    b"82\0" as *const u8 as *const ::core::ffi::c_char,
    b"83\0" as *const u8 as *const ::core::ffi::c_char,
    b"84\0" as *const u8 as *const ::core::ffi::c_char,
    b"85\0" as *const u8 as *const ::core::ffi::c_char,
    b"86\0" as *const u8 as *const ::core::ffi::c_char,
    b"87\0" as *const u8 as *const ::core::ffi::c_char,
    b"88\0" as *const u8 as *const ::core::ffi::c_char,
    b"89\0" as *const u8 as *const ::core::ffi::c_char,
    b"8A\0" as *const u8 as *const ::core::ffi::c_char,
    b"8B\0" as *const u8 as *const ::core::ffi::c_char,
    b"8C\0" as *const u8 as *const ::core::ffi::c_char,
    b"8D\0" as *const u8 as *const ::core::ffi::c_char,
    b"8E\0" as *const u8 as *const ::core::ffi::c_char,
    b"8F\0" as *const u8 as *const ::core::ffi::c_char,
    b"90\0" as *const u8 as *const ::core::ffi::c_char,
    b"91\0" as *const u8 as *const ::core::ffi::c_char,
    b"92\0" as *const u8 as *const ::core::ffi::c_char,
    b"93\0" as *const u8 as *const ::core::ffi::c_char,
    b"94\0" as *const u8 as *const ::core::ffi::c_char,
    b"95\0" as *const u8 as *const ::core::ffi::c_char,
    b"96\0" as *const u8 as *const ::core::ffi::c_char,
    b"97\0" as *const u8 as *const ::core::ffi::c_char,
    b"98\0" as *const u8 as *const ::core::ffi::c_char,
    b"99\0" as *const u8 as *const ::core::ffi::c_char,
    b"9A\0" as *const u8 as *const ::core::ffi::c_char,
    b"9B\0" as *const u8 as *const ::core::ffi::c_char,
    b"9C\0" as *const u8 as *const ::core::ffi::c_char,
    b"9D\0" as *const u8 as *const ::core::ffi::c_char,
    b"9E\0" as *const u8 as *const ::core::ffi::c_char,
    b"9F\0" as *const u8 as *const ::core::ffi::c_char,
    b"A0\0" as *const u8 as *const ::core::ffi::c_char,
    b"A1\0" as *const u8 as *const ::core::ffi::c_char,
    b"A2\0" as *const u8 as *const ::core::ffi::c_char,
    b"A3\0" as *const u8 as *const ::core::ffi::c_char,
    b"A4\0" as *const u8 as *const ::core::ffi::c_char,
    b"A5\0" as *const u8 as *const ::core::ffi::c_char,
    b"A6\0" as *const u8 as *const ::core::ffi::c_char,
    b"A7\0" as *const u8 as *const ::core::ffi::c_char,
    b"A8\0" as *const u8 as *const ::core::ffi::c_char,
    b"A9\0" as *const u8 as *const ::core::ffi::c_char,
    b"AA\0" as *const u8 as *const ::core::ffi::c_char,
    b"AB\0" as *const u8 as *const ::core::ffi::c_char,
    b"AC\0" as *const u8 as *const ::core::ffi::c_char,
    b"AD\0" as *const u8 as *const ::core::ffi::c_char,
    b"AE\0" as *const u8 as *const ::core::ffi::c_char,
    b"AF\0" as *const u8 as *const ::core::ffi::c_char,
    b"B0\0" as *const u8 as *const ::core::ffi::c_char,
    b"B1\0" as *const u8 as *const ::core::ffi::c_char,
    b"B2\0" as *const u8 as *const ::core::ffi::c_char,
    b"B3\0" as *const u8 as *const ::core::ffi::c_char,
    b"B4\0" as *const u8 as *const ::core::ffi::c_char,
    b"B5\0" as *const u8 as *const ::core::ffi::c_char,
    b"B6\0" as *const u8 as *const ::core::ffi::c_char,
    b"B7\0" as *const u8 as *const ::core::ffi::c_char,
    b"B8\0" as *const u8 as *const ::core::ffi::c_char,
    b"B9\0" as *const u8 as *const ::core::ffi::c_char,
    b"BA\0" as *const u8 as *const ::core::ffi::c_char,
    b"BB\0" as *const u8 as *const ::core::ffi::c_char,
    b"BC\0" as *const u8 as *const ::core::ffi::c_char,
    b"BD\0" as *const u8 as *const ::core::ffi::c_char,
    b"BE\0" as *const u8 as *const ::core::ffi::c_char,
    b"BF\0" as *const u8 as *const ::core::ffi::c_char,
    b"C0\0" as *const u8 as *const ::core::ffi::c_char,
    b"C1\0" as *const u8 as *const ::core::ffi::c_char,
    b"C2\0" as *const u8 as *const ::core::ffi::c_char,
    b"C3\0" as *const u8 as *const ::core::ffi::c_char,
    b"C4\0" as *const u8 as *const ::core::ffi::c_char,
    b"C5\0" as *const u8 as *const ::core::ffi::c_char,
    b"C6\0" as *const u8 as *const ::core::ffi::c_char,
    b"C7\0" as *const u8 as *const ::core::ffi::c_char,
    b"C8\0" as *const u8 as *const ::core::ffi::c_char,
    b"C9\0" as *const u8 as *const ::core::ffi::c_char,
    b"CA\0" as *const u8 as *const ::core::ffi::c_char,
    b"CB\0" as *const u8 as *const ::core::ffi::c_char,
    b"CC\0" as *const u8 as *const ::core::ffi::c_char,
    b"CD\0" as *const u8 as *const ::core::ffi::c_char,
    b"CE\0" as *const u8 as *const ::core::ffi::c_char,
    b"CF\0" as *const u8 as *const ::core::ffi::c_char,
    b"D0\0" as *const u8 as *const ::core::ffi::c_char,
    b"D1\0" as *const u8 as *const ::core::ffi::c_char,
    b"D2\0" as *const u8 as *const ::core::ffi::c_char,
    b"D3\0" as *const u8 as *const ::core::ffi::c_char,
    b"D4\0" as *const u8 as *const ::core::ffi::c_char,
    b"D5\0" as *const u8 as *const ::core::ffi::c_char,
    b"D6\0" as *const u8 as *const ::core::ffi::c_char,
    b"D7\0" as *const u8 as *const ::core::ffi::c_char,
    b"D8\0" as *const u8 as *const ::core::ffi::c_char,
    b"D9\0" as *const u8 as *const ::core::ffi::c_char,
    b"DA\0" as *const u8 as *const ::core::ffi::c_char,
    b"DB\0" as *const u8 as *const ::core::ffi::c_char,
    b"DC\0" as *const u8 as *const ::core::ffi::c_char,
    b"DD\0" as *const u8 as *const ::core::ffi::c_char,
    b"DE\0" as *const u8 as *const ::core::ffi::c_char,
    b"DF\0" as *const u8 as *const ::core::ffi::c_char,
    b"E0\0" as *const u8 as *const ::core::ffi::c_char,
    b"E1\0" as *const u8 as *const ::core::ffi::c_char,
    b"E2\0" as *const u8 as *const ::core::ffi::c_char,
    b"E3\0" as *const u8 as *const ::core::ffi::c_char,
    b"E4\0" as *const u8 as *const ::core::ffi::c_char,
    b"E5\0" as *const u8 as *const ::core::ffi::c_char,
    b"E6\0" as *const u8 as *const ::core::ffi::c_char,
    b"E7\0" as *const u8 as *const ::core::ffi::c_char,
    b"E8\0" as *const u8 as *const ::core::ffi::c_char,
    b"E9\0" as *const u8 as *const ::core::ffi::c_char,
    b"EA\0" as *const u8 as *const ::core::ffi::c_char,
    b"EB\0" as *const u8 as *const ::core::ffi::c_char,
    b"EC\0" as *const u8 as *const ::core::ffi::c_char,
    b"ED\0" as *const u8 as *const ::core::ffi::c_char,
    b"EE\0" as *const u8 as *const ::core::ffi::c_char,
    b"EF\0" as *const u8 as *const ::core::ffi::c_char,
    b"F0\0" as *const u8 as *const ::core::ffi::c_char,
    b"F1\0" as *const u8 as *const ::core::ffi::c_char,
    b"F2\0" as *const u8 as *const ::core::ffi::c_char,
    b"F3\0" as *const u8 as *const ::core::ffi::c_char,
    b"F4\0" as *const u8 as *const ::core::ffi::c_char,
    b"F5\0" as *const u8 as *const ::core::ffi::c_char,
    b"F6\0" as *const u8 as *const ::core::ffi::c_char,
    b"F7\0" as *const u8 as *const ::core::ffi::c_char,
    b"F8\0" as *const u8 as *const ::core::ffi::c_char,
    b"F9\0" as *const u8 as *const ::core::ffi::c_char,
    b"FA\0" as *const u8 as *const ::core::ffi::c_char,
    b"FB\0" as *const u8 as *const ::core::ffi::c_char,
    b"FC\0" as *const u8 as *const ::core::ffi::c_char,
    b"FD\0" as *const u8 as *const ::core::ffi::c_char,
    b"FE\0" as *const u8 as *const ::core::ffi::c_char,
    b"FF\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub static mut lexbor_str_res_char_to_two_hex_value_lowercase: [*const ::core::ffi::c_char; 257] = [
    b"00\0" as *const u8 as *const ::core::ffi::c_char,
    b"01\0" as *const u8 as *const ::core::ffi::c_char,
    b"02\0" as *const u8 as *const ::core::ffi::c_char,
    b"03\0" as *const u8 as *const ::core::ffi::c_char,
    b"04\0" as *const u8 as *const ::core::ffi::c_char,
    b"05\0" as *const u8 as *const ::core::ffi::c_char,
    b"06\0" as *const u8 as *const ::core::ffi::c_char,
    b"07\0" as *const u8 as *const ::core::ffi::c_char,
    b"08\0" as *const u8 as *const ::core::ffi::c_char,
    b"09\0" as *const u8 as *const ::core::ffi::c_char,
    b"0a\0" as *const u8 as *const ::core::ffi::c_char,
    b"0b\0" as *const u8 as *const ::core::ffi::c_char,
    b"0c\0" as *const u8 as *const ::core::ffi::c_char,
    b"0d\0" as *const u8 as *const ::core::ffi::c_char,
    b"0e\0" as *const u8 as *const ::core::ffi::c_char,
    b"0f\0" as *const u8 as *const ::core::ffi::c_char,
    b"10\0" as *const u8 as *const ::core::ffi::c_char,
    b"11\0" as *const u8 as *const ::core::ffi::c_char,
    b"12\0" as *const u8 as *const ::core::ffi::c_char,
    b"13\0" as *const u8 as *const ::core::ffi::c_char,
    b"14\0" as *const u8 as *const ::core::ffi::c_char,
    b"15\0" as *const u8 as *const ::core::ffi::c_char,
    b"16\0" as *const u8 as *const ::core::ffi::c_char,
    b"17\0" as *const u8 as *const ::core::ffi::c_char,
    b"18\0" as *const u8 as *const ::core::ffi::c_char,
    b"19\0" as *const u8 as *const ::core::ffi::c_char,
    b"1a\0" as *const u8 as *const ::core::ffi::c_char,
    b"1b\0" as *const u8 as *const ::core::ffi::c_char,
    b"1c\0" as *const u8 as *const ::core::ffi::c_char,
    b"1d\0" as *const u8 as *const ::core::ffi::c_char,
    b"1e\0" as *const u8 as *const ::core::ffi::c_char,
    b"1f\0" as *const u8 as *const ::core::ffi::c_char,
    b"20\0" as *const u8 as *const ::core::ffi::c_char,
    b"21\0" as *const u8 as *const ::core::ffi::c_char,
    b"22\0" as *const u8 as *const ::core::ffi::c_char,
    b"23\0" as *const u8 as *const ::core::ffi::c_char,
    b"24\0" as *const u8 as *const ::core::ffi::c_char,
    b"25\0" as *const u8 as *const ::core::ffi::c_char,
    b"26\0" as *const u8 as *const ::core::ffi::c_char,
    b"27\0" as *const u8 as *const ::core::ffi::c_char,
    b"28\0" as *const u8 as *const ::core::ffi::c_char,
    b"29\0" as *const u8 as *const ::core::ffi::c_char,
    b"2a\0" as *const u8 as *const ::core::ffi::c_char,
    b"2b\0" as *const u8 as *const ::core::ffi::c_char,
    b"2c\0" as *const u8 as *const ::core::ffi::c_char,
    b"2d\0" as *const u8 as *const ::core::ffi::c_char,
    b"2e\0" as *const u8 as *const ::core::ffi::c_char,
    b"2f\0" as *const u8 as *const ::core::ffi::c_char,
    b"30\0" as *const u8 as *const ::core::ffi::c_char,
    b"31\0" as *const u8 as *const ::core::ffi::c_char,
    b"32\0" as *const u8 as *const ::core::ffi::c_char,
    b"33\0" as *const u8 as *const ::core::ffi::c_char,
    b"34\0" as *const u8 as *const ::core::ffi::c_char,
    b"35\0" as *const u8 as *const ::core::ffi::c_char,
    b"36\0" as *const u8 as *const ::core::ffi::c_char,
    b"37\0" as *const u8 as *const ::core::ffi::c_char,
    b"38\0" as *const u8 as *const ::core::ffi::c_char,
    b"39\0" as *const u8 as *const ::core::ffi::c_char,
    b"3a\0" as *const u8 as *const ::core::ffi::c_char,
    b"3b\0" as *const u8 as *const ::core::ffi::c_char,
    b"3c\0" as *const u8 as *const ::core::ffi::c_char,
    b"3d\0" as *const u8 as *const ::core::ffi::c_char,
    b"3e\0" as *const u8 as *const ::core::ffi::c_char,
    b"3f\0" as *const u8 as *const ::core::ffi::c_char,
    b"40\0" as *const u8 as *const ::core::ffi::c_char,
    b"41\0" as *const u8 as *const ::core::ffi::c_char,
    b"42\0" as *const u8 as *const ::core::ffi::c_char,
    b"43\0" as *const u8 as *const ::core::ffi::c_char,
    b"44\0" as *const u8 as *const ::core::ffi::c_char,
    b"45\0" as *const u8 as *const ::core::ffi::c_char,
    b"46\0" as *const u8 as *const ::core::ffi::c_char,
    b"47\0" as *const u8 as *const ::core::ffi::c_char,
    b"48\0" as *const u8 as *const ::core::ffi::c_char,
    b"49\0" as *const u8 as *const ::core::ffi::c_char,
    b"4a\0" as *const u8 as *const ::core::ffi::c_char,
    b"4b\0" as *const u8 as *const ::core::ffi::c_char,
    b"4c\0" as *const u8 as *const ::core::ffi::c_char,
    b"4d\0" as *const u8 as *const ::core::ffi::c_char,
    b"4e\0" as *const u8 as *const ::core::ffi::c_char,
    b"4f\0" as *const u8 as *const ::core::ffi::c_char,
    b"50\0" as *const u8 as *const ::core::ffi::c_char,
    b"51\0" as *const u8 as *const ::core::ffi::c_char,
    b"52\0" as *const u8 as *const ::core::ffi::c_char,
    b"53\0" as *const u8 as *const ::core::ffi::c_char,
    b"54\0" as *const u8 as *const ::core::ffi::c_char,
    b"55\0" as *const u8 as *const ::core::ffi::c_char,
    b"56\0" as *const u8 as *const ::core::ffi::c_char,
    b"57\0" as *const u8 as *const ::core::ffi::c_char,
    b"58\0" as *const u8 as *const ::core::ffi::c_char,
    b"59\0" as *const u8 as *const ::core::ffi::c_char,
    b"5a\0" as *const u8 as *const ::core::ffi::c_char,
    b"5b\0" as *const u8 as *const ::core::ffi::c_char,
    b"5c\0" as *const u8 as *const ::core::ffi::c_char,
    b"5d\0" as *const u8 as *const ::core::ffi::c_char,
    b"5e\0" as *const u8 as *const ::core::ffi::c_char,
    b"5f\0" as *const u8 as *const ::core::ffi::c_char,
    b"60\0" as *const u8 as *const ::core::ffi::c_char,
    b"61\0" as *const u8 as *const ::core::ffi::c_char,
    b"62\0" as *const u8 as *const ::core::ffi::c_char,
    b"63\0" as *const u8 as *const ::core::ffi::c_char,
    b"64\0" as *const u8 as *const ::core::ffi::c_char,
    b"65\0" as *const u8 as *const ::core::ffi::c_char,
    b"66\0" as *const u8 as *const ::core::ffi::c_char,
    b"67\0" as *const u8 as *const ::core::ffi::c_char,
    b"68\0" as *const u8 as *const ::core::ffi::c_char,
    b"69\0" as *const u8 as *const ::core::ffi::c_char,
    b"6a\0" as *const u8 as *const ::core::ffi::c_char,
    b"6b\0" as *const u8 as *const ::core::ffi::c_char,
    b"6c\0" as *const u8 as *const ::core::ffi::c_char,
    b"6d\0" as *const u8 as *const ::core::ffi::c_char,
    b"6e\0" as *const u8 as *const ::core::ffi::c_char,
    b"6f\0" as *const u8 as *const ::core::ffi::c_char,
    b"70\0" as *const u8 as *const ::core::ffi::c_char,
    b"71\0" as *const u8 as *const ::core::ffi::c_char,
    b"72\0" as *const u8 as *const ::core::ffi::c_char,
    b"73\0" as *const u8 as *const ::core::ffi::c_char,
    b"74\0" as *const u8 as *const ::core::ffi::c_char,
    b"75\0" as *const u8 as *const ::core::ffi::c_char,
    b"76\0" as *const u8 as *const ::core::ffi::c_char,
    b"77\0" as *const u8 as *const ::core::ffi::c_char,
    b"78\0" as *const u8 as *const ::core::ffi::c_char,
    b"79\0" as *const u8 as *const ::core::ffi::c_char,
    b"7a\0" as *const u8 as *const ::core::ffi::c_char,
    b"7b\0" as *const u8 as *const ::core::ffi::c_char,
    b"7c\0" as *const u8 as *const ::core::ffi::c_char,
    b"7d\0" as *const u8 as *const ::core::ffi::c_char,
    b"7e\0" as *const u8 as *const ::core::ffi::c_char,
    b"7f\0" as *const u8 as *const ::core::ffi::c_char,
    b"80\0" as *const u8 as *const ::core::ffi::c_char,
    b"81\0" as *const u8 as *const ::core::ffi::c_char,
    b"82\0" as *const u8 as *const ::core::ffi::c_char,
    b"83\0" as *const u8 as *const ::core::ffi::c_char,
    b"84\0" as *const u8 as *const ::core::ffi::c_char,
    b"85\0" as *const u8 as *const ::core::ffi::c_char,
    b"86\0" as *const u8 as *const ::core::ffi::c_char,
    b"87\0" as *const u8 as *const ::core::ffi::c_char,
    b"88\0" as *const u8 as *const ::core::ffi::c_char,
    b"89\0" as *const u8 as *const ::core::ffi::c_char,
    b"8a\0" as *const u8 as *const ::core::ffi::c_char,
    b"8b\0" as *const u8 as *const ::core::ffi::c_char,
    b"8c\0" as *const u8 as *const ::core::ffi::c_char,
    b"8d\0" as *const u8 as *const ::core::ffi::c_char,
    b"8e\0" as *const u8 as *const ::core::ffi::c_char,
    b"8f\0" as *const u8 as *const ::core::ffi::c_char,
    b"90\0" as *const u8 as *const ::core::ffi::c_char,
    b"91\0" as *const u8 as *const ::core::ffi::c_char,
    b"92\0" as *const u8 as *const ::core::ffi::c_char,
    b"93\0" as *const u8 as *const ::core::ffi::c_char,
    b"94\0" as *const u8 as *const ::core::ffi::c_char,
    b"95\0" as *const u8 as *const ::core::ffi::c_char,
    b"96\0" as *const u8 as *const ::core::ffi::c_char,
    b"97\0" as *const u8 as *const ::core::ffi::c_char,
    b"98\0" as *const u8 as *const ::core::ffi::c_char,
    b"99\0" as *const u8 as *const ::core::ffi::c_char,
    b"9a\0" as *const u8 as *const ::core::ffi::c_char,
    b"9b\0" as *const u8 as *const ::core::ffi::c_char,
    b"9c\0" as *const u8 as *const ::core::ffi::c_char,
    b"9d\0" as *const u8 as *const ::core::ffi::c_char,
    b"9e\0" as *const u8 as *const ::core::ffi::c_char,
    b"9f\0" as *const u8 as *const ::core::ffi::c_char,
    b"a0\0" as *const u8 as *const ::core::ffi::c_char,
    b"a1\0" as *const u8 as *const ::core::ffi::c_char,
    b"a2\0" as *const u8 as *const ::core::ffi::c_char,
    b"a3\0" as *const u8 as *const ::core::ffi::c_char,
    b"a4\0" as *const u8 as *const ::core::ffi::c_char,
    b"a5\0" as *const u8 as *const ::core::ffi::c_char,
    b"a6\0" as *const u8 as *const ::core::ffi::c_char,
    b"a7\0" as *const u8 as *const ::core::ffi::c_char,
    b"a8\0" as *const u8 as *const ::core::ffi::c_char,
    b"a9\0" as *const u8 as *const ::core::ffi::c_char,
    b"aa\0" as *const u8 as *const ::core::ffi::c_char,
    b"ab\0" as *const u8 as *const ::core::ffi::c_char,
    b"ac\0" as *const u8 as *const ::core::ffi::c_char,
    b"ad\0" as *const u8 as *const ::core::ffi::c_char,
    b"ae\0" as *const u8 as *const ::core::ffi::c_char,
    b"af\0" as *const u8 as *const ::core::ffi::c_char,
    b"b0\0" as *const u8 as *const ::core::ffi::c_char,
    b"b1\0" as *const u8 as *const ::core::ffi::c_char,
    b"b2\0" as *const u8 as *const ::core::ffi::c_char,
    b"b3\0" as *const u8 as *const ::core::ffi::c_char,
    b"b4\0" as *const u8 as *const ::core::ffi::c_char,
    b"b5\0" as *const u8 as *const ::core::ffi::c_char,
    b"b6\0" as *const u8 as *const ::core::ffi::c_char,
    b"b7\0" as *const u8 as *const ::core::ffi::c_char,
    b"b8\0" as *const u8 as *const ::core::ffi::c_char,
    b"b9\0" as *const u8 as *const ::core::ffi::c_char,
    b"ba\0" as *const u8 as *const ::core::ffi::c_char,
    b"bb\0" as *const u8 as *const ::core::ffi::c_char,
    b"bc\0" as *const u8 as *const ::core::ffi::c_char,
    b"bd\0" as *const u8 as *const ::core::ffi::c_char,
    b"be\0" as *const u8 as *const ::core::ffi::c_char,
    b"bf\0" as *const u8 as *const ::core::ffi::c_char,
    b"c0\0" as *const u8 as *const ::core::ffi::c_char,
    b"c1\0" as *const u8 as *const ::core::ffi::c_char,
    b"c2\0" as *const u8 as *const ::core::ffi::c_char,
    b"c3\0" as *const u8 as *const ::core::ffi::c_char,
    b"c4\0" as *const u8 as *const ::core::ffi::c_char,
    b"c5\0" as *const u8 as *const ::core::ffi::c_char,
    b"c6\0" as *const u8 as *const ::core::ffi::c_char,
    b"c7\0" as *const u8 as *const ::core::ffi::c_char,
    b"c8\0" as *const u8 as *const ::core::ffi::c_char,
    b"c9\0" as *const u8 as *const ::core::ffi::c_char,
    b"ca\0" as *const u8 as *const ::core::ffi::c_char,
    b"cb\0" as *const u8 as *const ::core::ffi::c_char,
    b"cc\0" as *const u8 as *const ::core::ffi::c_char,
    b"cd\0" as *const u8 as *const ::core::ffi::c_char,
    b"ce\0" as *const u8 as *const ::core::ffi::c_char,
    b"cf\0" as *const u8 as *const ::core::ffi::c_char,
    b"d0\0" as *const u8 as *const ::core::ffi::c_char,
    b"d1\0" as *const u8 as *const ::core::ffi::c_char,
    b"d2\0" as *const u8 as *const ::core::ffi::c_char,
    b"d3\0" as *const u8 as *const ::core::ffi::c_char,
    b"d4\0" as *const u8 as *const ::core::ffi::c_char,
    b"d5\0" as *const u8 as *const ::core::ffi::c_char,
    b"d6\0" as *const u8 as *const ::core::ffi::c_char,
    b"d7\0" as *const u8 as *const ::core::ffi::c_char,
    b"d8\0" as *const u8 as *const ::core::ffi::c_char,
    b"d9\0" as *const u8 as *const ::core::ffi::c_char,
    b"da\0" as *const u8 as *const ::core::ffi::c_char,
    b"db\0" as *const u8 as *const ::core::ffi::c_char,
    b"dc\0" as *const u8 as *const ::core::ffi::c_char,
    b"dd\0" as *const u8 as *const ::core::ffi::c_char,
    b"de\0" as *const u8 as *const ::core::ffi::c_char,
    b"df\0" as *const u8 as *const ::core::ffi::c_char,
    b"e0\0" as *const u8 as *const ::core::ffi::c_char,
    b"e1\0" as *const u8 as *const ::core::ffi::c_char,
    b"e2\0" as *const u8 as *const ::core::ffi::c_char,
    b"e3\0" as *const u8 as *const ::core::ffi::c_char,
    b"e4\0" as *const u8 as *const ::core::ffi::c_char,
    b"e5\0" as *const u8 as *const ::core::ffi::c_char,
    b"e6\0" as *const u8 as *const ::core::ffi::c_char,
    b"e7\0" as *const u8 as *const ::core::ffi::c_char,
    b"e8\0" as *const u8 as *const ::core::ffi::c_char,
    b"e9\0" as *const u8 as *const ::core::ffi::c_char,
    b"ea\0" as *const u8 as *const ::core::ffi::c_char,
    b"eb\0" as *const u8 as *const ::core::ffi::c_char,
    b"ec\0" as *const u8 as *const ::core::ffi::c_char,
    b"ed\0" as *const u8 as *const ::core::ffi::c_char,
    b"ee\0" as *const u8 as *const ::core::ffi::c_char,
    b"ef\0" as *const u8 as *const ::core::ffi::c_char,
    b"f0\0" as *const u8 as *const ::core::ffi::c_char,
    b"f1\0" as *const u8 as *const ::core::ffi::c_char,
    b"f2\0" as *const u8 as *const ::core::ffi::c_char,
    b"f3\0" as *const u8 as *const ::core::ffi::c_char,
    b"f4\0" as *const u8 as *const ::core::ffi::c_char,
    b"f5\0" as *const u8 as *const ::core::ffi::c_char,
    b"f6\0" as *const u8 as *const ::core::ffi::c_char,
    b"f7\0" as *const u8 as *const ::core::ffi::c_char,
    b"f8\0" as *const u8 as *const ::core::ffi::c_char,
    b"f9\0" as *const u8 as *const ::core::ffi::c_char,
    b"fa\0" as *const u8 as *const ::core::ffi::c_char,
    b"fb\0" as *const u8 as *const ::core::ffi::c_char,
    b"fc\0" as *const u8 as *const ::core::ffi::c_char,
    b"fd\0" as *const u8 as *const ::core::ffi::c_char,
    b"fe\0" as *const u8 as *const ::core::ffi::c_char,
    b"ff\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_create() -> *mut lexbor_str_t {
    return lexbor_calloc(1 as size_t, ::core::mem::size_of::<lexbor_str_t>() as size_t)
        as *mut lexbor_str_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_init(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut size: size_t,
) -> *mut lxb_char_t {
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    (*str).data = lexbor_mraw_alloc(mraw, size.wrapping_add(1 as size_t))
        as *mut lxb_char_t;
    (*str).length = 0 as size_t;
    if php_zend_type_core::ptr_is_present((*str).data.is_null()) {
        *(*str).data = '\0' as i32 as lxb_char_t;
    }
    return (*str).data;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_init_append(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_char_t {
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    p = lexbor_mraw_alloc(mraw, length.wrapping_add(1 as size_t)) as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent(p.is_null()) {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    memcpy(p as *mut ::core::ffi::c_void, data as *const ::core::ffi::c_void, length);
    *p.offset(length as isize) = '\0' as i32 as lxb_char_t;
    (*str).data = p;
    (*str).length = length;
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_clean(mut str: *mut lexbor_str_t) {
    (*str).length = 0 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_clean_all(mut str: *mut lexbor_str_t) {
    memset(
        str as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<lexbor_str_t>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_destroy(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut destroy_obj: bool,
) -> *mut lexbor_str_t {
    if php_zend_type_core::ptr_is_absent(str.is_null()) {
        return ::core::ptr::null_mut::<lexbor_str_t>();
    }
    if php_zend_type_core::ptr_is_present((*str).data.is_null()) {
        lexbor_str_clean(str);
        (*str).data = lexbor_mraw_free(mraw, (*str).data as *mut ::core::ffi::c_void)
            as *mut lxb_char_t;
    }
    if destroy_obj {
        return lexbor_free(str as *mut ::core::ffi::c_void) as *mut lexbor_str_t;
    }
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_realloc(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut new_size: size_t,
) -> *mut lxb_char_t {
    let mut tmp: *mut lxb_char_t = lexbor_mraw_realloc(
        mraw,
        (*str).data as *mut ::core::ffi::c_void,
        new_size,
    ) as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    (*str).data = tmp;
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_check_size(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut plus_len: size_t,
) -> *mut lxb_char_t {
    let mut tmp: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    if (*str).length > SIZE_MAX.wrapping_sub(plus_len) {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    if (*str).length.wrapping_add(plus_len) <= lexbor_str_size(str) {
        return (*str).data;
    }
    tmp = lexbor_mraw_realloc(
        mraw,
        (*str).data as *mut ::core::ffi::c_void,
        (*str).length.wrapping_add(plus_len),
    ) as *mut lxb_char_t;
    if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    (*str).data = tmp;
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_append(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut buff: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_char_t {
    let mut data_begin: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    if php_zend_type_core::value_is_zero(length) {
        return (*str).data;
    }
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*str).length
        > SIZE_MAX.wrapping_sub(length.wrapping_add(1 as size_t))
    {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    if (*str).length.wrapping_add(length.wrapping_add(1 as size_t))
        > lexbor_str_size(str)
    {
        tmp = lexbor_mraw_realloc(
            mraw,
            (*str).data as *mut ::core::ffi::c_void,
            (*str).length.wrapping_add(length.wrapping_add(1 as size_t)),
        );
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
        (*str).data = tmp as *mut lxb_char_t;
    }
    data_begin = (*str).data.offset((*str).length as isize) as *mut lxb_char_t;
    memcpy(
        data_begin as *mut ::core::ffi::c_void,
        buff as *const ::core::ffi::c_void,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(length),
    );
    (*str).length = (*str).length.wrapping_add(length);
    *(*str).data.offset((*str).length as isize) = '\0' as i32 as lxb_char_t;
    return data_begin;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_append_before(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut buff: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_char_t {
    let mut data_begin: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*str).length
        > SIZE_MAX.wrapping_sub(length.wrapping_add(1 as size_t))
    {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    if (*str).length.wrapping_add(length.wrapping_add(1 as size_t))
        > lexbor_str_size(str)
    {
        tmp = lexbor_mraw_realloc(
            mraw,
            (*str).data as *mut ::core::ffi::c_void,
            (*str).length.wrapping_add(length.wrapping_add(1 as size_t)),
        );
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
        (*str).data = tmp as *mut lxb_char_t;
    }
    data_begin = (*str).data.offset((*str).length as isize) as *mut lxb_char_t;
    memmove(
        (*str).data.offset(length as isize) as *mut lxb_char_t
            as *mut ::core::ffi::c_void,
        (*str).data as *const ::core::ffi::c_void,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul((*str).length),
    );
    memcpy(
        (*str).data as *mut ::core::ffi::c_void,
        buff as *const ::core::ffi::c_void,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(length),
    );
    (*str).length = (*str).length.wrapping_add(length);
    *(*str).data.offset((*str).length as isize) = '\0' as i32 as lxb_char_t;
    return data_begin;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_append_one(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    data: lxb_char_t,
) -> *mut lxb_char_t {
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*str).length > SIZE_MAX.wrapping_sub(2 as size_t) {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    if (*str).length.wrapping_add(2 as size_t) > lexbor_str_size(str) {
        tmp = lexbor_mraw_realloc(
            mraw,
            (*str).data as *mut ::core::ffi::c_void,
            (*str).length.wrapping_add(2 as size_t),
        );
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
        (*str).data = tmp as *mut lxb_char_t;
    }
    *(*str).data.offset((*str).length as isize) = data;
    (*str).length = (*str).length.wrapping_add(1 as size_t);
    *(*str).data.offset((*str).length as isize) = '\0' as i32 as lxb_char_t;
    return (*str).data.offset((*str).length.wrapping_sub(1 as size_t) as isize)
        as *mut lxb_char_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_append_lowercase(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut data: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_char_t {
    let mut i: size_t = 0;
    let mut data_begin: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*str).length
        > SIZE_MAX.wrapping_sub(length.wrapping_add(1 as size_t))
    {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    if (*str).length.wrapping_add(length.wrapping_add(1 as size_t))
        > lexbor_str_size(str)
    {
        tmp = lexbor_mraw_realloc(
            mraw,
            (*str).data as *mut ::core::ffi::c_void,
            (*str).length.wrapping_add(length.wrapping_add(1 as size_t)),
        );
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
        (*str).data = tmp as *mut lxb_char_t;
    }
    data_begin = (*str).data.offset((*str).length as isize) as *mut lxb_char_t;
    i = 0 as size_t;
    while i < length {
        *data_begin.offset(i as isize) = lexbor_str_res_map_lowercase[*data
            .offset(i as isize) as usize];
        i = i.wrapping_add(1);
    }
    *data_begin.offset(i as isize) = '\0' as i32 as lxb_char_t;
    (*str).length = (*str).length.wrapping_add(length);
    return data_begin;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_append_with_rep_null_chars(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut buff: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_char_t {
    let mut pos: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut res: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut current_len: size_t = (*str).length;
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*str).length
        > SIZE_MAX.wrapping_sub(length.wrapping_add(1 as size_t))
    {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    if (*str).length.wrapping_add(length.wrapping_add(1 as size_t))
        > lexbor_str_size(str)
    {
        tmp = lexbor_mraw_realloc(
            mraw,
            (*str).data as *mut ::core::ffi::c_void,
            (*str).length.wrapping_add(length.wrapping_add(1 as size_t)),
        );
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
        (*str).data = tmp as *mut lxb_char_t;
    }
    end = buff.offset(length as isize);
    while buff != end {
        pos = memchr(
            buff as *const ::core::ffi::c_void,
            '\0' as i32,
            (::core::mem::size_of::<lxb_char_t>() as size_t)
                .wrapping_mul(end.offset_from(buff) as ::core::ffi::c_long as size_t),
        ) as *const lxb_char_t;
        if php_zend_type_core::ptr_is_absent(pos.is_null()) {
            break;
        }
        res = lexbor_str_append(
            str,
            mraw,
            buff,
            pos.offset_from(buff) as ::core::ffi::c_long as size_t,
        );
        if php_zend_type_core::ptr_is_absent(res.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
        res = lexbor_str_append(
            str,
            mraw,
            &raw const lexbor_str_res_ansi_replacement_character as *const lxb_char_t,
            (::core::mem::size_of::<[lxb_char_t; 4]>() as size_t)
                .wrapping_sub(1 as size_t),
        );
        if php_zend_type_core::ptr_is_absent(res.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
        buff = pos.offset(1 as ::core::ffi::c_int as isize);
    }
    if buff != end {
        res = lexbor_str_append(
            str,
            mraw,
            buff,
            end.offset_from(buff) as ::core::ffi::c_long as size_t,
        );
        if php_zend_type_core::ptr_is_absent(res.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
    }
    return (*str).data.offset(current_len as isize) as *mut lxb_char_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_copy(
    mut dest: *mut lexbor_str_t,
    mut target: *const lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
) -> *mut lxb_char_t {
    if php_zend_type_core::ptr_is_absent((*target).data.is_null()) {
        return ::core::ptr::null_mut::<lxb_char_t>();
    }
    if php_zend_type_core::ptr_is_absent((*dest).data.is_null()) {
        lexbor_str_init(dest, mraw, (*target).length);
        if php_zend_type_core::ptr_is_absent((*dest).data.is_null()) {
            return ::core::ptr::null_mut::<lxb_char_t>();
        }
    }
    return lexbor_str_append(dest, mraw, (*target).data, (*target).length);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_stay_only_whitespace(mut target: *mut lexbor_str_t) {
    let mut i: size_t = 0;
    let mut pos: size_t = 0 as size_t;
    let mut data: *mut lxb_char_t = (*target).data;
    i = 0 as size_t;
    while i < (*target).length {
        if *data.offset(i as isize) as ::core::ffi::c_int == ' ' as i32
            || *data.offset(i as isize) as ::core::ffi::c_int == '\t' as i32
            || *data.offset(i as isize) as ::core::ffi::c_int == '\n' as i32
            || *data.offset(i as isize) as ::core::ffi::c_int == '\u{c}' as i32
            || *data.offset(i as isize) as ::core::ffi::c_int == '\r' as i32
        {
            *data.offset(pos as isize) = *data.offset(i as isize);
            pos = pos.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    (*target).length = pos;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_strip_collapse_whitespace(
    mut target: *mut lexbor_str_t,
) {
    let mut i: size_t = 0;
    let mut offset: size_t = 0;
    let mut ws_i: size_t = 0;
    let mut data: *mut lxb_char_t = (*target).data;
    if php_zend_type_core::value_is_zero((*target).length) {
        return;
    }
    if *data as ::core::ffi::c_int == ' ' as i32
        || *data as ::core::ffi::c_int == '\t' as i32
        || *data as ::core::ffi::c_int == '\n' as i32
        || *data as ::core::ffi::c_int == '\u{c}' as i32
        || *data as ::core::ffi::c_int == '\r' as i32
    {
        *data = 0x20 as lxb_char_t;
    }
    i = 0 as size_t;
    offset = 0 as size_t;
    ws_i = 0 as size_t;
    while i < (*target).length {
        if *data.offset(i as isize) as ::core::ffi::c_int == ' ' as i32
            || *data.offset(i as isize) as ::core::ffi::c_int == '\t' as i32
            || *data.offset(i as isize) as ::core::ffi::c_int == '\n' as i32
            || *data.offset(i as isize) as ::core::ffi::c_int == '\u{c}' as i32
            || *data.offset(i as isize) as ::core::ffi::c_int == '\r' as i32
        {
            if *data.offset(ws_i as isize) as ::core::ffi::c_int
                != 0x20 as ::core::ffi::c_int
            {
                *data.offset(offset as isize) = 0x20 as lxb_char_t;
                ws_i = offset;
                offset = offset.wrapping_add(1);
            }
        } else {
            if *data.offset(ws_i as isize) as ::core::ffi::c_int
                == 0x20 as ::core::ffi::c_int
            {
                ws_i = offset;
            }
            *data.offset(offset as isize) = *data.offset(i as isize);
            offset = offset.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    if offset != i {
        if php_zend_type_core::value_is_nonzero(offset) {
            if *data.offset(offset.wrapping_sub(1 as size_t) as isize)
                as ::core::ffi::c_int == 0x20 as ::core::ffi::c_int
            {
                offset = offset.wrapping_sub(1);
            }
        }
        *data.offset(offset as isize) = 0 as lxb_char_t;
        (*target).length = offset;
    }
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_crop_whitespace_from_begin(
    mut target: *mut lexbor_str_t,
) -> size_t {
    let mut i: size_t = 0;
    let mut data: *mut lxb_char_t = (*target).data;
    i = 0 as size_t;
    while i < (*target).length {
        if *data.offset(i as isize) as ::core::ffi::c_int != ' ' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\t' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\n' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\u{c}' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\r' as i32
        {
            break;
        }
        i = i.wrapping_add(1);
    }
    if php_zend_type_core::value_is_nonzero(i) && i != (*target).length {
        memmove(
            (*target).data as *mut ::core::ffi::c_void,
            (*target).data.offset(i as isize) as *mut lxb_char_t
                as *const ::core::ffi::c_void,
            (*target).length.wrapping_sub(i),
        );
    }
    (*target).length = (*target).length.wrapping_sub(i);
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_whitespace_from_begin(
    mut target: *mut lexbor_str_t,
) -> size_t {
    let mut i: size_t = 0;
    let mut data: *mut lxb_char_t = (*target).data;
    i = 0 as size_t;
    while i < (*target).length {
        if *data.offset(i as isize) as ::core::ffi::c_int != ' ' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\t' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\n' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\u{c}' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\r' as i32
        {
            break;
        }
        i = i.wrapping_add(1);
    }
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_whitespace_from_end(
    mut target: *mut lexbor_str_t,
) -> size_t {
    let mut i: size_t = (*target).length;
    let mut data: *mut lxb_char_t = (*target).data;
    while php_zend_type_core::value_is_nonzero(i) {
        i = i.wrapping_sub(1);
        if *data.offset(i as isize) as ::core::ffi::c_int != ' ' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\t' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\n' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\u{c}' as i32
            && *data.offset(i as isize) as ::core::ffi::c_int != '\r' as i32
        {
            return (*target).length.wrapping_sub(i.wrapping_add(1 as size_t));
        }
    }
    return 0 as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_copy_to(
    mut str: *mut lexbor_str_t,
    mut buff: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_char_t {
    let mut data_begin: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    data_begin = (*str).data.offset((*str).length as isize) as *mut lxb_char_t;
    memcpy(
        data_begin as *mut ::core::ffi::c_void,
        buff as *const ::core::ffi::c_void,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(length),
    );
    (*str).length = (*str).length.wrapping_add(length);
    return data_begin;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_copy_to_with_null(
    mut str: *mut lexbor_str_t,
    mut buff: *const lxb_char_t,
    mut length: size_t,
) -> *mut lxb_char_t {
    let mut data_begin: *mut lxb_char_t = lexbor_str_copy_to(str, buff, length);
    *(*str).data.offset((*str).length as isize) = '\0' as i32 as lxb_char_t;
    return data_begin;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_ncasecmp_first(
    mut first: *const lxb_char_t,
    mut sec: *const lxb_char_t,
    mut sec_size: size_t,
) -> *const lxb_char_t {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < sec_size {
        if *first.offset(i as isize) as ::core::ffi::c_int == '\0' as i32 {
            return first.offset(i as isize) as *const lxb_char_t;
        }
        if lexbor_str_res_map_lowercase[*first.offset(i as isize) as usize]
            as ::core::ffi::c_int
            != lexbor_str_res_map_lowercase[*sec.offset(i as isize) as usize]
                as ::core::ffi::c_int
        {
            return ::core::ptr::null::<lxb_char_t>();
        }
        i = i.wrapping_add(1);
    }
    return first.offset(i as isize) as *const lxb_char_t;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_ncasecmp_end(
    mut first: *const lxb_char_t,
    mut sec: *const lxb_char_t,
    mut size: size_t,
) -> bool {
    while php_zend_type_core::value_is_nonzero(size) {
        size = size.wrapping_sub(1);
        if lexbor_str_res_map_lowercase[*first.offset(size as isize) as usize]
            as ::core::ffi::c_int
            != lexbor_str_res_map_lowercase[*sec.offset(size as isize) as usize]
                as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_ncasecmp_contain(
    mut where_0: *const lxb_char_t,
    mut where_size: size_t,
    mut what: *const lxb_char_t,
    mut what_size: size_t,
) -> bool {
    let mut i: size_t = 0 as size_t;
    while what_size <= where_size.wrapping_sub(i) {
        if lexbor_str_data_ncasecmp(
            where_0.offset(i as isize) as *const lxb_char_t,
            what,
            what_size,
        ) {
            return true_0 != 0;
        }
        i = i.wrapping_add(1);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_ncasecmp(
    mut first: *const lxb_char_t,
    mut sec: *const lxb_char_t,
    mut size: size_t,
) -> bool {
    let mut i: size_t = 0 as size_t;
    while i < size {
        if lexbor_str_res_map_lowercase[*first.offset(i as isize) as usize]
            as ::core::ffi::c_int
            != lexbor_str_res_map_lowercase[*sec.offset(i as isize) as usize]
                as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
        i = i.wrapping_add(1);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_nlocmp_right(
    mut first: *const lxb_char_t,
    mut sec: *const lxb_char_t,
    mut size: size_t,
) -> bool {
    let mut i: size_t = 0 as size_t;
    while i < size {
        if *first.offset(i as isize) as ::core::ffi::c_int
            != lexbor_str_res_map_lowercase[*sec.offset(i as isize) as usize]
                as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
        i = i.wrapping_add(1);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_nupcmp_right(
    mut first: *const lxb_char_t,
    mut sec: *const lxb_char_t,
    mut size: size_t,
) -> bool {
    let mut i: size_t = 0 as size_t;
    while i < size {
        if *first.offset(i as isize) as ::core::ffi::c_int
            != lexbor_str_res_map_uppercase[*sec.offset(i as isize) as usize]
                as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
        i = i.wrapping_add(1);
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_casecmp(
    mut first: *const lxb_char_t,
    mut sec: *const lxb_char_t,
) -> bool {
    loop {
        if lexbor_str_res_map_lowercase[*first as usize] as ::core::ffi::c_int
            != lexbor_str_res_map_lowercase[*sec as usize] as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
        if *first as ::core::ffi::c_int == '\0' as i32 {
            return true_0 != 0;
        }
        first = first.offset(1);
        sec = sec.offset(1);
    };
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_ncmp_end(
    mut first: *const lxb_char_t,
    mut sec: *const lxb_char_t,
    mut size: size_t,
) -> bool {
    while php_zend_type_core::value_is_nonzero(size) {
        size = size.wrapping_sub(1);
        if *first.offset(size as isize) as ::core::ffi::c_int
            != *sec.offset(size as isize) as ::core::ffi::c_int
        {
            return false_0 != 0;
        }
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_ncmp_contain(
    mut where_0: *const lxb_char_t,
    mut where_size: size_t,
    mut what: *const lxb_char_t,
    mut what_size: size_t,
) -> bool {
    let mut i: size_t = 0 as size_t;
    while what_size <= where_size.wrapping_sub(i) {
        if memcmp(
            where_0.offset(i as isize) as *const lxb_char_t
                as *const ::core::ffi::c_void,
            what as *const ::core::ffi::c_void,
            (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(what_size),
        ) == 0 as ::core::ffi::c_int
        {
            return true_0 != 0;
        }
        i = i.wrapping_add(1);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_ncmp(
    mut first: *const lxb_char_t,
    mut sec: *const lxb_char_t,
    mut size: size_t,
) -> bool {
    return memcmp(
        first as *const ::core::ffi::c_void,
        sec as *const ::core::ffi::c_void,
        (::core::mem::size_of::<lxb_char_t>() as size_t).wrapping_mul(size),
    ) == 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_cmp(
    mut first: *const lxb_char_t,
    mut sec: *const lxb_char_t,
) -> bool {
    loop {
        if *first as ::core::ffi::c_int != *sec as ::core::ffi::c_int {
            return false_0 != 0;
        }
        if *first as ::core::ffi::c_int == '\0' as i32 {
            return true_0 != 0;
        }
        first = first.offset(1);
        sec = sec.offset(1);
    };
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_cmp_ws(
    mut first: *const lxb_char_t,
    mut sec: *const lxb_char_t,
) -> bool {
    loop {
        if *first as ::core::ffi::c_int != *sec as ::core::ffi::c_int {
            return false_0 != 0;
        }
        if *first as ::core::ffi::c_int == ' ' as i32
            || *first as ::core::ffi::c_int == '\t' as i32
            || *first as ::core::ffi::c_int == '\n' as i32
            || *first as ::core::ffi::c_int == '\u{c}' as i32
            || *first as ::core::ffi::c_int == '\r' as i32
            || *first as ::core::ffi::c_int == '\0' as i32
        {
            return true_0 != 0;
        }
        first = first.offset(1);
        sec = sec.offset(1);
    };
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_to_lowercase(
    mut to: *mut lxb_char_t,
    mut from: *const lxb_char_t,
    mut len: size_t,
) {
    while php_zend_type_core::value_is_nonzero(len) {
        len = len.wrapping_sub(1);
        *to.offset(len as isize) = lexbor_str_res_map_lowercase[*from
            .offset(len as isize) as usize];
    }
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_to_uppercase(
    mut to: *mut lxb_char_t,
    mut from: *const lxb_char_t,
    mut len: size_t,
) {
    while php_zend_type_core::value_is_nonzero(len) {
        len = len.wrapping_sub(1);
        *to.offset(len as isize) = lexbor_str_res_map_uppercase[*from
            .offset(len as isize) as usize];
    }
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_find_lowercase(
    mut data: *const lxb_char_t,
    mut len: size_t,
) -> *const lxb_char_t {
    while php_zend_type_core::value_is_nonzero(len) {
        len = len.wrapping_sub(1);
        if *data.offset(len as isize) as ::core::ffi::c_int
            == lexbor_str_res_map_lowercase[*data.offset(len as isize) as usize]
                as ::core::ffi::c_int
        {
            return data.offset(len as isize) as *const lxb_char_t;
        }
    }
    return ::core::ptr::null::<lxb_char_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_find_uppercase(
    mut data: *const lxb_char_t,
    mut len: size_t,
) -> *const lxb_char_t {
    while php_zend_type_core::value_is_nonzero(len) {
        len = len.wrapping_sub(1);
        if *data.offset(len as isize) as ::core::ffi::c_int
            == lexbor_str_res_map_uppercase[*data.offset(len as isize) as usize]
                as ::core::ffi::c_int
        {
            return data.offset(len as isize) as *const lxb_char_t;
        }
    }
    return ::core::ptr::null::<lxb_char_t>();
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_noi(
    mut str: *mut lexbor_str_t,
) -> *mut lxb_char_t {
    return lexbor_str_data(str);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_length_noi(mut str: *mut lexbor_str_t) -> size_t {
    return lexbor_str_length(str);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_size_noi(mut str: *mut lexbor_str_t) -> size_t {
    return lexbor_str_size(str);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_data_set_noi(
    mut str: *mut lexbor_str_t,
    mut data: *mut lxb_char_t,
) {
    lexbor_str_data_set(str, data);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_str_length_set_noi(
    mut str: *mut lexbor_str_t,
    mut mraw: *mut lexbor_mraw_t,
    mut length: size_t,
) -> *mut lxb_char_t {
    return lexbor_str_length_set(str, mraw, length);
}
