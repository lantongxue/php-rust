//! Round 567 (JIT stage 8b chunk 1): faithful
//! translation of the DynASM x86 encoding engine
//! (`ext/opcache/jit/ir/dynasm/dasm_proto.h`, 83
//! lines, + `dynasm/dasm_x86.h`, 542 lines) with the
//! `DASM_M_GROW`/`DASM_M_FREE` overrides from
//! `ir_emit.c:35-52`, plus the `dasm_actions` byte
//! table (29,126 bytes) transcribed as a data
//! constant from the DynASM-generated
//! `ir_emit_x86.h:27-1453` by the asserted local
//! derivation script (tmp/r567/gen_dasm.py; size and
//! md5 asserted there, same precedent as the
//! generated ir_fold_hash table in round 560), plus
//! the section-number constants from
//! `ir_emit_x86.h:1468-1472`. The JIT stays
//! degraded-disabled; no fake enable, no new stubs.
//!
//! Configuration facts (measured on the oracle
//! build, round 566 inventory): x86_64 target,
//! IR_DEBUG is not defined, so DASM_CHECKS is not
//! defined either (ir_emit.c:54-56): the CK/CKPL
//! checks in dasm_put, the status/undefined-PC
//! checks in dasm_link and dasm_checkstep itself
//! map to nothing (dasm_checkstep is the
//! dasm_proto.h macro `0`), matching the nine
//! exported dasm_* symbols of the C ir_emit.o.
//! DASM_EXTERN is not defined anywhere in the TU,
//! so it is the dasm_x86.h default `0`. The
//! DASM_ALIGNED_WRITES variant is not selected, so
//! dasmw/dasmd/dasmq are the unaligned writes.
//! Dst_DECL/Dst_REF are the dasm_proto.h defaults
//! (`dasm_State **Dst` / `(*Dst)`).
//!
//! This module is wired into lib.rs: it is
//! link-complete on its own (it only needs
//! ir_mem_realloc/ir_mem_free and the SysV
//! VaListImpl). The ir_emit module stays unwired
//! until the remaining generated-header statics
//! land in the following 8b chunks. dasm_put is
//! a true C variadic definition (`ap: ...`), so C callers and Rust
//! callers (via an extern variadic declaration, the
//! established idiom in this codebase) pass the
//! action arguments as the C engine expects.

#![allow(non_camel_case_types, dead_code, unused_assignments)]

use ::core::ffi::{c_int, c_uint, c_void};

use crate::ext_opcache_jit_ir::{ir_mem_free, ir_mem_realloc};
use crate::zend_API::VaListImpl;

// ---- dasm_proto.h ----
pub const DASM_IDENT: &[u8] = b"DynASM 1.5.0\0";
pub const DASM_VERSION: c_int = 10500; // 1.5.0

// ---- dasm_x86.h action definitions ----
// DASM_STOP must be 255.
pub const DASM_DISP: c_int = 233;
pub const DASM_IMM_S: c_int = 234;
pub const DASM_IMM_B: c_int = 235;
pub const DASM_IMM_W: c_int = 236;
pub const DASM_IMM_D: c_int = 237;
pub const DASM_IMM_WB: c_int = 238;
pub const DASM_IMM_DB: c_int = 239;
pub const DASM_VREG: c_int = 240;
pub const DASM_SPACE: c_int = 241;
pub const DASM_SETLABEL: c_int = 242;
pub const DASM_REL_A: c_int = 243;
pub const DASM_REL_LG: c_int = 244;
pub const DASM_REL_PC: c_int = 245;
pub const DASM_IMM_LG: c_int = 246;
pub const DASM_IMM_PC: c_int = 247;
pub const DASM_LABEL_LG: c_int = 248;
pub const DASM_LABEL_PC: c_int = 249;
pub const DASM_ALIGN: c_int = 250;
pub const DASM_EXTERN: c_int = 251;
pub const DASM_ESC: c_int = 252;
pub const DASM_MARK: c_int = 253;
pub const DASM_SECTION: c_int = 254;
pub const DASM_STOP: c_int = 255;

/// Maximum number of section buffer positions for a
/// single dasm_put() call.
pub const DASM_MAXSECPOS: c_int = 25;

// DynASM encoder status codes. Action list offset
// or number are or'ed in.
pub const DASM_S_OK: c_int = 0x00000000;
pub const DASM_S_NOMEM: c_int = 0x01000000;
pub const DASM_S_PHASE: c_int = 0x02000000;
pub const DASM_S_MATCH_SEC: c_int = 0x03000000;
pub const DASM_S_RANGE_I: c_int = 0x11000000;
pub const DASM_S_RANGE_SEC: c_int = 0x12000000;
pub const DASM_S_RANGE_LG: c_int = 0x13000000;
pub const DASM_S_RANGE_PC: c_int = 0x14000000;
pub const DASM_S_RANGE_VREG: c_int = 0x15000000;
pub const DASM_S_UNDEF_L: c_int = 0x21000000;
pub const DASM_S_UNDEF_PC: c_int = 0x22000000;

// Macros to convert positions (8 bit section + 24
// bit index).
#[inline]
pub fn dasm_pos2idx(pos: c_int) -> c_int {
    pos & 0x00ffffff
}
#[inline]
pub fn dasm_pos2bias(pos: c_int) -> c_int {
    pos & !0x00ffffff
}
#[inline]
pub fn dasm_sec2pos(sec: c_int) -> c_int {
    sec << 24
}
#[inline]
pub fn dasm_pos2sec(pos: c_int) -> c_int {
    // C: ((pos)>>24) on a signed int.
    pos >> 24
}
/// DASM_POS2PTR(D, pos):
/// (D->sections[DASM_POS2SEC(pos)].rbuf + (pos))
#[inline]
pub unsafe fn dasm_pos2ptr(d: *mut dasm_State, pos: c_int) -> *mut c_int {
    (*d).sections
        .as_mut_ptr()
        .add(dasm_pos2sec(pos) as usize)
        .as_ref()
        .unwrap()
        .rbuf
        .offset(pos as isize)
}

/// Action list type.
pub type dasm_ActList = *const u8;

/// Per-section structure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct dasm_Section {
    pub rbuf: *mut c_int, // Biased buffer pointer (negative section bias).
    pub buf: *mut c_int,  // True buffer pointer.
    pub bsize: usize,     // Buffer size in bytes.
    pub pos: c_int,       // Biased buffer position.
    pub epos: c_int,      // End of biased buffer position - max single put.
    pub ofs: c_int,       // Byte offset into section.
}

/// Core structure holding the DynASM encoding state.
#[repr(C)]
pub struct dasm_State {
    pub psize: usize, // Allocated size of this structure.
    pub actionlist: dasm_ActList, // Current actionlist pointer.
    pub lglabels: *mut c_int, // Local/global chain/pos ptrs.
    pub lgsize: usize,
    pub pclabels: *mut c_int, // PC label chains/pos ptrs.
    pub pcsize: usize,
    pub globals: *mut *mut c_void, // Array of globals.
    pub section: *mut dasm_Section, // Pointer to active section.
    pub codesize: usize,      // Total size of all code sections.
    pub maxsection: c_int,    // 0 <= sectionidx < maxsection.
    pub status: c_int,        // Status code.
    pub sections: [dasm_Section; 1], // All sections. Alloc-extended.
}

/// The size of the core structure depends on the
/// max. number of sections: DASM_PSZ(ms).
#[inline]
pub fn dasm_psz(ms: c_int) -> usize {
    ::core::mem::size_of::<dasm_State>()
        + (ms as usize).wrapping_sub(1) * ::core::mem::size_of::<dasm_Section>()
}

// Section numbers from the generated header
// (ir_emit_x86.h:1468-1472, |.section code,
// cold_code, rodata, jmp_table).
pub const DASM_SECTION_CODE: c_int = 0;
pub const DASM_SECTION_COLD_CODE: c_int = 1;
pub const DASM_SECTION_RODATA: c_int = 2;
pub const DASM_SECTION_JMP_TABLE: c_int = 3;
pub const DASM_MAXSECTION: c_int = 4;

/// DASM_M_GROW as overridden in ir_emit.c:35-50.
/// The C macro `return`s from the enclosing
/// function when the limit is exceeded (after
/// setting Dst_REF->status), so this is a macro
/// too. `t` is the element type (for sizeof(t)).
macro_rules! dasm_m_grow {
    ($Dst:expr, $t:ty, $p:expr, $sz:expr, $need:expr) => {{
        let mut _sz: usize = $sz;
        let _need: usize = $need;
        if _sz < _need {
            let _limit: usize =
                ::core::mem::size_of::<$t>() * (dasm_sec2pos(1) as usize);
            if _need > _limit {
                (**$Dst).status = DASM_S_NOMEM;
                return;
            }
            if _sz < 16 {
                _sz = 16;
            }
            while _sz < _need {
                _sz += _sz;
            }
            if _sz > _limit {
                _sz = _limit;
            }
            $p = ir_mem_realloc($p as *mut c_void, _sz) as _;
            $sz = _sz;
        }
    }};
}

/// DASM_M_FREE as overridden in ir_emit.c:52.
#[inline]
unsafe fn dasm_m_free(p: *mut c_void) {
    ir_mem_free(p)
}

/// Initialize DynASM state.
#[no_mangle]
pub unsafe extern "C" fn dasm_init(Dst: *mut *mut dasm_State, maxsection: c_int) {
    let mut psz: usize = 0;
    *Dst = ::core::ptr::null_mut();
    dasm_m_grow!(Dst, dasm_State, *Dst, psz, dasm_psz(maxsection));
    let d: *mut dasm_State = *Dst;
    (*d).psize = psz;
    (*d).lglabels = ::core::ptr::null_mut();
    (*d).lgsize = 0;
    (*d).pclabels = ::core::ptr::null_mut();
    (*d).pcsize = 0;
    (*d).globals = ::core::ptr::null_mut();
    (*d).maxsection = maxsection;
    ::core::ptr::write_bytes(
        (*d).sections.as_mut_ptr(),
        0,
        maxsection as usize,
    );
}

/// Free DynASM state.
#[no_mangle]
pub unsafe extern "C" fn dasm_free(Dst: *mut *mut dasm_State) {
    let d: *mut dasm_State = *Dst;
    let mut i: c_int = 0;
    while i < (*d).maxsection {
        let sec = (*d).sections.as_mut_ptr().add(i as usize);
        if php_zend_type_core::ptr_is_present((*sec).buf.is_null()) {
            dasm_m_free((*sec).buf as *mut c_void);
        }
        i += 1;
    }
    if php_zend_type_core::ptr_is_present((*d).pclabels.is_null()) {
        dasm_m_free((*d).pclabels as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*d).lglabels.is_null()) {
        dasm_m_free((*d).lglabels as *mut c_void);
    }
    dasm_m_free(d as *mut c_void);
}

/// Setup global label array. Must be called before
/// dasm_setup().
#[no_mangle]
pub unsafe extern "C" fn dasm_setupglobal(
    Dst: *mut *mut dasm_State,
    gl: *mut *mut c_void,
    maxgl: c_uint,
) {
    let d: *mut dasm_State = *Dst;
    (*d).globals = gl;
    dasm_m_grow!(
        Dst,
        c_int,
        (*d).lglabels,
        (*d).lgsize,
        (10 + maxgl as usize) * ::core::mem::size_of::<c_int>()
    );
}

/// Grow PC label array. Can be called after
/// dasm_setup(), too.
#[no_mangle]
pub unsafe extern "C" fn dasm_growpc(Dst: *mut *mut dasm_State, maxpc: c_uint) {
    let d: *mut dasm_State = *Dst;
    let osz: usize = (*d).pcsize;
    dasm_m_grow!(
        Dst,
        c_int,
        (*d).pclabels,
        (*d).pcsize,
        maxpc as usize * ::core::mem::size_of::<c_int>()
    );
    ::core::ptr::write_bytes(
        ((*d).pclabels as *mut u8).add(osz),
        0,
        (*d).pcsize - osz,
    );
}

/// Setup encoder.
#[no_mangle]
pub unsafe extern "C" fn dasm_setup(
    Dst: *mut *mut dasm_State,
    actionlist: *const c_void,
) {
    let d: *mut dasm_State = *Dst;
    (*d).actionlist = actionlist as dasm_ActList;
    (*d).status = DASM_S_OK;
    (*d).section = (*d).sections.as_mut_ptr();
    ::core::ptr::write_bytes((*d).lglabels as *mut u8, 0, (*d).lgsize);
    if php_zend_type_core::ptr_is_present((*d).pclabels.is_null()) {
        ::core::ptr::write_bytes((*d).pclabels as *mut u8, 0, (*d).pcsize);
    }
    let mut i: c_int = 0;
    while i < (*d).maxsection {
        let sec = (*d).sections.as_mut_ptr().add(i as usize);
        (*sec).pos = dasm_sec2pos(i);
        // DASM_PTR_SUB(buf, pos): pointer arithmetic
        // through uintptr_t, avoiding UB.
        (*sec).rbuf = (((*sec).buf as usize)
            .wrapping_sub(::core::mem::size_of::<c_int>() * ((*sec).pos as usize)))
            as *mut c_int;
        (*sec).ofs = 0;
        i += 1;
    }
}

/// Pass 1: Store actions and args, link
/// branches/labels, estimate offsets.
/// (CK/CKPL map to nothing: no DASM_CHECKS.)
#[no_mangle]
pub unsafe extern "C" fn dasm_put(
    Dst: *mut *mut dasm_State,
    start: c_int,
    ap: ...
) {
    let mut ap = VaListImpl::from_va_list(ap);
    let d: *mut dasm_State = *Dst;
    let mut p: dasm_ActList = (*d).actionlist.offset(start as isize);
    let sec: *mut dasm_Section = (*d).section;
    let mut pos: c_int = (*sec).pos;
    let mut ofs: c_int = (*sec).ofs;
    let mut mrm: c_int = -1;
    let b: *mut c_int;

    if pos >= (*sec).epos {
        dasm_m_grow!(
            Dst,
            c_int,
            (*sec).buf,
            (*sec).bsize,
            (*sec).bsize + 2 * (DASM_MAXSECPOS as usize) * ::core::mem::size_of::<c_int>()
        );
        (*sec).rbuf = (*sec).buf.offset(-(dasm_pos2bias(pos) as isize));
        (*sec).epos = ((*sec).bsize / ::core::mem::size_of::<c_int>()) as c_int
            - DASM_MAXSECPOS
            + dasm_pos2bias(pos);
    }

    b = (*sec).rbuf;
    *b.offset(pos as isize) = start;
    pos += 1;

    'outer: loop {
        let mut action: c_int = *p as c_int;
        p = p.add(1);
        while action < DASM_DISP {
            ofs += 1;
            action = *p as c_int;
            p = p.add(1);
        }
        if action <= DASM_REL_A {
            let mut n: c_int = ap.arg::<c_int>();
            *b.offset(pos as isize) = n;
            pos += 1;
            // The C switch falls through
            // DISP -> IMM_DB -> REL_A/IMM_D and
            // IMM_WB -> IMM_W, with `goto ob`
            // (ofs++) from IMM_S/IMM_B and the
            // byte-range arms. Spelled out here.
            match action {
                DASM_DISP => {
                    let mut fall = true;
                    if php_zend_type_core::value_is_zero(n) {
                        if php_zend_type_core::value_is_negative(mrm) {
                            mrm = *p.offset(-2) as c_int;
                        }
                        if (mrm & 7) != 5 {
                            fall = false; // break
                        }
                    }
                    if fall {
                        // fallthrough to IMM_DB
                        if (((n as c_uint).wrapping_add(128)) & (-256i32 as c_uint)) == 0 {
                            ofs += 1; // goto ob
                        } else {
                            ofs += 4;
                        }
                    }
                }
                DASM_IMM_DB => {
                    if (((n as c_uint).wrapping_add(128)) & (-256i32 as c_uint)) == 0 {
                        ofs += 1; // goto ob
                    } else {
                        ofs += 4;
                    }
                }
                DASM_REL_A | DASM_IMM_D => {
                    ofs += 4;
                }
                DASM_IMM_S | DASM_IMM_B => {
                    ofs += 1; // ob
                }
                DASM_IMM_WB => {
                    if (((n as c_uint).wrapping_add(128)) & (-256i32 as c_uint)) == 0 {
                        ofs += 1; // goto ob
                    } else {
                        ofs += 2;
                    }
                }
                DASM_IMM_W => {
                    ofs += 2;
                }
                DASM_SPACE => {
                    p = p.add(1);
                    ofs += n;
                }
                DASM_SETLABEL => {
                    *b.offset((pos - 2) as isize) = -0x40000000;
                }
                DASM_VREG => {
                    if (*p as c_int) < 0x40 && *p.add(1) as c_int == DASM_DISP {
                        mrm = n;
                    }
                    if (*p as c_int) < 0x20 && (n & 7) == 4 {
                        ofs += 1;
                    }
                    match ((*p as c_int) >> 3) & 3 {
                        3 => {
                            n |= *b.offset((pos - 3) as isize);
                            n |= *b.offset((pos - 2) as isize);
                            if n <= 7 {
                                *b.offset((pos - 1) as isize) |= 0x10;
                                ofs -= 1;
                            }
                        }
                        2 => {
                            n |= *b.offset((pos - 2) as isize);
                            if n <= 7 {
                                *b.offset((pos - 1) as isize) |= 0x10;
                                ofs -= 1;
                            }
                        }
                        1 => {
                            if n <= 7 {
                                *b.offset((pos - 1) as isize) |= 0x10;
                                ofs -= 1;
                            }
                        }
                        _ => {}
                    }
                    p = p.add(1);
                    continue 'outer;
                }
                _ => {}
            }
            mrm = -1;
        } else {
            // C gotos putrel/linkrel/putlabel are
            // spelled out with flags below.
            match action {
                DASM_REL_LG | DASM_IMM_LG => {
                    let mut n: c_int = *p as c_int;
                    p = p.add(1);
                    let mut pl: *mut c_int = (*d).lglabels.offset(n as isize);
                    if n <= 246 {
                        // Bkwd rel or global: putrel.
                        n = *pl;
                        if php_zend_type_core::value_is_negative(n) {
                            *b.offset(pos as isize) = -n;
                        } else {
                            *b.offset(pos as isize) = n;
                            *pl = pos;
                        }
                    } else {
                        pl = pl.offset(-246);
                        n = *pl;
                        if php_zend_type_core::value_is_negative(n) {
                            n = 0;
                        }
                        // linkrel
                        *b.offset(pos as isize) = n;
                        *pl = pos;
                    }
                    pos += 1;
                    ofs += 4;
                    if action == DASM_REL_LG {
                        *b.offset(pos as isize) = ofs;
                        pos += 1;
                    } else {
                        // sizeof(ptrdiff_t) == 8
                        ofs += 4;
                    }
                }
                DASM_REL_PC | DASM_IMM_PC => {
                    let pl: *mut c_int =
                        (*d).pclabels.offset(ap.arg::<c_int>() as isize);
                    // putrel
                    let n: c_int = *pl;
                    if php_zend_type_core::value_is_negative(n) {
                        *b.offset(pos as isize) = -n;
                    } else {
                        *b.offset(pos as isize) = n;
                        *pl = pos;
                    }
                    pos += 1;
                    ofs += 4;
                    if action == DASM_REL_PC {
                        *b.offset(pos as isize) = ofs;
                        pos += 1;
                    } else {
                        ofs += 4;
                    }
                }
                DASM_LABEL_LG => {
                    let pl: *mut c_int =
                        (*d).lglabels.offset(*p as isize);
                    p = p.add(1);
                    // putlabel
                    let mut n: c_int = *pl;
                    while php_zend_type_core::value_is_positive(n) {
                        let pb: *mut c_int = dasm_pos2ptr(d, n);
                        n = *pb;
                        *pb = pos;
                    }
                    *pl = -pos;
                    *b.offset(pos as isize) = ofs;
                    pos += 1;
                }
                DASM_LABEL_PC => {
                    let pl: *mut c_int =
                        (*d).pclabels.offset(ap.arg::<c_int>() as isize);
                    // putlabel
                    let mut n: c_int = *pl;
                    while php_zend_type_core::value_is_positive(n) {
                        let pb: *mut c_int = dasm_pos2ptr(d, n);
                        n = *pb;
                        *pb = pos;
                    }
                    *pl = -pos;
                    *b.offset(pos as isize) = ofs;
                    pos += 1;
                }
                DASM_ALIGN => {
                    ofs += *p as c_int;
                    p = p.add(1);
                    *b.offset(pos as isize) = ofs;
                    pos += 1;
                }
                DASM_EXTERN => {
                    p = p.add(2);
                    ofs += 4;
                }
                DASM_ESC => {
                    p = p.add(1);
                    ofs += 1;
                }
                DASM_MARK => {
                    mrm = *p.offset(-2) as c_int;
                }
                DASM_SECTION => {
                    let n: c_int = *p as c_int;
                    (*d).section =
                        (*d).sections.as_mut_ptr().add(n as usize);
                    break 'outer; // fallthrough to STOP
                }
                DASM_STOP => {
                    break 'outer;
                }
                _ => {}
            }
        }
    }
    // stop:
    (*sec).pos = pos;
    (*sec).ofs = ofs;
}

