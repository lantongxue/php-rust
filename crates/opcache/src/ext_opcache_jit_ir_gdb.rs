//! Round 581 (JIT stage 9): faithful hand translation of
//! `ext/opcache/jit/ir/ir_gdb.c` (676 lines), Linux/x86_64
//! branch (ELF64, IR_TARGET_X64; the FreeBSD sysctl variant
//! of ir_gdb_present is not compiled on this target, exactly
//! as in the C build), plus the ir_elf_sectheader /
//! ir_elf_symbol types and ELFSECT/ELFSYM constants from
//! ir_elf.h (ir_elf_header already landed with ir_perf.c in
//! round 559; repeated here as a private type because the
//! perf copy is module-private). This completes the IR
//! library TUs: ir.c, ir_cfg, ir_check, ir_dump, ir_emit
//! (+DynASM), ir_gcm, ir_gdb, ir_patch, ir_perf, ir_ra,
//! ir_save, ir_sccp, ir_strtab. IR_EXTERNAL_GDB_ENTRY is
//! defined by ir_php.h in this build, so
//! __jit_debug_descriptor/__jit_debug_register_code are
//! extern (defined in Zend/zend_gdb.c, already translated
//! as src/zend_gdb.rs). Compile-wired behind the
//! existing JIT degrade; ir_gdb_register is called by
//! ir_emit_code only when IR_DEBUG_GDB is set, which never
//! happens while zend_jit_check_support reports FAILURE.
//! IR_ASSERT maps to debug_assert! as in the emit module.

#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use ::core::ffi::{c_char, c_int, c_void};

// ---- ir_elf.h (ELF64) ----

/// `typedef struct _ir_elf_header` (ir_elf.h:17-38, ELF64).
#[repr(C)]
#[derive(Clone, Copy)]
struct ir_elf_header {
    emagic: [u8; 4],
    eclass: u8,
    eendian: u8,
    eversion: u8,
    eosabi: u8,
    eabiversion: u8,
    epad: [u8; 7],
    type_: u16,
    machine: u16,
    version: u32,
    entry: usize,
    phofs: usize,
    shofs: usize,
    flags: u32,
    ehsize: u16,
    phentsize: u16,
    phnum: u16,
    shentsize: u16,
    shnum: u16,
    shstridx: u16,
}

/// `typedef struct ir_elf_sectheader` (ir_elf.h:40-51).
#[repr(C)]
#[derive(Clone, Copy)]
struct ir_elf_sectheader {
    name: u32,
    type_: u32,
    flags: usize,
    addr: usize,
    ofs: usize,
    size: usize,
    link: u32,
    info: u32,
    align: usize,
    entsize: usize,
}

const ELFSECT_IDX_ABS: u16 = 0xfff1;

const ELFSECT_TYPE_PROGBITS: u32 = 1;
const ELFSECT_TYPE_SYMTAB: u32 = 2;
const ELFSECT_TYPE_STRTAB: u32 = 3;
const ELFSECT_TYPE_NOBITS: u32 = 8;
// ELFSECT_TYPE_DYNSYM = 11 (unused in ir_gdb.c)

const ELFSECT_FLAGS_WRITE: usize = 1 << 0;
const ELFSECT_FLAGS_ALLOC: usize = 1 << 1;
const ELFSECT_FLAGS_EXEC: usize = 1 << 2;
const ELFSECT_FLAGS_TLS: usize = 1 << 10;

/// `typedef struct ir_elf_symbol` (ir_elf.h:65-81, ELF64).
#[repr(C)]
#[derive(Clone, Copy)]
struct ir_elf_symbol {
    name: u32,
    info: u8,
    other: u8,
    sectidx: u16,
    value: usize,
    size: u64,
}

// ELFSYM_BIND(info) / ELFSYM_TYPE(info) unused in ir_gdb.c;
// ELFSYM_INFO(bind, type) = ((bind) << 4) | (type).
const fn elfsym_info(bind: u8, type_: u8) -> u8 {
    (bind << 4) | type_
}

const ELFSYM_TYPE_DATA: u8 = 2;
const ELFSYM_TYPE_FUNC: u8 = 2;
const ELFSYM_TYPE_FILE: u8 = 4;

const ELFSYM_BIND_LOCAL: u8 = 0;
const ELFSYM_BIND_GLOBAL: u8 = 1;

// ---- ir_gdb.c ----

