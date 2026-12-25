extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut mysqlnd_allocator: st_mysqlnd_allocator_methods;
}
pub type size_t = usize;
pub type zend_uchar = ::core::ffi::c_uchar;
pub type MYSQLND_READ_BUFFER = st_mysqlnd_read_buffer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_read_buffer {
    pub data: *mut zend_uchar,
    pub offset: size_t,
    pub size: size_t,
    pub len: size_t,
    pub is_empty: Option<unsafe extern "C" fn(*const st_mysqlnd_read_buffer) -> bool>,
    pub read:
        Option<unsafe extern "C" fn(*mut st_mysqlnd_read_buffer, size_t, *mut zend_uchar) -> ()>,
    pub bytes_left: Option<unsafe extern "C" fn(*const st_mysqlnd_read_buffer) -> size_t>,
    pub free_buffer: Option<unsafe extern "C" fn(*mut *mut st_mysqlnd_read_buffer) -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct st_mysqlnd_allocator_methods {
    pub m_emalloc: Option<unsafe extern "C" fn(size_t) -> *mut ::core::ffi::c_void>,
    pub m_pemalloc: Option<unsafe extern "C" fn(size_t, bool) -> *mut ::core::ffi::c_void>,
    pub m_ecalloc:
        Option<unsafe extern "C" fn(::core::ffi::c_uint, size_t) -> *mut ::core::ffi::c_void>,
    pub m_pecalloc:
        Option<unsafe extern "C" fn(::core::ffi::c_uint, size_t, bool) -> *mut ::core::ffi::c_void>,
    pub m_erealloc:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> *mut ::core::ffi::c_void>,
    pub m_perealloc: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t, bool) -> *mut ::core::ffi::c_void,
    >,
    pub m_efree: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub m_pefree: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, bool) -> ()>,
    pub m_pememdup: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut ::core::ffi::c_char,
    >,
    pub m_pestrndup: Option<
        unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, bool) -> *mut ::core::ffi::c_char,
    >,
    pub m_pestrdup:
        Option<unsafe extern "C" fn(*const ::core::ffi::c_char, bool) -> *mut ::core::ffi::c_char>,
}
pub const TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn DBG_ENTER(func_name: *const ::core::ffi::c_char) {}
unsafe extern "C" fn mysqlnd_read_buffer_is_empty(buffer: *const MYSQLND_READ_BUFFER) -> bool {
    return if php_zend_type_core::value_is_nonzero((*buffer).len) { FALSE } else { TRUE } != 0;
}
unsafe extern "C" fn mysqlnd_read_buffer_read(
    mut buffer: *mut MYSQLND_READ_BUFFER,
    count: size_t,
    mut dest: *mut zend_uchar,
) {
    if (*buffer).len >= count {
        memcpy(
            dest as *mut ::core::ffi::c_void,
            (*buffer).data.offset((*buffer).offset as isize) as *const ::core::ffi::c_void,
            count,
        );
        (*buffer).offset = (*buffer).offset.wrapping_add(count);
        (*buffer).len = (*buffer).len.wrapping_sub(count);
    }
}
unsafe extern "C" fn mysqlnd_read_buffer_bytes_left(buffer: *const MYSQLND_READ_BUFFER) -> size_t {
    return (*buffer).len;
}
unsafe extern "C" fn mysqlnd_read_buffer_free(mut buffer: *mut *mut MYSQLND_READ_BUFFER) {
    DBG_ENTER(b"mysqlnd_read_buffer_free\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present((*buffer).is_null()) {
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(
            (**buffer).data as *mut ::core::ffi::c_void
        );
        mysqlnd_allocator
            .m_efree
            .expect("non-null function pointer")(*buffer as *mut ::core::ffi::c_void);
        *buffer = ::core::ptr::null_mut::<MYSQLND_READ_BUFFER>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn mysqlnd_create_read_buffer(count: size_t) -> *mut MYSQLND_READ_BUFFER {
    let mut ret: *mut MYSQLND_READ_BUFFER = mysqlnd_allocator
        .m_emalloc
        .expect("non-null function pointer")(
        ::core::mem::size_of::<MYSQLND_READ_BUFFER>() as size_t,
    ) as *mut MYSQLND_READ_BUFFER;
    DBG_ENTER(b"mysqlnd_create_read_buffer\0" as *const u8 as *const ::core::ffi::c_char);
    (*ret).is_empty = Some(
        mysqlnd_read_buffer_is_empty as unsafe extern "C" fn(*const MYSQLND_READ_BUFFER) -> bool,
    ) as Option<unsafe extern "C" fn(*const st_mysqlnd_read_buffer) -> bool>;
    (*ret).read = Some(
        mysqlnd_read_buffer_read
            as unsafe extern "C" fn(*mut MYSQLND_READ_BUFFER, size_t, *mut zend_uchar) -> (),
    )
        as Option<unsafe extern "C" fn(*mut st_mysqlnd_read_buffer, size_t, *mut zend_uchar) -> ()>;
    (*ret).bytes_left = Some(
        mysqlnd_read_buffer_bytes_left
            as unsafe extern "C" fn(*const MYSQLND_READ_BUFFER) -> size_t,
    )
        as Option<unsafe extern "C" fn(*const st_mysqlnd_read_buffer) -> size_t>;
    (*ret).free_buffer =
        Some(mysqlnd_read_buffer_free as unsafe extern "C" fn(*mut *mut MYSQLND_READ_BUFFER) -> ())
            as Option<unsafe extern "C" fn(*mut *mut st_mysqlnd_read_buffer) -> ()>;
    (*ret).data = mysqlnd_allocator
        .m_emalloc
        .expect("non-null function pointer")(count) as *mut zend_uchar;
    (*ret).len = count;
    (*ret).size = (*ret).len;
    (*ret).offset = 0 as size_t;
    return ret;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