/// Pass 2: Link sections, shrink branches/aligns,
/// fix label offsets. (The DASM_CHECKS block maps
/// to nothing.)
#[no_mangle]
pub unsafe extern "C" fn dasm_link(
    Dst: *mut *mut dasm_State,
    szp: *mut usize,
) -> c_int {
    let d: *mut dasm_State = *Dst;
    let mut ofs: c_int = 0;

    // Handle globals not defined in this
    // translation unit.
    {
        let mut idx: c_int = 10;
        while (idx as usize) * ::core::mem::size_of::<c_int>() < (*d).lgsize {
            let mut n: c_int = *(*d).lglabels.offset(idx as isize);
            // Undefined label: collapse rel chain
            // and replace with marker (< 0).
            while php_zend_type_core::value_is_positive(n) {
                let pb: *mut c_int = dasm_pos2ptr(d, n);
                n = *pb;
                *pb = -idx;
            }
            idx += 1;
        }
    }

    // Combine all code sections. No support for
    // data sections (yet).
    let mut secnum: c_int = 0;
    while secnum < (*d).maxsection {
        let sec: *mut dasm_Section =
            (*d).sections.as_mut_ptr().add(secnum as usize);
        let b: *mut c_int = (*sec).rbuf;
        let mut pos: c_int = dasm_sec2pos(secnum);
        let lastpos: c_int = (*sec).pos;

        while pos != lastpos {
            let mut p: dasm_ActList =
                (*d).actionlist.offset(*b.offset(pos as isize) as isize);
            pos += 1;
            let mut op: c_int = 0;
            'inner: loop {
                let mut action: c_int = *p as c_int;
                p = p.add(1);
                while action < DASM_DISP {
                    op = action;
                    action = *p as c_int;
                    p = p.add(1);
                }
                match action {
                    DASM_REL_LG => {
                        p = p.add(1);
                        // fallthrough to DASM_REL_PC
                        let mut shrink: c_int = if op == 0xe9 {
                            3
                        } else if (op & 0xf0) == 0x80 {
                            4
                        } else {
                            0
                        };
                        if php_zend_type_core::value_is_nonzero(shrink) {
                            // Shrinkable branch opcode?
                            let lpos: c_int = *b.offset(pos as isize);
                            if php_zend_type_core::value_is_negative(lpos) {
                                shrink = 0; // noshrink: ext global
                            } else {
                                let mut lofs: c_int =
                                    *dasm_pos2ptr(d, lpos);
                                if lpos > pos {
                                    // Fwd label: add cumulative
                                    // section offsets.
                                    let mut i: c_int = secnum;
                                    while i < dasm_pos2sec(lpos) {
                                        lofs += (*(*d)
                                            .sections
                                            .as_mut_ptr()
                                            .add(i as usize))
                                        .ofs;
                                        i += 1;
                                    }
                                } else {
                                    lofs -= ofs; // Bkwd label: unfix offset.
                                }
                                lofs -= *b.offset((pos + 1) as isize);
                                // Short branch ok?
                                if lofs >= -128 - shrink && lofs <= 127 {
                                    ofs -= shrink; // Yes.
                                } else {
                                    shrink = 0; // No, cannot shrink op.
                                }
                            }
                        }
                        *b.offset((pos + 1) as isize) = shrink;
                        pos += 2;
                    }
                    DASM_REL_PC => {
                        let mut shrink: c_int = if op == 0xe9 {
                            3
                        } else if (op & 0xf0) == 0x80 {
                            4
                        } else {
                            0
                        };
                        if php_zend_type_core::value_is_nonzero(shrink) {
                            let lpos: c_int = *b.offset(pos as isize);
                            if php_zend_type_core::value_is_negative(lpos) {
                                shrink = 0;
                            } else {
                                let mut lofs: c_int =
                                    *dasm_pos2ptr(d, lpos);
                                if lpos > pos {
                                    let mut i: c_int = secnum;
                                    while i < dasm_pos2sec(lpos) {
                                        lofs += (*(*d)
                                            .sections
                                            .as_mut_ptr()
                                            .add(i as usize))
                                        .ofs;
                                        i += 1;
                                    }
                                } else {
                                    lofs -= ofs;
                                }
                                lofs -= *b.offset((pos + 1) as isize);
                                if lofs >= -128 - shrink && lofs <= 127 {
                                    ofs -= shrink;
                                } else {
                                    shrink = 0;
                                }
                            }
                        }
                        *b.offset((pos + 1) as isize) = shrink;
                        pos += 2;
                    }
                    DASM_SPACE | DASM_IMM_LG | DASM_VREG => {
                        p = p.add(1);
                        pos += 1;
                    }
                    DASM_DISP | DASM_IMM_S | DASM_IMM_B | DASM_IMM_W
                    | DASM_IMM_D | DASM_IMM_WB | DASM_IMM_DB
                    | DASM_SETLABEL | DASM_REL_A | DASM_IMM_PC => {
                        pos += 1;
                    }
                    DASM_LABEL_LG => {
                        p = p.add(1);
                        *b.offset(pos as isize) += ofs; // Fix label offset.
                        pos += 1;
                    }
                    DASM_LABEL_PC => {
                        *b.offset(pos as isize) += ofs;
                        pos += 1;
                    }
                    DASM_ALIGN => {
                        ofs -= (*b.offset(pos as isize) + ofs) & (*p as c_int);
                        pos += 1;
                        p = p.add(1);
                    }
                    DASM_EXTERN => {
                        p = p.add(2);
                    }
                    DASM_ESC => {
                        op = *p as c_int;
                        p = p.add(1);
                    }
                    DASM_MARK => {}
                    DASM_SECTION | DASM_STOP => {
                        break 'inner;
                    }
                    _ => {}
                }
            }
        }
        ofs += (*sec).ofs; // Next section starts right after current.
        secnum += 1;
    }

    (*d).codesize = ofs as usize; // Total size of all code sections
    *szp = ofs as usize;
    DASM_S_OK
}

// dasmb/dasmw/dasmd/dasmq: unaligned writes
// (DASM_ALIGNED_WRITES not selected; the C
// IR_SET_ALIGNED(1, ...) types).
#[inline]
unsafe fn dasmb(mut cp: *mut *mut u8, x: c_int) {
    **cp = x as u8;
    *cp = (*cp).wrapping_add(1);
}
#[inline]
unsafe fn dasmw(cp: *mut *mut u8, x: c_int) {
    ::core::ptr::write_unaligned(*cp as *mut u16, x as u16);
    *cp = (*cp).add(2);
}
#[inline]
unsafe fn dasmd(cp: *mut *mut u8, x: c_int) {
    ::core::ptr::write_unaligned(*cp as *mut u32, x as u32);
    *cp = (*cp).add(4);
}
#[inline]
unsafe fn dasmq(cp: *mut *mut u8, x: u64) {
    ::core::ptr::write_unaligned(*cp as *mut u64, x);
    *cp = (*cp).add(8);
}
unsafe fn dasma_(mut cp: *mut u8, x: isize) -> *mut u8 {
    // sizeof(ptrdiff_t) == 8
    dasmq(&mut cp, x as u64);
    cp
}

/// Pass 3: Encode sections.
#[no_mangle]
pub unsafe extern "C" fn dasm_encode(
    Dst: *mut *mut dasm_State,
    buffer: *mut c_void,
) -> c_int {
    let d: *mut dasm_State = *Dst;
    let base: *mut u8 = buffer as *mut u8;
    let mut cp: *mut u8 = base;

    // Encode all code sections. No support for
    // data sections (yet).
    let mut secnum: c_int = 0;
    while secnum < (*d).maxsection {
        let sec: *mut dasm_Section =
            (*d).sections.as_mut_ptr().add(secnum as usize);
        let mut b: *mut c_int = (*sec).buf;
        // DASM_PTR_ADD(sec->rbuf, sec->pos)
        let endb: *mut c_int = (((*sec).rbuf as usize).wrapping_add(
            ::core::mem::size_of::<c_int>() * ((*sec).pos as usize),
        )) as *mut c_int;

        while b != endb {
            let mut p: dasm_ActList =
                (*d).actionlist.offset(*b as isize);
            b = b.add(1);
            let mut mark: *mut u8 = ::core::ptr::null_mut();
            'inner: loop {
                let mut action: c_int = *p as c_int;
                p = p.add(1);
                while action < DASM_DISP {
                    *cp = action as u8;
                    cp = cp.add(1);
                    action = *p as c_int;
                    p = p.add(1);
                }
                if action >= DASM_ALIGN {
                    match action {
                        DASM_ALIGN => {
                            b = b.add(1);
                            let n: c_int = *p as c_int;
                            p = p.add(1);
                            while ((cp as isize - base as isize) as c_int & n) != 0 {
                                *cp = 0x90; // nop
                                cp = cp.add(1);
                            }
                            continue 'inner;
                        }
                        DASM_EXTERN => {
                            // DASM_EXTERN(Dst, cp, p[1], *p) is 0.
                            let n: c_int = 0;
                            p = p.add(2);
                            dasmd(&mut cp, n); // goto wd
                            continue 'inner;
                        }
                        DASM_MARK => {
                            mark = cp;
                            continue 'inner;
                        }
                        DASM_ESC => {
                            action = *p as c_int;
                            p = p.add(1);
                            *cp = action as u8;
                            cp = cp.add(1);
                            continue 'inner;
                        }
                        DASM_SECTION | DASM_STOP => {
                            break 'inner;
                        }
                        _ => {}
                    }
                }
                let mut n: c_int = *b;
                b = b.add(1);
                // C fallthroughs DISP -> IMM_S/IMM_B
                // (wb), IMM_DB -> IMM_D (wd),
                // IMM_WB -> IMM_W, REL_LG -> REL_A
                // (rel_a -> wd) and IMM_LG -> IMM_PC
                // are spelled out; `goto db`/`goto wb`
                // from IMM_DB/IMM_WB likewise.
                match action {
                    DASM_DISP => {
                        if php_zend_type_core::ptr_is_absent(mark.is_null()) {
                            mark = cp;
                        }
                        let mm: *mut u8 = mark;
                        if *p as c_int != DASM_IMM_DB
                            && *p as c_int != DASM_IMM_WB
                        {
                            mark = ::core::ptr::null_mut();
                        }
                        let mut brk = false;
                        if php_zend_type_core::value_is_zero(n) {
                            let mut mrm: c_int = (*mm.offset(-1) & 7) as c_int;
                            if mrm == 4 {
                                mrm = (*mm & 7) as c_int;
                            }
                            if mrm != 5 {
                                *mm.offset(-1) =
                                    (*mm.offset(-1)).wrapping_sub(0x80);
                                brk = true;
                            }
                        }
                        if !brk {
                            if (((n as c_uint).wrapping_add(128))
                                & (-256i32 as c_uint))
                                != 0
                            {
                                dasmd(&mut cp, n); // goto wd
                            } else {
                                *mm.offset(-1) =
                                    (*mm.offset(-1)).wrapping_sub(0x40);
                                dasmb(&mut cp, n); // fallthrough wb
                            }
                        }
                    }
                    DASM_IMM_S | DASM_IMM_B => {
                        dasmb(&mut cp, n); // wb
                    }
                    DASM_IMM_DB => {
                        if (((n as c_uint).wrapping_add(128))
                            & (-256i32 as c_uint))
                            == 0
                        {
                            // db:
                            if php_zend_type_core::ptr_is_absent(mark.is_null()) {
                                mark = cp;
                            }
                            *mark.offset(-2) = (*mark.offset(-2)).wrapping_add(2);
                            mark = ::core::ptr::null_mut();
                            dasmb(&mut cp, n); // goto wb
                        } else {
                            mark = ::core::ptr::null_mut();
                            dasmd(&mut cp, n); // fallthrough wd
                        }
                    }
                    DASM_IMM_D => {
                        dasmd(&mut cp, n); // wd
                    }
                    DASM_IMM_WB => {
                        if (((n as c_uint).wrapping_add(128))
                            & (-256i32 as c_uint))
                            == 0
                        {
                            // goto db
                            if php_zend_type_core::ptr_is_absent(mark.is_null()) {
                                mark = cp;
                            }
                            *mark.offset(-2) = (*mark.offset(-2)).wrapping_add(2);
                            mark = ::core::ptr::null_mut();
                            dasmb(&mut cp, n);
                        } else {
                            mark = ::core::ptr::null_mut();
                            dasmw(&mut cp, n);
                        }
                    }
                    DASM_IMM_W => {
                        dasmw(&mut cp, n);
                    }
                    DASM_VREG => {
                        let t: c_int = *p as c_int;
                        p = p.add(1);
                        let mut ex: *mut u8 = cp.offset(-((t & 7) as isize));
                        if (n & 8) != 0 && t < 0xa0 {
                            if (*ex & 0x80) != 0 {
                                *ex.add(1) ^= (0x20 << (t >> 6)) as u8;
                            } else {
                                *ex ^= (1 << (t >> 6)) as u8;
                            }
                            n &= 7;
                        } else if (n & 0x10) != 0 {
                            if (*ex & 0x80) != 0 {
                                *ex = 0xc5;
                                *ex.add(1) = (*ex.add(1) & 0x80) | *ex.add(2);
                                ex = ex.add(2);
                            }
                            loop {
                                ex = ex.add(1);
                                if !(ex < cp) {
                                    break;
                                }
                                *ex.offset(-1) = *ex;
                            }
                            if php_zend_type_core::ptr_is_present(mark.is_null()) {
                                mark = mark.offset(-1);
                            }
                            cp = cp.offset(-1);
                            n &= 7;
                        }
                        if t >= 0xc0 {
                            n <<= 4;
                        } else if t >= 0x40 {
                            n <<= 3;
                        } else if n == 4 && t < 0x20 {
                            *cp.offset(-1) ^= n as u8;
                            *cp = 0x20;
                            cp = cp.add(1);
                        }
                        *cp.offset(-1) ^= n as u8;
                    }
                    DASM_REL_LG => {
                        p = p.add(1);
                        if php_zend_type_core::value_is_nonnegative(n) {
                            // goto rel_pc
                            let shrink: c_int = *b;
                            b = b.add(1);
                            let pb: *mut c_int = dasm_pos2ptr(d, n);
                            if *pb < 0 {
                                n = *pb.add(1);
                                // goto rel_a
                                n = n.wrapping_sub(
                                    (cp.add(4) as usize) as c_uint as c_int,
                                );
                                dasmd(&mut cp, n);
                            } else {
                                n = *pb
                                    - ((cp as isize - base as isize) as c_int
                                        + 4
                                        - shrink);
                                if php_zend_type_core::value_is_zero(shrink) {
                                    dasmd(&mut cp, n);
                                } else {
                                    if shrink == 4 {
                                        cp = cp.offset(-1);
                                        *cp.offset(-1) =
                                            (*cp).wrapping_sub(0x10);
                                    } else {
                                        *cp.offset(-1) = 0xeb;
                                    }
                                    dasmb(&mut cp, n);
                                }
                            }
                        } else {
                            b = b.add(1);
                            n = (*(*d).globals.offset((-n - 10) as isize)
                                as isize) as c_int;
                            // fallthrough REL_A: rel_a
                            n = n.wrapping_sub(
                                (cp.add(4) as usize) as c_uint as c_int,
                            );
                            dasmd(&mut cp, n); // goto wd
                        }
                    }
                    DASM_REL_A => {
                        // rel_a
                        n = n.wrapping_sub(
                            (cp.add(4) as usize) as c_uint as c_int,
                        );
                        dasmd(&mut cp, n); // goto wd
                    }
                    DASM_REL_PC => {
                        // rel_pc
                        let shrink: c_int = *b;
                        b = b.add(1);
                        let pb: *mut c_int = dasm_pos2ptr(d, n);
                        if *pb < 0 {
                            n = *pb.add(1);
                            // goto rel_a
                            n = n.wrapping_sub(
                                (cp.add(4) as usize) as c_uint as c_int,
                            );
                            dasmd(&mut cp, n);
                        } else {
                            n = *pb
                                - ((cp as isize - base as isize) as c_int
                                    + 4
                                    - shrink);
                            if php_zend_type_core::value_is_zero(shrink) {
                                dasmd(&mut cp, n); // goto wd
                            } else {
                                if shrink == 4 {
                                    cp = cp.offset(-1);
                                    *cp.offset(-1) = (*cp).wrapping_sub(0x10);
                                } else {
                                    *cp.offset(-1) = 0xeb;
                                }
                                dasmb(&mut cp, n); // goto wb
                            }
                        }
                    }
                    DASM_IMM_LG => {
                        p = p.add(1);
                        if php_zend_type_core::value_is_negative(n) {
                            cp = dasma_(
                                cp,
                                *(*d).globals.offset((-n - 10) as isize)
                                    as isize,
                            );
                        } else {
                            // fallthrough IMM_PC
                            let pb: *mut c_int = dasm_pos2ptr(d, n);
                            cp = dasma_(
                                cp,
                                if *pb < 0 {
                                    *pb.add(1) as isize
                                } else {
                                    *pb as isize + base as isize
                                },
                            );
                        }
                    }
                    DASM_IMM_PC => {
                        let pb: *mut c_int = dasm_pos2ptr(d, n);
                        cp = dasma_(
                            cp,
                            if *pb < 0 {
                                *pb.add(1) as isize
                            } else {
                                *pb as isize + base as isize
                            },
                        );
                    }
                    DASM_LABEL_LG => {
                        let idx: c_int = *p as c_int;
                        p = p.add(1);
                        if idx >= 10 {
                            *(*d).globals.offset((idx - 10) as isize) =
                                base.add(if *p as c_int == DASM_SETLABEL {
                                    *b as usize
                                } else {
                                    n as usize
                                }) as *mut c_void;
                        }
                    }
                    DASM_LABEL_PC | DASM_SETLABEL => {}
                    DASM_SPACE => {
                        let fill: c_int = *p as c_int;
                        p = p.add(1);
                        // while (n--) *cp++ = fill;
                        loop {
                            let c: c_int = n;
                            n = n.wrapping_sub(1);
                            if php_zend_type_core::value_is_zero(c) {
                                break;
                            }
                            *cp = fill as u8;
                            cp = cp.add(1);
                        }
                    }
                    _ => {}
                }
            }
        }
        secnum += 1;
    }

    if base.add((*d).codesize) != cp {
        // Check for phase errors.
        return DASM_S_PHASE;
    }
    DASM_S_OK
}

/// Get PC label offset.
#[no_mangle]
pub unsafe extern "C" fn dasm_getpclabel(
    Dst: *mut *mut dasm_State,
    pc: c_uint,
) -> c_int {
    let d: *mut dasm_State = *Dst;
    if (pc as usize) * ::core::mem::size_of::<c_int>() < (*d).pcsize {
        let pos: c_int = *(*d).pclabels.offset(pc as isize);
        if php_zend_type_core::value_is_negative(pos) {
            return *dasm_pos2ptr(d, -pos);
        }
        if php_zend_type_core::value_is_positive(pos) {
            return -1; // Undefined.
        }
    }
    -2 // Unused or out of range.
}