/* DWARF definitions. */
const DW_CIE_VERSION: u8 = 1;

/* CFA (Canonical frame address) */
const DW_CFA_nop: u8 = 0x0;
const DW_CFA_offset_extended: u8 = 0x5;
const DW_CFA_def_cfa: u8 = 0xc;
const DW_CFA_def_cfa_offset: u8 = 0xe;
const DW_CFA_offset_extended_sf: u8 = 0x11;
const DW_CFA_advance_loc: u8 = 0x40;
const DW_CFA_offset: u8 = 0x80;

const DW_EH_PE_udata4: u8 = 0x03;
const DW_EH_PE_textrel: u8 = 0x20;

const DW_TAG_compile_unit: u32 = 0x11;

const DW_children_no: u8 = 0;
const DW_children_yes: u8 = 1;

const DW_AT_name: u32 = 0x03;
const DW_AT_stmt_list: u32 = 0x10;
const DW_AT_low_pc: u32 = 0x11;
const DW_AT_high_pc: u32 = 0x12;

const DW_FORM_addr: u32 = 0x01;
const DW_FORM_data4: u32 = 0x06;
const DW_FORM_string: u32 = 0x08;

const DW_LNS_extended_op: u8 = 0;
const DW_LNS_copy: u8 = 1;
const DW_LNS_advance_pc: u8 = 2;
const DW_LNS_advance_line: u8 = 3;

const DW_LNE_end_sequence: u8 = 1;
const DW_LNE_set_address: u8 = 2;

/* IR_TARGET_X64 register numbering (ir_gdb.c:95-101).
 * Yes, the order is strange, but correct. */
const DW_REG_AX: u8 = 0;
const DW_REG_DX: u8 = 1;
const DW_REG_CX: u8 = 2;
const DW_REG_BX: u8 = 3;
const DW_REG_SI: u8 = 4;
const DW_REG_DI: u8 = 5;
const DW_REG_BP: u8 = 6;
const DW_REG_SP: u8 = 7;
const DW_REG_8: u8 = 8;
const DW_REG_9: u8 = 9;
const DW_REG_10: u8 = 10;
const DW_REG_11: u8 = 11;
const DW_REG_12: u8 = 12;
const DW_REG_13: u8 = 13;
const DW_REG_14: u8 = 14;
const DW_REG_15: u8 = 15;
const DW_REG_RA: u8 = 16;

const GDBJIT_SECT_NULL: usize = 0;
const GDBJIT_SECT_text: usize = 1;
const GDBJIT_SECT_eh_frame: usize = 2;
const GDBJIT_SECT_shstrtab: usize = 3;
const GDBJIT_SECT_strtab: usize = 4;
const GDBJIT_SECT_symtab: usize = 5;
const GDBJIT_SECT_debug_info: usize = 6;
const GDBJIT_SECT_debug_abbrev: usize = 7;
const GDBJIT_SECT_debug_line: usize = 8;
const GDBJIT_SECT__MAX: usize = 9;

const GDBJIT_SYM_UNDEF: usize = 0;
const GDBJIT_SYM_FILE: usize = 1;
const GDBJIT_SYM_FUNC: usize = 2;
const GDBJIT_SYM__MAX: usize = 3;

#[repr(C)]
struct ir_gdbjit_obj {
    hdr: ir_elf_header,
    sect: [ir_elf_sectheader; GDBJIT_SECT__MAX],
    sym: [ir_elf_symbol; GDBJIT_SYM__MAX],
    space: [u8; 4096],
}

static ir_elfhdr_template: ir_elf_header = ir_elf_header {
    emagic: [0x7f, b'E', b'L', b'F'],
    eclass: 2,   /* ELF64 */
    eendian: 1,  /* little endian */
    eversion: 1,
    eosabi: 0,   /* Linux: TODO: Nope, it's not 3. ??? */
    eabiversion: 0,
    epad: [0, 0, 0, 0, 0, 0, 0],
    type_: 1,
    machine: 62, /* IR_TARGET_X64 */
    version: 1,
    entry: 0,
    phofs: 0,
    shofs: ::core::mem::offset_of!(ir_gdbjit_obj, sect),
    flags: 0,
    ehsize: ::core::mem::size_of::<ir_elf_header>() as u16,
    phentsize: 0,
    phnum: 0,
    shentsize: ::core::mem::size_of::<ir_elf_sectheader>() as u16,
    shnum: GDBJIT_SECT__MAX as u16,
    shstridx: GDBJIT_SECT_shstrtab as u16,
};

