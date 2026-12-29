//! Round 558 (JIT stage 1): faithful hand translation of
//! `ext/opcache/jit/ir/ir_strtab.c` (236 lines), the first
//! translation unit of the IR library that the OPcache JIT is
//! built on, plus the `ir_strtab` / `ir_ref` types from
//! `jit/ir/ir.h:427,525-548`.
//!
//! Why hand-written: the JIT TUs were assessed in round 22 as
//! having no c2rust path as a whole (DynASM Lua DSL in
//! `ir/ir_x86.dasc` generating `ir_emit_x86.h`, fixed-register
//! VM-helper ABI). The staged plan recorded in NOTES therefore
//! translates the IR library TU by TU, starting with this
//! self-contained string table (its only dependencies are the
//! `ir_mem_*` allocator macros, which `jit/ir/ir_php.h` maps
//! to emalloc/erealloc/efree under IR_PHP).
//!
//! This module is compile-wired (`pub mod` in lib.rs, symbols
//! exported with their C names) but not yet called: the JIT
//! stays degraded-disabled exactly as before
//! (`zend_jit_check_support` reports FAILURE, so
//! `opcache.jit=tracing|function` parses and is reported in
//! `opcache_get_status()['jit']` kind/opt_level/opt_flags
//! with enabled/on false and buffer 0/0). Nothing here
//! enables JIT compilation; `zend_jit_op_array` /
//! `zend_jit_script` / `zend_jit_blacklist_function` remain
//! gen-shim abort stubs so a leaked JIT_G(on) stays loud.
//! Later stages translate ir.c and the remaining ir/*.c TUs,
//! then zend_jit.c (which #includes zend_jit_helpers.c,
//! zend_jit_ir.c and zend_jit_trace.c), the DynASM-generated
//! emitter, and zend_jit_vm_helpers.c, before check_support
//! may return SUCCESS.

use ::core::ffi::{c_char, c_void};

/// `typedef int32_t ir_ref;` (ir.h:427).
pub type ir_ref = i32;

/// `typedef struct _ir_strtab` (ir.h:526-535).
#[repr(C)]
pub struct ir_strtab {
    pub data: *mut c_void,
    pub mask: u32,
    pub size: u32,
    pub count: u32,
    pub pos: u32,
    pub buf: *mut c_char,
    pub buf_size: u32,
    pub buf_top: u32,
}

/// `typedef void (*ir_strtab_apply_t)(const char *str,
/// uint32_t len, ir_ref val);` (ir.h:539).
pub type ir_strtab_apply_t =
    unsafe extern "C" fn(str_: *const c_char, len: u32, val: ir_ref);

/// `typedef struct _ir_strtab_bucket` (ir_strtab.c:13-19).
#[repr(C)]
struct ir_strtab_bucket {
    h: u32,
    len: u32,
    str_: *const c_char,
    next: u32,
    val: ir_ref,
}

// IR_INVALID_IDX (ir_private.h:846).
const IR_INVALID_IDX: u32 = 0xffffffff;

// ir_mem_malloc / ir_mem_realloc / ir_mem_free under IR_PHP
// (ir_php.h:27-30): emalloc / erealloc / efree.
unsafe fn ir_mem_malloc(size: usize) -> *mut c_void {
    crate::zend_alloc::_emalloc(size)
}
unsafe fn ir_mem_realloc(ptr: *mut c_void, size: usize) -> *mut c_void {
    crate::zend_alloc::_erealloc(ptr, size)
}
unsafe fn ir_mem_free(ptr: *mut c_void) {
    crate::zend_alloc::_efree(ptr)
}

/// Hash-table slot access exactly as C writes it:
/// `((uint32_t*)data)[(int32_t)(h | strtab->mask)]`, where
/// mask is the negated hash size, so the index is negative
/// and addresses the table stored before `data`.
fn slot(data: &mut c_char, h: u32, mask: u32) -> *mut u32 {
    ((data as *mut c_char) as *mut u32).wrapping_offset((h | mask) as i32 as isize)
}

unsafe fn ir_str_hash(mut str_: *const c_char, len: usize) -> u32 {
    let mut h: u32 = 5381;
    let mut i: usize = 0;
    while i < len {
        // h = ((h << 5) + h) + *str; (*str is a signed char)
        h = h
            .wrapping_shl(5)
            .wrapping_add(h)
            .wrapping_add(*str_ as i32 as u32);
        str_ = str_.wrapping_add(1);
        i += 1;
    }
    h | 0x10000000
}

fn ir_strtab_hash_size(mut size: u32) -> u32 {
    // Use big enough power of 2.
    size -= 1;
    size |= size >> 1;
    size |= size >> 2;
    size |= size >> 4;
    size |= size >> 8;
    size |= size >> 16;
    size + 1
}