// ---- dasm_actions (ir_emit_x86.h:27-1453) ----
// Transcribed by tmp/r567/gen_dasm.py from the
// DynASM-generated header; byte count and md5
// asserted in the script. Data constant, not
// compiled upstream code.
pub static dasm_actions: [u8; 29126] = [
    64,184,240,42,237,255,72,199,192,240,35,237,255,72,141,5,240,131,243,255,
    72,184,240,34,237,237,255,64,176,240,34,235,255,102,64,184,240,42,236,255,
    64,48,192,240,131,240,35,255,102,64,49,192,240,131,240,51,255,72,49,192,
    240,131,240,35,255,64,138,4,240,131,37,237,255,102,64,139,4,240,139,37,
    237,255,72,139,4,240,131,37,237,255,64,138,128,253,240,131,240,3,233,255,
    102,64,139,128,253,240,131,240,19,233,255,72,139,128,253,240,131,240,3,233,
    255,64,138,4,240,131,197,240,68,237,255,102,64,139,4,240,131,197,240,84,
    237,255,72,139,4,240,131,197,240,68,237,255,64,138,132,253,240,131,192,240,
    68,240,36,233,255,102,64,139,132,253,240,131,192,240,68,240,60,233,255,72,
    139,132,253,240,131,192,240,68,240,36,233,255,64,138,4,240,131,133,240,68,
    237,255,102,64,139,4,240,131,133,240,84,237,255,72,139,4,240,131,133,240,
    68,237,255,64,138,132,253,240,131,128,240,68,240,36,233,255,102,64,139,132,
    253,240,131,128,240,68,240,60,233,255,72,139,132,253,240,131,128,240,68,240,
    36,233,255,64,138,4,240,131,69,240,68,237,255,102,64,139,4,240,131,69,
    240,84,237,255,72,139,4,240,131,69,240,68,237,255,64,138,132,253,240,131,
    64,240,68,240,36,233,255,102,64,139,132,253,240,131,64,240,68,240,60,233,
    255,72,139,132,253,240,131,64,240,68,240,36,233,255,64,138,132,253,240,131,
    0,240,68,240,36,233,255,102,64,139,132,253,240,131,0,240,68,240,60,233,
    255,72,139,132,253,240,131,0,240,68,240,36,233,255,196,225,120,240,160,87,
    192,240,133,240,45,255,64,15,87,192,240,132,240,52,255,196,225,121,240,160,
    87,192,240,133,240,45,255,102,64,15,87,192,240,132,240,52,255,197,252,251,
    16,5,240,132,245,255,197,252,250,16,5,240,132,245,255,252,242,64,15,16,
    5,240,140,245,255,252,243,64,15,16,5,240,140,245,255,197,252,251,16,4,
    240,132,37,237,255,197,252,250,16,4,240,132,37,237,255,196,225,123,16,128,
    253,240,133,240,13,233,255,196,225,122,16,128,253,240,133,240,13,233,255,196,
    225,123,16,4,240,133,197,240,78,237,255,196,225,122,16,4,240,133,197,240,
    78,237,255,196,225,123,16,132,253,240,133,192,240,70,240,54,233,255,196,225,
    122,16,132,253,240,133,192,240,70,240,54,233,255,196,225,123,16,4,240,133,
    133,240,78,237,255,196,225,122,16,4,240,133,133,240,78,237,255,196,225,123,
    16,132,253,240,133,128,240,70,240,54,233,255,196,225,122,16,132,253,240,133,
    128,240,70,240,54,233,255,196,225,123,16,4,240,133,69,240,78,237,255,196,
    225,122,16,4,240,133,69,240,78,237,255,196,225,123,16,132,253,240,133,64,
    240,70,240,54,233,255,196,225,122,16,132,253,240,133,64,240,70,240,54,233,
    255,196,225,123,16,132,253,240,133,0,240,70,240,54,233,255,196,225,122,16,
    132,253,240,133,0,240,70,240,54,233,255,252,242,64,15,16,4,240,140,37,
    237,255,252,243,64,15,16,4,240,140,37,237,255,252,242,64,15,16,128,253,
    240,132,240,20,233,255,252,243,64,15,16,128,253,240,132,240,20,233,255,252,
    242,64,15,16,4,240,132,197,240,85,237,255,252,243,64,15,16,4,240,132,
    197,240,85,237,255,252,242,64,15,16,132,253,240,132,192,240,69,240,61,233,
    255,252,243,64,15,16,132,253,240,132,192,240,69,240,61,233,255,252,242,64,
    15,16,4,240,132,133,240,85,237,255,252,243,64,15,16,4,240,132,133,240,
    85,237,255,252,242,64,15,16,132,253,240,132,128,240,69,240,61,233,255,252,
    243,64,15,16,132,253,240,132,128,240,69,240,61,233,255,252,242,64,15,16,
    4,240,132,69,240,85,237,255,252,243,64,15,16,4,240,132,69,240,85,237,
    255,252,242,64,15,16,132,253,240,132,64,240,69,240,61,233,255,252,243,64,
    15,16,132,253,240,132,64,240,69,240,61,233,255,252,242,64,15,16,132,253,
    240,132,0,240,69,240,61,233,255,252,243,64,15,16,132,253,240,132,0,240,
    69,240,61,233,255,72,137,192,240,131,240,35,255,72,141,128,253,240,131,240,
    3,233,255,72,141,5,240,131,245,255,64,136,4,240,131,37,237,255,102,64,
    137,4,240,139,37,237,255,72,137,4,240,131,37,237,255,64,136,128,253,240,
    131,240,3,233,255,102,64,137,128,253,240,131,240,19,233,255,72,137,128,253,
    240,131,240,3,233,255,64,136,4,240,131,197,240,68,237,255,102,64,137,4,
    240,131,197,240,84,237,255,72,137,4,240,131,197,240,68,237,255,64,136,132,
    253,240,131,192,240,68,240,36,233,255,102,64,137,132,253,240,131,192,240,68,
    240,60,233,255,72,137,132,253,240,131,192,240,68,240,36,233,255,64,136,4,
    240,131,133,240,68,237,255,102,64,137,4,240,131,133,240,84,237,255,72,137,
    4,240,131,133,240,68,237,255,64,136,132,253,240,131,128,240,68,240,36,233,
    255,102,64,137,132,253,240,131,128,240,68,240,60,233,255,72,137,132,253,240,
    131,128,240,68,240,36,233,255,64,136,4,240,131,69,240,68,237,255,102,64,
    137,4,240,131,69,240,84,237,255,72,137,4,240,131,69,240,68,237,255,64,
    136,132,253,240,131,64,240,68,240,36,233,255,102,64,137,132,253,240,131,64,
    240,68,240,60,233,255,72,137,132,253,240,131,64,240,68,240,36,233,255,64,
    136,132,253,240,131,0,240,68,240,36,233,255,102,64,137,132,253,240,131,0,
    240,68,240,60,233,255,72,137,132,253,240,131,0,240,68,240,36,233,255,196,
    225,252,251,17,4,240,133,37,237,255,252,242,64,15,17,4,240,140,37,237,
    255,197,252,250,17,4,240,132,37,237,255,252,243,64,15,17,4,240,140,37,
    237,255,196,225,252,251,17,128,253,240,133,240,5,233,255,252,242,64,15,17,
    128,253,240,132,240,20,233,255,196,225,122,17,128,253,240,133,240,13,233,255,
    252,243,64,15,17,128,253,240,132,240,20,233,255,196,225,252,251,17,4,240,
    133,197,240,70,237,255,252,242,64,15,17,4,240,132,197,240,85,237,255,196,
    225,122,17,4,240,133,197,240,78,237,255,252,243,64,15,17,4,240,132,197,
    240,85,237,255,196,225,252,251,17,132,253,240,133,192,240,70,240,38,233,255,
    252,242,64,15,17,132,253,240,132,192,240,69,240,61,233,255,196,225,122,17,
    132,253,240,133,192,240,70,240,54,233,255,252,243,64,15,17,132,253,240,132,
    192,240,69,240,61,233,255,196,225,252,251,17,4,240,133,133,240,70,237,255,
    252,242,64,15,17,4,240,132,133,240,85,237,255,196,225,122,17,4,240,133,
    133,240,78,237,255,252,243,64,15,17,4,240,132,133,240,85,237,255,196,225,
    252,251,17,132,253,240,133,128,240,70,240,38,233,255,252,242,64,15,17,132,
    253,240,132,128,240,69,240,61,233,255,196,225,122,17,132,253,240,133,128,240,
    70,240,54,233,255,252,243,64,15,17,132,253,240,132,128,240,69,240,61,233,
    255,196,225,252,251,17,4,240,133,69,240,70,237,255,252,242,64,15,17,4,
    240,132,69,240,85,237,255,196,225,122,17,4,240,133,69,240,78,237,255,252,
    243,64,15,17,4,240,132,69,240,85,237,255,196,225,252,251,17,132,253,240,
    133,64,240,70,240,38,233,255,252,242,64,15,17,132,253,240,132,64,240,69,
    240,61,233,255,196,225,122,17,132,253,240,133,64,240,70,240,54,233,255,252,
    243,64,15,17,132,253,240,132,64,240,69,240,61,233,255,196,225,252,251,17,
    132,253,240,133,0,240,70,240,38,233,255,252,242,64,15,17,132,253,240,132,
    0,240,69,240,61,233,255,196,225,122,17,132,253,240,133,0,240,70,240,54,
    233,255,252,243,64,15,17,132,253,240,132,0,240,69,240,61,233,255,198,4,
    37,237,235,255,102,199,4,37,237,236,255,199,4,37,237,237,255,72,199,4,
    37,237,237,255,64,198,128,253,240,11,233,235,255,102,64,199,128,253,240,11,
    233,236,255,64,199,128,253,240,11,233,237,255,72,199,128,253,240,3,233,237,
    255,64,198,4,197,240,76,237,235,255,102,64,199,4,197,240,76,237,236,255,
    64,199,4,197,240,76,237,237,255,72,199,4,197,240,68,237,237,255,64,198,
    132,253,192,240,68,240,52,233,235,255,102,64,199,132,253,192,240,68,240,52,
    233,236,255,64,199,132,253,192,240,68,240,52,233,237,255,72,199,132,253,192,
    240,68,240,36,233,237,255,64,198,4,133,240,76,237,235,255,102,64,199,4,
    133,240,76,237,236,255,64,199,4,133,240,76,237,237,255,72,199,4,133,240,
    68,237,237,255,64,198,132,253,128,240,68,240,52,233,235,255,102,64,199,132,
    253,128,240,68,240,52,233,236,255,64,199,132,253,128,240,68,240,52,233,237,
    255,72,199,132,253,128,240,68,240,36,233,237,255,64,198,4,69,240,76,237,
    235,255,102,64,199,4,69,240,76,237,236,255,64,199,4,69,240,76,237,237,
    255,72,199,4,69,240,68,237,237,255,64,198,132,253,64,240,68,240,52,233,
    235,255,102,64,199,132,253,64,240,68,240,52,233,236,255,64,199,132,253,64,
    240,68,240,52,233,237,255,72,199,132,253,64,240,68,240,36,233,237,255,64,
    198,132,253,0,240,68,240,52,233,235,255,102,64,199,132,253,0,240,68,240,
    52,233,236,255,64,199,132,253,0,240,68,240,52,233,237,255,72,199,132,253,
    0,240,68,240,36,233,237,255,64,136,192,240,131,240,35,255,102,64,137,192,
    240,131,240,51,255,64,134,192,240,131,240,35,255,102,64,135,192,240,131,240,
    51,255,72,135,192,240,131,240,35,255,152,255,64,15,191,192,240,132,240,52,
    255,64,15,183,192,240,132,240,52,255,64,15,190,192,240,132,240,36,255,64,
    15,182,192,240,132,240,36,255,196,225,121,40,192,240,133,240,45,255,196,225,
    120,40,192,240,133,240,45,255,102,64,15,40,192,240,132,240,52,255,64,80,
    240,42,72,137,192,240,131,240,35,255,64,80,240,42,255,72,129,232,240,35,
    239,255,132,192,15,132,244,247,255,64,15,41,128,253,240,132,240,20,233,255,
    248,1,255,72,129,192,240,35,239,255,64,88,240,42,255,72,137,192,240,131,
    240,35,64,88,240,42,255,64,0,192,240,131,240,35,255,102,64,1,192,240,
    131,240,51,255,72,1,192,240,131,240,35,255,64,40,192,240,131,240,35,255,
    102,64,41,192,240,131,240,51,255,72,41,192,240,131,240,35,255,102,64,15,
    175,192,240,132,240,52,255,72,15,175,192,240,132,240,36,255,64,8,192,240,
    131,240,35,255,102,64,9,192,240,131,240,51,255,72,9,192,240,131,240,35,
    255,64,32,192,240,131,240,35,255,102,64,33,192,240,131,240,51,255,72,33,
    192,240,131,240,35,255,64,128,192,240,35,235,255,102,64,129,192,240,43,238,
    255,64,129,192,240,43,239,255,64,128,232,240,35,235,255,102,64,129,232,240,
    43,238,255,64,129,232,240,43,239,255,102,64,105,192,240,131,240,51,238,255,
    64,105,192,240,131,240,51,239,255,72,105,192,240,131,240,35,239,255,64,128,
    200,240,35,235,255,102,64,129,200,240,43,238,255,64,129,200,240,43,239,255,
    72,129,200,240,35,239,255,64,128,224,240,35,235,255,102,64,129,224,240,43,
    238,255,64,129,224,240,43,239,255,72,129,224,240,35,239,255,64,128,252,240,
    240,35,235,255,102,64,129,252,240,240,43,238,255,64,129,252,240,240,43,239,
    255,72,129,252,240,240,35,239,255,64,2,4,240,131,37,237,255,102,64,3,
    4,240,139,37,237,255,72,3,4,240,131,37,237,255,64,2,128,253,240,131,
    240,3,233,255,102,64,3,128,253,240,131,240,19,233,255,72,3,128,253,240,
    131,240,3,233,255,64,2,4,240,131,197,240,68,237,255,102,64,3,4,240,
    131,197,240,84,237,255,72,3,4,240,131,197,240,68,237,255,64,2,132,253,
    240,131,192,240,68,240,36,233,255,102,64,3,132,253,240,131,192,240,68,240,
    60,233,255,72,3,132,253,240,131,192,240,68,240,36,233,255,64,2,4,240,
    131,133,240,68,237,255,102,64,3,4,240,131,133,240,84,237,255,72,3,4,
    240,131,133,240,68,237,255,64,2,132,253,240,131,128,240,68,240,36,233,255,
    102,64,3,132,253,240,131,128,240,68,240,60,233,255,72,3,132,253,240,131,
    128,240,68,240,36,233,255,64,2,4,240,131,69,240,68,237,255,102,64,3,
    4,240,131,69,240,84,237,255,72,3,4,240,131,69,240,68,237,255,64,2,
    132,253,240,131,64,240,68,240,36,233,255,102,64,3,132,253,240,131,64,240,
    68,240,60,233,255,72,3,132,253,240,131,64,240,68,240,36,233,255,64,2,
    132,253,240,131,0,240,68,240,36,233,255,102,64,3,132,253,240,131,0,240,
    68,240,60,233,255,72,3,132,253,240,131,0,240,68,240,36,233,255,64,42,
    4,240,131,37,237,255,102,64,43,4,240,139,37,237,255,72,43,4,240,131,
    37,237,255,64,42,128,253,240,131,240,3,233,255,102,64,43,128,253,240,131,
    240,19,233,255,72,43,128,253,240,131,240,3,233,255,64,42,4,240,131,197,
    240,68,237,255,102,64,43,4,240,131,197,240,84,237,255,72,43,4,240,131,
    197,240,68,237,255,64,42,132,253,240,131,192,240,68,240,36,233,255,102,64,
    43,132,253,240,131,192,240,68,240,60,233,255,72,43,132,253,240,131,192,240,
    68,240,36,233,255,64,42,4,240,131,133,240,68,237,255,102,64,43,4,240,
    131,133,240,84,237,255,72,43,4,240,131,133,240,68,237,255,64,42,132,253,
    240,131,128,240,68,240,36,233,255,102,64,43,132,253,240,131,128,240,68,240,
    60,233,255,72,43,132,253,240,131,128,240,68,240,36,233,255,64,42,4,240,
    131,69,240,68,237,255,102,64,43,4,240,131,69,240,84,237,255,72,43,4,
    240,131,69,240,68,237,255,64,42,132,253,240,131,64,240,68,240,36,233,255,
    102,64,43,132,253,240,131,64,240,68,240,60,233,255,72,43,132,253,240,131,
    64,240,68,240,36,233,255,64,42,132,253,240,131,0,240,68,240,36,233,255,
    102,64,43,132,253,240,131,0,240,68,240,60,233,255,72,43,132,253,240,131,
    0,240,68,240,36,233,255,102,64,15,175,4,240,140,37,237,255,72,15,175,
    4,240,132,37,237,255,102,64,15,175,128,253,240,132,240,20,233,255,72,15,
    175,128,253,240,132,240,4,233,255,102,64,15,175,4,240,132,197,240,85,237,
    255,72,15,175,4,240,132,197,240,69,237,255,102,64,15,175,132,253,240,132,
    192,240,69,240,61,233,255,72,15,175,132,253,240,132,192,240,69,240,37,233,
    255,102,64,15,175,4,240,132,133,240,85,237,255,72,15,175,4,240,132,133,
    240,69,237,255,102,64,15,175,132,253,240,132,128,240,69,240,61,233,255,72,
    15,175,132,253,240,132,128,240,69,240,37,233,255,102,64,15,175,4,240,132,
    69,240,85,237,255,72,15,175,4,240,132,69,240,69,237,255,102,64,15,175,
    132,253,240,132,64,240,69,240,61,233,255,72,15,175,132,253,240,132,64,240,
    69,240,37,233,255,102,64,15,175,132,253,240,132,0,240,69,240,61,233,255,
    72,15,175,132,253,240,132,0,240,69,240,37,233,255,64,10,4,240,131,37,
    237,255,102,64,11,4,240,139,37,237,255,72,11,4,240,131,37,237,255,64,
    10,128,253,240,131,240,3,233,255,102,64,11,128,253,240,131,240,19,233,255,
    72,11,128,253,240,131,240,3,233,255,64,10,4,240,131,197,240,68,237,255,
    102,64,11,4,240,131,197,240,84,237,255,72,11,4,240,131,197,240,68,237,
    255,64,10,132,253,240,131,192,240,68,240,36,233,255,102,64,11,132,253,240,
    131,192,240,68,240,60,233,255,72,11,132,253,240,131,192,240,68,240,36,233,
    255,64,10,4,240,131,133,240,68,237,255,102,64,11,4,240,131,133,240,84,
    237,255,72,11,4,240,131,133,240,68,237,255,64,10,132,253,240,131,128,240,
    68,240,36,233,255,102,64,11,132,253,240,131,128,240,68,240,60,233,255,72,
    11,132,253,240,131,128,240,68,240,36,233,255,64,10,4,240,131,69,240,68,
    237,255,102,64,11,4,240,131,69,240,84,237,255,72,11,4,240,131,69,240,
    68,237,255,64,10,132,253,240,131,64,240,68,240,36,233,255,102,64,11,132,
    253,240,131,64,240,68,240,60,233,255,72,11,132,253,240,131,64,240,68,240,
    36,233,255,64,10,132,253,240,131,0,240,68,240,36,233,255,102,64,11,132,
    253,240,131,0,240,68,240,60,233,255,72,11,132,253,240,131,0,240,68,240,
    36,233,255,64,34,4,240,131,37,237,255,102,64,35,4,240,139,37,237,255,
    72,35,4,240,131,37,237,255,64,34,128,253,240,131,240,3,233,255,102,64,
    35,128,253,240,131,240,19,233,255,72,35,128,253,240,131,240,3,233,255,64,
    34,4,240,131,197,240,68,237,255,102,64,35,4,240,131,197,240,84,237,255,
    72,35,4,240,131,197,240,68,237,255,64,34,132,253,240,131,192,240,68,240,
    36,233,255,102,64,35,132,253,240,131,192,240,68,240,60,233,255,72,35,132,
    253,240,131,192,240,68,240,36,233,255,64,34,4,240,131,133,240,68,237,255,
    102,64,35,4,240,131,133,240,84,237,255,72,35,4,240,131,133,240,68,237,
    255,64,34,132,253,240,131,128,240,68,240,36,233,255,102,64,35,132,253,240,
    131,128,240,68,240,60,233,255,72,35,132,253,240,131,128,240,68,240,36,233,
    255,64,34,4,240,131,69,240,68,237,255,102,64,35,4,240,131,69,240,84,
    237,255,72,35,4,240,131,69,240,68,237,255,64,34,132,253,240,131,64,240,
    68,240,36,233,255,102,64,35,132,253,240,131,64,240,68,240,60,233,255,72,
    35,132,253,240,131,64,240,68,240,36,233,255,64,34,132,253,240,131,0,240,
    68,240,36,233,255,102,64,35,132,253,240,131,0,240,68,240,60,233,255,72,
    35,132,253,240,131,0,240,68,240,36,233,255,64,50,4,240,131,37,237,255,
    102,64,51,4,240,139,37,237,255,72,51,4,240,131,37,237,255,64,50,128,
    253,240,131,240,3,233,255,102,64,51,128,253,240,131,240,19,233,255,72,51,
    128,253,240,131,240,3,233,255,64,50,4,240,131,197,240,68,237,255,102,64,
    51,4,240,131,197,240,84,237,255,72,51,4,240,131,197,240,68,237,255,64,
    50,132,253,240,131,192,240,68,240,36,233,255,102,64,51,132,253,240,131,192,
    240,68,240,60,233,255,72,51,132,253,240,131,192,240,68,240,36,233,255,64,
    50,4,240,131,133,240,68,237,255,102,64,51,4,240,131,133,240,84,237,255,
    72,51,4,240,131,133,240,68,237,255,64,50,132,253,240,131,128,240,68,240,
    36,233,255,102,64,51,132,253,240,131,128,240,68,240,60,233,255,72,51,132,
    253,240,131,128,240,68,240,36,233,255,64,50,4,240,131,69,240,68,237,255,
    102,64,51,4,240,131,69,240,84,237,255,72,51,4,240,131,69,240,68,237,
    255,64,50,132,253,240,131,64,240,68,240,36,233,255,102,64,51,132,253,240,
    131,64,240,68,240,60,233,255,72,51,132,253,240,131,64,240,68,240,36,233,
    255,64,50,132,253,240,131,0,240,68,240,36,233,255,102,64,51,132,253,240,
    131,0,240,68,240,60,233,255,72,51,132,253,240,131,0,240,68,240,36,233,
    255,102,64,105,4,240,139,253,37,237,238,255,64,105,4,240,139,253,37,237,
    239,255,72,105,4,240,131,253,37,237,239,255,102,64,105,128,253,240,131,240,
    19,233,238,255,64,105,128,253,240,131,240,19,233,239,255,72,105,128,253,240,
    131,240,3,233,239,255,102,64,105,4,253,240,131,197,240,84,237,238,255,64,
    105,4,253,240,131,197,240,84,237,239,255,72,105,4,253,240,131,197,240,68,
    237,239,255,102,64,105,132,253,240,131,192,240,68,240,60,233,238,255,64,105,
    132,253,240,131,192,240,68,240,60,233,239,255,72,105,132,253,240,131,192,240,
    68,240,36,233,239,255,102,64,105,4,253,240,131,133,240,84,237,238,255,64,
    105,4,253,240,131,133,240,84,237,239,255,72,105,4,253,240,131,133,240,68,
    237,239,255,102,64,105,132,253,240,131,128,240,68,240,60,233,238,255,64,105,
    132,253,240,131,128,240,68,240,60,233,239,255,72,105,132,253,240,131,128,240,
    68,240,36,233,239,255,102,64,105,4,253,240,131,69,240,84,237,238,255,64,
    105,4,253,240,131,69,240,84,237,239,255,72,105,4,253,240,131,69,240,68,
    237,239,255,102,64,105,132,253,240,131,64,240,68,240,60,233,238,255,64,105,
    132,253,240,131,64,240,68,240,60,233,239,255,72,105,132,253,240,131,64,240,
    68,240,36,233,239,255,102,64,105,132,253,240,131,0,240,68,240,60,233,238,
    255,64,105,132,253,240,131,0,240,68,240,60,233,239,255,72,105,132,253,240,
    131,0,240,68,240,36,233,239,255,64,56,192,240,131,240,35,255,102,64,57,
    192,240,131,240,51,255,72,57,192,240,131,240,35,255,102,64,15,79,192,240,
    132,240,52,255,72,15,79,192,240,132,240,36,255,102,64,15,71,192,240,132,
    240,52,255,72,15,71,192,240,132,240,36,255,102,64,15,76,192,240,132,240,
    52,255,72,15,76,192,240,132,240,36,255,102,64,15,66,192,240,132,240,52,
    255,72,15,66,192,240,132,240,36,255,64,15,144,208,240,36,255,64,15,146,
    208,240,36,255,15,129,245,255,15,128,245,255,15,131,245,255,15,130,245,255,
    252,233,245,255,128,4,37,237,235,255,102,129,4,253,37,237,238,255,129,4,
    253,37,237,239,255,72,129,4,253,37,237,239,255,64,128,128,253,240,11,233,
    235,255,102,64,129,128,253,240,11,233,238,255,64,129,128,253,240,11,233,239,
    255,72,129,128,253,240,3,233,239,255,64,128,4,197,240,76,237,235,255,102,
    64,129,4,253,197,240,76,237,238,255,64,129,4,253,197,240,76,237,239,255,
    72,129,4,253,197,240,68,237,239,255,64,128,132,253,192,240,68,240,52,233,
    235,255,102,64,129,132,253,192,240,68,240,52,233,238,255,64,129,132,253,192,
    240,68,240,52,233,239,255,72,129,132,253,192,240,68,240,36,233,239,255,64,
    128,4,133,240,76,237,235,255,102,64,129,4,253,133,240,76,237,238,255,64,
    129,4,253,133,240,76,237,239,255,72,129,4,253,133,240,68,237,239,255,64,
    128,132,253,128,240,68,240,52,233,235,255,102,64,129,132,253,128,240,68,240,
    52,233,238,255,64,129,132,253,128,240,68,240,52,233,239,255,72,129,132,253,
    128,240,68,240,36,233,239,255,64,128,4,69,240,76,237,235,255,102,64,129,
    4,253,69,240,76,237,238,255,64,129,4,253,69,240,76,237,239,255,72,129,
    4,253,69,240,68,237,239,255,64,128,132,253,64,240,68,240,52,233,235,255,
    102,64,129,132,253,64,240,68,240,52,233,238,255,64,129,132,253,64,240,68,
    240,52,233,239,255,72,129,132,253,64,240,68,240,36,233,239,255,64,128,132,
    253,0,240,68,240,52,233,235,255,102,64,129,132,253,0,240,68,240,52,233,
    238,255,64,129,132,253,0,240,68,240,52,233,239,255,72,129,132,253,0,240,
    68,240,36,233,239,255,128,44,37,237,235,255,102,129,44,253,37,237,238,255,
    129,44,253,37,237,239,255,72,129,44,253,37,237,239,255,64,128,168,253,240,
    11,233,235,255,102,64,129,168,253,240,11,233,238,255,64,129,168,253,240,11,
    233,239,255,72,129,168,253,240,3,233,239,255,64,128,44,197,240,76,237,235,
    255,102,64,129,44,253,197,240,76,237,238,255,64,129,44,253,197,240,76,237,
    239,255,72,129,44,253,197,240,68,237,239,255,64,128,172,253,192,240,68,240,
    52,233,235,255,102,64,129,172,253,192,240,68,240,52,233,238,255,64,129,172,
    253,192,240,68,240,52,233,239,255,72,129,172,253,192,240,68,240,36,233,239,
    255,64,128,44,133,240,76,237,235,255,102,64,129,44,253,133,240,76,237,238,
    255,64,129,44,253,133,240,76,237,239,255,72,129,44,253,133,240,68,237,239,
    255,64,128,172,253,128,240,68,240,52,233,235,255,102,64,129,172,253,128,240,
    68,240,52,233,238,255,64,129,172,253,128,240,68,240,52,233,239,255,72,129,
    172,253,128,240,68,240,36,233,239,255,64,128,44,69,240,76,237,235,255,102,
    64,129,44,253,69,240,76,237,238,255,64,129,44,253,69,240,76,237,239,255,
    72,129,44,253,69,240,68,237,239,255,64,128,172,253,64,240,68,240,52,233,
    235,255,102,64,129,172,253,64,240,68,240,52,233,238,255,64,129,172,253,64,
    240,68,240,52,233,239,255,72,129,172,253,64,240,68,240,36,233,239,255,64,
    128,172,253,0,240,68,240,52,233,235,255,102,64,129,172,253,0,240,68,240,
    52,233,238,255,64,129,172,253,0,240,68,240,52,233,239,255,72,129,172,253,
    0,240,68,240,36,233,239,255,128,12,37,237,235,255,102,129,12,253,37,237,
    238,255,129,12,253,37,237,239,255,72,129,12,253,37,237,239,255,64,128,136,
    253,240,11,233,235,255,102,64,129,136,253,240,11,233,238,255,64,129,136,253,
    240,11,233,239,255,72,129,136,253,240,3,233,239,255,64,128,12,197,240,76,
    237,235,255,102,64,129,12,253,197,240,76,237,238,255,64,129,12,253,197,240,
    76,237,239,255,72,129,12,253,197,240,68,237,239,255,64,128,140,253,192,240,
    68,240,52,233,235,255,102,64,129,140,253,192,240,68,240,52,233,238,255,64,
    129,140,253,192,240,68,240,52,233,239,255,72,129,140,253,192,240,68,240,36,
    233,239,255,64,128,12,133,240,76,237,235,255,102,64,129,12,253,133,240,76,
    237,238,255,64,129,12,253,133,240,76,237,239,255,72,129,12,253,133,240,68,
    237,239,255,64,128,140,253,128,240,68,240,52,233,235,255,102,64,129,140,253,
    128,240,68,240,52,233,238,255,64,129,140,253,128,240,68,240,52,233,239,255,
    72,129,140,253,128,240,68,240,36,233,239,255,64,128,12,69,240,76,237,235,
    255,102,64,129,12,253,69,240,76,237,238,255,64,129,12,253,69,240,76,237,
    239,255,72,129,12,253,69,240,68,237,239,255,64,128,140,253,64,240,68,240,
    52,233,235,255,102,64,129,140,253,64,240,68,240,52,233,238,255,64,129,140,
    253,64,240,68,240,52,233,239,255,72,129,140,253,64,240,68,240,36,233,239,
    255,64,128,140,253,0,240,68,240,52,233,235,255,102,64,129,140,253,0,240,
    68,240,52,233,238,255,64,129,140,253,0,240,68,240,52,233,239,255,72,129,
    140,253,0,240,68,240,36,233,239,255,128,36,37,237,235,255,102,129,36,253,
    37,237,238,255,129,36,253,37,237,239,255,72,129,36,253,37,237,239,255,64,
    128,160,253,240,11,233,235,255,102,64,129,160,253,240,11,233,238,255,64,129,
    160,253,240,11,233,239,255,72,129,160,253,240,3,233,239,255,64,128,36,197,
    240,76,237,235,255,102,64,129,36,253,197,240,76,237,238,255,64,129,36,253,
    197,240,76,237,239,255,72,129,36,253,197,240,68,237,239,255,64,128,164,253,
    192,240,68,240,52,233,235,255,102,64,129,164,253,192,240,68,240,52,233,238,
    255,64,129,164,253,192,240,68,240,52,233,239,255,72,129,164,253,192,240,68,
    240,36,233,239,255,64,128,36,133,240,76,237,235,255,102,64,129,36,253,133,
    240,76,237,238,255,64,129,36,253,133,240,76,237,239,255,72,129,36,253,133,
    240,68,237,239,255,64,128,164,253,128,240,68,240,52,233,235,255,102,64,129,
    164,253,128,240,68,240,52,233,238,255,64,129,164,253,128,240,68,240,52,233,
    239,255,72,129,164,253,128,240,68,240,36,233,239,255,64,128,36,69,240,76,
    237,235,255,102,64,129,36,253,69,240,76,237,238,255,64,129,36,253,69,240,
    76,237,239,255,72,129,36,253,69,240,68,237,239,255,64,128,164,253,64,240,
    68,240,52,233,235,255,102,64,129,164,253,64,240,68,240,52,233,238,255,64,
    129,164,253,64,240,68,240,52,233,239,255,72,129,164,253,64,240,68,240,36,
    233,239,255,64,128,164,253,0,240,68,240,52,233,235,255,102,64,129,164,253,
    0,240,68,240,52,233,238,255,64,129,164,253,0,240,68,240,52,233,239,255,
    72,129,164,253,0,240,68,240,36,233,239,255,128,52,37,237,235,255,102,129,
    52,253,37,237,238,255,129,52,253,37,237,239,255,72,129,52,253,37,237,239,
    255,64,128,176,253,240,11,233,235,255,102,64,129,176,253,240,11,233,238,255,
    64,129,176,253,240,11,233,239,255,72,129,176,253,240,3,233,239,255,64,128,
    52,197,240,76,237,235,255,102,64,129,52,253,197,240,76,237,238,255,64,129,
    52,253,197,240,76,237,239,255,72,129,52,253,197,240,68,237,239,255,64,128,
    180,253,192,240,68,240,52,233,235,255,102,64,129,180,253,192,240,68,240,52,
    233,238,255,64,129,180,253,192,240,68,240,52,233,239,255,72,129,180,253,192,
    240,68,240,36,233,239,255,64,128,52,133,240,76,237,235,255,102,64,129,52,
    253,133,240,76,237,238,255,64,129,52,253,133,240,76,237,239,255,72,129,52,
    253,133,240,68,237,239,255,64,128,180,253,128,240,68,240,52,233,235,255,102,
    64,129,180,253,128,240,68,240,52,233,238,255,64,129,180,253,128,240,68,240,
    52,233,239,255,72,129,180,253,128,240,68,240,36,233,239,255,64,128,52,69,
    240,76,237,235,255,102,64,129,52,253,69,240,76,237,238,255,64,129,52,253,
    69,240,76,237,239,255,72,129,52,253,69,240,68,237,239,255,64,128,180,253,
    64,240,68,240,52,233,235,255,102,64,129,180,253,64,240,68,240,52,233,238,
    255,64,129,180,253,64,240,68,240,52,233,239,255,72,129,180,253,64,240,68,
    240,36,233,239,255,64,128,180,253,0,240,68,240,52,233,235,255,102,64,129,
    180,253,0,240,68,240,52,233,238,255,64,129,180,253,0,240,68,240,52,233,
    239,255,72,129,180,253,0,240,68,240,36,233,239,255,64,0,4,240,131,37,
    237,255,102,64,1,4,240,139,37,237,255,72,1,4,240,131,37,237,255,64,
    0,128,253,240,131,240,3,233,255,102,64,1,128,253,240,131,240,19,233,255,
    72,1,128,253,240,131,240,3,233,255,64,0,4,240,131,197,240,68,237,255,
    102,64,1,4,240,131,197,240,84,237,255,72,1,4,240,131,197,240,68,237,
    255,64,0,132,253,240,131,192,240,68,240,36,233,255,102,64,1,132,253,240,
    131,192,240,68,240,60,233,255,72,1,132,253,240,131,192,240,68,240,36,233,
    255,64,0,4,240,131,133,240,68,237,255,102,64,1,4,240,131,133,240,84,
    237,255,72,1,4,240,131,133,240,68,237,255,64,0,132,253,240,131,128,240,
    68,240,36,233,255,102,64,1,132,253,240,131,128,240,68,240,60,233,255,72,
    1,132,253,240,131,128,240,68,240,36,233,255,64,0,4,240,131,69,240,68,
    237,255,102,64,1,4,240,131,69,240,84,237,255,72,1,4,240,131,69,240,
    68,237,255,64,0,132,253,240,131,64,240,68,240,36,233,255,102,64,1,132,
    253,240,131,64,240,68,240,60,233,255,72,1,132,253,240,131,64,240,68,240,
    36,233,255,64,0,132,253,240,131,0,240,68,240,36,233,255,102,64,1,132,
    253,240,131,0,240,68,240,60,233,255,72,1,132,253,240,131,0,240,68,240,
    36,233,255,64,40,4,240,131,37,237,255,102,64,41,4,240,139,37,237,255,
    72,41,4,240,131,37,237,255,64,40,128,253,240,131,240,3,233,255,102,64,
    41,128,253,240,131,240,19,233,255,72,41,128,253,240,131,240,3,233,255,64,
    40,4,240,131,197,240,68,237,255,102,64,41,4,240,131,197,240,84,237,255,
    72,41,4,240,131,197,240,68,237,255,64,40,132,253,240,131,192,240,68,240,
    36,233,255,102,64,41,132,253,240,131,192,240,68,240,60,233,255,72,41,132,
    253,240,131,192,240,68,240,36,233,255,64,40,4,240,131,133,240,68,237,255,
    102,64,41,4,240,131,133,240,84,237,255,72,41,4,240,131,133,240,68,237,
    255,64,40,132,253,240,131,128,240,68,240,36,233,255,102,64,41,132,253,240,
    131,128,240,68,240,60,233,255,72,41,132,253,240,131,128,240,68,240,36,233,
    255,64,40,4,240,131,69,240,68,237,255,102,64,41,4,240,131,69,240,84,
    237,255,72,41,4,240,131,69,240,68,237,255,64,40,132,253,240,131,64,240,
    68,240,36,233,255,102,64,41,132,253,240,131,64,240,68,240,60,233,255,72,
    41,132,253,240,131,64,240,68,240,36,233,255,64,40,132,253,240,131,0,240,
    68,240,36,233,255,102,64,41,132,253,240,131,0,240,68,240,60,233,255,72,
    41,132,253,240,131,0,240,68,240,36,233,255,64,8,4,240,131,37,237,255,
    102,64,9,4,240,139,37,237,255,72,9,4,240,131,37,237,255,64,8,128,
    253,240,131,240,3,233,255,102,64,9,128,253,240,131,240,19,233,255,72,9,
    128,253,240,131,240,3,233,255,64,8,4,240,131,197,240,68,237,255,102,64,
    9,4,240,131,197,240,84,237,255,72,9,4,240,131,197,240,68,237,255,64,
    8,132,253,240,131,192,240,68,240,36,233,255,102,64,9,132,253,240,131,192,
    240,68,240,60,233,255,72,9,132,253,240,131,192,240,68,240,36,233,255,64,
    8,4,240,131,133,240,68,237,255,102,64,9,4,240,131,133,240,84,237,255,
    72,9,4,240,131,133,240,68,237,255,64,8,132,253,240,131,128,240,68,240,
    36,233,255,102,64,9,132,253,240,131,128,240,68,240,60,233,255,72,9,132,
    253,240,131,128,240,68,240,36,233,255,64,8,4,240,131,69,240,68,237,255,
    102,64,9,4,240,131,69,240,84,237,255,72,9,4,240,131,69,240,68,237,
    255,64,8,132,253,240,131,64,240,68,240,36,233,255,102,64,9,132,253,240,
    131,64,240,68,240,60,233,255,72,9,132,253,240,131,64,240,68,240,36,233,
    255,64,8,132,253,240,131,0,240,68,240,36,233,255,102,64,9,132,253,240,
    131,0,240,68,240,60,233,255,72,9,132,253,240,131,0,240,68,240,36,233,
    255,64,32,4,240,131,37,237,255,102,64,33,4,240,139,37,237,255,72,33,
    4,240,131,37,237,255,64,32,128,253,240,131,240,3,233,255,102,64,33,128,
    253,240,131,240,19,233,255,72,33,128,253,240,131,240,3,233,255,64,32,4,
    240,131,197,240,68,237,255,102,64,33,4,240,131,197,240,84,237,255,72,33,
    4,240,131,197,240,68,237,255,64,32,132,253,240,131,192,240,68,240,36,233,
    255,102,64,33,132,253,240,131,192,240,68,240,60,233,255,72,33,132,253,240,
    131,192,240,68,240,36,233,255,64,32,4,240,131,133,240,68,237,255,102,64,
    33,4,240,131,133,240,84,237,255,72,33,4,240,131,133,240,68,237,255,64,
    32,132,253,240,131,128,240,68,240,36,233,255,102,64,33,132,253,240,131,128,
    240,68,240,60,233,255,72,33,132,253,240,131,128,240,68,240,36,233,255,64,
    32,4,240,131,69,240,68,237,255,102,64,33,4,240,131,69,240,84,237,255,
    72,33,4,240,131,69,240,68,237,255,64,32,132,253,240,131,64,240,68,240,
    36,233,255,102,64,33,132,253,240,131,64,240,68,240,60,233,255,72,33,132,
    253,240,131,64,240,68,240,36,233,255,64,32,132,253,240,131,0,240,68,240,
    36,233,255,102,64,33,132,253,240,131,0,240,68,240,60,233,255,72,33,132,
    253,240,131,0,240,68,240,36,233,255,64,48,4,240,131,37,237,255,102,64,
    49,4,240,139,37,237,255,72,49,4,240,131,37,237,255,64,48,128,253,240,
    131,240,3,233,255,102,64,49,128,253,240,131,240,19,233,255,72,49,128,253,
    240,131,240,3,233,255,64,48,4,240,131,197,240,68,237,255,102,64,49,4,
    240,131,197,240,84,237,255,72,49,4,240,131,197,240,68,237,255,64,48,132,
    253,240,131,192,240,68,240,36,233,255,102,64,49,132,253,240,131,192,240,68,
    240,60,233,255,72,49,132,253,240,131,192,240,68,240,36,233,255,64,48,4,
    240,131,133,240,68,237,255,102,64,49,4,240,131,133,240,84,237,255,72,49,
    4,240,131,133,240,68,237,255,64,48,132,253,240,131,128,240,68,240,36,233,
    255,102,64,49,132,253,240,131,128,240,68,240,60,233,255,72,49,132,253,240,
    131,128,240,68,240,36,233,255,64,48,4,240,131,69,240,68,237,255,102,64,
    49,4,240,131,69,240,84,237,255,72,49,4,240,131,69,240,68,237,255,64,
    48,132,253,240,131,64,240,68,240,36,233,255,102,64,49,132,253,240,131,64,
    240,68,240,60,233,255,72,49,132,253,240,131,64,240,68,240,36,233,255,64,
    48,132,253,240,131,0,240,68,240,36,233,255,102,64,49,132,253,240,131,0,
    240,68,240,60,233,255,72,49,132,253,240,131,0,240,68,240,36,233,255,64,
    192,224,240,35,235,255,102,64,193,224,240,43,235,255,72,193,224,240,35,235,
    255,64,192,232,240,35,235,255,102,64,193,232,240,43,235,255,72,193,232,240,
    35,235,255,102,64,15,186,232,240,44,235,255,72,15,186,232,240,36,235,255,
    102,64,15,186,252,240,240,44,235,255,72,15,186,252,240,240,36,235,255,64,
    193,232,240,43,63,255,72,193,232,240,35,63,255,72,141,132,253,240,131,0,
    240,68,240,36,233,255,64,141,128,253,240,131,240,19,233,255,64,132,192,240,
    131,240,35,255,102,64,133,192,240,131,240,51,255,72,133,192,240,131,240,35,
    255,102,64,15,73,192,240,132,240,52,255,72,15,73,192,240,132,240,36,255,
    64,192,252,248,240,35,235,255,102,64,193,252,248,240,43,235,255,72,193,252,
    248,240,35,235,255,192,36,37,237,235,255,102,193,36,37,237,235,255,72,193,
    36,37,237,235,255,64,192,160,253,240,11,233,235,255,102,64,193,160,253,240,
    11,233,235,255,72,193,160,253,240,3,233,235,255,64,192,36,197,240,76,237,
    235,255,102,64,193,36,197,240,76,237,235,255,72,193,36,197,240,68,237,235,
    255,64,192,164,253,192,240,68,240,52,233,235,255,102,64,193,164,253,192,240,
    68,240,52,233,235,255,72,193,164,253,192,240,68,240,36,233,235,255,64,192,
    36,133,240,76,237,235,255,102,64,193,36,133,240,76,237,235,255,72,193,36,
    133,240,68,237,235,255,64,192,164,253,128,240,68,240,52,233,235,255,102,64,
    193,164,253,128,240,68,240,52,233,235,255,72,193,164,253,128,240,68,240,36,
    233,235,255,64,192,36,69,240,76,237,235,255,102,64,193,36,69,240,76,237,
    235,255,72,193,36,69,240,68,237,235,255,64,192,164,253,64,240,68,240,52,
    233,235,255,102,64,193,164,253,64,240,68,240,52,233,235,255,72,193,164,253,
    64,240,68,240,36,233,235,255,64,192,164,253,0,240,68,240,52,233,235,255,
    102,64,193,164,253,0,240,68,240,52,233,235,255,72,193,164,253,0,240,68,
    240,36,233,235,255,192,44,37,237,235,255,102,193,44,37,237,235,255,72,193,
    44,37,237,235,255,64,192,168,253,240,11,233,235,255,102,64,193,168,253,240,
    11,233,235,255,72,193,168,253,240,3,233,235,255,64,192,44,197,240,76,237,
    235,255,102,64,193,44,197,240,76,237,235,255,72,193,44,197,240,68,237,235,
    255,64,192,172,253,192,240,68,240,52,233,235,255,102,64,193,172,253,192,240,
    68,240,52,233,235,255,72,193,172,253,192,240,68,240,36,233,235,255,64,192,
    44,133,240,76,237,235,255,102,64,193,44,133,240,76,237,235,255,72,193,44,
    133,240,68,237,235,255,64,192,172,253,128,240,68,240,52,233,235,255,102,64,
    193,172,253,128,240,68,240,52,233,235,255,72,193,172,253,128,240,68,240,36,
    233,235,255,64,192,44,69,240,76,237,235,255,102,64,193,44,69,240,76,237,
    235,255,72,193,44,69,240,68,237,235,255,64,192,172,253,64,240,68,240,52,
    233,235,255,102,64,193,172,253,64,240,68,240,52,233,235,255,72,193,172,253,
    64,240,68,240,36,233,235,255,64,192,172,253,0,240,68,240,52,233,235,255,
    102,64,193,172,253,0,240,68,240,52,233,235,255,72,193,172,253,0,240,68,
    240,36,233,235,255,64,210,224,240,35,255,102,64,211,224,240,43,255,72,211,
    224,240,35,255,64,210,232,240,35,255,102,64,211,232,240,43,255,72,211,232,
    240,35,255,64,210,252,248,240,35,255,102,64,211,252,248,240,43,255,72,211,
    252,248,240,35,255,64,210,192,240,35,255,102,64,211,192,240,43,255,72,211,
    192,240,35,255,64,210,200,240,35,255,102,64,211,200,240,43,255,72,211,200,
    240,35,255,210,36,37,237,255,102,211,36,37,237,255,72,211,36,37,237,255,
    64,210,160,253,240,11,233,255,102,64,211,160,253,240,11,233,255,72,211,160,
    253,240,3,233,255,64,210,36,197,240,76,237,255,102,64,211,36,197,240,76,
    237,255,72,211,36,197,240,68,237,255,64,210,164,253,192,240,68,240,52,233,
    255,102,64,211,164,253,192,240,68,240,52,233,255,72,211,164,253,192,240,68,
    240,36,233,255,64,210,36,133,240,76,237,255,102,64,211,36,133,240,76,237,
    255,72,211,36,133,240,68,237,255,64,210,164,253,128,240,68,240,52,233,255,
    102,64,211,164,253,128,240,68,240,52,233,255,72,211,164,253,128,240,68,240,
    36,233,255,64,210,36,69,240,76,237,255,102,64,211,36,69,240,76,237,255,
    72,211,36,69,240,68,237,255,64,210,164,253,64,240,68,240,52,233,255,102,
    64,211,164,253,64,240,68,240,52,233,255,72,211,164,253,64,240,68,240,36,
    233,255,64,210,164,253,0,240,68,240,52,233,255,102,64,211,164,253,0,240,
    68,240,52,233,255,72,211,164,253,0,240,68,240,36,233,255,210,44,37,237,
    255,102,211,44,37,237,255,72,211,44,37,237,255,64,210,168,253,240,11,233,
    255,102,64,211,168,253,240,11,233,255,72,211,168,253,240,3,233,255,64,210,
    44,197,240,76,237,255,102,64,211,44,197,240,76,237,255,72,211,44,197,240,
    68,237,255,64,210,172,253,192,240,68,240,52,233,255,102,64,211,172,253,192,
    240,68,240,52,233,255,72,211,172,253,192,240,68,240,36,233,255,64,210,44,
    133,240,76,237,255,102,64,211,44,133,240,76,237,255,72,211,44,133,240,68,
    237,255,64,210,172,253,128,240,68,240,52,233,255,102,64,211,172,253,128,240,
    68,240,52,233,255,72,211,172,253,128,240,68,240,36,233,255,64,210,44,69,
    240,76,237,255,102,64,211,44,69,240,76,237,255,72,211,44,69,240,68,237,
    255,64,210,172,253,64,240,68,240,52,233,255,102,64,211,172,253,64,240,68,
    240,52,233,255,72,211,172,253,64,240,68,240,36,233,255,64,210,172,253,0,
    240,68,240,52,233,255,102,64,211,172,253,0,240,68,240,52,233,255,72,211,
    172,253,0,240,68,240,36,233,255,210,60,37,237,255,102,211,60,37,237,255,
    72,211,60,37,237,255,64,210,184,253,240,11,233,255,102,64,211,184,253,240,
    11,233,255,72,211,184,253,240,3,233,255,64,210,60,197,240,76,237,255,102,
    64,211,60,197,240,76,237,255,72,211,60,197,240,68,237,255,64,210,188,253,
    192,240,68,240,52,233,255,102,64,211,188,253,192,240,68,240,52,233,255,72,
    211,188,253,192,240,68,240,36,233,255,64,210,60,133,240,76,237,255,102,64,
    211,60,133,240,76,237,255,72,211,60,133,240,68,237,255,64,210,188,253,128,
    240,68,240,52,233,255,102,64,211,188,253,128,240,68,240,52,233,255,72,211,
    188,253,128,240,68,240,36,233,255,64,210,60,69,240,76,237,255,102,64,211,
    60,69,240,76,237,255,72,211,60,69,240,68,237,255,64,210,188,253,64,240,
    68,240,52,233,255,102,64,211,188,253,64,240,68,240,52,233,255,72,211,188,
    253,64,240,68,240,36,233,255,64,210,188,253,0,240,68,240,52,233,255,102,
    64,211,188,253,0,240,68,240,52,233,255,72,211,188,253,0,240,68,240,36,
    233,255,210,4,37,237,255,102,211,4,37,237,255,72,211,4,37,237,255,64,
    210,128,253,240,11,233,255,102,64,211,128,253,240,11,233,255,72,211,128,253,
    240,3,233,255,64,210,4,197,240,76,237,255,102,64,211,4,197,240,76,237,
    255,72,211,4,197,240,68,237,255,64,210,132,253,192,240,68,240,52,233,255,
    102,64,211,132,253,192,240,68,240,52,233,255,72,211,132,253,192,240,68,240,
    36,233,255,64,210,4,133,240,76,237,255,102,64,211,4,133,240,76,237,255,
    72,211,4,133,240,68,237,255,64,210,132,253,128,240,68,240,52,233,255,102,
    64,211,132,253,128,240,68,240,52,233,255,72,211,132,253,128,240,68,240,36,
    233,255,64,210,4,69,240,76,237,255,102,64,211,4,69,240,76,237,255,72,
    211,4,69,240,68,237,255,64,210,132,253,64,240,68,240,52,233,255,102,64,
    211,132,253,64,240,68,240,52,233,255,72,211,132,253,64,240,68,240,36,233,
    255,64,210,132,253,0,240,68,240,52,233,255,102,64,211,132,253,0,240,68,
    240,52,233,255,72,211,132,253,0,240,68,240,36,233,255,210,12,37,237,255,
    102,211,12,37,237,255,72,211,12,37,237,255,64,210,136,253,240,11,233,255,
    102,64,211,136,253,240,11,233,255,72,211,136,253,240,3,233,255,64,210,12,
    197,240,76,237,255,102,64,211,12,197,240,76,237,255,72,211,12,197,240,68,
    237,255,64,210,140,253,192,240,68,240,52,233,255,102,64,211,140,253,192,240,
    68,240,52,233,255,72,211,140,253,192,240,68,240,36,233,255,64,210,12,133,
    240,76,237,255,102,64,211,12,133,240,76,237,255,72,211,12,133,240,68,237,
    255,64,210,140,253,128,240,68,240,52,233,255,102,64,211,140,253,128,240,68,
    240,52,233,255,72,211,140,253,128,240,68,240,36,233,255,64,210,12,69,240,
    76,237,255,102,64,211,12,69,240,76,237,255,72,211,12,69,240,68,237,255,
    64,210,140,253,64,240,68,240,52,233,255,102,64,211,140,253,64,240,68,240,
    52,233,255,72,211,140,253,64,240,68,240,36,233,255,64,210,140,253,0,240,
    68,240,52,233,255,102,64,211,140,253,0,240,68,240,52,233,255,72,211,140,
    253,0,240,68,240,36,233,255,64,192,192,240,35,235,255,102,64,193,192,240,
    43,235,255,72,193,192,240,35,235,255,64,192,200,240,35,235,255,102,64,193,
    200,240,43,235,255,72,193,200,240,35,235,255,192,60,37,237,235,255,102,193,
    60,37,237,235,255,72,193,60,37,237,235,255,64,192,184,253,240,11,233,235,
    255,102,64,193,184,253,240,11,233,235,255,72,193,184,253,240,3,233,235,255,
    64,192,60,197,240,76,237,235,255,102,64,193,60,197,240,76,237,235,255,72,
    193,60,197,240,68,237,235,255,64,192,188,253,192,240,68,240,52,233,235,255,
    102,64,193,188,253,192,240,68,240,52,233,235,255,72,193,188,253,192,240,68,
    240,36,233,235,255,64,192,60,133,240,76,237,235,255,102,64,193,60,133,240,
    76,237,235,255,72,193,60,133,240,68,237,235,255,64,192,188,253,128,240,68,
    240,52,233,235,255,102,64,193,188,253,128,240,68,240,52,233,235,255,72,193,
    188,253,128,240,68,240,36,233,235,255,64,192,60,69,240,76,237,235,255,102,
    64,193,60,69,240,76,237,235,255,72,193,60,69,240,68,237,235,255,64,192,
    188,253,64,240,68,240,52,233,235,255,102,64,193,188,253,64,240,68,240,52,
    233,235,255,72,193,188,253,64,240,68,240,36,233,235,255,64,192,188,253,0,
    240,68,240,52,233,235,255,102,64,193,188,253,0,240,68,240,52,233,235,255,
    72,193,188,253,0,240,68,240,36,233,235,255,192,4,37,237,235,255,102,193,
    4,37,237,235,255,72,193,4,37,237,235,255,64,192,128,253,240,11,233,235,
    255,102,64,193,128,253,240,11,233,235,255,72,193,128,253,240,3,233,235,255,
    64,192,4,197,240,76,237,235,255,102,64,193,4,197,240,76,237,235,255,72,
    193,4,197,240,68,237,235,255,64,192,132,253,192,240,68,240,52,233,235,255,
    102,64,193,132,253,192,240,68,240,52,233,235,255,72,193,132,253,192,240,68,
    240,36,233,235,255,64,192,4,133,240,76,237,235,255,102,64,193,4,133,240,
    76,237,235,255,72,193,4,133,240,68,237,235,255,64,192,132,253,128,240,68,
    240,52,233,235,255,102,64,193,132,253,128,240,68,240,52,233,235,255,72,193,
    132,253,128,240,68,240,36,233,235,255,64,192,4,69,240,76,237,235,255,102,
    64,193,4,69,240,76,237,235,255,72,193,4,69,240,68,237,235,255,64,192,
    132,253,64,240,68,240,52,233,235,255,102,64,193,132,253,64,240,68,240,52,
    233,235,255,72,193,132,253,64,240,68,240,36,233,235,255,64,192,132,253,0,
    240,68,240,52,233,235,255,102,64,193,132,253,0,240,68,240,52,233,235,255,
    72,193,132,253,0,240,68,240,36,233,235,255,192,12,37,237,235,255,102,193,
    12,37,237,235,255,72,193,12,37,237,235,255,64,192,136,253,240,11,233,235,
    255,102,64,193,136,253,240,11,233,235,255,72,193,136,253,240,3,233,235,255,
    64,192,12,197,240,76,237,235,255,102,64,193,12,197,240,76,237,235,255,72,
    193,12,197,240,68,237,235,255,64,192,140,253,192,240,68,240,52,233,235,255,
    102,64,193,140,253,192,240,68,240,52,233,235,255,72,193,140,253,192,240,68,
    240,36,233,235,255,64,192,12,133,240,76,237,235,255,102,64,193,12,133,240,
    76,237,235,255,72,193,12,133,240,68,237,235,255,64,192,140,253,128,240,68,
    240,52,233,235,255,102,64,193,140,253,128,240,68,240,52,233,235,255,72,193,
    140,253,128,240,68,240,36,233,235,255,64,192,12,69,240,76,237,235,255,102,
    64,193,12,69,240,76,237,235,255,72,193,12,69,240,68,237,235,255,64,192,
    140,253,64,240,68,240,52,233,235,255,102,64,193,140,253,64,240,68,240,52,
    233,235,255,72,193,140,253,64,240,68,240,36,233,235,255,64,192,140,253,0,
    240,68,240,52,233,235,255,102,64,193,140,253,0,240,68,240,52,233,235,255,
    72,193,140,253,0,240,68,240,36,233,235,255,64,252,254,192,240,35,255,102,
    64,252,255,192,240,43,255,72,252,255,192,240,35,255,64,252,254,200,240,35,
    255,102,64,252,255,200,240,43,255,72,252,255,200,240,35,255,64,252,246,208,
    240,35,255,102,64,252,247,208,240,43,255,72,252,247,208,240,35,255,64,252,
    246,216,240,35,255,102,64,252,247,216,240,43,255,72,252,247,216,240,35,255,
    64,15,200,240,43,255,72,15,200,240,35,255,102,252,243,64,15,189,192,240,
    132,240,52,255,102,64,15,189,192,240,132,240,52,102,64,131,252,240,240,43,
    15,255,102,252,243,64,15,188,192,240,132,240,52,255,102,64,15,188,192,240,
    132,240,52,255,102,252,243,64,15,184,192,240,132,240,52,255,252,243,64,15,
    189,192,240,132,240,52,64,131,232,240,43,24,255,64,15,189,192,240,132,240,
    52,102,64,131,252,240,240,43,7,255,64,15,189,192,240,132,240,52,102,64,
    131,252,240,240,43,31,255,252,243,72,15,189,192,240,132,240,36,255,72,15,
    189,192,240,132,240,36,102,64,131,252,240,240,43,63,255,252,243,72,15,188,
    192,240,132,240,36,255,252,243,72,15,184,192,240,132,240,36,255,102,252,243,
    64,15,189,4,240,140,37,237,255,102,252,243,64,15,189,128,253,240,132,240,
    20,233,255,102,252,243,64,15,189,4,240,132,197,240,85,237,255,102,252,243,
    64,15,189,132,253,240,132,192,240,69,240,61,233,255,102,252,243,64,15,189,
    4,240,132,133,240,85,237,255,102,252,243,64,15,189,132,253,240,132,128,240,
    69,240,61,233,255,102,252,243,64,15,189,4,240,132,69,240,85,237,255,102,
    252,243,64,15,189,132,253,240,132,64,240,69,240,61,233,255,102,252,243,64,
    15,189,132,253,240,132,0,240,69,240,61,233,255,102,64,15,189,4,240,140,
    37,237,255,102,64,15,189,128,253,240,132,240,20,233,255,102,64,15,189,4,
    240,132,197,240,85,237,255,102,64,15,189,132,253,240,132,192,240,69,240,61,
    233,255,102,64,15,189,4,240,132,133,240,85,237,255,102,64,15,189,132,253,
    240,132,128,240,69,240,61,233,255,102,64,15,189,4,240,132,69,240,85,237,
    255,102,64,15,189,132,253,240,132,64,240,69,240,61,233,255,102,64,15,189,
    132,253,240,132,0,240,69,240,61,233,255,102,252,243,64,15,188,4,240,140,
    37,237,255,102,252,243,64,15,188,128,253,240,132,240,20,233,255,102,252,243,
    64,15,188,4,240,132,197,240,85,237,255,102,252,243,64,15,188,132,253,240,
    132,192,240,69,240,61,233,255,102,252,243,64,15,188,4,240,132,133,240,85,
    237,255,102,252,243,64,15,188,132,253,240,132,128,240,69,240,61,233,255,102,
    252,243,64,15,188,4,240,132,69,240,85,237,255,102,252,243,64,15,188,132,
    253,240,132,64,240,69,240,61,233,255,102,252,243,64,15,188,132,253,240,132,
    0,240,69,240,61,233,255,102,64,15,188,4,240,140,37,237,255,102,64,15,
    188,128,253,240,132,240,20,233,255,102,64,15,188,4,240,132,197,240,85,237,
    255,102,64,15,188,132,253,240,132,192,240,69,240,61,233,255,102,64,15,188,
    4,240,132,133,240,85,237,255,102,64,15,188,132,253,240,132,128,240,69,240,
    61,233,255,102,64,15,188,4,240,132,69,240,85,237,255,102,64,15,188,132,
    253,240,132,64,240,69,240,61,233,255,102,64,15,188,132,253,240,132,0,240,
    69,240,61,233,255,102,252,243,64,15,184,4,240,140,37,237,255,102,252,243,
    64,15,184,128,253,240,132,240,20,233,255,102,252,243,64,15,184,4,240,132,
    197,240,85,237,255,102,252,243,64,15,184,132,253,240,132,192,240,69,240,61,
    233,255,102,252,243,64,15,184,4,240,132,133,240,85,237,255,102,252,243,64,
    15,184,132,253,240,132,128,240,69,240,61,233,255,102,252,243,64,15,184,4,
    240,132,69,240,85,237,255,102,252,243,64,15,184,132,253,240,132,64,240,69,
    240,61,233,255,102,252,243,64,15,184,132,253,240,132,0,240,69,240,61,233,
    255,252,243,72,15,189,4,240,132,37,237,255,252,243,72,15,189,128,253,240,
    132,240,4,233,255,252,243,72,15,189,4,240,132,197,240,69,237,255,252,243,
    72,15,189,132,253,240,132,192,240,69,240,37,233,255,252,243,72,15,189,4,
    240,132,133,240,69,237,255,252,243,72,15,189,132,253,240,132,128,240,69,240,
    37,233,255,252,243,72,15,189,4,240,132,69,240,69,237,255,252,243,72,15,
    189,132,253,240,132,64,240,69,240,37,233,255,252,243,72,15,189,132,253,240,
    132,0,240,69,240,37,233,255,252,243,72,15,188,4,240,132,37,237,255,252,
    243,72,15,188,128,253,240,132,240,4,233,255,252,243,72,15,188,4,240,132,
    197,240,69,237,255,252,243,72,15,188,132,253,240,132,192,240,69,240,37,233,
    255,252,243,72,15,188,4,240,132,133,240,69,237,255,252,243,72,15,188,132,
    253,240,132,128,240,69,240,37,233,255,252,243,72,15,188,4,240,132,69,240,
    69,237,255,252,243,72,15,188,132,253,240,132,64,240,69,240,37,233,255,252,
    243,72,15,188,132,253,240,132,0,240,69,240,37,233,255,252,243,72,15,184,
    4,240,132,37,237,255,252,243,72,15,184,128,253,240,132,240,4,233,255,252,
    243,72,15,184,4,240,132,197,240,69,237,255,252,243,72,15,184,132,253,240,
    132,192,240,69,240,37,233,255,252,243,72,15,184,4,240,132,133,240,69,237,
    255,252,243,72,15,184,132,253,240,132,128,240,69,240,37,233,255,252,243,72,
    15,184,4,240,132,69,240,69,237,255,252,243,72,15,184,132,253,240,132,64,
    240,69,240,37,233,255,252,243,72,15,184,132,253,240,132,0,240,69,240,37,
    233,255,64,137,192,240,131,240,51,64,209,232,240,43,64,131,224,240,43,85,
    64,41,192,240,131,240,51,64,137,192,240,131,240,51,64,131,224,240,43,51,
    64,193,232,240,43,2,64,131,224,240,43,51,64,1,192,240,131,240,51,64,
    137,192,240,131,240,51,64,193,232,240,43,4,64,1,192,240,131,240,51,64,
    131,224,240,43,15,255,64,137,192,240,131,240,51,64,209,232,240,43,64,129,
    224,240,43,85,85,0,0,64,41,192,240,131,240,51,64,137,192,240,131,240,
    51,64,129,224,240,43,51,51,0,0,64,193,232,240,43,2,64,129,224,240,
    43,51,51,0,0,64,1,192,240,131,240,51,64,137,192,240,131,240,51,64,
    193,232,240,43,4,64,1,192,240,131,240,51,64,129,224,240,43,15,15,0,
    0,255,64,137,192,240,131,240,51,64,193,232,240,43,8,64,131,224,240,43,
    15,64,1,192,240,131,240,51,255,64,137,192,240,131,240,51,64,209,232,240,
    43,64,129,224,240,43,85,85,85,85,64,41,192,240,131,240,51,64,137,192,
    240,131,240,51,64,129,224,240,43,51,51,51,51,64,193,232,240,43,2,64,
    129,224,240,43,51,51,51,51,64,1,192,240,131,240,51,64,137,192,240,131,
    240,51,64,193,232,240,43,4,64,1,192,240,131,240,51,64,129,224,240,43,
    15,15,15,15,255,64,105,192,240,131,240,51,1,1,1,1,64,193,232,240,
    43,24,255,72,137,192,240,131,240,35,72,209,232,240,35,72,184,240,34,237,
    237,72,33,192,240,131,240,35,72,41,192,240,131,240,35,72,137,192,240,131,
    240,35,72,184,240,34,237,237,72,33,192,240,131,240,35,72,193,232,240,35,
    2,72,33,192,240,131,240,35,255,72,1,192,240,131,240,35,72,137,192,240,
    131,240,35,72,193,232,240,35,4,72,1,192,240,131,240,35,72,184,240,34,
    237,237,72,33,192,240,131,240,35,72,184,240,34,237,237,72,15,175,192,240,
    132,240,36,72,193,232,240,35,56,255,252,254,4,37,237,255,102,252,255,4,
    37,237,255,72,252,255,4,37,237,255,64,252,254,128,253,240,11,233,255,102,
    64,252,255,128,253,240,11,233,255,72,252,255,128,253,240,3,233,255,64,252,
    254,4,197,240,76,237,255,102,64,252,255,4,197,240,76,237,255,72,252,255,
    4,197,240,68,237,255,64,252,254,132,253,192,240,68,240,52,233,255,102,64,
    252,255,132,253,192,240,68,240,52,233,255,72,252,255,132,253,192,240,68,240,
    36,233,255,64,252,254,4,133,240,76,237,255,102,64,252,255,4,133,240,76,
    237,255,72,252,255,4,133,240,68,237,255,64,252,254,132,253,128,240,68,240,
    52,233,255,102,64,252,255,132,253,128,240,68,240,52,233,255,72,252,255,132,
    253,128,240,68,240,36,233,255,64,252,254,4,69,240,76,237,255,102,64,252,
    255,4,69,240,76,237,255,72,252,255,4,69,240,68,237,255,64,252,254,132,
    253,64,240,68,240,52,233,255,102,64,252,255,132,253,64,240,68,240,52,233,
    255,72,252,255,132,253,64,240,68,240,36,233,255,64,252,254,132,253,0,240,
    68,240,52,233,255,102,64,252,255,132,253,0,240,68,240,52,233,255,72,252,
    255,132,253,0,240,68,240,36,233,255,252,254,12,37,237,255,102,252,255,12,
    37,237,255,72,252,255,12,37,237,255,64,252,254,136,253,240,11,233,255,102,
    64,252,255,136,253,240,11,233,255,72,252,255,136,253,240,3,233,255,64,252,
    254,12,197,240,76,237,255,102,64,252,255,12,197,240,76,237,255,72,252,255,
    12,197,240,68,237,255,64,252,254,140,253,192,240,68,240,52,233,255,102,64,
    252,255,140,253,192,240,68,240,52,233,255,72,252,255,140,253,192,240,68,240,
    36,233,255,64,252,254,12,133,240,76,237,255,102,64,252,255,12,133,240,76,
    237,255,72,252,255,12,133,240,68,237,255,64,252,254,140,253,128,240,68,240,
    52,233,255,102,64,252,255,140,253,128,240,68,240,52,233,255,72,252,255,140,
    253,128,240,68,240,36,233,255,64,252,254,12,69,240,76,237,255,102,64,252,
    255,12,69,240,76,237,255,72,252,255,12,69,240,68,237,255,64,252,254,140,
    253,64,240,68,240,52,233,255,102,64,252,255,140,253,64,240,68,240,52,233,
    255,72,252,255,140,253,64,240,68,240,36,233,255,64,252,254,140,253,0,240,
    68,240,52,233,255,102,64,252,255,140,253,0,240,68,240,52,233,255,72,252,
    255,140,253,0,240,68,240,36,233,255,252,246,20,37,237,255,102,252,247,20,
    37,237,255,72,252,247,20,37,237,255,64,252,246,144,253,240,11,233,255,102,
    64,252,247,144,253,240,11,233,255,72,252,247,144,253,240,3,233,255,64,252,
    246,20,197,240,76,237,255,102,64,252,247,20,197,240,76,237,255,72,252,247,
    20,197,240,68,237,255,64,252,246,148,253,192,240,68,240,52,233,255,102,64,
    252,247,148,253,192,240,68,240,52,233,255,72,252,247,148,253,192,240,68,240,
    36,233,255,64,252,246,20,133,240,76,237,255,102,64,252,247,20,133,240,76,
    237,255,72,252,247,20,133,240,68,237,255,64,252,246,148,253,128,240,68,240,
    52,233,255,102,64,252,247,148,253,128,240,68,240,52,233,255,72,252,247,148,
    253,128,240,68,240,36,233,255,64,252,246,20,69,240,76,237,255,102,64,252,
    247,20,69,240,76,237,255,72,252,247,20,69,240,68,237,255,64,252,246,148,
    253,64,240,68,240,52,233,255,102,64,252,247,148,253,64,240,68,240,52,233,
    255,72,252,247,148,253,64,240,68,240,36,233,255,64,252,246,148,253,0,240,
    68,240,52,233,255,102,64,252,247,148,253,0,240,68,240,52,233,255,72,252,
    247,148,253,0,240,68,240,36,233,255,252,246,28,37,237,255,102,252,247,28,
    37,237,255,72,252,247,28,37,237,255,64,252,246,152,253,240,11,233,255,102,
    64,252,247,152,253,240,11,233,255,72,252,247,152,253,240,3,233,255,64,252,
    246,28,197,240,76,237,255,102,64,252,247,28,197,240,76,237,255,72,252,247,
    28,197,240,68,237,255,64,252,246,156,253,192,240,68,240,52,233,255,102,64,
    252,247,156,253,192,240,68,240,52,233,255,72,252,247,156,253,192,240,68,240,
    36,233,255,64,252,246,28,133,240,76,237,255,102,64,252,247,28,133,240,76,
    237,255,72,252,247,28,133,240,68,237,255,64,252,246,156,253,128,240,68,240,
    52,233,255,102,64,252,247,156,253,128,240,68,240,52,233,255,72,252,247,156,
    253,128,240,68,240,36,233,255,64,252,246,28,69,240,76,237,255,102,64,252,
    247,28,69,240,76,237,255,72,252,247,28,69,240,68,237,255,64,252,246,156,
    253,64,240,68,240,52,233,255,102,64,252,247,156,253,64,240,68,240,52,233,
    255,72,252,247,156,253,64,240,68,240,36,233,255,64,252,246,156,253,0,240,
    68,240,52,233,255,102,64,252,247,156,253,0,240,68,240,52,233,255,72,252,
    247,156,253,0,240,68,240,36,233,255,102,64,15,72,192,240,132,240,52,255,
    72,15,72,192,240,132,240,36,255,64,128,252,240,240,35,1,255,128,60,37,
    237,235,255,102,129,60,253,37,237,238,255,131,60,37,237,0,255,72,131,60,
    37,237,0,255,64,128,184,253,240,11,233,235,255,102,64,129,184,253,240,11,
    233,238,255,64,131,184,253,240,11,233,0,255,72,131,184,253,240,3,233,0,
    255,64,128,60,197,240,76,237,235,255,102,64,129,60,253,197,240,76,237,238,
    255,64,131,60,197,240,76,237,0,255,72,131,60,197,240,68,237,0,255,64,
    128,188,253,192,240,68,240,52,233,235,255,102,64,129,188,253,192,240,68,240,
    52,233,238,255,64,131,188,253,192,240,68,240,52,233,0,255,72,131,188,253,
    192,240,68,240,36,233,0,255,64,128,60,133,240,76,237,235,255,102,64,129,
    60,253,133,240,76,237,238,255,64,131,60,133,240,76,237,0,255,72,131,60,
    133,240,68,237,0,255,64,128,188,253,128,240,68,240,52,233,235,255,102,64,
    129,188,253,128,240,68,240,52,233,238,255,64,131,188,253,128,240,68,240,52,
    233,0,255,72,131,188,253,128,240,68,240,36,233,0,255,64,128,60,69,240,
    76,237,235,255,102,64,129,60,253,69,240,76,237,238,255,64,131,60,69,240,
    76,237,0,255,72,131,60,69,240,68,237,0,255,64,128,188,253,64,240,68,
    240,52,233,235,255,102,64,129,188,253,64,240,68,240,52,233,238,255,64,131,
    188,253,64,240,68,240,52,233,0,255,72,131,188,253,64,240,68,240,36,233,
    0,255,64,128,188,253,0,240,68,240,52,233,235,255,102,64,129,188,253,0,
    240,68,240,52,233,238,255,64,131,188,253,0,240,68,240,52,233,0,255,72,
    131,188,253,0,240,68,240,36,233,0,255,64,15,148,208,240,36,255,64,252,
    246,232,240,35,255,102,64,252,247,232,240,43,255,72,252,247,232,240,35,255,
    252,246,44,37,237,255,102,252,247,44,37,237,255,72,252,247,44,37,237,255,
    64,252,246,168,253,240,11,233,255,102,64,252,247,168,253,240,11,233,255,72,
    252,247,168,253,240,3,233,255,64,252,246,44,197,240,76,237,255,102,64,252,
    247,44,197,240,76,237,255,72,252,247,44,197,240,68,237,255,64,252,246,172,
    253,192,240,68,240,52,233,255,102,64,252,247,172,253,192,240,68,240,52,233,
    255,72,252,247,172,253,192,240,68,240,36,233,255,64,252,246,44,133,240,76,
    237,255,102,64,252,247,44,133,240,76,237,255,72,252,247,44,133,240,68,237,
    255,64,252,246,172,253,128,240,68,240,52,233,255,102,64,252,247,172,253,128,
    240,68,240,52,233,255,72,252,247,172,253,128,240,68,240,36,233,255,64,252,
    246,44,69,240,76,237,255,102,64,252,247,44,69,240,76,237,255,72,252,247,
    44,69,240,68,237,255,64,252,246,172,253,64,240,68,240,52,233,255,102,64,
    252,247,172,253,64,240,68,240,52,233,255,72,252,247,172,253,64,240,68,240,
    36,233,255,64,252,246,172,253,0,240,68,240,52,233,255,102,64,252,247,172,
    253,0,240,68,240,52,233,255,72,252,247,172,253,0,240,68,240,36,233,255,
    64,252,246,224,240,35,255,102,64,252,247,224,240,43,255,72,252,247,224,240,
    35,255,252,246,36,37,237,255,102,252,247,36,37,237,255,72,252,247,36,37,
    237,255,64,252,246,160,253,240,11,233,255,102,64,252,247,160,253,240,11,233,
    255,72,252,247,160,253,240,3,233,255,64,252,246,36,197,240,76,237,255,102,
    64,252,247,36,197,240,76,237,255,72,252,247,36,197,240,68,237,255,64,252,
    246,164,253,192,240,68,240,52,233,255,102,64,252,247,164,253,192,240,68,240,
    52,233,255,72,252,247,164,253,192,240,68,240,36,233,255,64,252,246,36,133,
    240,76,237,255,102,64,252,247,36,133,240,76,237,255,72,252,247,36,133,240,
    68,237,255,64,252,246,164,253,128,240,68,240,52,233,255,102,64,252,247,164,
    253,128,240,68,240,52,233,255,72,252,247,164,253,128,240,68,240,36,233,255,
    64,252,246,36,69,240,76,237,255,102,64,252,247,36,69,240,76,237,255,72,
    252,247,36,69,240,68,237,255,64,252,246,164,253,64,240,68,240,52,233,255,
    102,64,252,247,164,253,64,240,68,240,52,233,255,72,252,247,164,253,64,240,
    68,240,36,233,255,64,252,246,164,253,0,240,68,240,52,233,255,102,64,252,
    247,164,253,0,240,68,240,52,233,255,72,252,247,164,253,0,240,68,240,36,
    233,255,72,153,255,102,153,255,102,152,255,64,252,246,252,248,240,35,255,102,
    64,252,247,252,248,240,43,255,72,252,247,252,248,240,35,255,252,246,60,37,
    237,255,102,252,247,60,37,237,255,72,252,247,60,37,237,255,64,252,246,184,
    253,240,11,233,255,102,64,252,247,184,253,240,11,233,255,72,252,247,184,253,
    240,3,233,255,64,252,246,60,197,240,76,237,255,102,64,252,247,60,197,240,
    76,237,255,72,252,247,60,197,240,68,237,255,64,252,246,188,253,192,240,68,
    240,52,233,255,102,64,252,247,188,253,192,240,68,240,52,233,255,72,252,247,
    188,253,192,240,68,240,36,233,255,64,252,246,60,133,240,76,237,255,102,64,
    252,247,60,133,240,76,237,255,72,252,247,60,133,240,68,237,255,64,252,246,
    188,253,128,240,68,240,52,233,255,102,64,252,247,188,253,128,240,68,240,52,
    233,255,72,252,247,188,253,128,240,68,240,36,233,255,64,252,246,60,69,240,
    76,237,255,102,64,252,247,60,69,240,76,237,255,72,252,247,60,69,240,68,
    237,255,64,252,246,188,253,64,240,68,240,52,233,255,102,64,252,247,188,253,
    64,240,68,240,52,233,255,72,252,247,188,253,64,240,68,240,36,233,255,64,
    252,246,188,253,0,240,68,240,52,233,255,102,64,252,247,188,253,0,240,68,
    240,52,233,255,72,252,247,188,253,0,240,68,240,36,233,255,102,15,182,192,
    255,64,252,246,252,240,240,35,255,102,64,252,247,252,240,240,43,255,72,252,
    247,252,240,240,35,255,252,246,52,37,237,255,102,252,247,52,37,237,255,72,
    252,247,52,37,237,255,64,252,246,176,253,240,11,233,255,102,64,252,247,176,
    253,240,11,233,255,72,252,247,176,253,240,3,233,255,64,252,246,52,197,240,
    76,237,255,102,64,252,247,52,197,240,76,237,255,72,252,247,52,197,240,68,
    237,255,64,252,246,180,253,192,240,68,240,52,233,255,102,64,252,247,180,253,
    192,240,68,240,52,233,255,72,252,247,180,253,192,240,68,240,36,233,255,64,
    252,246,52,133,240,76,237,255,102,64,252,247,52,133,240,76,237,255,72,252,
    247,52,133,240,68,237,255,64,252,246,180,253,128,240,68,240,52,233,255,102,
    64,252,247,180,253,128,240,68,240,52,233,255,72,252,247,180,253,128,240,68,
    240,36,233,255,64,252,246,52,69,240,76,237,255,102,64,252,247,52,69,240,
    76,237,255,72,252,247,52,69,240,68,237,255,64,252,246,180,253,64,240,68,
    240,52,233,255,102,64,252,247,180,253,64,240,68,240,52,233,255,72,252,247,
    180,253,64,240,68,240,36,233,255,64,252,246,180,253,0,240,68,240,52,233,
    255,102,64,252,247,180,253,0,240,68,240,52,233,255,72,252,247,180,253,0,
    240,68,240,36,233,255,136,224,255,64,136,192,240,35,255,64,136,160,253,240,
    11,233,255,254,2,249,255,250,15,248,10,0,0,0,0,0,0,0,128,0,
    0,0,0,0,0,0,0,254,0,197,252,249,240,160,87,5,240,132,244,10,
    255,102,64,15,87,5,240,140,244,10,255,250,15,248,11,0,0,0,128,0,
    0,0,0,0,0,0,0,0,0,0,0,254,0,197,252,248,240,160,87,5,
    240,132,244,11,255,64,15,87,5,240,140,244,11,255,250,15,248,12,252,255,
    252,255,252,255,252,255,252,255,252,255,252,255,127,0,0,0,0,0,0,0,
    0,254,0,197,252,249,240,160,84,5,240,132,244,12,255,102,64,15,84,5,
    240,140,244,12,255,250,15,248,13,252,255,252,255,252,255,127,0,0,0,0,
    0,0,0,0,0,0,0,0,254,0,197,252,248,240,160,84,5,240,132,244,
    13,255,64,15,84,5,240,140,244,13,255,252,242,64,15,88,192,240,132,240,
    52,255,252,243,64,15,88,192,240,132,240,52,255,252,242,64,15,92,192,240,
    132,240,52,255,252,243,64,15,92,192,240,132,240,52,255,252,242,64,15,89,
    192,240,132,240,52,255,252,243,64,15,89,192,240,132,240,52,255,252,242,64,
    15,94,192,240,132,240,52,255,252,243,64,15,94,192,240,132,240,52,255,252,
    242,64,15,93,192,240,132,240,52,255,252,243,64,15,93,192,240,132,240,52,
    255,252,242,64,15,95,192,240,132,240,52,255,252,243,64,15,95,192,240,132,
    240,52,255,252,242,64,15,88,5,240,140,245,255,252,243,64,15,88,5,240,
    140,245,255,252,242,64,15,92,5,240,140,245,255,252,243,64,15,92,5,240,
    140,245,255,252,242,64,15,89,5,240,140,245,255,252,243,64,15,89,5,240,
    140,245,255,252,242,64,15,94,5,240,140,245,255,252,243,64,15,94,5,240,
    140,245,255,252,242,64,15,93,5,240,140,245,255,252,243,64,15,93,5,240,
    140,245,255,252,242,64,15,95,5,240,140,245,255,252,243,64,15,95,5,240,
    140,245,255,252,242,64,15,88,4,240,140,37,237,255,252,243,64,15,88,4,
    240,140,37,237,255,252,242,64,15,88,128,253,240,132,240,20,233,255,252,243,
    64,15,88,128,253,240,132,240,20,233,255,252,242,64,15,88,4,240,132,197,
    240,85,237,255,252,243,64,15,88,4,240,132,197,240,85,237,255,252,242,64,
    15,88,132,253,240,132,192,240,69,240,61,233,255,252,243,64,15,88,132,253,
    240,132,192,240,69,240,61,233,255,252,242,64,15,88,4,240,132,133,240,85,
    237,255,252,243,64,15,88,4,240,132,133,240,85,237,255,252,242,64,15,88,
    132,253,240,132,128,240,69,240,61,233,255,252,243,64,15,88,132,253,240,132,
    128,240,69,240,61,233,255,252,242,64,15,88,4,240,132,69,240,85,237,255,
    252,243,64,15,88,4,240,132,69,240,85,237,255,252,242,64,15,88,132,253,
    240,132,64,240,69,240,61,233,255,252,243,64,15,88,132,253,240,132,64,240,
    69,240,61,233,255,252,242,64,15,88,132,253,240,132,0,240,69,240,61,233,
    255,252,243,64,15,88,132,253,240,132,0,240,69,240,61,233,255,252,242,64,
    15,92,4,240,140,37,237,255,252,243,64,15,92,4,240,140,37,237,255,252,
    242,64,15,92,128,253,240,132,240,20,233,255,252,243,64,15,92,128,253,240,
    132,240,20,233,255,252,242,64,15,92,4,240,132,197,240,85,237,255,252,243,
    64,15,92,4,240,132,197,240,85,237,255,252,242,64,15,92,132,253,240,132,
    192,240,69,240,61,233,255,252,243,64,15,92,132,253,240,132,192,240,69,240,
    61,233,255,252,242,64,15,92,4,240,132,133,240,85,237,255,252,243,64,15,
    92,4,240,132,133,240,85,237,255,252,242,64,15,92,132,253,240,132,128,240,
    69,240,61,233,255,252,243,64,15,92,132,253,240,132,128,240,69,240,61,233,
    255,252,242,64,15,92,4,240,132,69,240,85,237,255,252,243,64,15,92,4,
    240,132,69,240,85,237,255,252,242,64,15,92,132,253,240,132,64,240,69,240,
    61,233,255,252,243,64,15,92,132,253,240,132,64,240,69,240,61,233,255,252,
    242,64,15,92,132,253,240,132,0,240,69,240,61,233,255,252,243,64,15,92,
    132,253,240,132,0,240,69,240,61,233,255,252,242,64,15,89,4,240,140,37,
    237,255,252,243,64,15,89,4,240,140,37,237,255,252,242,64,15,89,128,253,
    240,132,240,20,233,255,252,243,64,15,89,128,253,240,132,240,20,233,255,252,
    242,64,15,89,4,240,132,197,240,85,237,255,252,243,64,15,89,4,240,132,
    197,240,85,237,255,252,242,64,15,89,132,253,240,132,192,240,69,240,61,233,
    255,252,243,64,15,89,132,253,240,132,192,240,69,240,61,233,255,252,242,64,
    15,89,4,240,132,133,240,85,237,255,252,243,64,15,89,4,240,132,133,240,
    85,237,255,252,242,64,15,89,132,253,240,132,128,240,69,240,61,233,255,252,
    243,64,15,89,132,253,240,132,128,240,69,240,61,233,255,252,242,64,15,89,
    4,240,132,69,240,85,237,255,252,243,64,15,89,4,240,132,69,240,85,237,
    255,252,242,64,15,89,132,253,240,132,64,240,69,240,61,233,255,252,243,64,
    15,89,132,253,240,132,64,240,69,240,61,233,255,252,242,64,15,89,132,253,
    240,132,0,240,69,240,61,233,255,252,243,64,15,89,132,253,240,132,0,240,
    69,240,61,233,255,252,242,64,15,94,4,240,140,37,237,255,252,243,64,15,
    94,4,240,140,37,237,255,252,242,64,15,94,128,253,240,132,240,20,233,255,
    252,243,64,15,94,128,253,240,132,240,20,233,255,252,242,64,15,94,4,240,
    132,197,240,85,237,255,252,243,64,15,94,4,240,132,197,240,85,237,255,252,
    242,64,15,94,132,253,240,132,192,240,69,240,61,233,255,252,243,64,15,94,
    132,253,240,132,192,240,69,240,61,233,255,252,242,64,15,94,4,240,132,133,
    240,85,237,255,252,243,64,15,94,4,240,132,133,240,85,237,255,252,242,64,
    15,94,132,253,240,132,128,240,69,240,61,233,255,252,243,64,15,94,132,253,
    240,132,128,240,69,240,61,233,255,252,242,64,15,94,4,240,132,69,240,85,
    237,255,252,243,64,15,94,4,240,132,69,240,85,237,255,252,242,64,15,94,
    132,253,240,132,64,240,69,240,61,233,255,252,243,64,15,94,132,253,240,132,
    64,240,69,240,61,233,255,252,242,64,15,94,132,253,240,132,0,240,69,240,
    61,233,255,252,243,64,15,94,132,253,240,132,0,240,69,240,61,233,255,252,
    242,64,15,93,4,240,140,37,237,255,252,243,64,15,93,4,240,140,37,237,
    255,252,242,64,15,93,128,253,240,132,240,20,233,255,252,243,64,15,93,128,
    253,240,132,240,20,233,255,252,242,64,15,93,4,240,132,197,240,85,237,255,
    252,243,64,15,93,4,240,132,197,240,85,237,255,252,242,64,15,93,132,253,
    240,132,192,240,69,240,61,233,255,252,243,64,15,93,132,253,240,132,192,240,
    69,240,61,233,255,252,242,64,15,93,4,240,132,133,240,85,237,255,252,243,
    64,15,93,4,240,132,133,240,85,237,255,252,242,64,15,93,132,253,240,132,
    128,240,69,240,61,233,255,252,243,64,15,93,132,253,240,132,128,240,69,240,
    61,233,255,252,242,64,15,93,4,240,132,69,240,85,237,255,252,243,64,15,
    93,4,240,132,69,240,85,237,255,252,242,64,15,93,132,253,240,132,64,240,
    69,240,61,233,255,252,243,64,15,93,132,253,240,132,64,240,69,240,61,233,
    255,252,242,64,15,93,132,253,240,132,0,240,69,240,61,233,255,252,243,64,
    15,93,132,253,240,132,0,240,69,240,61,233,255,252,242,64,15,95,4,240,
    140,37,237,255,252,243,64,15,95,4,240,140,37,237,255,252,242,64,15,95,
    128,253,240,132,240,20,233,255,252,243,64,15,95,128,253,240,132,240,20,233,
    255,252,242,64,15,95,4,240,132,197,240,85,237,255,252,243,64,15,95,4,
    240,132,197,240,85,237,255,252,242,64,15,95,132,253,240,132,192,240,69,240,
    61,233,255,252,243,64,15,95,132,253,240,132,192,240,69,240,61,233,255,252,
    242,64,15,95,4,240,132,133,240,85,237,255,252,243,64,15,95,4,240,132,
    133,240,85,237,255,252,242,64,15,95,132,253,240,132,128,240,69,240,61,233,
    255,252,243,64,15,95,132,253,240,132,128,240,69,240,61,233,255,252,242,64,
    15,95,4,240,132,69,240,85,237,255,252,243,64,15,95,4,240,132,69,240,
    85,237,255,252,242,64,15,95,132,253,240,132,64,240,69,240,61,233,255,252,
    243,64,15,95,132,253,240,132,64,240,69,240,61,233,255,252,242,64,15,95,
    132,253,240,132,0,240,69,240,61,233,255,252,243,64,15,95,132,253,240,132,
    0,240,69,240,61,233,255,196,225,123,240,160,88,192,240,133,240,45,255,196,
    225,122,240,160,88,192,240,133,240,45,255,196,225,123,240,160,92,192,240,133,
    240,45,255,196,225,122,240,160,92,192,240,133,240,45,255,196,225,123,240,160,
    89,192,240,133,240,45,255,196,225,122,240,160,89,192,240,133,240,45,255,196,
    225,123,240,160,94,192,240,133,240,45,255,196,225,122,240,160,94,192,240,133,
    240,45,255,196,225,123,240,160,93,192,240,133,240,45,255,196,225,122,240,160,
    93,192,240,133,240,45,255,196,225,123,240,160,95,192,240,133,240,45,255,196,
    225,122,240,160,95,192,240,133,240,45,255,197,252,251,240,160,88,5,240,132,
    245,255,197,252,250,240,160,88,5,240,132,245,255,197,252,251,240,160,92,5,
    240,132,245,255,197,252,250,240,160,92,5,240,132,245,255,197,252,251,240,160,
    89,5,240,132,245,255,197,252,250,240,160,89,5,240,132,245,255,197,252,251,
    240,160,94,5,240,132,245,255,197,252,250,240,160,94,5,240,132,245,255,197,
    252,251,240,160,93,5,240,132,245,255,197,252,250,240,160,93,5,240,132,245,
    255,197,252,251,240,160,95,5,240,132,245,255,197,252,250,240,160,95,5,240,
    132,245,255,197,252,251,240,160,88,4,240,132,37,237,255,197,252,250,240,160,
    88,4,240,132,37,237,255,196,225,123,240,160,88,128,253,240,133,240,13,233,
    255,196,225,122,240,160,88,128,253,240,133,240,13,233,255,196,225,123,240,160,
    88,4,240,133,197,240,78,237,255,196,225,122,240,160,88,4,240,133,197,240,
    78,237,255,196,225,123,240,160,88,132,253,240,133,192,240,70,240,54,233,255,
    196,225,122,240,160,88,132,253,240,133,192,240,70,240,54,233,255,196,225,123,
    240,160,88,4,240,133,133,240,78,237,255,196,225,122,240,160,88,4,240,133,
    133,240,78,237,255,196,225,123,240,160,88,132,253,240,133,128,240,70,240,54,
    233,255,196,225,122,240,160,88,132,253,240,133,128,240,70,240,54,233,255,196,
    225,123,240,160,88,4,240,133,69,240,78,237,255,196,225,122,240,160,88,4,
    240,133,69,240,78,237,255,196,225,123,240,160,88,132,253,240,133,64,240,70,
    240,54,233,255,196,225,122,240,160,88,132,253,240,133,64,240,70,240,54,233,
    255,196,225,123,240,160,88,132,253,240,133,0,240,70,240,54,233,255,196,225,
    122,240,160,88,132,253,240,133,0,240,70,240,54,233,255,197,252,251,240,160,
    92,4,240,132,37,237,255,197,252,250,240,160,92,4,240,132,37,237,255,196,
    225,123,240,160,92,128,253,240,133,240,13,233,255,196,225,122,240,160,92,128,
    253,240,133,240,13,233,255,196,225,123,240,160,92,4,240,133,197,240,78,237,
    255,196,225,122,240,160,92,4,240,133,197,240,78,237,255,196,225,123,240,160,
    92,132,253,240,133,192,240,70,240,54,233,255,196,225,122,240,160,92,132,253,
    240,133,192,240,70,240,54,233,255,196,225,123,240,160,92,4,240,133,133,240,
    78,237,255,196,225,122,240,160,92,4,240,133,133,240,78,237,255,196,225,123,
    240,160,92,132,253,240,133,128,240,70,240,54,233,255,196,225,122,240,160,92,
    132,253,240,133,128,240,70,240,54,233,255,196,225,123,240,160,92,4,240,133,
    69,240,78,237,255,196,225,122,240,160,92,4,240,133,69,240,78,237,255,196,
    225,123,240,160,92,132,253,240,133,64,240,70,240,54,233,255,196,225,122,240,
    160,92,132,253,240,133,64,240,70,240,54,233,255,196,225,123,240,160,92,132,
    253,240,133,0,240,70,240,54,233,255,196,225,122,240,160,92,132,253,240,133,
    0,240,70,240,54,233,255,197,252,251,240,160,89,4,240,132,37,237,255,197,
    252,250,240,160,89,4,240,132,37,237,255,196,225,123,240,160,89,128,253,240,
    133,240,13,233,255,196,225,122,240,160,89,128,253,240,133,240,13,233,255,196,
    225,123,240,160,89,4,240,133,197,240,78,237,255,196,225,122,240,160,89,4,
    240,133,197,240,78,237,255,196,225,123,240,160,89,132,253,240,133,192,240,70,
    240,54,233,255,196,225,122,240,160,89,132,253,240,133,192,240,70,240,54,233,
    255,196,225,123,240,160,89,4,240,133,133,240,78,237,255,196,225,122,240,160,
    89,4,240,133,133,240,78,237,255,196,225,123,240,160,89,132,253,240,133,128,
    240,70,240,54,233,255,196,225,122,240,160,89,132,253,240,133,128,240,70,240,
    54,233,255,196,225,123,240,160,89,4,240,133,69,240,78,237,255,196,225,122,
    240,160,89,4,240,133,69,240,78,237,255,196,225,123,240,160,89,132,253,240,
    133,64,240,70,240,54,233,255,196,225,122,240,160,89,132,253,240,133,64,240,
    70,240,54,233,255,196,225,123,240,160,89,132,253,240,133,0,240,70,240,54,
    233,255,196,225,122,240,160,89,132,253,240,133,0,240,70,240,54,233,255,197,
    252,251,240,160,94,4,240,132,37,237,255,197,252,250,240,160,94,4,240,132,
    37,237,255,196,225,123,240,160,94,128,253,240,133,240,13,233,255,196,225,122,
    240,160,94,128,253,240,133,240,13,233,255,196,225,123,240,160,94,4,240,133,
    197,240,78,237,255,196,225,122,240,160,94,4,240,133,197,240,78,237,255,196,
    225,123,240,160,94,132,253,240,133,192,240,70,240,54,233,255,196,225,122,240,
    160,94,132,253,240,133,192,240,70,240,54,233,255,196,225,123,240,160,94,4,
    240,133,133,240,78,237,255,196,225,122,240,160,94,4,240,133,133,240,78,237,
    255,196,225,123,240,160,94,132,253,240,133,128,240,70,240,54,233,255,196,225,
    122,240,160,94,132,253,240,133,128,240,70,240,54,233,255,196,225,123,240,160,
    94,4,240,133,69,240,78,237,255,196,225,122,240,160,94,4,240,133,69,240,
    78,237,255,196,225,123,240,160,94,132,253,240,133,64,240,70,240,54,233,255,
    196,225,122,240,160,94,132,253,240,133,64,240,70,240,54,233,255,196,225,123,
    240,160,94,132,253,240,133,0,240,70,240,54,233,255,196,225,122,240,160,94,
    132,253,240,133,0,240,70,240,54,233,255,197,252,251,240,160,93,4,240,132,
    37,237,255,197,252,250,240,160,93,4,240,132,37,237,255,196,225,123,240,160,
    93,128,253,240,133,240,13,233,255,196,225,122,240,160,93,128,253,240,133,240,
    13,233,255,196,225,123,240,160,93,4,240,133,197,240,78,237,255,196,225,122,
    240,160,93,4,240,133,197,240,78,237,255,196,225,123,240,160,93,132,253,240,
    133,192,240,70,240,54,233,255,196,225,122,240,160,93,132,253,240,133,192,240,
    70,240,54,233,255,196,225,123,240,160,93,4,240,133,133,240,78,237,255,196,
    225,122,240,160,93,4,240,133,133,240,78,237,255,196,225,123,240,160,93,132,
    253,240,133,128,240,70,240,54,233,255,196,225,122,240,160,93,132,253,240,133,
    128,240,70,240,54,233,255,196,225,123,240,160,93,4,240,133,69,240,78,237,
    255,196,225,122,240,160,93,4,240,133,69,240,78,237,255,196,225,123,240,160,
    93,132,253,240,133,64,240,70,240,54,233,255,196,225,122,240,160,93,132,253,
    240,133,64,240,70,240,54,233,255,196,225,123,240,160,93,132,253,240,133,0,
    240,70,240,54,233,255,196,225,122,240,160,93,132,253,240,133,0,240,70,240,
    54,233,255,197,252,251,240,160,95,4,240,132,37,237,255,197,252,250,240,160,
    95,4,240,132,37,237,255,196,225,123,240,160,95,128,253,240,133,240,13,233,
    255,196,225,122,240,160,95,128,253,240,133,240,13,233,255,196,225,123,240,160,
    95,4,240,133,197,240,78,237,255,196,225,122,240,160,95,4,240,133,197,240,
    78,237,255,196,225,123,240,160,95,132,253,240,133,192,240,70,240,54,233,255,
    196,225,122,240,160,95,132,253,240,133,192,240,70,240,54,233,255,196,225,123,
    240,160,95,4,240,133,133,240,78,237,255,196,225,122,240,160,95,4,240,133,
    133,240,78,237,255,196,225,123,240,160,95,132,253,240,133,128,240,70,240,54,
    233,255,196,225,122,240,160,95,132,253,240,133,128,240,70,240,54,233,255,196,
    225,123,240,160,95,4,240,133,69,240,78,237,255,196,225,122,240,160,95,4,
    240,133,69,240,78,237,255,196,225,123,240,160,95,132,253,240,133,64,240,70,
    240,54,233,255,196,225,122,240,160,95,132,253,240,133,64,240,70,240,54,233,
    255,196,225,123,240,160,95,132,253,240,133,0,240,70,240,54,233,255,196,225,
    122,240,160,95,132,253,240,133,0,240,70,240,54,233,255,64,128,252,248,240,
    35,235,255,102,64,129,252,248,240,43,238,255,64,129,252,248,240,43,239,255,
    72,129,252,248,240,35,239,255,64,58,4,240,131,37,237,255,102,64,59,4,
    240,139,37,237,255,72,59,4,240,131,37,237,255,64,58,128,253,240,131,240,
    3,233,255,102,64,59,128,253,240,131,240,19,233,255,72,59,128,253,240,131,
    240,3,233,255,64,58,4,240,131,197,240,68,237,255,102,64,59,4,240,131,
    197,240,84,237,255,72,59,4,240,131,197,240,68,237,255,64,58,132,253,240,
    131,192,240,68,240,36,233,255,102,64,59,132,253,240,131,192,240,68,240,60,
    233,255,72,59,132,253,240,131,192,240,68,240,36,233,255,64,58,4,240,131,
    133,240,68,237,255,102,64,59,4,240,131,133,240,84,237,255,72,59,4,240,
    131,133,240,68,237,255,64,58,132,253,240,131,128,240,68,240,36,233,255,102,
    64,59,132,253,240,131,128,240,68,240,60,233,255,72,59,132,253,240,131,128,
    240,68,240,36,233,255,64,58,4,240,131,69,240,68,237,255,102,64,59,4,
    240,131,69,240,84,237,255,72,59,4,240,131,69,240,68,237,255,64,58,132,
    253,240,131,64,240,68,240,36,233,255,102,64,59,132,253,240,131,64,240,68,
    240,60,233,255,72,59,132,253,240,131,64,240,68,240,36,233,255,64,58,132,
    253,240,131,0,240,68,240,36,233,255,102,64,59,132,253,240,131,0,240,68,
    240,60,233,255,72,59,132,253,240,131,0,240,68,240,36,233,255,64,56,4,
    240,131,37,237,255,102,64,57,4,240,139,37,237,255,72,57,4,240,131,37,
    237,255,64,56,128,253,240,131,240,3,233,255,102,64,57,128,253,240,131,240,
    19,233,255,72,57,128,253,240,131,240,3,233,255,64,56,4,240,131,197,240,
    68,237,255,102,64,57,4,240,131,197,240,84,237,255,72,57,4,240,131,197,
    240,68,237,255,64,56,132,253,240,131,192,240,68,240,36,233,255,102,64,57,
    132,253,240,131,192,240,68,240,60,233,255,72,57,132,253,240,131,192,240,68,
    240,36,233,255,64,56,4,240,131,133,240,68,237,255,102,64,57,4,240,131,
    133,240,84,237,255,72,57,4,240,131,133,240,68,237,255,64,56,132,253,240,
    131,128,240,68,240,36,233,255,102,64,57,132,253,240,131,128,240,68,240,60,
    233,255,72,57,132,253,240,131,128,240,68,240,36,233,255,64,56,4,240,131,
    69,240,68,237,255,102,64,57,4,240,131,69,240,84,237,255,72,57,4,240,
    131,69,240,68,237,255,64,56,132,253,240,131,64,240,68,240,36,233,255,102,
    64,57,132,253,240,131,64,240,68,240,60,233,255,72,57,132,253,240,131,64,
    240,68,240,36,233,255,64,56,132,253,240,131,0,240,68,240,36,233,255,102,
    64,57,132,253,240,131,0,240,68,240,60,233,255,72,57,132,253,240,131,0,
    240,68,240,36,233,255,129,60,253,37,237,239,255,72,129,60,253,37,237,239,
    255,64,129,184,253,240,11,233,239,255,72,129,184,253,240,3,233,239,255,64,
    129,60,253,197,240,76,237,239,255,72,129,60,253,197,240,68,237,239,255,64,
    129,188,253,192,240,68,240,52,233,239,255,72,129,188,253,192,240,68,240,36,
    233,239,255,64,129,60,253,133,240,76,237,239,255,72,129,60,253,133,240,68,
    237,239,255,64,129,188,253,128,240,68,240,52,233,239,255,72,129,188,253,128,
    240,68,240,36,233,239,255,64,129,60,253,69,240,76,237,239,255,72,129,60,
    253,69,240,68,237,239,255,64,129,188,253,64,240,68,240,52,233,239,255,72,
    129,188,253,64,240,68,240,36,233,239,255,64,129,188,253,0,240,68,240,52,
    233,239,255,72,129,188,253,0,240,68,240,36,233,239,255,64,15,149,208,240,
    36,255,64,15,152,208,240,36,255,64,15,156,208,240,36,255,64,15,153,208,
    240,36,255,64,15,157,208,240,36,255,64,15,158,208,240,36,255,64,15,159,
    208,240,36,255,64,15,147,208,240,36,255,64,15,150,208,240,36,255,64,15,
    151,208,240,36,255,15,148,20,37,237,255,64,15,148,144,253,240,12,233,255,
    64,15,148,20,197,240,77,237,255,64,15,148,148,253,192,240,69,240,53,233,
    255,64,15,148,20,133,240,77,237,255,64,15,148,148,253,128,240,69,240,53,
    233,255,64,15,148,20,69,240,77,237,255,64,15,148,148,253,64,240,69,240,
    53,233,255,64,15,148,148,253,0,240,69,240,53,233,255,15,149,20,37,237,
    255,64,15,149,144,253,240,12,233,255,64,15,149,20,197,240,77,237,255,64,
    15,149,148,253,192,240,69,240,53,233,255,64,15,149,20,133,240,77,237,255,
    64,15,149,148,253,128,240,69,240,53,233,255,64,15,149,20,69,240,77,237,
    255,64,15,149,148,253,64,240,69,240,53,233,255,64,15,149,148,253,0,240,
    69,240,53,233,255,15,156,20,37,237,255,64,15,156,144,253,240,12,233,255,
    64,15,156,20,197,240,77,237,255,64,15,156,148,253,192,240,69,240,53,233,
    255,64,15,156,20,133,240,77,237,255,64,15,156,148,253,128,240,69,240,53,
    233,255,64,15,156,20,69,240,77,237,255,64,15,156,148,253,64,240,69,240,
    53,233,255,64,15,156,148,253,0,240,69,240,53,233,255,15,157,20,37,237,
    255,64,15,157,144,253,240,12,233,255,64,15,157,20,197,240,77,237,255,64,
    15,157,148,253,192,240,69,240,53,233,255,64,15,157,20,133,240,77,237,255,
    64,15,157,148,253,128,240,69,240,53,233,255,64,15,157,20,69,240,77,237,
    255,64,15,157,148,253,64,240,69,240,53,233,255,64,15,157,148,253,0,240,
    69,240,53,233,255,15,158,20,37,237,255,64,15,158,144,253,240,12,233,255,
    64,15,158,20,197,240,77,237,255,64,15,158,148,253,192,240,69,240,53,233,
    255,64,15,158,20,133,240,77,237,255,64,15,158,148,253,128,240,69,240,53,
    233,255,64,15,158,20,69,240,77,237,255,64,15,158,148,253,64,240,69,240,
    53,233,255,64,15,158,148,253,0,240,69,240,53,233,255,15,159,20,37,237,
    255,64,15,159,144,253,240,12,233,255,64,15,159,20,197,240,77,237,255,64,
    15,159,148,253,192,240,69,240,53,233,255,64,15,159,20,133,240,77,237,255,
    64,15,159,148,253,128,240,69,240,53,233,255,64,15,159,20,69,240,77,237,
    255,64,15,159,148,253,64,240,69,240,53,233,255,64,15,159,148,253,0,240,
    69,240,53,233,255,15,146,20,37,237,255,64,15,146,144,253,240,12,233,255,
    64,15,146,20,197,240,77,237,255,64,15,146,148,253,192,240,69,240,53,233,
    255,64,15,146,20,133,240,77,237,255,64,15,146,148,253,128,240,69,240,53,
    233,255,64,15,146,20,69,240,77,237,255,64,15,146,148,253,64,240,69,240,
    53,233,255,64,15,146,148,253,0,240,69,240,53,233,255,15,147,20,37,237,
    255,64,15,147,144,253,240,12,233,255,64,15,147,20,197,240,77,237,255,64,
    15,147,148,253,192,240,69,240,53,233,255,64,15,147,20,133,240,77,237,255,
    64,15,147,148,253,128,240,69,240,53,233,255,64,15,147,20,69,240,77,237,
    255,64,15,147,148,253,64,240,69,240,53,233,255,64,15,147,148,253,0,240,
    69,240,53,233,255,15,150,20,37,237,255,64,15,150,144,253,240,12,233,255,
    64,15,150,20,197,240,77,237,255,64,15,150,148,253,192,240,69,240,53,233,
    255,64,15,150,20,133,240,77,237,255,64,15,150,148,253,128,240,69,240,53,
    233,255,64,15,150,20,69,240,77,237,255,64,15,150,148,253,64,240,69,240,
    53,233,255,64,15,150,148,253,0,240,69,240,53,233,255,15,151,20,37,237,
    255,64,15,151,144,253,240,12,233,255,64,15,151,20,197,240,77,237,255,64,
    15,151,148,253,192,240,69,240,53,233,255,64,15,151,20,133,240,77,237,255,
    64,15,151,148,253,128,240,69,240,53,233,255,64,15,151,20,69,240,77,237,
    255,64,15,151,148,253,64,240,69,240,53,233,255,64,15,151,148,253,0,240,
    69,240,53,233,255,64,184,240,42,1,0,0,0,255,72,199,192,240,35,1,
    0,0,0,255,132,228,255,132,252,255,255,132,252,237,255,132,252,246,255,64,
    252,246,192,240,35,235,255,102,64,252,247,192,240,43,236,255,64,252,247,192,
    240,43,237,255,72,252,247,192,240,35,237,255,64,132,4,240,131,37,237,255,
    102,64,133,4,240,139,37,237,255,72,133,4,240,131,37,237,255,64,132,128,
    253,240,131,240,3,233,255,102,64,133,128,253,240,131,240,19,233,255,72,133,
    128,253,240,131,240,3,233,255,64,132,4,240,131,197,240,68,237,255,102,64,
    133,4,240,131,197,240,84,237,255,72,133,4,240,131,197,240,68,237,255,64,
    132,132,253,240,131,192,240,68,240,36,233,255,102,64,133,132,253,240,131,192,
    240,68,240,60,233,255,72,133,132,253,240,131,192,240,68,240,36,233,255,64,
    132,4,240,131,133,240,68,237,255,102,64,133,4,240,131,133,240,84,237,255,
    72,133,4,240,131,133,240,68,237,255,64,132,132,253,240,131,128,240,68,240,
    36,233,255,102,64,133,132,253,240,131,128,240,68,240,60,233,255,72,133,132,
    253,240,131,128,240,68,240,36,233,255,64,132,4,240,131,69,240,68,237,255,
    102,64,133,4,240,131,69,240,84,237,255,72,133,4,240,131,69,240,68,237,
    255,64,132,132,253,240,131,64,240,68,240,36,233,255,102,64,133,132,253,240,
    131,64,240,68,240,60,233,255,72,133,132,253,240,131,64,240,68,240,36,233,
    255,64,132,132,253,240,131,0,240,68,240,36,233,255,102,64,133,132,253,240,
    131,0,240,68,240,60,233,255,72,133,132,253,240,131,0,240,68,240,36,233,
    255,252,246,4,37,237,235,255,102,252,247,4,37,237,236,255,252,247,4,37,
    237,237,255,72,252,247,4,37,237,237,255,64,252,246,128,253,240,11,233,235,
    255,102,64,252,247,128,253,240,11,233,236,255,64,252,247,128,253,240,11,233,
    237,255,72,252,247,128,253,240,3,233,237,255,64,252,246,4,197,240,76,237,
    235,255,102,64,252,247,4,197,240,76,237,236,255,64,252,247,4,197,240,76,
    237,237,255,72,252,247,4,197,240,68,237,237,255,64,252,246,132,253,192,240,
    68,240,52,233,235,255,102,64,252,247,132,253,192,240,68,240,52,233,236,255,
    64,252,247,132,253,192,240,68,240,52,233,237,255,72,252,247,132,253,192,240,
    68,240,36,233,237,255,64,252,246,4,133,240,76,237,235,255,102,64,252,247,
    4,133,240,76,237,236,255,64,252,247,4,133,240,76,237,237,255,72,252,247,
    4,133,240,68,237,237,255,64,252,246,132,253,128,240,68,240,52,233,235,255,
    102,64,252,247,132,253,128,240,68,240,52,233,236,255,64,252,247,132,253,128,
    240,68,240,52,233,237,255,72,252,247,132,253,128,240,68,240,36,233,237,255,
    64,252,246,4,69,240,76,237,235,255,102,64,252,247,4,69,240,76,237,236,
    255,64,252,247,4,69,240,76,237,237,255,72,252,247,4,69,240,68,237,237,
    255,64,252,246,132,253,64,240,68,240,52,233,235,255,102,64,252,247,132,253,
    64,240,68,240,52,233,236,255,64,252,247,132,253,64,240,68,240,52,233,237,
    255,72,252,247,132,253,64,240,68,240,36,233,237,255,64,252,246,132,253,0,
    240,68,240,52,233,235,255,102,64,252,247,132,253,0,240,68,240,52,233,236,
    255,64,252,247,132,253,0,240,68,240,52,233,237,255,72,252,247,132,253,0,
    240,68,240,36,233,237,255,196,225,121,46,192,240,133,240,45,255,196,225,120,
    46,192,240,133,240,45,255,102,64,15,46,192,240,132,240,52,255,197,252,249,
    46,5,240,132,245,255,197,252,248,46,5,240,132,245,255,102,64,15,46,5,
    240,140,245,255,197,252,249,46,4,240,132,37,237,255,197,252,248,46,4,240,
    132,37,237,255,196,225,121,46,128,253,240,133,240,13,233,255,196,225,120,46,
    128,253,240,133,240,13,233,255,196,225,121,46,4,240,133,197,240,78,237,255,
    196,225,120,46,4,240,133,197,240,78,237,255,196,225,121,46,132,253,240,133,
    192,240,70,240,54,233,255,196,225,120,46,132,253,240,133,192,240,70,240,54,
    233,255,196,225,121,46,4,240,133,133,240,78,237,255,196,225,120,46,4,240,
    133,133,240,78,237,255,196,225,121,46,132,253,240,133,128,240,70,240,54,233,
    255,196,225,120,46,132,253,240,133,128,240,70,240,54,233,255,196,225,121,46,
    4,240,133,69,240,78,237,255,196,225,120,46,4,240,133,69,240,78,237,255,
    196,225,121,46,132,253,240,133,64,240,70,240,54,233,255,196,225,120,46,132,
    253,240,133,64,240,70,240,54,233,255,196,225,121,46,132,253,240,133,0,240,
    70,240,54,233,255,196,225,120,46,132,253,240,133,0,240,70,240,54,233,255,
    102,64,15,46,4,240,140,37,237,255,102,64,15,46,128,253,240,132,240,20,
    233,255,102,64,15,46,4,240,132,197,240,85,237,255,102,64,15,46,132,253,
    240,132,192,240,69,240,61,233,255,102,64,15,46,4,240,132,133,240,85,237,
    255,102,64,15,46,132,253,240,132,128,240,69,240,61,233,255,102,64,15,46,
    4,240,132,69,240,85,237,255,102,64,15,46,132,253,240,132,64,240,69,240,
    61,233,255,102,64,15,46,132,253,240,132,0,240,69,240,61,233,255,64,15,
    155,208,240,36,64,184,240,42,0,0,0,0,64,15,69,192,240,132,240,52,
    255,64,15,154,208,240,36,64,184,240,42,1,0,0,0,64,15,69,192,240,
    132,240,52,255,64,15,155,208,240,36,64,184,240,42,0,0,0,0,64,15,
    67,192,240,132,240,52,255,64,15,155,208,240,36,64,184,240,42,0,0,0,
    0,64,15,71,192,240,132,240,52,255,64,15,154,208,240,36,64,184,240,42,
    1,0,0,0,64,15,67,192,240,132,240,52,255,64,15,154,208,240,36,64,
    184,240,42,1,0,0,0,64,15,71,192,240,132,240,52,255,64,15,155,208,
    240,36,255,64,15,154,208,240,36,255,15,132,245,255,15,133,245,255,15,136,
    245,255,15,140,245,255,15,137,245,255,15,141,245,255,15,142,245,255,15,143,
    245,255,15,134,245,255,15,135,245,255,15,138,244,247,15,132,245,248,1,255,
    15,138,245,15,132,245,255,15,133,245,15,138,245,255,15,138,244,247,15,130,
    245,248,1,255,15,138,245,15,130,245,255,15,138,244,247,15,134,245,248,1,
    255,15,138,245,15,134,245,255,15,138,245,15,131,245,255,15,138,245,15,135,
    245,255,15,139,245,255,102,64,15,69,192,240,132,240,52,255,72,15,69,192,
    240,132,240,36,255,102,64,15,68,192,240,132,240,52,255,72,15,68,192,240,
    132,240,36,255,15,132,244,248,255,250,15,248,14,0,0,0,0,0,0,0,
    0,254,0,197,252,249,46,5,240,132,244,14,255,197,252,248,46,5,240,132,
    244,14,255,102,64,15,46,5,240,140,244,14,255,15,138,244,247,15,132,244,
    248,248,1,255,252,233,244,249,248,2,255,248,3,255,15,133,244,248,248,1,
    255,102,64,15,77,192,240,132,240,52,255,72,15,77,192,240,132,240,36,255,
    102,64,15,78,192,240,132,240,52,255,72,15,78,192,240,132,240,36,255,102,
    64,15,67,192,240,132,240,52,255,72,15,67,192,240,132,240,36,255,102,64,
    15,70,192,240,132,240,52,255,72,15,70,192,240,132,240,36,255,15,133,244,
    248,255,15,141,244,248,255,15,140,244,248,255,15,143,244,248,255,15,142,244,
    248,255,15,131,244,248,255,15,130,244,248,255,15,135,244,248,255,15,134,244,
    248,255,15,133,244,248,15,138,244,248,255,15,138,244,247,15,132,244,248,255,
    15,138,244,248,15,131,244,248,255,15,138,244,248,15,135,244,248,255,15,138,
    244,247,15,130,244,248,255,15,138,244,247,15,134,244,248,255,15,139,244,248,
    255,194,236,255,195,255,217,252,238,255,217,232,255,221,5,245,255,217,5,245,
    255,64,221,128,253,240,11,233,255,64,217,128,253,240,11,233,255,102,64,15,
    190,192,240,132,240,36,255,72,15,190,192,240,132,240,36,255,72,15,191,192,
    240,132,240,36,255,72,152,255,72,99,192,240,131,240,35,255,102,64,15,190,
    4,240,140,37,237,255,102,64,15,190,128,253,240,132,240,20,233,255,102,64,
    15,190,4,240,132,197,240,85,237,255,102,64,15,190,132,253,240,132,192,240,
    69,240,61,233,255,102,64,15,190,4,240,132,133,240,85,237,255,102,64,15,
    190,132,253,240,132,128,240,69,240,61,233,255,102,64,15,190,4,240,132,69,
    240,85,237,255,102,64,15,190,132,253,240,132,64,240,69,240,61,233,255,102,
    64,15,190,132,253,240,132,0,240,69,240,61,233,255,72,15,190,4,240,132,
    37,237,255,72,15,190,128,253,240,132,240,4,233,255,72,15,190,4,240,132,
    197,240,69,237,255,72,15,190,132,253,240,132,192,240,69,240,37,233,255,72,
    15,190,4,240,132,133,240,69,237,255,72,15,190,132,253,240,132,128,240,69,
    240,37,233,255,72,15,190,4,240,132,69,240,69,237,255,72,15,190,132,253,
    240,132,64,240,69,240,37,233,255,72,15,190,132,253,240,132,0,240,69,240,
    37,233,255,64,15,191,4,240,140,37,237,255,64,15,191,128,253,240,132,240,
    20,233,255,64,15,191,4,240,132,197,240,85,237,255,64,15,191,132,253,240,
    132,192,240,69,240,61,233,255,64,15,191,4,240,132,133,240,85,237,255,64,
    15,191,132,253,240,132,128,240,69,240,61,233,255,64,15,191,4,240,132,69,
    240,85,237,255,64,15,191,132,253,240,132,64,240,69,240,61,233,255,64,15,
    191,132,253,240,132,0,240,69,240,61,233,255,72,15,191,4,240,132,37,237,
    255,72,15,191,128,253,240,132,240,4,233,255,72,15,191,4,240,132,197,240,
    69,237,255,72,15,191,132,253,240,132,192,240,69,240,37,233,255,72,15,191,
    4,240,132,133,240,69,237,255,72,15,191,132,253,240,132,128,240,69,240,37,
    233,255,72,15,191,4,240,132,69,240,69,237,255,72,15,191,132,253,240,132,
    64,240,69,240,37,233,255,72,15,191,132,253,240,132,0,240,69,240,37,233,
    255,72,99,4,240,131,37,237,255,72,99,128,253,240,131,240,3,233,255,72,
    99,4,240,131,197,240,68,237,255,72,99,132,253,240,131,192,240,68,240,36,
    233,255,72,99,4,240,131,133,240,68,237,255,72,99,132,253,240,131,128,240,
    68,240,36,233,255,72,99,4,240,131,69,240,68,237,255,72,99,132,253,240,
    131,64,240,68,240,36,233,255,72,99,132,253,240,131,0,240,68,240,36,233,
    255,102,64,15,182,192,240,132,240,36,255,72,15,182,192,240,132,240,36,255,
    72,15,183,192,240,132,240,36,255,102,64,15,182,4,240,140,37,237,255,102,
    64,15,182,128,253,240,132,240,20,233,255,102,64,15,182,4,240,132,197,240,
    85,237,255,102,64,15,182,132,253,240,132,192,240,69,240,61,233,255,102,64,
    15,182,4,240,132,133,240,85,237,255,102,64,15,182,132,253,240,132,128,240,
    69,240,61,233,255,102,64,15,182,4,240,132,69,240,85,237,255,102,64,15,
    182,132,253,240,132,64,240,69,240,61,233,255,102,64,15,182,132,253,240,132,
    0,240,69,240,61,233,255,72,15,182,4,240,132,37,237,255,72,15,182,128,
    253,240,132,240,4,233,255,72,15,182,4,240,132,197,240,69,237,255,72,15,
    182,132,253,240,132,192,240,69,240,37,233,255,72,15,182,4,240,132,133,240,
    69,237,255,72,15,182,132,253,240,132,128,240,69,240,37,233,255,72,15,182,
    4,240,132,69,240,69,237,255,72,15,182,132,253,240,132,64,240,69,240,37,
    233,255,72,15,182,132,253,240,132,0,240,69,240,37,233,255,64,15,183,4,
    240,140,37,237,255,64,15,183,128,253,240,132,240,20,233,255,64,15,183,4,
    240,132,197,240,85,237,255,64,15,183,132,253,240,132,192,240,69,240,61,233,
    255,64,15,183,4,240,132,133,240,85,237,255,64,15,183,132,253,240,132,128,
    240,69,240,61,233,255,64,15,183,4,240,132,69,240,85,237,255,64,15,183,
    132,253,240,132,64,240,69,240,61,233,255,64,15,183,132,253,240,132,0,240,
    69,240,61,233,255,72,15,183,4,240,132,37,237,255,72,15,183,128,253,240,
    132,240,4,233,255,72,15,183,4,240,132,197,240,69,237,255,72,15,183,132,
    253,240,132,192,240,69,240,37,233,255,72,15,183,4,240,132,133,240,69,237,
    255,72,15,183,132,253,240,132,128,240,69,240,37,233,255,72,15,183,4,240,
    132,69,240,69,237,255,72,15,183,132,253,240,132,64,240,69,240,37,233,255,
    72,15,183,132,253,240,132,0,240,69,240,37,233,255,64,128,224,240,35,252,
    255,255,196,225,252,249,126,192,240,133,240,37,255,102,72,15,126,192,240,132,
    240,36,255,196,225,121,126,192,240,133,240,45,255,102,64,15,126,192,240,132,
    240,52,255,196,225,252,249,110,192,240,133,240,37,255,102,72,15,110,192,240,
    132,240,36,255,196,225,121,110,192,240,133,240,45,255,102,64,15,110,192,240,
    132,240,52,255,64,129,192,240,43,0,0,0,128,255,64,141,128,240,131,240,
    19,0,0,0,128,255,72,133,192,240,131,240,35,15,136,244,247,254,1,72,
    209,232,240,35,72,131,208,240,35,0,255,196,225,120,240,160,87,192,240,133,
    240,45,196,225,252,251,240,160,42,192,240,133,240,37,196,225,123,240,160,88,
    192,240,133,240,45,255,102,64,15,252,239,192,240,132,240,52,252,242,72,15,
    42,192,240,132,240,36,252,242,64,15,88,192,240,132,240,52,255,196,225,120,
    240,160,87,192,240,133,240,45,196,225,252,250,240,160,42,192,240,133,240,37,
    196,225,122,240,160,88,192,240,133,240,45,255,102,64,15,252,239,192,240,132,
    240,52,252,243,72,15,42,192,240,132,240,36,252,243,64,15,88,192,240,132,
    240,52,255,252,233,244,248,254,0,196,225,120,240,160,87,192,240,133,240,45,
    196,225,123,240,160,42,192,240,133,240,45,255,102,64,15,252,239,192,240,132,
    240,52,252,242,64,15,42,192,240,132,240,52,255,196,225,120,240,160,87,192,
    240,133,240,45,196,225,122,240,160,42,192,240,133,240,45,255,102,64,15,252,
    239,192,240,132,240,52,252,243,64,15,42,192,240,132,240,52,255,196,225,120,
    240,160,87,192,240,133,240,45,196,225,252,251,240,160,42,192,240,133,240,37,
    255,102,64,15,252,239,192,240,132,240,52,252,242,72,15,42,192,240,132,240,
    36,255,196,225,120,240,160,87,192,240,133,240,45,196,225,252,250,240,160,42,
    192,240,133,240,37,255,102,64,15,252,239,192,240,132,240,52,252,243,72,15,
    42,192,240,132,240,36,255,250,7,248,15,0,0,0,0,237,254,0,197,252,
    251,240,160,88,5,240,132,244,15,255,252,242,64,15,88,5,240,140,244,15,
    255,250,3,248,16,237,254,0,197,252,250,240,160,88,5,240,132,244,16,255,
    252,243,64,15,88,5,240,140,244,16,255,197,252,251,240,160,42,4,240,132,
    37,237,255,196,225,123,240,160,42,128,253,240,133,240,13,233,255,196,225,123,
    240,160,42,4,240,133,197,240,78,237,255,196,225,123,240,160,42,132,253,240,
    133,192,240,70,240,54,233,255,196,225,123,240,160,42,4,240,133,133,240,78,
    237,255,196,225,123,240,160,42,132,253,240,133,128,240,70,240,54,233,255,196,
    225,123,240,160,42,4,240,133,69,240,78,237,255,196,225,123,240,160,42,132,
    253,240,133,64,240,70,240,54,233,255,196,225,123,240,160,42,132,253,240,133,
    0,240,70,240,54,233,255,102,64,15,252,239,192,240,132,240,52,255,252,242,
    64,15,42,4,240,140,37,237,255,252,242,64,15,42,128,253,240,132,240,20,
    233,255,252,242,64,15,42,4,240,132,197,240,85,237,255,252,242,64,15,42,
    132,253,240,132,192,240,69,240,61,233,255,252,242,64,15,42,4,240,132,133,
    240,85,237,255,252,242,64,15,42,132,253,240,132,128,240,69,240,61,233,255,
    252,242,64,15,42,4,240,132,69,240,85,237,255,252,242,64,15,42,132,253,
    240,132,64,240,69,240,61,233,255,252,242,64,15,42,132,253,240,132,0,240,
    69,240,61,233,255,197,252,250,240,160,42,4,240,132,37,237,255,196,225,122,
    240,160,42,128,253,240,133,240,13,233,255,196,225,122,240,160,42,4,240,133,
    197,240,78,237,255,196,225,122,240,160,42,132,253,240,133,192,240,70,240,54,
    233,255,196,225,122,240,160,42,4,240,133,133,240,78,237,255,196,225,122,240,
    160,42,132,253,240,133,128,240,70,240,54,233,255,196,225,122,240,160,42,4,
    240,133,69,240,78,237,255,196,225,122,240,160,42,132,253,240,133,64,240,70,
    240,54,233,255,196,225,122,240,160,42,132,253,240,133,0,240,70,240,54,233,
    255,252,243,64,15,42,4,240,140,37,237,255,252,243,64,15,42,128,253,240,
    132,240,20,233,255,252,243,64,15,42,4,240,132,197,240,85,237,255,252,243,
    64,15,42,132,253,240,132,192,240,69,240,61,233,255,252,243,64,15,42,4,
    240,132,133,240,85,237,255,252,243,64,15,42,132,253,240,132,128,240,69,240,
    61,233,255,252,243,64,15,42,4,240,132,69,240,85,237,255,252,243,64,15,
    42,132,253,240,132,64,240,69,240,61,233,255,252,243,64,15,42,132,253,240,
    132,0,240,69,240,61,233,255,196,225,252,251,240,160,42,4,240,133,37,237,
    255,196,225,252,251,240,160,42,128,253,240,133,240,5,233,255,196,225,252,251,
    240,160,42,4,240,133,197,240,70,237,255,196,225,252,251,240,160,42,132,253,
    240,133,192,240,70,240,38,233,255,196,225,252,251,240,160,42,4,240,133,133,
    240,70,237,255,196,225,252,251,240,160,42,132,253,240,133,128,240,70,240,38,
    233,255,196,225,252,251,240,160,42,4,240,133,69,240,70,237,255,196,225,252,
    251,240,160,42,132,253,240,133,64,240,70,240,38,233,255,196,225,252,251,240,
    160,42,132,253,240,133,0,240,70,240,38,233,255,252,242,72,15,42,4,240,
    132,37,237,255,252,242,72,15,42,128,253,240,132,240,4,233,255,252,242,72,
    15,42,4,240,132,197,240,69,237,255,252,242,72,15,42,132,253,240,132,192,
    240,69,240,37,233,255,252,242,72,15,42,4,240,132,133,240,69,237,255,252,
    242,72,15,42,132,253,240,132,128,240,69,240,37,233,255,252,242,72,15,42,
    4,240,132,69,240,69,237,255,252,242,72,15,42,132,253,240,132,64,240,69,
    240,37,233,255,252,242,72,15,42,132,253,240,132,0,240,69,240,37,233,255,
    196,225,252,250,240,160,42,4,240,133,37,237,255,196,225,252,250,240,160,42,
    128,253,240,133,240,5,233,255,196,225,252,250,240,160,42,4,240,133,197,240,
    70,237,255,196,225,252,250,240,160,42,132,253,240,133,192,240,70,240,38,233,
    255,196,225,252,250,240,160,42,4,240,133,133,240,70,237,255,196,225,252,250,
    240,160,42,132,253,240,133,128,240,70,240,38,233,255,196,225,252,250,240,160,
    42,4,240,133,69,240,70,237,255,196,225,252,250,240,160,42,132,253,240,133,
    64,240,70,240,38,233,255,196,225,252,250,240,160,42,132,253,240,133,0,240,
    70,240,38,233,255,252,243,72,15,42,4,240,132,37,237,255,252,243,72,15,
    42,128,253,240,132,240,4,233,255,252,243,72,15,42,4,240,132,197,240,69,
    237,255,252,243,72,15,42,132,253,240,132,192,240,69,240,37,233,255,252,243,
    72,15,42,4,240,132,133,240,69,237,255,252,243,72,15,42,132,253,240,132,
    128,240,69,240,37,233,255,252,243,72,15,42,4,240,132,69,240,69,237,255,
    252,243,72,15,42,132,253,240,132,64,240,69,240,37,233,255,252,243,72,15,
    42,132,253,240,132,0,240,69,240,37,233,255,196,225,123,44,192,240,133,240,
    45,255,252,242,64,15,44,192,240,132,240,52,255,196,225,122,44,192,240,133,
    240,45,255,252,243,64,15,44,192,240,132,240,52,255,196,225,252,251,44,192,
    240,133,240,37,255,252,242,72,15,44,192,240,132,240,36,255,196,225,252,250,
    44,192,240,133,240,37,255,252,243,72,15,44,192,240,132,240,36,255,197,252,
    251,44,5,240,132,245,255,252,242,64,15,44,5,240,140,245,255,197,252,250,
    44,5,240,132,245,255,252,243,64,15,44,5,240,140,245,255,196,225,252,251,
    44,5,240,133,245,255,252,242,72,15,44,5,240,132,245,255,196,225,252,250,
    44,5,240,133,245,255,252,243,72,15,44,5,240,132,245,255,197,252,251,44,
    4,240,132,37,237,255,196,225,123,44,128,253,240,133,240,13,233,255,196,225,
    123,44,4,240,133,197,240,78,237,255,196,225,123,44,132,253,240,133,192,240,
    70,240,54,233,255,196,225,123,44,4,240,133,133,240,78,237,255,196,225,123,
    44,132,253,240,133,128,240,70,240,54,233,255,196,225,123,44,4,240,133,69,
    240,78,237,255,196,225,123,44,132,253,240,133,64,240,70,240,54,233,255,196,
    225,123,44,132,253,240,133,0,240,70,240,54,233,255,252,242,64,15,44,4,
    240,140,37,237,255,252,242,64,15,44,128,253,240,132,240,20,233,255,252,242,
    64,15,44,4,240,132,197,240,85,237,255,252,242,64,15,44,132,253,240,132,
    192,240,69,240,61,233,255,252,242,64,15,44,4,240,132,133,240,85,237,255,
    252,242,64,15,44,132,253,240,132,128,240,69,240,61,233,255,252,242,64,15,
    44,4,240,132,69,240,85,237,255,252,242,64,15,44,132,253,240,132,64,240,
    69,240,61,233,255,252,242,64,15,44,132,253,240,132,0,240,69,240,61,233,
    255,197,252,250,44,4,240,132,37,237,255,196,225,122,44,128,253,240,133,240,
    13,233,255,196,225,122,44,4,240,133,197,240,78,237,255,196,225,122,44,132,
    253,240,133,192,240,70,240,54,233,255,196,225,122,44,4,240,133,133,240,78,
    237,255,196,225,122,44,132,253,240,133,128,240,70,240,54,233,255,196,225,122,
    44,4,240,133,69,240,78,237,255,196,225,122,44,132,253,240,133,64,240,70,
    240,54,233,255,196,225,122,44,132,253,240,133,0,240,70,240,54,233,255,252,
    243,64,15,44,4,240,140,37,237,255,252,243,64,15,44,128,253,240,132,240,
    20,233,255,252,243,64,15,44,4,240,132,197,240,85,237,255,252,243,64,15,
    44,132,253,240,132,192,240,69,240,61,233,255,252,243,64,15,44,4,240,132,
    133,240,85,237,255,252,243,64,15,44,132,253,240,132,128,240,69,240,61,233,
    255,252,243,64,15,44,4,240,132,69,240,85,237,255,252,243,64,15,44,132,
    253,240,132,64,240,69,240,61,233,255,252,243,64,15,44,132,253,240,132,0,
    240,69,240,61,233,255,196,225,252,251,44,4,240,133,37,237,255,196,225,252,
    251,44,128,253,240,133,240,5,233,255,196,225,252,251,44,4,240,133,197,240,
    70,237,255,196,225,252,251,44,132,253,240,133,192,240,70,240,38,233,255,196,
    225,252,251,44,4,240,133,133,240,70,237,255,196,225,252,251,44,132,253,240,
    133,128,240,70,240,38,233,255,196,225,252,251,44,4,240,133,69,240,70,237,
    255,196,225,252,251,44,132,253,240,133,64,240,70,240,38,233,255,196,225,252,
    251,44,132,253,240,133,0,240,70,240,38,233,255,252,242,72,15,44,4,240,
    132,37,237,255,252,242,72,15,44,128,253,240,132,240,4,233,255,252,242,72,
    15,44,4,240,132,197,240,69,237,255,252,242,72,15,44,132,253,240,132,192,
    240,69,240,37,233,255,252,242,72,15,44,4,240,132,133,240,69,237,255,252,
    242,72,15,44,132,253,240,132,128,240,69,240,37,233,255,252,242,72,15,44,
    4,240,132,69,240,69,237,255,252,242,72,15,44,132,253,240,132,64,240,69,
    240,37,233,255,252,242,72,15,44,132,253,240,132,0,240,69,240,37,233,255,
    196,225,252,250,44,4,240,133,37,237,255,196,225,252,250,44,128,253,240,133,
    240,5,233,255,196,225,252,250,44,4,240,133,197,240,70,237,255,196,225,252,
    250,44,132,253,240,133,192,240,70,240,38,233,255,196,225,252,250,44,4,240,
    133,133,240,70,237,255,196,225,252,250,44,132,253,240,133,128,240,70,240,38,
    233,255,196,225,252,250,44,4,240,133,69,240,70,237,255,196,225,252,250,44,
    132,253,240,133,64,240,70,240,38,233,255,196,225,252,250,44,132,253,240,133,
    0,240,70,240,38,233,255,252,243,72,15,44,4,240,132,37,237,255,252,243,
    72,15,44,128,253,240,132,240,4,233,255,252,243,72,15,44,4,240,132,197,
    240,69,237,255,252,243,72,15,44,132,253,240,132,192,240,69,240,37,233,255,
    252,243,72,15,44,4,240,132,133,240,69,237,255,252,243,72,15,44,132,253,
    240,132,128,240,69,240,37,233,255,252,243,72,15,44,4,240,132,69,240,69,
    237,255,252,243,72,15,44,132,253,240,132,64,240,69,240,37,233,255,252,243,
    72,15,44,132,253,240,132,0,240,69,240,37,233,255,196,225,123,240,160,90,
    192,240,133,240,45,255,252,242,64,15,90,192,240,132,240,52,255,196,225,122,
    240,160,90,192,240,133,240,45,255,252,243,64,15,90,192,240,132,240,52,255,
    197,252,251,240,160,90,5,240,132,245,255,252,242,64,15,90,5,240,140,245,
    255,197,252,250,240,160,90,5,240,132,245,255,252,243,64,15,90,5,240,140,
    245,255,197,252,251,240,160,90,4,240,132,37,237,255,196,225,123,240,160,90,
    128,253,240,133,240,13,233,255,196,225,123,240,160,90,4,240,133,197,240,78,
    237,255,196,225,123,240,160,90,132,253,240,133,192,240,70,240,54,233,255,196,
    225,123,240,160,90,4,240,133,133,240,78,237,255,196,225,123,240,160,90,132,
    253,240,133,128,240,70,240,54,233,255,196,225,123,240,160,90,4,240,133,69,
    240,78,237,255,196,225,123,240,160,90,132,253,240,133,64,240,70,240,54,233,
    255,196,225,123,240,160,90,132,253,240,133,0,240,70,240,54,233,255,252,242,
    64,15,90,4,240,140,37,237,255,252,242,64,15,90,128,253,240,132,240,20,
    233,255,252,242,64,15,90,4,240,132,197,240,85,237,255,252,242,64,15,90,
    132,253,240,132,192,240,69,240,61,233,255,252,242,64,15,90,4,240,132,133,
    240,85,237,255,252,242,64,15,90,132,253,240,132,128,240,69,240,61,233,255,
    252,242,64,15,90,4,240,132,69,240,85,237,255,252,242,64,15,90,132,253,
    240,132,64,240,69,240,61,233,255,252,242,64,15,90,132,253,240,132,0,240,
    69,240,61,233,255,197,252,250,240,160,90,4,240,132,37,237,255,196,225,122,
    240,160,90,128,253,240,133,240,13,233,255,196,225,122,240,160,90,4,240,133,
    197,240,78,237,255,196,225,122,240,160,90,132,253,240,133,192,240,70,240,54,
    233,255,196,225,122,240,160,90,4,240,133,133,240,78,237,255,196,225,122,240,
    160,90,132,253,240,133,128,240,70,240,54,233,255,196,225,122,240,160,90,4,
    240,133,69,240,78,237,255,196,225,122,240,160,90,132,253,240,133,64,240,70,
    240,54,233,255,196,225,122,240,160,90,132,253,240,133,0,240,70,240,54,233,
    255,252,243,64,15,90,4,240,140,37,237,255,252,243,64,15,90,128,253,240,
    132,240,20,233,255,252,243,64,15,90,4,240,132,197,240,85,237,255,252,243,
    64,15,90,132,253,240,132,192,240,69,240,61,233,255,252,243,64,15,90,4,
    240,132,133,240,85,237,255,252,243,64,15,90,132,253,240,132,128,240,69,240,
    61,233,255,252,243,64,15,90,4,240,132,69,240,85,237,255,252,243,64,15,
    90,132,253,240,132,64,240,69,240,61,233,255,252,243,64,15,90,132,253,240,
    132,0,240,69,240,61,233,255,72,141,128,253,240,131,240,3,233,72,137,128,
    253,240,131,240,3,233,255,72,139,128,253,240,131,240,3,233,72,137,128,253,
    240,131,240,3,233,255,64,139,128,253,240,131,240,19,233,64,137,128,253,240,
    131,240,19,233,64,139,128,253,240,131,240,19,233,72,137,128,253,240,131,240,
    3,233,72,139,128,253,240,131,240,3,233,72,137,128,253,240,131,240,3,233,
    72,139,128,253,240,131,240,3,233,255,72,129,192,240,35,239,72,129,224,240,
    35,239,255,72,129,192,240,35,239,72,137,128,253,240,131,240,3,233,255,64,
    139,128,253,240,131,240,19,233,64,129,252,248,240,43,239,15,141,244,247,64,
    129,192,240,43,239,64,137,128,253,240,131,240,19,233,72,3,128,253,240,131,
    240,3,233,252,233,244,248,248,1,72,139,128,253,240,131,240,3,233,255,72,
    129,192,240,35,239,72,137,128,253,240,131,240,3,233,248,2,255,64,139,128,
    253,240,131,240,19,233,64,129,252,248,240,43,239,15,141,244,247,64,131,192,
    240,43,16,64,137,128,253,240,131,240,19,233,72,3,128,253,240,131,240,3,
    233,255,72,131,192,240,35,8,72,137,128,253,240,131,240,3,233,248,2,255,
    72,184,240,34,237,237,72,1,192,240,131,240,35,255,72,129,252,248,240,35,
    239,15,135,245,255,64,252,255,36,197,240,76,246,247,255,72,141,5,240,131,
    244,247,64,252,255,164,253,192,240,68,240,52,233,255,254,3,250,7,248,1,
    255,0,0,0,0,0,0,0,0,255,15,140,244,247,255,15,130,244,247,255,
    72,141,188,253,36,233,255,72,137,198,240,131,255,252,243,164,255,72,137,231,
    255,72,199,193,237,252,243,164,255,72,141,132,253,240,131,36,233,255,232,243,
    255,64,252,255,208,240,43,255,252,255,20,37,237,255,64,252,255,144,253,240,
    11,233,255,64,252,255,20,197,240,76,237,255,64,252,255,148,253,192,240,68,
    240,52,233,255,64,252,255,20,133,240,76,237,255,64,252,255,148,253,128,240,
    68,240,52,233,255,64,252,255,20,69,240,76,237,255,64,252,255,148,253,64,
    240,68,240,52,233,255,64,252,255,148,253,0,240,68,240,52,233,255,64,221,
    152,253,240,11,233,255,64,217,152,253,240,11,233,255,252,233,243,255,64,252,
    255,224,240,43,255,252,255,36,37,237,255,64,252,255,160,253,240,11,233,255,
    64,252,255,36,197,240,76,237,255,64,252,255,36,133,240,76,237,255,64,252,
    255,164,253,128,240,68,240,52,233,255,64,252,255,36,69,240,76,237,255,64,
    252,255,164,253,64,240,68,240,52,233,255,64,252,255,164,253,0,240,68,240,
    52,233,255,72,199,192,237,255,72,184,237,237,255,252,255,224,255,15,138,243,
    15,132,245,255,15,138,243,15,130,245,255,15,138,243,15,134,245,255,15,133,
    243,255,15,132,243,255,15,137,243,255,15,141,243,255,15,136,243,255,15,140,
    243,255,15,143,243,255,15,142,243,255,15,131,243,255,15,130,243,255,15,135,
    243,255,15,134,243,255,15,133,243,15,138,243,255,15,138,243,15,132,243,255,
    15,138,243,15,130,243,255,15,138,243,15,134,243,255,15,138,243,15,131,243,
    255,15,138,243,15,135,243,255,15,139,243,255,15,138,244,247,15,132,243,248,
    1,255,15,138,244,247,15,130,243,248,1,255,15,138,244,247,15,134,243,248,
    1,255,252,255,32,255,15,133,244,247,255,252,255,32,254,0,15,129,243,255,
    15,128,243,255,64,141,4,240,139,37,237,255,64,141,4,240,131,197,240,84,
    237,255,64,141,132,253,240,131,192,240,68,240,60,233,255,64,141,4,240,131,
    133,240,84,237,255,64,141,132,253,240,131,128,240,68,240,60,233,255,64,141,
    4,240,131,69,240,84,237,255,64,141,132,253,240,131,64,240,68,240,60,233,
    255,64,141,132,253,240,131,0,240,68,240,60,233,255,72,141,4,240,131,37,
    237,255,72,141,4,240,131,197,240,68,237,255,72,141,132,253,240,131,192,240,
    68,240,36,233,255,72,141,4,240,131,133,240,68,237,255,72,141,132,253,240,
    131,128,240,68,240,36,233,255,72,141,4,240,131,69,240,68,237,255,72,141,
    132,253,240,131,64,240,68,240,36,233,255,100,255,72,139,4,240,131,37,8,
    0,0,0,72,139,128,253,240,131,240,3,233,72,139,128,253,240,131,240,3,
    233,255,196,225,123,81,192,240,133,240,45,255,196,225,122,81,192,240,133,240,
    45,255,252,242,64,15,81,192,240,132,240,52,255,252,243,64,15,81,192,240,
    132,240,52,255,196,227,121,240,160,11,192,240,133,240,37,235,255,196,227,121,
    240,160,10,192,240,133,240,37,235,255,102,64,15,58,11,192,240,133,240,53,
    235,255,102,64,15,58,10,192,240,133,240,53,235,255,72,129,252,236,239,72,
    137,132,253,36,233,72,137,140,253,36,233,72,137,148,253,36,233,72,137,156,
    253,36,233,72,137,172,253,36,233,72,137,180,253,36,233,72,137,188,253,36,
    233,76,137,132,253,36,233,76,137,140,253,36,233,76,137,148,253,36,233,76,
    137,156,253,36,233,76,137,164,253,36,233,76,137,172,253,36,233,76,137,180,
    253,36,233,76,137,188,253,36,233,252,242,15,17,132,253,36,233,252,242,15,
    17,140,253,36,233,252,242,15,17,148,253,36,233,255,252,242,15,17,156,253,
    36,233,252,242,15,17,164,253,36,233,252,242,15,17,172,253,36,233,252,242,
    15,17,180,253,36,233,252,242,15,17,188,253,36,233,252,242,68,15,17,132,
    253,36,233,252,242,68,15,17,140,253,36,233,252,242,68,15,17,148,253,36,
    233,252,242,68,15,17,156,253,36,233,252,242,68,15,17,164,253,36,233,252,
    242,68,15,17,172,253,36,233,252,242,68,15,17,180,253,36,233,252,242,68,
    15,17,188,253,36,233,72,137,224,240,35,72,141,132,253,240,131,36,233,72,
    137,132,253,240,131,36,233,72,139,132,253,240,131,36,233,255,72,129,252,236,
    239,255,252,255,208,255,72,129,196,239,255,252,243,15,30,252,250,255,250,15,
    255,204,255,250,7,249,237,237,255,250,3,249,237,255,250,7,249,255,106,235,
    252,235,235,255,106,235,72,129,4,253,36,239,252,233,243,255,252,255,37,244,
    247,248,1,237,237,255,
];