/* Context for generating the ELF object for the GDB JIT API. */
#[repr(C)]
struct ir_gdbjit_ctx {
    p: *mut u8,           /* Pointer to next address in obj.space. */
    startp: *mut u8,      /* Pointer to start address in obj.space. */
    mcaddr: usize,        /* Machine code address. */
    szmcode: u32,         /* Size of machine code. */
    lineno: i32,          /* Starting line number. */
    name: *const c_char,  /* JIT function name */
    filename: *const c_char, /* Starting file name. */
    objsize: usize,       /* Final size of ELF object. */
    obj: ir_gdbjit_obj,   /* In-memory ELF object. */
}

/* Add a zero-terminated string */
unsafe fn ir_gdbjit_strz(ctx: *mut ir_gdbjit_ctx, mut str_: *const c_char) -> u32 {
    let mut p = (*ctx).p;
    let ofs = (p as usize - (*ctx).startp as usize) as u32;
    loop {
        *p = *str_ as u8;
        p = p.add(1);
        let c = *str_;
        str_ = str_.add(1);
        if php_zend_type_core::value_is_zero(c) {
            break;
        }
    }
    (*ctx).p = p;
    ofs
}

/* Add a ULEB128 value */
unsafe fn ir_gdbjit_uleb128(mut ctx: *mut ir_gdbjit_ctx, mut v: u32) {
    let mut p = (*ctx).p;
    while v >= 0x80 {
        *p = ((v & 0x7f) | 0x80) as u8;
        p = p.wrapping_add(1);
        v >>= 7;
    }
    *p = v as u8;
    p = p.wrapping_add(1);
    (*ctx).p = p;
}

/* Add a SLEB128 value */
unsafe fn ir_gdbjit_sleb128(mut ctx: *mut ir_gdbjit_ctx, mut v: i32) {
    let mut p = (*ctx).p;
    while (v.wrapping_add(0x40) as u32) >= 0x80 {
        *p = ((v & 0x7f) | 0x80) as u8;
        p = p.wrapping_add(1);
        v >>= 7;
    }
    *p = (v & 0x7f) as u8;
    p = p.wrapping_add(1);
    (*ctx).p = p;
}

unsafe fn ir_gdbjit_secthdr(ctx: *mut ir_gdbjit_ctx) {
    *(*ctx).p = b'\0';
    (*ctx).p = (*ctx).p.add(1);

    // SECTDEF(id, tp, al): sect = &ctx->obj.sect[GDBJIT_SECT_##id];
    // sect->name = ir_gdbjit_strz(ctx, "." #id);
    // sect->type = ELFSECT_TYPE_##tp; sect->align = (al)
    macro_rules! sectdef {
        ($id:expr, $name:expr, $tp:expr, $al:expr) => {{
            let sect = &raw mut (*ctx).obj.sect[$id];
            (*sect).name = ir_gdbjit_strz(ctx, $name);
            (*sect).type_ = $tp;
            (*sect).align = $al;
            sect
        }};
    }

    let sect = sectdef!(GDBJIT_SECT_text, b".text\0" as *const u8 as *const c_char, ELFSECT_TYPE_NOBITS, 16);
    (*sect).flags = ELFSECT_FLAGS_ALLOC | ELFSECT_FLAGS_EXEC;
    (*sect).addr = (*ctx).mcaddr;
    (*sect).ofs = 0;
    (*sect).size = (*ctx).szmcode as usize;

    let sect = sectdef!(GDBJIT_SECT_eh_frame, b".eh_frame\0" as *const u8 as *const c_char, ELFSECT_TYPE_PROGBITS, ::core::mem::size_of::<usize>());
    (*sect).flags = ELFSECT_FLAGS_ALLOC;

    sectdef!(GDBJIT_SECT_shstrtab, b".shstrtab\0" as *const u8 as *const c_char, ELFSECT_TYPE_STRTAB, 1);
    sectdef!(GDBJIT_SECT_strtab, b".strtab\0" as *const u8 as *const c_char, ELFSECT_TYPE_STRTAB, 1);

    let sect = sectdef!(GDBJIT_SECT_symtab, b".symtab\0" as *const u8 as *const c_char, ELFSECT_TYPE_SYMTAB, ::core::mem::size_of::<usize>());
    (*sect).ofs = ::core::mem::offset_of!(ir_gdbjit_obj, sym);
    (*sect).size = ::core::mem::size_of_val(&(*ctx).obj.sym);
    (*sect).link = GDBJIT_SECT_strtab as u32;
    (*sect).entsize = ::core::mem::size_of::<ir_elf_symbol>();
    (*sect).info = GDBJIT_SYM_FUNC as u32;

    sectdef!(GDBJIT_SECT_debug_info, b".debug_info\0" as *const u8 as *const c_char, ELFSECT_TYPE_PROGBITS, 1);
    sectdef!(GDBJIT_SECT_debug_abbrev, b".debug_abbrev\0" as *const u8 as *const c_char, ELFSECT_TYPE_PROGBITS, 1);
    sectdef!(GDBJIT_SECT_debug_line, b".debug_line\0" as *const u8 as *const c_char, ELFSECT_TYPE_PROGBITS, 1);
}

