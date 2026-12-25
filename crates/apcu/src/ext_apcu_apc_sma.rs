extern "C" {
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn php_error_docref(
        docref: *const ::core::ffi::c_char,
        type_0: ::core::ffi::c_int,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn apc_mutex_create(lock: *mut apc_mutex_t) -> zend_bool;
    fn apc_mutex_lock(lock: *mut apc_mutex_t) -> zend_bool;
    fn apc_mutex_unlock(lock: *mut apc_mutex_t) -> zend_bool;
    fn apc_mmap(
        file_mask: *mut ::core::ffi::c_char,
        size: size_t,
        hugepage_size: zend_long,
    ) -> *mut ::core::ffi::c_void;
    fn apc_unmap(shmaddr: *mut ::core::ffi::c_void, size: size_t);
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type int64_t = __int64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
pub type __pthread_list_t = __pthread_internal_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __pthread_mutex_s {
    pub __lock: ::core::ffi::c_int,
    pub __count: ::core::ffi::c_uint,
    pub __owner: ::core::ffi::c_int,
    pub __nusers: ::core::ffi::c_uint,
    pub __kind: ::core::ffi::c_int,
    pub __spins: ::core::ffi::c_short,
    pub __elision: ::core::ffi::c_short,
    pub __list: __pthread_list_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_mutex_t {
    pub __data: __pthread_mutex_s,
    pub __size: [::core::ffi::c_char; 40],
    pub __align: ::core::ffi::c_long,
}
pub type uint32_t = __uint32_t;
pub type zend_long = int64_t;
pub type zend_bool = bool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct apc_sma_link_t {
    pub size: zend_long,
    pub offset: zend_long,
    pub next: *mut apc_sma_link_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct apc_sma_info_t {
    pub seg_size: size_t,
    pub list: *mut apc_sma_link_t,
}
pub type apc_sma_expunge_f = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> zend_bool,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _apc_sma_t {
    pub initialized: zend_bool,
    pub expunge: apc_sma_expunge_f,
    pub data: *mut *mut ::core::ffi::c_void,
    pub size: size_t,
    pub max_alloc_size: size_t,
    pub shmaddr: *mut ::core::ffi::c_void,
}
pub type apc_sma_t = _apc_sma_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct block_t {
    pub size: size_t,
    pub prev_size: size_t,
    pub fnext: size_t,
    pub fprev: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sma_header_t {
    pub sma_lock: apc_mutex_t,
    pub min_block_size: size_t,
    pub avail: size_t,
}
pub type apc_mutex_t = pthread_mutex_t;
pub type apc_sma_malloc_init_f = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
pub type apc_sma_move_f = Option<
    unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
        *mut ::core::ffi::c_void,
    ) -> zend_bool,
>;
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
pub const MINBLOCKSIZE: size_t = ((1 as size_t)
    .wrapping_add(ZEND_MM_ALIGNMENT)
    .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK)
    .wrapping_add(
        (::core::mem::size_of::<block_t>() as size_t)
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK,
    );
pub const BEST_FIT_LIMIT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn link_free_block_at_start(
    mut smaheader: *mut sma_header_t,
    mut cur: *mut block_t,
) {
    let mut dst: *mut block_t = (smaheader as *mut ::core::ffi::c_char)
        .offset(
            ((::core::mem::size_of::<sma_header_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize)) as isize,
        ) as *mut block_t;
    (*cur).fnext = (*dst).fnext;
    (*cur).fprev = (dst as *mut ::core::ffi::c_char)
        .offset_from(smaheader as *mut ::core::ffi::c_char) as ::core::ffi::c_long
        as size_t;
    (*dst).fnext = (cur as *mut ::core::ffi::c_char)
        .offset_from(smaheader as *mut ::core::ffi::c_char) as ::core::ffi::c_long
        as size_t;
    (*((smaheader as *mut ::core::ffi::c_char).offset((*cur).fnext as isize)
        as *mut block_t))
        .fprev = (*dst).fnext;
}
#[inline]
unsafe extern "C" fn unlink_free_block(
    mut smaheader: *mut sma_header_t,
    mut cur: *mut block_t,
) {
    (*((smaheader as *mut ::core::ffi::c_char).offset((*cur).fprev as isize)
        as *mut block_t))
        .fnext = (*cur).fnext;
    (*((smaheader as *mut ::core::ffi::c_char).offset((*cur).fnext as isize)
        as *mut block_t))
        .fprev = (*cur).fprev;
}
#[inline]
unsafe extern "C" fn find_block(
    mut smaheader: *mut sma_header_t,
    mut realsize: size_t,
) -> *mut block_t {
    let mut cur: *mut block_t = (smaheader as *mut ::core::ffi::c_char)
        .offset(
            ((::core::mem::size_of::<sma_header_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize)) as isize,
        ) as *mut block_t;
    let mut found: *mut block_t = ::core::ptr::null_mut::<block_t>();
    let mut i: uint32_t = 0;
    if (*smaheader).avail < realsize {
        return ::core::ptr::null_mut::<block_t>();
    }
    while php_zend_type_core::value_is_nonzero((*cur).fnext) {
        cur = (smaheader as *mut ::core::ffi::c_char).offset((*cur).fnext as isize)
            as *mut block_t;
        if !((*cur).size >= realsize) {
            continue;
        }
        found = cur;
        break;
    }
    if php_zend_type_core::ptr_is_present(found.is_null()) {
        i = 0 as uint32_t;
        while i < BEST_FIT_LIMIT as uint32_t && php_zend_type_core::value_is_nonzero((*cur).fnext) {
            cur = (smaheader as *mut ::core::ffi::c_char).offset((*cur).fnext as isize)
                as *mut block_t;
            if (*cur).size >= realsize && (*cur).size < (*found).size {
                found = cur;
            }
            i = i.wrapping_add(1);
        }
    }
    return found;
}
unsafe extern "C" fn sma_allocate(
    mut smaheader: *mut sma_header_t,
    mut size: size_t,
) -> size_t {
    let mut cur: *mut block_t = ::core::ptr::null_mut::<block_t>();
    let mut realsize: size_t = 0;
    realsize = size
        .wrapping_add(
            (::core::mem::size_of::<block_t>() as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK;
    cur = find_block(smaheader, realsize);
    if php_zend_type_core::ptr_is_absent(cur.is_null()) {
        return SIZE_MAX as size_t;
    }
    unlink_free_block(smaheader, cur);
    if (*cur).size >= realsize
        && (*cur).size < realsize.wrapping_add((*smaheader).min_block_size)
    {
        (*((cur as *mut ::core::ffi::c_char).offset((*cur).size as isize)
            as *mut block_t))
            .prev_size = 0 as size_t;
    } else {
        let mut nxt: *mut block_t = ::core::ptr::null_mut::<block_t>();
        let mut oldsize: size_t = 0;
        oldsize = (*cur).size;
        (*cur).size = realsize;
        nxt = (cur as *mut ::core::ffi::c_char).offset((*cur).size as isize)
            as *mut block_t;
        (*nxt).prev_size = 0 as size_t;
        (*nxt).size = oldsize.wrapping_sub(realsize);
        (*((nxt as *mut ::core::ffi::c_char).offset((*nxt).size as isize)
            as *mut block_t))
            .prev_size = (*nxt).size;
        link_free_block_at_start(smaheader, nxt);
    }
    (*cur).fnext = 0 as size_t;
    (*cur).fprev = realsize;
    (*smaheader).avail = (*smaheader).avail.wrapping_sub((*cur).size);
    return ((cur as *mut ::core::ffi::c_char)
        .offset_from(smaheader as *mut ::core::ffi::c_char) as ::core::ffi::c_long
        as size_t)
        .wrapping_add(
            (::core::mem::size_of::<block_t>() as size_t)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK,
        );
}
unsafe extern "C" fn sma_deallocate(
    mut smaheader: *mut sma_header_t,
    mut offset: size_t,
) -> size_t {
    let mut cur: *mut block_t = ::core::ptr::null_mut::<block_t>();
    let mut prv: *mut block_t = ::core::ptr::null_mut::<block_t>();
    let mut nxt: *mut block_t = ::core::ptr::null_mut::<block_t>();
    let mut size: size_t = 0;
    '_c2rust_label: {
        if offset
            >= (::core::mem::size_of::<block_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize)
        {} else {
            __assert_fail(
                b"offset >= ALIGNWORD(sizeof(block_t))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_sma.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                212 as ::core::ffi::c_uint,
                b"size_t sma_deallocate(sma_header_t *, size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    offset = (offset as ::core::ffi::c_ulong)
        .wrapping_sub(
            ((::core::mem::size_of::<block_t>() as usize)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as usize) & ZEND_MM_ALIGNMENT_MASK)
                as ::core::ffi::c_ulong,
        ) as size_t as size_t;
    cur = (smaheader as *mut ::core::ffi::c_char).offset(offset as isize)
        as *mut block_t;
    (*smaheader).avail = (*smaheader).avail.wrapping_add((*cur).size);
    size = (*cur).size;
    if php_zend_type_core::value_is_nonzero((*cur).prev_size) {
        prv = (cur as *mut ::core::ffi::c_char).offset(-((*cur).prev_size as isize))
            as *mut block_t;
        unlink_free_block(smaheader, prv);
        (*prv).size = (*prv).size.wrapping_add((*cur).size);
        cur = prv;
    }
    nxt = (cur as *mut ::core::ffi::c_char).offset((*cur).size as isize) as *mut block_t;
    if php_zend_type_core::value_is_nonzero((*nxt).fnext) {
        '_c2rust_label_0: {
            if (*(((cur as *mut ::core::ffi::c_char).offset((*cur).size as isize)
                as *mut block_t as *mut ::core::ffi::c_char)
                .offset(
                    (*((cur as *mut ::core::ffi::c_char).offset((*cur).size as isize)
                        as *mut block_t))
                        .size as isize,
                ) as *mut block_t))
                .prev_size == (*nxt).size
            {} else {
                __assert_fail(
                    b"NEXT_SBLOCK(NEXT_SBLOCK(cur))->prev_size == nxt->size\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_sma.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    236 as ::core::ffi::c_uint,
                    b"size_t sma_deallocate(sma_header_t *, size_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        unlink_free_block(smaheader, nxt);
        (*cur).size = (*cur).size.wrapping_add((*nxt).size);
    }
    (*((cur as *mut ::core::ffi::c_char).offset((*cur).size as isize) as *mut block_t))
        .prev_size = (*cur).size;
    link_free_block_at_start(smaheader, cur);
    return size;
}
#[no_mangle]
pub unsafe extern "C" fn apc_sma_init(
    mut sma: *mut apc_sma_t,
    mut data: *mut *mut ::core::ffi::c_void,
    mut expunge: apc_sma_expunge_f,
    mut size: size_t,
    mut min_alloc_size: size_t,
    mut mask: *mut ::core::ffi::c_char,
    mut hugepage_size: zend_long,
) {
    if (*sma).initialized {
        return;
    }
    (*sma).initialized = 1 as ::core::ffi::c_int != 0;
    (*sma).expunge = expunge;
    (*sma).data = data;
    (*sma).size = (if php_zend_type_core::value_is_positive(size) {
        size
    } else {
        (30 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t
    })
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK;
    (*sma).shmaddr = apc_mmap(mask, (*sma).size, hugepage_size);
    let mut smaheader: *mut sma_header_t = (*sma).shmaddr as *mut sma_header_t;
    apc_mutex_create(&raw mut (*smaheader).sma_lock);
    (*smaheader).min_block_size = if php_zend_type_core::value_is_positive(min_alloc_size) {
        min_alloc_size
            .wrapping_add(
                (::core::mem::size_of::<block_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK
    } else {
        MINBLOCKSIZE
    };
    (*smaheader).avail = (*sma)
        .size
        .wrapping_sub(
            (::core::mem::size_of::<sma_header_t>() as size_t)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK,
        )
        .wrapping_sub(
            (::core::mem::size_of::<block_t>() as size_t)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK,
        )
        .wrapping_sub(
            (::core::mem::size_of::<block_t>() as size_t)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK,
        );
    (*sma).max_alloc_size = (*smaheader)
        .avail
        .wrapping_sub(
            (::core::mem::size_of::<block_t>() as size_t)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK,
        );
    let mut first: *mut block_t = (smaheader as *mut ::core::ffi::c_char)
        .offset(
            ((::core::mem::size_of::<sma_header_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize)) as isize,
        ) as *mut block_t;
    (*first).size = 0 as size_t;
    (*first).fnext = ((::core::mem::size_of::<sma_header_t>() as usize)
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as usize) & ZEND_MM_ALIGNMENT_MASK)
        .wrapping_add(
            (::core::mem::size_of::<block_t>() as usize)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as usize) & ZEND_MM_ALIGNMENT_MASK,
        ) as size_t;
    (*first).fprev = 0 as size_t;
    (*first).prev_size = 0 as size_t;
    let mut empty: *mut block_t = (smaheader as *mut ::core::ffi::c_char)
        .offset((*first).fnext as isize) as *mut block_t;
    (*empty).size = (*smaheader).avail;
    (*empty).fnext = ((empty as *mut ::core::ffi::c_char)
        .offset_from(smaheader as *mut ::core::ffi::c_char) as ::core::ffi::c_long
        as size_t)
        .wrapping_add((*empty).size);
    (*empty).fprev = ((::core::mem::size_of::<sma_header_t>() as usize)
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as usize) & ZEND_MM_ALIGNMENT_MASK) as size_t;
    (*empty).prev_size = 0 as size_t;
    let mut last: *mut block_t = (smaheader as *mut ::core::ffi::c_char)
        .offset((*empty).fnext as isize) as *mut block_t;
    (*last).size = 0 as size_t;
    (*last).fnext = 0 as size_t;
    (*last).fprev = (empty as *mut ::core::ffi::c_char)
        .offset_from(smaheader as *mut ::core::ffi::c_char) as ::core::ffi::c_long
        as size_t;
    (*last).prev_size = (*empty).size;
}
#[no_mangle]
pub unsafe extern "C" fn apc_sma_detach(mut sma: *mut apc_sma_t) {
    '_c2rust_label: {
        if (*sma).initialized {} else {
            __assert_fail(
                b"sma->initialized\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_sma.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                305 as ::core::ffi::c_uint,
                b"void apc_sma_detach(apc_sma_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*sma).initialized = 0 as ::core::ffi::c_int != 0;
    apc_unmap((*sma).shmaddr, (*sma).size);
}
#[no_mangle]
pub unsafe extern "C" fn apc_sma_malloc(
    mut sma: *mut apc_sma_t,
    mut n: size_t,
    mut init_callback: apc_sma_malloc_init_f,
) -> *mut ::core::ffi::c_void {
    let mut off: size_t = 0;
    let mut nuked: zend_bool = 0 as ::core::ffi::c_int != 0;
    loop {
        '_c2rust_label: {
            if (*sma).initialized {} else {
                __assert_fail(
                    b"sma->initialized\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_sma.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    320 as ::core::ffi::c_uint,
                    b"void *apc_sma_malloc(apc_sma_t *, size_t, apc_sma_malloc_init_f)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if n > (*sma).max_alloc_size {
            return NULL;
        }
        if !apc_mutex_lock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock) {
            return NULL;
        }
        off = sma_allocate((*sma).shmaddr as *mut sma_header_t, n);
        if off != SIZE_MAX as size_t {
            let mut p: *mut ::core::ffi::c_void = ((*sma).shmaddr
                as *mut ::core::ffi::c_char)
                .offset(off as isize) as *mut ::core::ffi::c_void;
            if init_callback.is_some() {
                init_callback.expect("non-null function pointer")(p);
            }
            apc_mutex_unlock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock);
            return p;
        }
        apc_mutex_unlock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock);
        if nuked {
            break;
        }
        nuked = (*sma).expunge.expect("non-null function pointer")(*(*sma).data, n);
    }
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn apc_sma_free(
    mut sma: *mut apc_sma_t,
    mut p: *mut ::core::ffi::c_void,
) {
    let mut offset: size_t = 0;
    if php_zend_type_core::ptr_is_absent(p.is_null()) {
        return;
    }
    '_c2rust_label: {
        if (*sma).initialized {} else {
            __assert_fail(
                b"sma->initialized\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/hatch/workspace/php-rust/tmp/r553/apcu-build/apc_sma.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                367 as ::core::ffi::c_uint,
                b"void apc_sma_free(apc_sma_t *, void *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    offset = (p as *mut ::core::ffi::c_char)
        .offset_from((*sma).shmaddr as *mut ::core::ffi::c_char) as ::core::ffi::c_long
        as size_t;
    if p < (*sma).shmaddr as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void
        || offset >= (*sma).size
    {
        php_error_docref(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_ERROR,
            b"apc_sma_free: could not locate address %p\0" as *const u8
                as *const ::core::ffi::c_char,
            p,
        );
        return;
    }
    if !apc_mutex_lock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock) {
        return;
    }
    sma_deallocate((*sma).shmaddr as *mut sma_header_t, offset);
    apc_mutex_unlock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock);
}
#[no_mangle]
pub unsafe extern "C" fn apc_sma_info(
    mut sma: *mut apc_sma_t,
    mut limited: zend_bool,
) -> *mut apc_sma_info_t {
    if !(*sma).initialized {
        return ::core::ptr::null_mut::<apc_sma_info_t>();
    }
    let mut info: *mut apc_sma_info_t = (if 0 != 0 {
        if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 8 as usize {
            _emalloc_8()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 16 as usize {
            _emalloc_16()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 24 as usize {
            _emalloc_24()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 32 as usize {
            _emalloc_32()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 40 as usize {
            _emalloc_40()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 48 as usize {
            _emalloc_48()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 56 as usize {
            _emalloc_56()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 64 as usize {
            _emalloc_64()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 80 as usize {
            _emalloc_80()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 96 as usize {
            _emalloc_96()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 112 as usize {
            _emalloc_112()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 128 as usize {
            _emalloc_128()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 160 as usize {
            _emalloc_160()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 192 as usize {
            _emalloc_192()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 224 as usize {
            _emalloc_224()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 256 as usize {
            _emalloc_256()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 320 as usize {
            _emalloc_320()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 384 as usize {
            _emalloc_384()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 448 as usize {
            _emalloc_448()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 512 as usize {
            _emalloc_512()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 640 as usize {
            _emalloc_640()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 768 as usize {
            _emalloc_768()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 896 as usize {
            _emalloc_896()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 1024 as usize {
            _emalloc_1024()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 1280 as usize {
            _emalloc_1280()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 1536 as usize {
            _emalloc_1536()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 1792 as usize {
            _emalloc_1792()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 2048 as usize {
            _emalloc_2048()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 2560 as usize {
            _emalloc_2560()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize <= 3072 as usize {
            _emalloc_3072()
        } else if ::core::mem::size_of::<apc_sma_info_t>() as usize
            <= ZEND_MM_MAX_LARGE_SIZE
        {
            _emalloc_large(::core::mem::size_of::<apc_sma_info_t>() as size_t)
        } else {
            _emalloc_huge(::core::mem::size_of::<apc_sma_info_t>() as size_t)
        }
    } else {
        _emalloc(::core::mem::size_of::<apc_sma_info_t>() as size_t)
    }) as *mut apc_sma_info_t;
    (*info).seg_size = (*sma)
        .size
        .wrapping_sub(
            ((::core::mem::size_of::<sma_header_t>() as size_t)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK)
                .wrapping_add(
                    (::core::mem::size_of::<block_t>() as size_t)
                        .wrapping_add(ZEND_MM_ALIGNMENT)
                        .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK,
                )
                .wrapping_add(
                    (::core::mem::size_of::<block_t>() as size_t)
                        .wrapping_add(ZEND_MM_ALIGNMENT)
                        .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK,
                ),
        );
    (*info).list = ::core::ptr::null_mut::<apc_sma_link_t>();
    if limited {
        return info;
    }
    if !apc_mutex_lock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock) {
        _efree(info as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<apc_sma_info_t>();
    }
    let mut smaheader: *mut sma_header_t = (*sma).shmaddr as *mut sma_header_t;
    let mut cur: *mut block_t = (smaheader as *mut ::core::ffi::c_char)
        .offset(
            ((::core::mem::size_of::<sma_header_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize)) as isize,
        ) as *mut block_t;
    let mut link: *mut *mut apc_sma_link_t = &raw mut (*info).list;
    cur = (smaheader as *mut ::core::ffi::c_char).offset((*cur).fnext as isize)
        as *mut block_t;
    while php_zend_type_core::value_is_nonzero((*cur).fnext) {
        *link = (if 0 != 0 {
            if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 8 as usize {
                _emalloc_8()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 16 as usize {
                _emalloc_16()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 24 as usize {
                _emalloc_24()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 32 as usize {
                _emalloc_32()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 40 as usize {
                _emalloc_40()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 48 as usize {
                _emalloc_48()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 56 as usize {
                _emalloc_56()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 64 as usize {
                _emalloc_64()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 80 as usize {
                _emalloc_80()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 96 as usize {
                _emalloc_96()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 112 as usize {
                _emalloc_112()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 128 as usize {
                _emalloc_128()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 160 as usize {
                _emalloc_160()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 192 as usize {
                _emalloc_192()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 224 as usize {
                _emalloc_224()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 256 as usize {
                _emalloc_256()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 320 as usize {
                _emalloc_320()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 384 as usize {
                _emalloc_384()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 448 as usize {
                _emalloc_448()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 512 as usize {
                _emalloc_512()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 640 as usize {
                _emalloc_640()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 768 as usize {
                _emalloc_768()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 896 as usize {
                _emalloc_896()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 1024 as usize
            {
                _emalloc_1024()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 1280 as usize
            {
                _emalloc_1280()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 1536 as usize
            {
                _emalloc_1536()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 1792 as usize
            {
                _emalloc_1792()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 2048 as usize
            {
                _emalloc_2048()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 2560 as usize
            {
                _emalloc_2560()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize <= 3072 as usize
            {
                _emalloc_3072()
            } else if ::core::mem::size_of::<apc_sma_link_t>() as usize
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(::core::mem::size_of::<apc_sma_link_t>() as size_t)
            } else {
                _emalloc_huge(::core::mem::size_of::<apc_sma_link_t>() as size_t)
            }
        } else {
            _emalloc(::core::mem::size_of::<apc_sma_link_t>() as size_t)
        }) as *mut apc_sma_link_t;
        (**link).size = (*cur).size as zend_long;
        (**link).offset = (cur as *mut ::core::ffi::c_char)
            .offset_from(smaheader as *mut ::core::ffi::c_char) as ::core::ffi::c_long
            as size_t as zend_long;
        (**link).next = ::core::ptr::null_mut::<apc_sma_link_t>();
        link = &raw mut (**link).next;
        cur = (smaheader as *mut ::core::ffi::c_char).offset((*cur).fnext as isize)
            as *mut block_t;
    }
    apc_mutex_unlock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock);
    return info;
}
#[no_mangle]
pub unsafe extern "C" fn apc_sma_free_info(
    mut sma: *mut apc_sma_t,
    mut info: *mut apc_sma_info_t,
) {
    let mut p: *mut apc_sma_link_t = (*info).list;
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        let mut q: *mut apc_sma_link_t = p;
        p = (*p).next;
        _efree(q as *mut ::core::ffi::c_void);
    }
    _efree(info as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn apc_sma_get_avail_mem(mut sma: *mut apc_sma_t) -> size_t {
    return (*((*sma).shmaddr as *mut sma_header_t)).avail;
}
#[no_mangle]
pub unsafe extern "C" fn apc_sma_check_avail(
    mut sma: *mut apc_sma_t,
    mut size: size_t,
) -> zend_bool {
    return (*((*sma).shmaddr as *mut sma_header_t)).avail
        >= size
            .wrapping_add(
                (::core::mem::size_of::<block_t>() as size_t)
                    .wrapping_add(8 as ::core::ffi::c_int as size_t)
                    .wrapping_sub(1 as size_t)
                    & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
            )
            .wrapping_add(ZEND_MM_ALIGNMENT)
            .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK;
}
#[no_mangle]
pub unsafe extern "C" fn apc_sma_check_avail_contiguous(
    mut sma: *mut apc_sma_t,
    mut size: size_t,
) -> zend_bool {
    let mut realsize: size_t = size
        .wrapping_add(
            (::core::mem::size_of::<block_t>() as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t),
        )
        .wrapping_add(ZEND_MM_ALIGNMENT)
        .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK;
    let mut smaheader: *mut sma_header_t = (*sma).shmaddr as *mut sma_header_t;
    if (*smaheader).avail < realsize {
        return 0 as ::core::ffi::c_int != 0;
    }
    if !apc_mutex_lock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock) {
        return 0 as ::core::ffi::c_int != 0;
    }
    let mut cur: *mut block_t = (smaheader as *mut ::core::ffi::c_char)
        .offset(
            ((::core::mem::size_of::<sma_header_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize)) as isize,
        ) as *mut block_t;
    while php_zend_type_core::value_is_nonzero((*cur).fnext) {
        cur = (smaheader as *mut ::core::ffi::c_char).offset((*cur).fnext as isize)
            as *mut block_t;
        if (*cur).size >= realsize {
            apc_mutex_unlock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock);
            return 1 as ::core::ffi::c_int != 0;
        }
    }
    apc_mutex_unlock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock);
    return 0 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn apc_sma_defrag(
    mut sma: *mut apc_sma_t,
    mut data: *mut ::core::ffi::c_void,
    mut move_0: apc_sma_move_f,
) {
    let mut smaheader: *mut sma_header_t = (*sma).shmaddr as *mut sma_header_t;
    let mut cur: *mut block_t = (smaheader as *mut ::core::ffi::c_char)
        .offset(
            ((::core::mem::size_of::<sma_header_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize)) as isize,
        )
        .offset(
            ((::core::mem::size_of::<block_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize)) as isize,
        ) as *mut block_t;
    let mut first: *mut block_t = (smaheader as *mut ::core::ffi::c_char)
        .offset(
            ((::core::mem::size_of::<sma_header_t>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize)) as isize,
        ) as *mut block_t;
    let mut reclaimed_size: size_t = 0 as size_t;
    if !apc_mutex_lock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock) {
        return;
    }
    (*first).fnext = (*sma)
        .size
        .wrapping_sub(
            (::core::mem::size_of::<block_t>() as size_t)
                .wrapping_add(ZEND_MM_ALIGNMENT)
                .wrapping_sub(1 as size_t) & ZEND_MM_ALIGNMENT_MASK,
        );
    (*((smaheader as *mut ::core::ffi::c_char).offset((*first).fnext as isize)
        as *mut block_t))
        .fprev = (first as *mut ::core::ffi::c_char)
        .offset_from(smaheader as *mut ::core::ffi::c_char) as ::core::ffi::c_long
        as size_t;
    while php_zend_type_core::value_is_nonzero((*cur).size) {
        if php_zend_type_core::value_is_zero((*cur).fnext) {
            cur = (cur as *mut ::core::ffi::c_char).offset((*cur).size as isize)
                as *mut block_t;
        } else {
            let mut nxt: *mut block_t = (cur as *mut ::core::ffi::c_char)
                .offset((*cur).size as isize) as *mut block_t;
            if php_zend_type_core::value_is_zero((*nxt).size)
                || !move_0
                    .expect(
                        "non-null function pointer",
                    )(
                    data,
                    (nxt as *mut ::core::ffi::c_char)
                        .offset(
                            ((::core::mem::size_of::<block_t>() as usize)
                                .wrapping_add(ZEND_MM_ALIGNMENT)
                                .wrapping_sub(1 as usize) & ZEND_MM_ALIGNMENT_MASK) as isize,
                        ) as *mut ::core::ffi::c_void,
                    (cur as *mut ::core::ffi::c_char)
                        .offset(
                            ((::core::mem::size_of::<block_t>() as usize)
                                .wrapping_add(ZEND_MM_ALIGNMENT)
                                .wrapping_sub(1 as usize) & ZEND_MM_ALIGNMENT_MASK) as isize,
                        ) as *mut ::core::ffi::c_void,
                )
            {
                link_free_block_at_start(smaheader, cur);
                (*cur).prev_size = 0 as size_t;
                (*nxt).prev_size = (*cur).size;
                cur = (nxt as *mut ::core::ffi::c_char).offset((*nxt).size as isize)
                    as *mut block_t;
            } else {
                let mut free_size: size_t = (*nxt).size.wrapping_sub((*nxt).fprev);
                reclaimed_size = reclaimed_size.wrapping_add(free_size);
                (*nxt).size = (*nxt).size.wrapping_sub(free_size);
                free_size = free_size.wrapping_add((*cur).size);
                memmove(
                    cur as *mut ::core::ffi::c_void,
                    nxt as *const ::core::ffi::c_void,
                    (*nxt).size,
                );
                (*cur).prev_size = 0 as size_t;
                cur = (cur as *mut ::core::ffi::c_char).offset((*cur).size as isize)
                    as *mut block_t;
                (*cur).size = free_size;
                (*cur).fnext = 1 as size_t;
                nxt = (cur as *mut ::core::ffi::c_char).offset((*cur).size as isize)
                    as *mut block_t;
                if php_zend_type_core::value_is_nonzero((*nxt).fnext) {
                    (*cur).size = (*cur).size.wrapping_add((*nxt).size);
                }
            }
        }
    }
    (*smaheader).avail = (*smaheader).avail.wrapping_add(reclaimed_size);
    apc_mutex_unlock(&raw mut (*((*sma).shmaddr as *mut sma_header_t)).sma_lock);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const E_ERROR: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 0 as ::core::ffi::c_long;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
