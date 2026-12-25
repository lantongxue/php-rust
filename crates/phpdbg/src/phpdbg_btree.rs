// Round 550: sapi/phpdbg TU translated mechanically with
// c2rust (see NOTES.md); one of 19 modules of crates/phpdbg,
// linked into the phpdbg bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
// Opaque forward declarations (c2rust emitted these as extern types,
// which are unstable on stable Rust; empty repr(C) structs are equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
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
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __zend_malloc(len: size_t) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type uint64_t = __uint64_t;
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
pub type zend_ulong = uint64_t;
pub type C2RustUnnamed = ::core::ffi::c_int;
pub const FAILURE: C2RustUnnamed = -1;
pub const SUCCESS: C2RustUnnamed = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree_result {
    pub idx: zend_ulong,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union _phpdbg_btree_branch {
    pub branches: [*mut phpdbg_btree_branch; 2],
    pub result: phpdbg_btree_result,
}
pub type phpdbg_btree_branch = _phpdbg_btree_branch;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree {
    pub count: zend_ulong,
    pub depth: zend_ulong,
    pub persistent: bool,
    pub branch: *mut phpdbg_btree_branch,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct phpdbg_btree_position {
    pub tree: *mut phpdbg_btree,
    pub cur: zend_ulong,
    pub end: zend_ulong,
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_init(
    mut tree: *mut phpdbg_btree,
    mut depth: zend_ulong,
) {
    (*tree).depth = depth;
    (*tree).branch = ::core::ptr::null_mut::<phpdbg_btree_branch>();
    (*tree).persistent = 0 as ::core::ffi::c_int != 0;
    (*tree).count = 0 as zend_ulong;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_find(
    mut tree: *mut phpdbg_btree,
    mut idx: zend_ulong,
) -> *mut phpdbg_btree_result {
    let mut branch: *mut phpdbg_btree_branch = (*tree).branch;
    let mut i: ::core::ffi::c_int = (*tree).depth.wrapping_sub(1 as zend_ulong)
        as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(branch.is_null()) {
        return ::core::ptr::null_mut::<phpdbg_btree_result>();
    }
    loop {
        if (idx >> i).wrapping_rem(2 as zend_ulong) == 1 as zend_ulong {
            if !(*branch).branches[1 as ::core::ffi::c_int as usize].is_null() {
                branch = (*branch)
                    .branches[(1 as ::core::ffi::c_int != 0) as ::core::ffi::c_int
                    as usize];
            } else {
                return ::core::ptr::null_mut::<phpdbg_btree_result>()
            }
        } else if !(*branch).branches[0 as ::core::ffi::c_int as usize].is_null() {
            branch = (*branch)
                .branches[(0 as ::core::ffi::c_int != 0) as ::core::ffi::c_int as usize];
        } else {
            return ::core::ptr::null_mut::<phpdbg_btree_result>()
        }
        let fresh1 = i;
        i = i - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh1)) {
            break;
        }
    }
    return &raw mut (*branch).result;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_find_closest(
    mut tree: *mut phpdbg_btree,
    mut idx: zend_ulong,
) -> *mut phpdbg_btree_result {
    let mut branch: *mut phpdbg_btree_branch = (*tree).branch;
    let mut i: ::core::ffi::c_int = (*tree).depth.wrapping_sub(1 as zend_ulong)
        as ::core::ffi::c_int;
    let mut last_superior_i: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    if php_zend_type_core::ptr_is_absent(branch.is_null()) {
        return ::core::ptr::null_mut::<phpdbg_btree_result>();
    }
    loop {
        if (idx >> i).wrapping_rem(2 as zend_ulong) == 0 as zend_ulong {
            if !(*branch).branches[0 as ::core::ffi::c_int as usize].is_null() {
                branch = (*branch)
                    .branches[(0 as ::core::ffi::c_int != 0) as ::core::ffi::c_int
                    as usize];
            } else {
                if last_superior_i == -(1 as ::core::ffi::c_int) {
                    return ::core::ptr::null_mut::<phpdbg_btree_result>();
                }
                branch = (*tree).branch;
                i = (*tree).depth.wrapping_sub(1 as zend_ulong) as ::core::ffi::c_int;
                loop {
                    branch = (*branch)
                        .branches[((idx >> i).wrapping_rem(2 as zend_ulong)
                        == 1 as zend_ulong
                        && !(*branch)
                            .branches[1 as ::core::ffi::c_int as usize]
                            .is_null()) as ::core::ffi::c_int as usize];
                    i -= 1;
                    if !(i > last_superior_i) {
                        break;
                    }
                }
                branch = (*branch)
                    .branches[(0 as ::core::ffi::c_int != 0) as ::core::ffi::c_int
                    as usize];
                loop {
                    let fresh2 = i;
                    i = i - 1;
                    if !(php_zend_type_core::value_is_nonzero(fresh2)) {
                        break;
                    }
                    branch = (*branch)
                        .branches[!(*branch)
                        .branches[1 as ::core::ffi::c_int as usize]
                        .is_null() as ::core::ffi::c_int as usize];
                }
                break;
            }
        } else if !(*branch).branches[1 as ::core::ffi::c_int as usize].is_null() {
            if !(*branch).branches[0 as ::core::ffi::c_int as usize].is_null() {
                last_superior_i = i;
            }
            branch = (*branch)
                .branches[(1 as ::core::ffi::c_int != 0) as ::core::ffi::c_int as usize];
        } else {
            branch = (*branch)
                .branches[(0 as ::core::ffi::c_int != 0) as ::core::ffi::c_int as usize];
            loop {
                let fresh3 = i;
                i = i - 1;
                if !(php_zend_type_core::value_is_nonzero(fresh3)) {
                    break;
                }
                branch = (*branch)
                    .branches[!(*branch)
                    .branches[1 as ::core::ffi::c_int as usize]
                    .is_null() as ::core::ffi::c_int as usize];
            }
            break;
        }
        let fresh4 = i;
        i = i - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh4)) {
            break;
        }
    }
    return &raw mut (*branch).result;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_find_between(
    mut tree: *mut phpdbg_btree,
    mut lower_idx: zend_ulong,
    mut higher_idx: zend_ulong,
) -> phpdbg_btree_position {
    let mut pos: phpdbg_btree_position = phpdbg_btree_position {
        tree: ::core::ptr::null_mut::<phpdbg_btree>(),
        cur: 0,
        end: 0,
    };
    pos.tree = tree;
    pos.end = lower_idx;
    pos.cur = higher_idx;
    return pos;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_next(
    mut pos: *mut phpdbg_btree_position,
) -> *mut phpdbg_btree_result {
    let mut result: *mut phpdbg_btree_result = phpdbg_btree_find_closest(
        (*pos).tree,
        (*pos).cur,
    );
    if php_zend_type_core::ptr_is_absent(result.is_null()) || (*result).idx < (*pos).end {
        return ::core::ptr::null_mut::<phpdbg_btree_result>();
    }
    (*pos).cur = (*result).idx.wrapping_sub(1 as zend_ulong);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_insert_or_update(
    mut tree: *mut phpdbg_btree,
    mut idx: zend_ulong,
    mut ptr: *mut ::core::ffi::c_void,
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = (*tree).depth.wrapping_sub(1 as zend_ulong)
        as ::core::ffi::c_int;
    let mut branch: *mut *mut phpdbg_btree_branch = &raw mut (*tree).branch;
    while php_zend_type_core::ptr_is_present((*branch).is_null()) {
        branch = (&raw mut (**branch).branches as *mut *mut phpdbg_btree_branch)
            .offset((idx >> i).wrapping_rem(2 as zend_ulong) as isize)
            as *mut *mut phpdbg_btree_branch;
        let fresh7 = i;
        i = i - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh7)) {
            break;
        }
    }
    if php_zend_type_core::ptr_is_absent((*branch).is_null()) {
        if php_zend_type_core::flags_are_clear(flags, PHPDBG_BTREE_INSERT) {
            return FAILURE as ::core::ffi::c_int;
        }
        let mut memory: *mut phpdbg_btree_branch = (if (*tree).persistent
            as ::core::ffi::c_int != 0
        {
            __zend_malloc(
                ((i + 2 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(
                        ::core::mem::size_of::<phpdbg_btree_branch>() as size_t,
                    ),
            )
        } else if 0 != 0 {
            if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 8 as usize
            {
                _emalloc_8()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 16 as usize
            {
                _emalloc_16()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 24 as usize
            {
                _emalloc_24()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 32 as usize
            {
                _emalloc_32()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 40 as usize
            {
                _emalloc_40()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 48 as usize
            {
                _emalloc_48()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 56 as usize
            {
                _emalloc_56()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 64 as usize
            {
                _emalloc_64()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 80 as usize
            {
                _emalloc_80()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 96 as usize
            {
                _emalloc_96()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 112 as usize
            {
                _emalloc_112()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 128 as usize
            {
                _emalloc_128()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 160 as usize
            {
                _emalloc_160()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 192 as usize
            {
                _emalloc_192()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 224 as usize
            {
                _emalloc_224()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 256 as usize
            {
                _emalloc_256()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 320 as usize
            {
                _emalloc_320()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 384 as usize
            {
                _emalloc_384()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 448 as usize
            {
                _emalloc_448()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 512 as usize
            {
                _emalloc_512()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 640 as usize
            {
                _emalloc_640()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 768 as usize
            {
                _emalloc_768()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 896 as usize
            {
                _emalloc_896()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 1024 as usize
            {
                _emalloc_1024()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 1280 as usize
            {
                _emalloc_1280()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 1536 as usize
            {
                _emalloc_1536()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 1792 as usize
            {
                _emalloc_1792()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 2048 as usize
            {
                _emalloc_2048()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 2560 as usize
            {
                _emalloc_2560()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= 3072 as usize
            {
                _emalloc_3072()
            } else if ((i + 2 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<phpdbg_btree_branch>() as usize)
                <= ZEND_MM_MAX_LARGE_SIZE
            {
                _emalloc_large(
                    ((i + 2 as ::core::ffi::c_int) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<phpdbg_btree_branch>() as size_t,
                        ),
                )
            } else {
                _emalloc_huge(
                    ((i + 2 as ::core::ffi::c_int) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<phpdbg_btree_branch>() as size_t,
                        ),
                )
            }
        } else {
            _emalloc(
                ((i + 2 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(
                        ::core::mem::size_of::<phpdbg_btree_branch>() as size_t,
                    ),
            )
        }) as *mut phpdbg_btree_branch;
        let mut node: *mut phpdbg_btree_branch = memory;
        loop {
            (*node)
                .branches[((idx >> i).wrapping_rem(2 as zend_ulong) == 0)
                as ::core::ffi::c_int as usize] = ::core::ptr::null_mut::<
                phpdbg_btree_branch,
            >();
            (*node).branches[(idx >> i).wrapping_rem(2 as zend_ulong) as usize] = node
                .offset(1 as ::core::ffi::c_int as isize);
            node = node.offset(1);
            let fresh8 = i;
            i = i - 1;
            if !(php_zend_type_core::value_is_nonzero(fresh8)) {
                break;
            }
        }
        (*node).result.idx = idx;
        (*node).result.ptr = ptr;
        *branch = memory;
        (*tree).count = (*tree).count.wrapping_add(1);
        return SUCCESS as ::core::ffi::c_int;
    } else if php_zend_type_core::flags_are_clear(flags, PHPDBG_BTREE_UPDATE) {
        return FAILURE as ::core::ffi::c_int
    }
    (**branch).result.idx = idx;
    (**branch).result.ptr = ptr;
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_delete(
    mut tree: *mut phpdbg_btree,
    mut idx: zend_ulong,
) -> ::core::ffi::c_int {
    // Round 550 hand fix: c2rust mistranslated the C goto
    // do-while (phpdbg_btree.c:185-203), decrementing i before
    // the body. The C code itself starts at i = depth and
    // shifts idx >> depth on the first body, which is UB;
    // compiled with x86-64 shift masking that descent uses
    // bit 0 at the root (bit 63 level) and every later descent
    // is one level off, so delete usually returns FAILURE and
    // leaves stale entries that a later find can hit by
    // allocation-layout luck (observed: watch_004 double
    // remove_watchpoint + segfault). The intended walk, like
    // insert/find, is i = depth - 1 down to 0: one descent
    // per bit level from root to result node, recording
    // i_last_dual_branch = i before descending.
    let mut i: ::core::ffi::c_int = (*tree).depth.wrapping_sub(1) as ::core::ffi::c_int;
    let mut branch: *mut phpdbg_btree_branch = (*tree).branch;
    let mut i_last_dual_branch: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut last_dual_branch_branch: ::core::ffi::c_int = 0;
    let mut last_dual_branch: *mut phpdbg_btree_branch = ::core::ptr::null_mut::<
        phpdbg_btree_branch,
    >();
    loop {
        if php_zend_type_core::ptr_is_absent(branch.is_null()) {
            return FAILURE as ::core::ffi::c_int;
        }
        if !(*branch).branches[0 as ::core::ffi::c_int as usize].is_null()
            && !(*branch).branches[1 as ::core::ffi::c_int as usize].is_null()
        {
            last_dual_branch = branch;
            i_last_dual_branch = i;
            last_dual_branch_branch = (idx >> i).wrapping_rem(2 as zend_ulong)
                as ::core::ffi::c_int;
        }
        branch = (*branch).branches[(idx >> i).wrapping_rem(2 as zend_ulong) as usize];
        if php_zend_type_core::ptr_is_absent(branch.is_null()) {
            return FAILURE as ::core::ffi::c_int;
        }
        let fresh5 = i;
        i = i - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh5)) {
            break;
        }
    }
    (*tree).count = (*tree).count.wrapping_sub(1);
    if i_last_dual_branch == -(1 as ::core::ffi::c_int) {
        if php_zend_type_core::value_is_nonzero((*tree).persistent as ::core::ffi::c_int) {
            free((*tree).branch as *mut ::core::ffi::c_void);
        } else {
            _efree((*tree).branch as *mut ::core::ffi::c_void);
        };
        (*tree).branch = ::core::ptr::null_mut::<phpdbg_btree_branch>();
    } else {
        if (*last_dual_branch).branches[last_dual_branch_branch as usize]
            == last_dual_branch.offset(1 as ::core::ffi::c_int as isize)
        {
            let mut original_branch: *mut phpdbg_btree_branch = (*last_dual_branch)
                .branches[(php_zend_type_core::value_is_zero(last_dual_branch_branch)) as ::core::ffi::c_int as usize];
            memcpy(
                last_dual_branch.offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                (*last_dual_branch)
                    .branches[(php_zend_type_core::value_is_zero(last_dual_branch_branch)) as ::core::ffi::c_int
                    as usize] as *const ::core::ffi::c_void,
                ((i_last_dual_branch + 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(
                        ::core::mem::size_of::<phpdbg_btree_branch>() as size_t,
                    ),
            );
            if php_zend_type_core::value_is_nonzero((*tree).persistent as ::core::ffi::c_int) {
                free(
                    (*last_dual_branch)
                        .branches[(php_zend_type_core::value_is_zero(last_dual_branch_branch)) as ::core::ffi::c_int
                        as usize] as *mut ::core::ffi::c_void,
                );
            } else {
                _efree(
                    (*last_dual_branch)
                        .branches[(php_zend_type_core::value_is_zero(last_dual_branch_branch)) as ::core::ffi::c_int
                        as usize] as *mut ::core::ffi::c_void,
                );
            };
            (*last_dual_branch)
                .branches[(php_zend_type_core::value_is_zero(last_dual_branch_branch)) as ::core::ffi::c_int
                as usize] = last_dual_branch.offset(1 as ::core::ffi::c_int as isize);
            branch = (*last_dual_branch)
                .branches[(php_zend_type_core::value_is_zero(last_dual_branch_branch)) as ::core::ffi::c_int as usize];
            i = i_last_dual_branch;
            loop {
                let fresh6 = i;
                i = i - 1;
                if !(php_zend_type_core::value_is_nonzero(fresh6)) {
                    break;
                }
                // Round 550 hand fix: C computes the branch index
                // once (branch->branches[1] == ++original_branch),
                // assigns through it, and branch takes the assigned
                // value. c2rust recomputed the index after the
                // assignment, when branches[1] may already hold the
                // new pointer, descending into the wrong child.
                original_branch = original_branch.offset(1);
                let branch_idx = ((*branch).branches[1 as ::core::ffi::c_int as usize]
                    == original_branch) as ::core::ffi::c_int as usize;
                let new_branch = last_dual_branch
                    .offset(i_last_dual_branch as isize)
                    .offset(-(i as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                (*branch).branches[branch_idx] = new_branch;
                branch = new_branch;
            }
        } else {
            if php_zend_type_core::value_is_nonzero((*tree).persistent as ::core::ffi::c_int) {
                free(
                    (*last_dual_branch).branches[last_dual_branch_branch as usize]
                        as *mut ::core::ffi::c_void,
                );
            } else {
                _efree(
                    (*last_dual_branch).branches[last_dual_branch_branch as usize]
                        as *mut ::core::ffi::c_void,
                );
            };
        }
        (*last_dual_branch).branches[last_dual_branch_branch as usize] = ::core::ptr::null_mut::<
            phpdbg_btree_branch,
        >();
    }
    return SUCCESS as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_clean_recursive(
    mut branch: *mut phpdbg_btree_branch,
    mut depth: zend_ulong,
    mut persistent: bool,
) {
    let mut start: *mut phpdbg_btree_branch = branch;
    loop {
        let fresh0 = depth;
        depth = depth.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh0)) {
            break;
        }
        let mut use_branch: bool = branch.offset(1 as ::core::ffi::c_int as isize)
            == (*branch).branches[0 as ::core::ffi::c_int as usize];
        if !(*branch).branches[use_branch as usize].is_null() {
            phpdbg_btree_clean_recursive(
                (*branch).branches[use_branch as usize],
                depth,
                persistent,
            );
        }
        branch = branch.offset(1);
    }
    if php_zend_type_core::value_is_nonzero(persistent as ::core::ffi::c_int) {
        free(start as *mut ::core::ffi::c_void);
    } else {
        _efree(start as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_clean(mut tree: *mut phpdbg_btree) {
    if php_zend_type_core::ptr_is_present((*tree).branch.is_null()) {
        phpdbg_btree_clean_recursive((*tree).branch, (*tree).depth, (*tree).persistent);
        (*tree).branch = ::core::ptr::null_mut::<phpdbg_btree_branch>();
        (*tree).count = 0 as zend_ulong;
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_branch_dump(
    mut branch: *mut phpdbg_btree_branch,
    mut depth: zend_ulong,
) {
    if php_zend_type_core::ptr_is_present(branch.is_null()) {
        let fresh9 = depth;
        depth = depth.wrapping_sub(1);
        if php_zend_type_core::value_is_nonzero(fresh9) {
            phpdbg_btree_branch_dump(
                (*branch).branches[0 as ::core::ffi::c_int as usize],
                depth,
            );
            phpdbg_btree_branch_dump(
                (*branch).branches[1 as ::core::ffi::c_int as usize],
                depth,
            );
        } else {
            fprintf(
                stderr,
                b"%p: %p\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*branch).result.idx as *mut ::core::ffi::c_void,
                (*branch).result.ptr,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn phpdbg_btree_dump(mut tree: *mut phpdbg_btree) {
    phpdbg_btree_branch_dump((*tree).branch, (*tree).depth);
}
pub const PHPDBG_BTREE_INSERT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const PHPDBG_BTREE_UPDATE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