unsafe fn ir_gdbjit_symtab(ctx: *mut ir_gdbjit_ctx) {
    *(*ctx).p = b'\0';
    (*ctx).p = (*ctx).p.add(1);

    let sym = &raw mut (*ctx).obj.sym[GDBJIT_SYM_FILE];
    (*sym).name = ir_gdbjit_strz(ctx, b"JIT code\0" as *const u8 as *const c_char);
    (*sym).sectidx = ELFSECT_IDX_ABS;
    (*sym).info = elfsym_info(ELFSYM_BIND_LOCAL, ELFSYM_TYPE_FILE);

    let sym = &raw mut (*ctx).obj.sym[GDBJIT_SYM_FUNC];
    (*sym).name = ir_gdbjit_strz(ctx, (*ctx).name);
    (*sym).sectidx = GDBJIT_SECT_text as u16;
    (*sym).value = 0;
    (*sym).size = (*ctx).szmcode as u64;
    (*sym).info = elfsym_info(ELFSYM_BIND_GLOBAL, ELFSYM_TYPE_FUNC);
}

/* Shortcuts to generate DWARF structures (ir_gdb.c:283-293):
 * DB/DI8/DU16/DU32/DADDR write unaligned at p and advance;
 * DUV/DSV/DSTR round-trip through ctx->p; DALIGNNOP pads
 * with DW_CFA_nop; DSECT back-patches a u32 section size.
 * Mapped to small inline helpers over a *mut *mut u8. */
unsafe fn db(p: &mut *mut u8, x: u8) {
    **p = x;
    *p = (*p).add(1);
}
unsafe fn di8(p: &mut *mut u8, x: i8) {
    **p = x as u8;
    *p = (*p).add(1);
}
unsafe fn du16(p: &mut *mut u8, x: u16) {
    ::core::ptr::write_unaligned(*p as *mut u16, x);
    *p = (*p).add(2);
}
unsafe fn du32(p: &mut *mut u8, x: u32) {
    ::core::ptr::write_unaligned(*p as *mut u32, x);
    *p = (*p).add(4);
}
unsafe fn daddr(p: &mut *mut u8, x: usize) {
    ::core::ptr::write_unaligned(*p as *mut usize, x);
    *p = (*p).add(::core::mem::size_of::<usize>());
}
unsafe fn duv(ctx: *mut ir_gdbjit_ctx, p: &mut *mut u8, x: u32) {
    (*ctx).p = *p;
    ir_gdbjit_uleb128(ctx, x);
    *p = (*ctx).p;
}
unsafe fn dsv(ctx: *mut ir_gdbjit_ctx, p: &mut *mut u8, x: i32) {
    (*ctx).p = *p;
    ir_gdbjit_sleb128(ctx, x);
    *p = (*ctx).p;
}
unsafe fn dstr(ctx: *mut ir_gdbjit_ctx, p: &mut *mut u8, str_: *const c_char) {
    (*ctx).p = *p;
    ir_gdbjit_strz(ctx, str_);
    *p = (*ctx).p;
}
unsafe fn dalignnop(p: &mut *mut u8, s: usize) {
    while (*p as usize) & (s - 1) != 0 {
        **p = DW_CFA_nop;
        *p = (*p).add(1);
    }
}