unsafe fn ir_strtab_resize(strtab: *mut ir_strtab) {
    let old_hash_size = (-((*strtab).mask as i32)) as u32;
    let old_data = (*strtab).data as *mut c_char;
    let size = (*strtab).size * 2;
    let hash_size = ir_strtab_hash_size(size);
    let data = ir_mem_malloc(
        hash_size as usize * ::core::mem::size_of::<u32>()
            + size as usize * ::core::mem::size_of::<ir_strtab_bucket>(),
    ) as *mut c_char;
    let mut p: *mut ir_strtab_bucket;
    let mut pos: u32;
    let mut i: u32;

    libc::memset(
        data as *mut c_void,
        IR_INVALID_IDX as i32,
        hash_size as usize * ::core::mem::size_of::<u32>(),
    );
    (*strtab).data =
        data.add(hash_size as usize * ::core::mem::size_of::<u32>()) as *mut c_void;
    (*strtab).mask = (-(hash_size as i32)) as u32;
    (*strtab).size = size;

    libc::memcpy(
        (*strtab).data,
        old_data as *const c_void,
        (*strtab).count as usize * ::core::mem::size_of::<ir_strtab_bucket>(),
    );
    ir_mem_free(
        old_data.sub(old_hash_size as usize * ::core::mem::size_of::<u32>())
            as *mut c_void,
    );

    i = (*strtab).count;
    pos = 0;
    p = (*strtab).data as *mut ir_strtab_bucket;
    loop {
        let h = (*p).h | (*strtab).mask;
        (*p).next = *slot(&mut *((*strtab).data as *mut c_char), h, 0);
        *slot(&mut *((*strtab).data as *mut c_char), h, 0) = pos;
        pos += ::core::mem::size_of::<ir_strtab_bucket>() as u32;
        p = p.add(1);
        i -= 1;
        if php_zend_type_core::value_is_zero(i) {
            break;
        }
    }
}