unsafe fn ir_gdbjit_ehframe(ctx: *mut ir_gdbjit_ctx, sp_offset: u32, sp_adjustment: u32) {
    let mut p = (*ctx).p;
    let framep = p;

    /* DWARF EH CIE (Common Information Entry) */
    // DSECT(CIE, ...)
    let szp_cie = p as *mut u32;
    p = p.add(4);
    du32(&mut p, 0); /* CIE ID. */
    db(&mut p, DW_CIE_VERSION); /* Version */
    dstr(ctx, &mut p, b"zR\0" as *const u8 as *const c_char); /* Augmentation String. */
    duv(ctx, &mut p, 1); /* Code alignment factor. */
    dsv(ctx, &mut p, -(::core::mem::size_of::<usize>() as i32)); /* Data alignment factor. */
    db(&mut p, DW_REG_RA); /* Return address register. */
    db(&mut p, 1);
    db(&mut p, DW_EH_PE_textrel | DW_EH_PE_udata4); /* Augmentation data. */
    /* IR_TARGET_X64 */
    db(&mut p, DW_CFA_def_cfa);
    duv(ctx, &mut p, DW_REG_SP as u32);
    duv(ctx, &mut p, ::core::mem::size_of::<usize>() as u32);
    db(&mut p, DW_CFA_offset | DW_REG_RA);
    duv(ctx, &mut p, 1);
    dalignnop(&mut p, ::core::mem::size_of::<usize>());
    ::core::ptr::write_unaligned(szp_cie, (p as usize - szp_cie as usize - 4) as u32);

    /* DWARF EH FDE (Frame Description Entry). */
    // DSECT(FDE, ...)
    let szp_fde = p as *mut u32;
    p = p.add(4);
    let cie_ofs = (p as usize - framep as usize) as u32;
    du32(&mut p, cie_ofs); /* Offset to CIE Pointer. */
    du32(&mut p, 0); /* Machine code offset relative to .text. */
    du32(&mut p, (*ctx).szmcode); /* Machine code length. */
    db(&mut p, 0); /* Augmentation data. */
    db(&mut p, DW_CFA_def_cfa_offset);
    duv(ctx, &mut p, sp_offset);
    if php_zend_type_core::value_is_nonzero(sp_adjustment) && sp_adjustment > sp_offset {
        db(&mut p, DW_CFA_advance_loc | 1);
        db(&mut p, DW_CFA_def_cfa_offset);
        duv(ctx, &mut p, sp_adjustment);
    }
    dalignnop(&mut p, ::core::mem::size_of::<usize>());
    ::core::ptr::write_unaligned(szp_fde, (p as usize - szp_fde as usize - 4) as u32);

    (*ctx).p = p;
}

unsafe fn ir_gdbjit_debuginfo(ctx: *mut ir_gdbjit_ctx) {
    let mut p = (*ctx).p;

    // DSECT(info, ...)
    let szp_info = p as *mut u32;
    p = p.add(4);
    du16(&mut p, 2); /* DWARF version. */
    du32(&mut p, 0); /* Abbrev offset. */
    db(&mut p, ::core::mem::size_of::<usize>() as u8); /* Pointer size. */

    duv(ctx, &mut p, 1); /* Abbrev #1: DW_TAG_compile_unit. */
    dstr(ctx, &mut p, (*ctx).filename); /* DW_AT_name. */
    daddr(&mut p, (*ctx).mcaddr); /* DW_AT_low_pc. */
    daddr(&mut p, (*ctx).mcaddr + (*ctx).szmcode as usize); /* DW_AT_high_pc. */
    du32(&mut p, 0); /* DW_AT_stmt_list. */
    ::core::ptr::write_unaligned(szp_info, (p as usize - szp_info as usize - 4) as u32);

    (*ctx).p = p;
}

unsafe fn ir_gdbjit_debugabbrev(ctx: *mut ir_gdbjit_ctx) {
    let mut p = (*ctx).p;

    /* Abbrev #1: DW_TAG_compile_unit. */
    duv(ctx, &mut p, 1);
    duv(ctx, &mut p, DW_TAG_compile_unit);
    db(&mut p, DW_children_no);
    duv(ctx, &mut p, DW_AT_name);
    duv(ctx, &mut p, DW_FORM_string);
    duv(ctx, &mut p, DW_AT_low_pc);
    duv(ctx, &mut p, DW_FORM_addr);
    duv(ctx, &mut p, DW_AT_high_pc);
    duv(ctx, &mut p, DW_FORM_addr);
    duv(ctx, &mut p, DW_AT_stmt_list);
    duv(ctx, &mut p, DW_FORM_data4);
    db(&mut p, 0);
    db(&mut p, 0);
    db(&mut p, 0);

    (*ctx).p = p;
}

unsafe fn ir_gdbjit_debugline(ctx: *mut ir_gdbjit_ctx) {
    let mut p = (*ctx).p;

    // DSECT(line, ...)
    let szp_line = p as *mut u32;
    p = p.add(4);
    du16(&mut p, 2); /* DWARF version. */
    // DSECT(header, ...)
    let szp_header = p as *mut u32;
    p = p.add(4);
    db(&mut p, 1); /* Minimum instruction length. */
    db(&mut p, 1); /* is_stmt. */
    di8(&mut p, 0); /* Line base for special opcodes. */
    db(&mut p, 2); /* Line range for special opcodes. */
    db(&mut p, 3 + 1); /* Opcode base at DW_LNS_advance_line+1. */
    db(&mut p, 0);
    db(&mut p, 1);
    db(&mut p, 1); /* Standard opcode lengths. */
    /* Directory table. */
    db(&mut p, 0);
    /* File name table. */
    dstr(ctx, &mut p, (*ctx).filename);
    duv(ctx, &mut p, 0);
    duv(ctx, &mut p, 0);
    duv(ctx, &mut p, 0);
    db(&mut p, 0);
    ::core::ptr::write_unaligned(szp_header, (p as usize - szp_header as usize - 4) as u32);
    // DLNE(DW_LNE_set_address, sizeof(uintptr_t))
    db(&mut p, DW_LNS_extended_op);
    duv(ctx, &mut p, 1 + ::core::mem::size_of::<usize>() as u32);
    db(&mut p, DW_LNE_set_address);
    daddr(&mut p, (*ctx).mcaddr);
    if php_zend_type_core::value_is_nonzero((*ctx).lineno) {
        db(&mut p, DW_LNS_advance_line);
        dsv(ctx, &mut p, (*ctx).lineno - 1);
    }
    db(&mut p, DW_LNS_copy);
    db(&mut p, DW_LNS_advance_pc);
    duv(ctx, &mut p, (*ctx).szmcode);
    // DLNE(DW_LNE_end_sequence, 0)
    db(&mut p, DW_LNS_extended_op);
    duv(ctx, &mut p, 1);
    db(&mut p, DW_LNE_end_sequence);
    ::core::ptr::write_unaligned(szp_line, (p as usize - szp_line as usize - 4) as u32);

    (*ctx).p = p;
}

type ir_gdbjit_initf = unsafe fn(*mut ir_gdbjit_ctx);

fn ir_gdbjit_initsect(ctx: &mut ir_gdbjit_ctx, sect: usize) {
    (*ctx).startp = (*ctx).p;
    (*ctx).obj.sect[sect].ofs =
        ((*ctx).p as usize).wrapping_sub(&raw const (*ctx).obj as usize);
}

fn ir_gdbjit_initsect_done(ctx: &mut ir_gdbjit_ctx, sect: usize) {
    (*ctx).obj.sect[sect].size = (*ctx).p as usize - (*ctx).startp as usize;
}