unsafe fn ir_strtab_grow_buf(strtab: *mut ir_strtab, len: u32) {
    let old = (*strtab).buf as isize;

    loop {
        (*strtab).buf_size *= 2;
        if (*strtab).buf_size - (*strtab).buf_top >= len + 1 {
            break;
        }
    }

    (*strtab).buf =
        ir_mem_realloc((*strtab).buf as *mut c_void, (*strtab).buf_size as usize)
            as *mut c_char;
    if (*strtab).buf as isize != old {
        let offset = (*strtab).buf as isize - old;
        let mut p = (*strtab).data as *mut ir_strtab_bucket;
        let mut i: u32;
        i = (*strtab).count;
        while php_zend_type_core::value_is_positive(i) {
            (*p).str_ = (*p).str_.offset(offset);
            p = p.add(1);
            i -= 1;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_strtab_init(
    strtab: *mut ir_strtab,
    size: u32,
    buf_size: u32,
) {
    debug_assert!(php_zend_type_core::value_is_positive(size)); // IR_ASSERT(php_zend_type_core::value_is_positive(size))
    let hash_size = ir_strtab_hash_size(size);
    let data = ir_mem_malloc(
        hash_size as usize * ::core::mem::size_of::<u32>()
            + size as usize * ::core::mem::size_of::<ir_strtab_bucket>(),
    ) as *mut c_char;
    libc::memset(
        data as *mut c_void,
        IR_INVALID_IDX as i32,
        hash_size as usize * ::core::mem::size_of::<u32>(),
    );
    (*strtab).data =
        data.add(hash_size as usize * ::core::mem::size_of::<u32>()) as *mut c_void;
    (*strtab).mask = (-(hash_size as i32)) as u32;
    (*strtab).size = size;
    (*strtab).count = 0;
    (*strtab).pos = 0;
    if php_zend_type_core::value_is_nonzero(buf_size) {
        (*strtab).buf = ir_mem_malloc(buf_size as usize) as *mut c_char;
        (*strtab).buf_size = buf_size;
        (*strtab).buf_top = 0;
    } else {
        (*strtab).buf = ::core::ptr::null_mut();
        (*strtab).buf_size = 0;
        (*strtab).buf_top = 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_strtab_find(
    strtab: *const ir_strtab,
    str_: *const c_char,
    len: u32,
) -> ir_ref {
    let h = ir_str_hash(str_, len as usize);
    let data = (*strtab).data as *const c_char;
    let mut pos = *slot(&mut *(data as *mut c_char), h, (*strtab).mask);
    let mut p: *mut ir_strtab_bucket;

    while pos != IR_INVALID_IDX {
        p = data.add(pos as usize) as *mut ir_strtab_bucket;
        if (*p).h == h
            && (*p).len == len
            && libc::memcmp((*p).str_ as *const c_void, str_ as *const c_void, len as usize)
                == 0
        {
            return (*p).val;
        }
        pos = (*p).next;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn ir_strtab_lookup(
    strtab: *mut ir_strtab,
    mut str_: *const c_char,
    len: u32,
    val: ir_ref,
) -> ir_ref {
    let mut h = ir_str_hash(str_, len as usize);
    let mut data = (*strtab).data as *mut c_char;
    let mut pos = *slot(&mut *(data), h, (*strtab).mask);
    let mut p: *mut ir_strtab_bucket;

    while pos != IR_INVALID_IDX {
        p = data.add(pos as usize) as *mut ir_strtab_bucket;
        if (*p).h == h
            && (*p).len == len
            && libc::memcmp((*p).str_ as *const c_void, str_ as *const c_void, len as usize)
                == 0
        {
            return (*p).val;
        }
        pos = (*p).next;
    }

    debug_assert!(php_zend_type_core::value_is_nonzero(val)); // IR_ASSERT(php_zend_type_core::value_is_nonzero(val))

    if (*strtab).count >= (*strtab).size {
        ir_strtab_resize(strtab);
        data = (*strtab).data as *mut c_char;
    }

    if php_zend_type_core::ptr_is_present((*strtab).buf.is_null()) {
        if (*strtab).buf_size - (*strtab).buf_top < len + 1 {
            ir_strtab_grow_buf(strtab, len + 1);
        }

        libc::memcpy(
            (*strtab).buf.add((*strtab).buf_top as usize) as *mut c_void,
            str_ as *const c_void,
            len as usize,
        );
        *(*strtab).buf.add(((*strtab).buf_top + len) as usize) = 0;
        str_ = (*strtab).buf.add((*strtab).buf_top as usize);
        (*strtab).buf_top += len + 1;
    }

    pos = (*strtab).pos;
    (*strtab).pos += ::core::mem::size_of::<ir_strtab_bucket>() as u32;
    (*strtab).count += 1;
    p = data.add(pos as usize) as *mut ir_strtab_bucket;
    (*p).h = h;
    (*p).len = len;
    (*p).str_ = str_;
    h |= (*strtab).mask;
    (*p).next = *slot(&mut *(data), h, 0);
    *slot(&mut *(data), h, 0) = pos;
    (*p).val = val;
    val
}

#[no_mangle]
pub unsafe extern "C" fn ir_strtab_update(
    strtab: *mut ir_strtab,
    str_: *const c_char,
    len: u32,
    val: ir_ref,
) -> ir_ref {
    let h = ir_str_hash(str_, len as usize);
    let data = (*strtab).data as *mut c_char;
    let mut pos = *slot(&mut *(data), h, (*strtab).mask);
    let mut p: *mut ir_strtab_bucket;

    while pos != IR_INVALID_IDX {
        p = data.add(pos as usize) as *mut ir_strtab_bucket;
        if (*p).h == h
            && (*p).len == len
            && libc::memcmp((*p).str_ as *const c_void, str_ as *const c_void, len as usize)
                == 0
        {
            (*p).val = val;
            return val;
        }
        pos = (*p).next;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn ir_strtab_str(
    strtab: *const ir_strtab,
    idx: ir_ref,
) -> *const c_char {
    debug_assert!(php_zend_type_core::value_is_nonnegative(idx) && (idx as u32) < (*strtab).count);
    (*((*strtab).data as *const ir_strtab_bucket).add(idx as usize)).str_
}

#[no_mangle]
pub unsafe extern "C" fn ir_strtab_strl(
    strtab: *const ir_strtab,
    idx: ir_ref,
    len: *mut usize,
) -> *const c_char {
    let b = ((*strtab).data as *const ir_strtab_bucket).add(idx as usize);
    debug_assert!(php_zend_type_core::value_is_nonnegative(idx) && (idx as u32) < (*strtab).count);
    *len = (*b).len as usize;
    (*b).str_
}

#[no_mangle]
pub unsafe extern "C" fn ir_strtab_free(strtab: *mut ir_strtab) {
    let hash_size = (-((*strtab).mask as i32)) as u32;
    let data = ((*strtab).data as *mut c_char)
        .sub(hash_size as usize * ::core::mem::size_of::<u32>());
    ir_mem_free(data as *mut c_void);
    (*strtab).data = ::core::ptr::null_mut();
    if php_zend_type_core::ptr_is_present((*strtab).buf.is_null()) {
        ir_mem_free((*strtab).buf as *mut c_void);
        (*strtab).buf = ::core::ptr::null_mut();
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_strtab_apply(
    strtab: *const ir_strtab,
    func: ir_strtab_apply_t,
) {
    let mut i: u32 = 0;
    while i < (*strtab).count {
        let b = &*((*strtab).data as *const ir_strtab_bucket).add(i as usize);
        func(b.str_, b.len, b.val);
        i += 1;
    }
}