unsafe fn ir_gdbjit_buildobj(ctx: *mut ir_gdbjit_ctx, sp_offset: u32, sp_adjustment: u32) {
    let obj = &raw mut (*ctx).obj;

    /* Fill in ELF header and clear structures. */
    ::core::ptr::copy_nonoverlapping(
        &raw const ir_elfhdr_template,
        &raw mut (*obj).hdr,
        1,
    );
    ::core::ptr::write_bytes(
        (*obj).sect.as_mut_ptr(),
        0,
        GDBJIT_SECT__MAX,
    );
    ::core::ptr::write_bytes(
        (*obj).sym.as_mut_ptr(),
        0,
        GDBJIT_SYM__MAX,
    );

    /* Initialize sections. */
    (*ctx).p = (*obj).space.as_mut_ptr();
    ir_gdbjit_initsect(&mut *(ctx), GDBJIT_SECT_shstrtab);
    ir_gdbjit_secthdr(ctx);
    ir_gdbjit_initsect_done(&mut *(ctx), GDBJIT_SECT_shstrtab);
    ir_gdbjit_initsect(&mut *(ctx), GDBJIT_SECT_strtab);
    ir_gdbjit_symtab(ctx);
    ir_gdbjit_initsect_done(&mut *(ctx), GDBJIT_SECT_strtab);
    ir_gdbjit_initsect(&mut *(ctx), GDBJIT_SECT_debug_info);
    ir_gdbjit_debuginfo(ctx);
    ir_gdbjit_initsect_done(&mut *(ctx), GDBJIT_SECT_debug_info);
    ir_gdbjit_initsect(&mut *(ctx), GDBJIT_SECT_debug_abbrev);
    ir_gdbjit_debugabbrev(ctx);
    ir_gdbjit_initsect_done(&mut *(ctx), GDBJIT_SECT_debug_abbrev);
    ir_gdbjit_initsect(&mut *(ctx), GDBJIT_SECT_debug_line);
    ir_gdbjit_debugline(ctx);
    ir_gdbjit_initsect_done(&mut *(ctx), GDBJIT_SECT_debug_line);
    // SECTALIGN(ctx->p, sizeof(uintptr_t))
    (*ctx).p = (((*ctx).p as usize + (::core::mem::size_of::<usize>() - 1))
        & !(::core::mem::size_of::<usize>() - 1)) as *mut u8;
    ir_gdbjit_initsect(&mut *(ctx), GDBJIT_SECT_eh_frame);
    ir_gdbjit_ehframe(ctx, sp_offset, sp_adjustment);
    ir_gdbjit_initsect_done(&mut *(ctx), GDBJIT_SECT_eh_frame);
    (*ctx).objsize = ((*ctx).p as usize).wrapping_sub(obj as usize);

    debug_assert!((*ctx).objsize < ::core::mem::size_of::<ir_gdbjit_obj>());
}

const IR_GDBJIT_NOACTION: u32 = 0;
const IR_GDBJIT_REGISTER: u32 = 1;
const IR_GDBJIT_UNREGISTER: u32 = 2;

#[repr(C)]
pub struct ir_gdbjit_code_entry {
    pub next_entry: *mut ir_gdbjit_code_entry,
    pub prev_entry: *mut ir_gdbjit_code_entry,
    pub symfile_addr: *const c_char,
    pub symfile_size: u64,
}

#[repr(C)]
pub struct ir_gdbjit_descriptor {
    pub version: u32,
    pub action_flag: u32,
    pub relevant_entry: *mut ir_gdbjit_code_entry,
    pub first_entry: *mut ir_gdbjit_code_entry,
}

/* IR_EXTERNAL_GDB_ENTRY is defined by ir_php.h:33 in
 * this build, so the descriptor and the registration
 * breakpoint are extern here (ir_gdb.c:507-510) and
 * defined in Zend/zend_gdb.c (src/zend_gdb.rs). */
extern "C" {
    static mut __jit_debug_descriptor: ir_gdbjit_descriptor;
    fn __jit_debug_register_code();
}

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn close(fd: c_int) -> c_int;
    fn strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char;
    fn atoi(s: *const c_char) -> c_int;
    fn snprintf(s: *mut c_char, n: usize, format: *const c_char, ...) -> c_int;
    fn readlink(path: *const c_char, buf: *mut c_char, bufsiz: usize) -> isize;
}

unsafe fn ir_gdb_register_code(object: *const c_void, size: usize) -> bool {
    let entry = malloc(::core::mem::size_of::<ir_gdbjit_code_entry>() + size)
        as *mut ir_gdbjit_code_entry;
    if php_zend_type_core::ptr_is_absent(entry.is_null()) {
        return false;
    }

    (*entry).symfile_addr =
        (entry as *mut c_char).add(::core::mem::size_of::<ir_gdbjit_code_entry>());
    (*entry).symfile_size = size as u64;

    ::core::ptr::copy_nonoverlapping(
        object as *const u8,
        (*entry).symfile_addr as *mut u8,
        size,
    );

    let elf_header = (*entry).symfile_addr as *mut ir_elf_header;
    let mut elf_section = ((*entry).symfile_addr as *const u8)
        .add((*elf_header).shofs) as *mut ir_elf_sectheader;
    let elf_section_end = (elf_section as *const u8)
        .add((*elf_header).shentsize as usize * (*elf_header).shnum as usize)
        as *mut ir_elf_sectheader;

    while (elf_section as usize) < (elf_section_end as usize) {
        if ((*elf_section).flags & ELFSECT_FLAGS_ALLOC) != 0 && php_zend_type_core::value_is_zero((*elf_section).addr) {
            (*elf_section).addr =
                ((*entry).symfile_addr as usize).wrapping_add((*elf_section).ofs);
        }
        elf_section = (elf_section as *mut u8)
            .add((*elf_header).shentsize as usize) as *mut ir_elf_sectheader;
    }

    (*entry).prev_entry = ::core::ptr::null_mut();
    (*entry).next_entry = __jit_debug_descriptor.first_entry;

    if php_zend_type_core::ptr_is_present((*entry).next_entry.is_null()) {
        (*(*entry).next_entry).prev_entry = entry;
    }
    __jit_debug_descriptor.first_entry = entry;

    /* Notify GDB */
    __jit_debug_descriptor.relevant_entry = entry;
    __jit_debug_descriptor.action_flag = IR_GDBJIT_REGISTER;
    __jit_debug_register_code();

    true
}

#[no_mangle]
pub unsafe extern "C" fn ir_gdb_unregister_all() {
    __jit_debug_descriptor.action_flag = IR_GDBJIT_UNREGISTER;
    loop {
        let entry = __jit_debug_descriptor.first_entry;
        if php_zend_type_core::ptr_is_absent(entry.is_null()) {
            break;
        }
        __jit_debug_descriptor.first_entry = (*entry).next_entry;
        if php_zend_type_core::ptr_is_present((*entry).next_entry.is_null()) {
            (*(*entry).next_entry).prev_entry = ::core::ptr::null_mut();
        }
        /* Notify GDB */
        __jit_debug_descriptor.relevant_entry = entry;
        __jit_debug_register_code();

        free(entry as *mut c_void);
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_gdb_present() -> bool {
    let mut ret = false;
    /* __linux__ branch (ir_gdb.c:577-609): netbsd while
     * having this procfs part, does not hold the tracer pid */
    const O_RDONLY: c_int = 0;
    let fd = open(b"/proc/self/status\0" as *const u8 as *const c_char, O_RDONLY);
    if php_zend_type_core::value_is_positive(fd) {
        let mut buf = [0 as c_char; 1024];
        let n = read(fd, buf.as_mut_ptr() as *mut c_void, buf.len() - 1);
        if php_zend_type_core::value_is_positive(n) {
            buf[n as usize] = 0;
            let mut s = strstr(buf.as_ptr(), b"TracerPid:\0" as *const u8 as *const c_char);
            if php_zend_type_core::ptr_is_present(s.is_null()) {
                s = s.add(::core::mem::size_of_val(b"TracerPid:\0") - 1);
                while *s == b' ' as c_char || *s == b'\t' as c_char {
                    s = s.add(1);
                }
                let pid = atoi(s);
                if php_zend_type_core::value_is_nonzero(pid) {
                    let mut out = [0 as c_char; 1024];
                    snprintf(
                        buf.as_mut_ptr(),
                        buf.len(),
                        b"/proc/%d/exe\0" as *const u8 as *const c_char,
                        pid,
                    );
                    if readlink(buf.as_ptr(), out.as_mut_ptr(), out.len() - 1) > 0 {
                        if !strstr(out.as_ptr(), b"gdb\0" as *const u8 as *const c_char)
                            .is_null()
                        {
                            ret = true;
                        }
                    }
                }
            }
        }

        close(fd);
    }

    ret
}

#[no_mangle]
pub unsafe extern "C" fn ir_gdb_register(
    name: *const c_char,
    start: *const c_void,
    size: usize,
    sp_offset: u32,
    sp_adjustment: u32,
) -> c_int {
    let mut ctx: ir_gdbjit_ctx = ::core::mem::zeroed();

    ctx.mcaddr = start as usize;
    ctx.szmcode = size as u32;
    ctx.name = name;
    ctx.filename = b"unknown\0" as *const u8 as *const c_char;
    ctx.lineno = 0;

    ir_gdbjit_buildobj(&raw mut ctx, sp_offset, sp_adjustment);

    ir_gdb_register_code(
        &raw const ctx.obj as *const c_void,
        ctx.objsize,
    ) as c_int
}

#[no_mangle]
pub unsafe extern "C" fn ir_gdb_init() {
    /* This might enable registration of all JIT-ed code, but unfortunately,
     * in case of many functions, this takes enormous time. */
    if ir_gdb_present() {
        // #if 0: _debug |= IR_DEBUG_GDB;
    }
}
