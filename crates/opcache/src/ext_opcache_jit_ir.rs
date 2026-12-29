//! Round 559 (JIT stage 2): shared IR types/constants/inline
//! helpers from `ext/opcache/jit/ir/ir.h`, `ir_private.h` and
//! `ir_x86.h` (x86_64 target, IR_PHP: ir_mem_* map to
//! emalloc/ecalloc/erealloc/efree, IR_PHP_OPS is empty), plus
//! the `ir.c` dependency subset that this round's four TUs
//! (ir_patch/ir_perf/ir_save/ir_check) link against, translated
//! faithfully so nothing is stubbed: the type/op tables
//! (ir.c:44-310, generated from the IR_TYPES/IR_OPS macro lists
//! exactly as the C preprocessor expands them),
//! ir_print_escaped_str / ir_print_const (ir.c:81-228),
//! ir_str / ir_strl / ir_get_str / ir_get_strl (ir.c:704-733),
//! ir_binding_find (ir.c:1190-1194) with the whole
//! ir_hashtab_*/ir_addrtab_* family (ir.c:1570-1805), the
//! memory API ir_mem_mmap/unmap/protect/unprotect/flush
//! (ir.c:1868-1975, non-Windows, HAVE_PKEY_MPROTECT is not
//! defined in this build), and ir_reg_name + ir_rule_name from
//! ir_x86.dasc:906-965,1119-1230 (the .dasc is the source; the
//! DynASM-generated ir_emit_x86.h is its expansion).
//!
//! Round 560 (JIT stage 3) adds the rest of ir.c except the
//! folding engine: construction (grow/init/free/truncate,
//! const/proto/emit families), use lists, array/list helpers,
//! alias analyses and the _ir_* construction API with
//! dominating predicates (ir.c:308-960, 1106-1570,
//! 1977-3444).
//!
//! Round 561 (JIT stage 3b) adds the folding engine:
//! ir_folding / ir_fold / ir_fold0-3 with _ir_fold_cse /
//! _ir_fold_cast (ir.c:861-1105), the 993 ir_fold.h patterns
//! (995 IR_FOLD lines minus 2 commented out; 3,599 lines)
//! in 306 shared bodies plus the generated ir_fold_hash.h
//! semi-perfect hash table (3,614 entries), script-generated
//! Rust from the C patterns (generator local only), and the
//! direct ir_fold dependents _ir_DIV, _ir_MOD,
//! _ir_ADD_OFFSET, _ir_VLOAD and _ir_LOAD. ir.c is now
//! 163/163 exported symbols. Nothing here is called yet and
//! nothing enables the JIT: it stays degraded-disabled
//! behind zend_jit_check_support FAILURE, as in round 558.
//!
//! Round 562 (JIT stage 4) adds the shared helpers the
//! ir_cfg/ir_dump TUs need: full BB/flags2 constants (fixing
//! IR_BB_LOOP_HEADER), live-info types, bitset/list/worklist/
//! bitqueue inline helpers and ir_next_control.

#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use ::core::ffi::{c_char, c_double, c_int, c_uint, c_void};

pub use crate::ext_opcache_jit_ir_strtab::{ir_ref, ir_strtab};

extern "C" {
    fn fprintf(stream: *mut libc::FILE, format: *const c_char, ...) -> c_int;
    fn fputs(s: *const c_char, stream: *mut libc::FILE) -> c_int;
    fn fputc(c: c_int, stream: *mut libc::FILE) -> c_int;
    fn snprintf(
        s: *mut c_char,
        n: usize,
        format: *const c_char,
        ...
    ) -> c_int;
    fn strtod(nptr: *const c_char, endptr: *mut *mut c_char) -> c_double;
}

/// `const char *table[N]` with C layout; Sync because the
/// pointed-to strings are immutable literals.
#[repr(transparent)]
pub struct IrPtrTable<const N: usize>(pub [*const c_char; N]);
unsafe impl<const N: usize> Sync for IrPtrTable<N> {}

// ir_mem_* under IR_PHP (ir_php.h:27-30).
pub unsafe fn ir_mem_malloc(size: usize) -> *mut c_void {
    crate::zend_alloc::_emalloc(size)
}
pub unsafe fn ir_mem_calloc(nmemb: usize, size: usize) -> *mut c_void {
    crate::zend_alloc::_ecalloc(nmemb, size)
}
pub unsafe fn ir_mem_realloc(ptr: *mut c_void, size: usize) -> *mut c_void {
    crate::zend_alloc::_erealloc(ptr, size)
}
pub unsafe fn ir_mem_free(ptr: *mut c_void) {
    crate::zend_alloc::_efree(ptr)
}

// @generated-tables-begin (tmp/r559/gen_tables.py from IR_TYPES/IR_OPS/IR_RULES/IR_GP_REGS/IR_FP_REGS)
pub const IR_VOID: u8 = 0;
pub const IR_BOOL: u8 = 1;
pub const IR_U8: u8 = 2;
pub const IR_U16: u8 = 3;
pub const IR_U32: u8 = 4;
pub const IR_U64: u8 = 5;
pub const IR_ADDR: u8 = 6;
pub const IR_CHAR: u8 = 7;
pub const IR_I8: u8 = 8;
pub const IR_I16: u8 = 9;
pub const IR_I32: u8 = 10;
pub const IR_I64: u8 = 11;
pub const IR_DOUBLE: u8 = 12;
pub const IR_FLOAT: u8 = 13;
pub const IR_LAST_TYPE: usize = 14;

pub const IR_NOP: u8 = 0;
pub const IR_C_BOOL: u8 = 1;
pub const IR_C_U8: u8 = 2;
pub const IR_C_U16: u8 = 3;
pub const IR_C_U32: u8 = 4;
pub const IR_C_U64: u8 = 5;
pub const IR_C_ADDR: u8 = 6;
pub const IR_C_CHAR: u8 = 7;
pub const IR_C_I8: u8 = 8;
pub const IR_C_I16: u8 = 9;
pub const IR_C_I32: u8 = 10;
pub const IR_C_I64: u8 = 11;
pub const IR_C_DOUBLE: u8 = 12;
pub const IR_C_FLOAT: u8 = 13;
pub const IR_EQ: u8 = 14;
pub const IR_NE: u8 = 15;
pub const IR_LT: u8 = 16;
pub const IR_GE: u8 = 17;
pub const IR_LE: u8 = 18;
pub const IR_GT: u8 = 19;
pub const IR_ULT: u8 = 20;
pub const IR_UGE: u8 = 21;
pub const IR_ULE: u8 = 22;
pub const IR_UGT: u8 = 23;
pub const IR_ORDERED: u8 = 24;
pub const IR_UNORDERED: u8 = 25;
pub const IR_ADD: u8 = 26;
pub const IR_SUB: u8 = 27;
pub const IR_MUL: u8 = 28;
pub const IR_DIV: u8 = 29;
pub const IR_MOD: u8 = 30;
pub const IR_NEG: u8 = 31;
pub const IR_ABS: u8 = 32;
pub const IR_SEXT: u8 = 33;
pub const IR_ZEXT: u8 = 34;
pub const IR_TRUNC: u8 = 35;
pub const IR_BITCAST: u8 = 36;
pub const IR_INT2FP: u8 = 37;
pub const IR_FP2INT: u8 = 38;
pub const IR_FP2FP: u8 = 39;
pub const IR_PROTO: u8 = 40;
pub const IR_ADD_OV: u8 = 41;
pub const IR_SUB_OV: u8 = 42;
pub const IR_MUL_OV: u8 = 43;
pub const IR_OVERFLOW: u8 = 44;
pub const IR_NOT: u8 = 45;
pub const IR_OR: u8 = 46;
pub const IR_AND: u8 = 47;
pub const IR_XOR: u8 = 48;
pub const IR_SHL: u8 = 49;
pub const IR_SHR: u8 = 50;
pub const IR_SAR: u8 = 51;
pub const IR_ROL: u8 = 52;
pub const IR_ROR: u8 = 53;
pub const IR_BSWAP: u8 = 54;
pub const IR_CTPOP: u8 = 55;
pub const IR_CTLZ: u8 = 56;
pub const IR_CTTZ: u8 = 57;
pub const IR_MIN: u8 = 58;
pub const IR_MAX: u8 = 59;
pub const IR_COND: u8 = 60;
pub const IR_VADDR: u8 = 61;
pub const IR_FRAME_ADDR: u8 = 62;
pub const IR_PHI: u8 = 63;
pub const IR_COPY: u8 = 64;
pub const IR_PI: u8 = 65;
pub const IR_ARGVAL: u8 = 66;
pub const IR_PARAM: u8 = 67;
pub const IR_VAR: u8 = 68;
pub const IR_FUNC_ADDR: u8 = 69;
pub const IR_FUNC: u8 = 70;
pub const IR_SYM: u8 = 71;
pub const IR_LABEL: u8 = 72;
pub const IR_STR: u8 = 73;
pub const IR_CALL: u8 = 74;
pub const IR_TAILCALL: u8 = 75;
pub const IR_ALLOCA: u8 = 76;
pub const IR_AFREE: u8 = 77;
pub const IR_BLOCK_BEGIN: u8 = 78;
pub const IR_BLOCK_END: u8 = 79;
pub const IR_VLOAD: u8 = 80;
pub const IR_VLOAD_v: u8 = 81;
pub const IR_VSTORE: u8 = 82;
pub const IR_VSTORE_v: u8 = 83;
pub const IR_RLOAD: u8 = 84;
pub const IR_RSTORE: u8 = 85;
pub const IR_LOAD: u8 = 86;
pub const IR_LOAD_v: u8 = 87;
pub const IR_STORE: u8 = 88;
pub const IR_STORE_v: u8 = 89;
pub const IR_TLS: u8 = 90;
pub const IR_TRAP: u8 = 91;
pub const IR_VA_START: u8 = 92;
pub const IR_VA_END: u8 = 93;
pub const IR_VA_COPY: u8 = 94;
pub const IR_VA_ARG: u8 = 95;
pub const IR_GUARD: u8 = 96;
pub const IR_GUARD_NOT: u8 = 97;
pub const IR_SNAPSHOT: u8 = 98;
pub const IR_START: u8 = 99;
pub const IR_ENTRY: u8 = 100;
pub const IR_BEGIN: u8 = 101;
pub const IR_IF_TRUE: u8 = 102;
pub const IR_IF_FALSE: u8 = 103;
pub const IR_CASE_VAL: u8 = 104;
pub const IR_CASE_RANGE: u8 = 105;
pub const IR_CASE_DEFAULT: u8 = 106;
pub const IR_MERGE: u8 = 107;
pub const IR_LOOP_BEGIN: u8 = 108;
pub const IR_END: u8 = 109;
pub const IR_LOOP_END: u8 = 110;
pub const IR_IF: u8 = 111;
pub const IR_SWITCH: u8 = 112;
pub const IR_IGOTO: u8 = 113;
pub const IR_IJMP: u8 = 114;
pub const IR_RETURN: u8 = 115;
pub const IR_UNREACHABLE: u8 = 116;
pub const IR_ASM: u8 = 117;
pub const IR_ASM_OUT: u8 = 118;
pub const IR_ASM_GOTO: u8 = 119;
pub const IR_EXITCALL: u8 = 120;
pub const IR_LAST_OP: usize = 121;

#[no_mangle]
pub static ir_type_flags: [u8; IR_LAST_TYPE] = [0, ((1<<7)|(1<<5))|1, ((1<<5))|1, ((1<<5))|2, ((1<<5))|4, ((1<<5))|8, ((1<<7)|(1<<5))|8, ((1<<7)|(1<<4))|1, ((1<<4))|1, ((1<<4))|2, ((1<<4))|4, ((1<<4))|8, ((1<<6))|8, ((1<<6))|4];
#[no_mangle]
pub static ir_type_name: IrPtrTable<IR_LAST_TYPE> = IrPtrTable([c"void".as_ptr(), c"BOOL".as_ptr(), c"U8".as_ptr(), c"U16".as_ptr(), c"U32".as_ptr(), c"U64".as_ptr(), c"ADDR".as_ptr(), c"CHAR".as_ptr(), c"I8".as_ptr(), c"I16".as_ptr(), c"I32".as_ptr(), c"I64".as_ptr(), c"DOUBLE".as_ptr(), c"FLOAT".as_ptr()]);
#[no_mangle]
pub static ir_type_size: [u8; IR_LAST_TYPE] = [0, 1, 1, 2, 4, 8, 8, 1, 1, 2, 4, 8, 8, 4];
#[no_mangle]
pub static ir_type_cname: IrPtrTable<IR_LAST_TYPE> = IrPtrTable([c"void".as_ptr(), c"bool".as_ptr(), c"uint8_t".as_ptr(), c"uint16_t".as_ptr(), c"uint32_t".as_ptr(), c"uint64_t".as_ptr(), c"uintptr_t".as_ptr(), c"char".as_ptr(), c"int8_t".as_ptr(), c"int16_t".as_ptr(), c"int32_t".as_ptr(), c"int64_t".as_ptr(), c"double".as_ptr(), c"float".as_ptr()]);
#[no_mangle]
pub static ir_op_name: IrPtrTable<IR_LAST_OP> = IrPtrTable([
    c"NOP".as_ptr(),
    c"C_BOOL".as_ptr(),
    c"C_U8".as_ptr(),
    c"C_U16".as_ptr(),
    c"C_U32".as_ptr(),
    c"C_U64".as_ptr(),
    c"C_ADDR".as_ptr(),
    c"C_CHAR".as_ptr(),
    c"C_I8".as_ptr(),
    c"C_I16".as_ptr(),
    c"C_I32".as_ptr(),
    c"C_I64".as_ptr(),
    c"C_DOUBLE".as_ptr(),
    c"C_FLOAT".as_ptr(),
    c"EQ".as_ptr(),
    c"NE".as_ptr(),
    c"LT".as_ptr(),
    c"GE".as_ptr(),
    c"LE".as_ptr(),
    c"GT".as_ptr(),
    c"ULT".as_ptr(),
    c"UGE".as_ptr(),
    c"ULE".as_ptr(),
    c"UGT".as_ptr(),
    c"ORDERED".as_ptr(),
    c"UNORDERED".as_ptr(),
    c"ADD".as_ptr(),
    c"SUB".as_ptr(),
    c"MUL".as_ptr(),
    c"DIV".as_ptr(),
    c"MOD".as_ptr(),
    c"NEG".as_ptr(),
    c"ABS".as_ptr(),
    c"SEXT".as_ptr(),
    c"ZEXT".as_ptr(),
    c"TRUNC".as_ptr(),
    c"BITCAST".as_ptr(),
    c"INT2FP".as_ptr(),
    c"FP2INT".as_ptr(),
    c"FP2FP".as_ptr(),
    c"PROTO".as_ptr(),
    c"ADD_OV".as_ptr(),
    c"SUB_OV".as_ptr(),
    c"MUL_OV".as_ptr(),
    c"OVERFLOW".as_ptr(),
    c"NOT".as_ptr(),
    c"OR".as_ptr(),
    c"AND".as_ptr(),
    c"XOR".as_ptr(),
    c"SHL".as_ptr(),
    c"SHR".as_ptr(),
    c"SAR".as_ptr(),
    c"ROL".as_ptr(),
    c"ROR".as_ptr(),
    c"BSWAP".as_ptr(),
    c"CTPOP".as_ptr(),
    c"CTLZ".as_ptr(),
    c"CTTZ".as_ptr(),
    c"MIN".as_ptr(),
    c"MAX".as_ptr(),
    c"COND".as_ptr(),
    c"VADDR".as_ptr(),
    c"FRAME_ADDR".as_ptr(),
    c"PHI".as_ptr(),
    c"COPY".as_ptr(),
    c"PI".as_ptr(),
    c"ARGVAL".as_ptr(),
    c"PARAM".as_ptr(),
    c"VAR".as_ptr(),
    c"FUNC_ADDR".as_ptr(),
    c"FUNC".as_ptr(),
    c"SYM".as_ptr(),
    c"LABEL".as_ptr(),
    c"STR".as_ptr(),
    c"CALL".as_ptr(),
    c"TAILCALL".as_ptr(),
    c"ALLOCA".as_ptr(),
    c"AFREE".as_ptr(),
    c"BLOCK_BEGIN".as_ptr(),
    c"BLOCK_END".as_ptr(),
    c"VLOAD".as_ptr(),
    c"VLOAD_v".as_ptr(),
    c"VSTORE".as_ptr(),
    c"VSTORE_v".as_ptr(),
    c"RLOAD".as_ptr(),
    c"RSTORE".as_ptr(),
    c"LOAD".as_ptr(),
    c"LOAD_v".as_ptr(),
    c"STORE".as_ptr(),
    c"STORE_v".as_ptr(),
    c"TLS".as_ptr(),
    c"TRAP".as_ptr(),
    c"VA_START".as_ptr(),
    c"VA_END".as_ptr(),
    c"VA_COPY".as_ptr(),
    c"VA_ARG".as_ptr(),
    c"GUARD".as_ptr(),
    c"GUARD_NOT".as_ptr(),
    c"SNAPSHOT".as_ptr(),
    c"START".as_ptr(),
    c"ENTRY".as_ptr(),
    c"BEGIN".as_ptr(),
    c"IF_TRUE".as_ptr(),
    c"IF_FALSE".as_ptr(),
    c"CASE_VAL".as_ptr(),
    c"CASE_RANGE".as_ptr(),
    c"CASE_DEFAULT".as_ptr(),
    c"MERGE".as_ptr(),
    c"LOOP_BEGIN".as_ptr(),
    c"END".as_ptr(),
    c"LOOP_END".as_ptr(),
    c"IF".as_ptr(),
    c"SWITCH".as_ptr(),
    c"IGOTO".as_ptr(),
    c"IJMP".as_ptr(),
    c"RETURN".as_ptr(),
    c"UNREACHABLE".as_ptr(),
    c"ASM".as_ptr(),
    c"ASM_OUT".as_ptr(),
    c"ASM_GOTO".as_ptr(),
    c"EXITCALL".as_ptr(),
]);
#[no_mangle]
pub static ir_op_flags: [u32; IR_LAST_OP] = [
    0x00000000, // NOP v ___ ___ ___
    0x00000100, // C_BOOL r0 ___ ___ ___
    0x00000100, // C_U8 r0 ___ ___ ___
    0x00000100, // C_U16 r0 ___ ___ ___
    0x00000100, // C_U32 r0 ___ ___ ___
    0x00000100, // C_U64 r0 ___ ___ ___
    0x00000100, // C_ADDR r0 ___ ___ ___
    0x00000100, // C_CHAR r0 ___ ___ ___
    0x00000100, // C_I8 r0 ___ ___ ___
    0x00000100, // C_I16 r0 ___ ___ ___
    0x00000100, // C_I32 r0 ___ ___ ___
    0x00000100, // C_I64 r0 ___ ___ ___
    0x00000100, // C_DOUBLE r0 ___ ___ ___
    0x00000100, // C_FLOAT r0 ___ ___ ___
    0x01100912, // EQ d2C def def ___
    0x01100912, // NE d2C def def ___
    0x01100112, // LT d2 def def ___
    0x01100112, // GE d2 def def ___
    0x01100112, // LE d2 def def ___
    0x01100112, // GT d2 def def ___
    0x01100112, // ULT d2 def def ___
    0x01100112, // UGE d2 def def ___
    0x01100112, // ULE d2 def def ___
    0x01100112, // UGT d2 def def ___
    0x01100112, // ORDERED d2 def def ___
    0x01100112, // UNORDERED d2 def def ___
    0x01100912, // ADD d2C def def ___
    0x01100112, // SUB d2 def def ___
    0x01100912, // MUL d2C def def ___
    0x6110011b, // DIV d3 def def grd
    0x6110011b, // MOD d3 def def grd
    0x00100109, // NEG d1 def ___ ___
    0x00100109, // ABS d1 def ___ ___
    0x00100109, // SEXT d1 def ___ ___
    0x00100109, // ZEXT d1 def ___ ___
    0x00100109, // TRUNC d1 def ___ ___
    0x00100109, // BITCAST d1 def ___ ___
    0x00100109, // INT2FP d1 def ___ ___
    0x00100109, // FP2INT d1 def ___ ___
    0x00100109, // FP2FP d1 def ___ ___
    0x0a100111, // PROTO d1X1 def pro ___
    0x01100912, // ADD_OV d2C def def ___
    0x01100112, // SUB_OV d2 def def ___
    0x01100912, // MUL_OV d2C def def ___
    0x00100109, // OVERFLOW d1 def ___ ___
    0x00100109, // NOT d1 def ___ ___
    0x01100912, // OR d2C def def ___
    0x01100912, // AND d2C def def ___
    0x01100912, // XOR d2C def def ___
    0x01100112, // SHL d2 def def ___
    0x01100112, // SHR d2 def def ___
    0x01100112, // SAR d2 def def ___
    0x01100112, // ROL d2 def def ___
    0x01100112, // ROR d2 def def ___
    0x00100109, // BSWAP d1 def ___ ___
    0x00100109, // CTPOP d1 def ___ ___
    0x00100109, // CTLZ d1 def ___ ___
    0x00100109, // CTTZ d1 def ___ ___
    0x01100912, // MIN d2C def def ___
    0x01100912, // MAX d2C def def ___
    0x1110011b, // COND d3 def def def
    0x00100109, // VADDR d1 var ___ ___
    0x00000100, // FRAME_ADDR d0 ___ ___ ___
    0x11408104, // PHI pN reg def def
    0x09100111, // COPY d1X1 def opt ___
    0x01408112, // PI p2 reg def ___
    0x88100119, // ARGVAL d1X2 def num num
    0x87408119, // PARAM p1X2 reg str num
    0x07408111, // VAR p1X1 reg str ___
    0x00000100, // FUNC_ADDR r0 ___ ___ ___
    0x00000100, // FUNC r0 ___ ___ ___
    0x00000100, // SYM r0 ___ ___ ___
    0x00000100, // LABEL r0 ___ ___ ___
    0x00000100, // STR r0 ___ ___ ___
    0x11200644, // CALL xN src def def
    0x11200644, // TAILCALL xN src def def
    0x012006d2, // ALLOCA a2 src def ___
    0x012006d2, // AFREE a2 src def ___
    0x002006c9, // BLOCK_BEGIN a1 src ___ ___
    0x012006d2, // BLOCK_END a2 src def ___
    0x01200612, // VLOAD l2 src var ___
    0x01200612, // VLOAD_v l2 src var ___
    0x1120069b, // VSTORE s3 src var def
    0x1120069b, // VSTORE_v s3 src var def
    0x98200619, // RLOAD l1X2 src num opt
    0x8120069a, // RSTORE s2X1 src def num
    0x01200612, // LOAD l2 src ref ___
    0x01200612, // LOAD_v l2 src ref ___
    0x1120069b, // STORE s3 src ref def
    0x1120069b, // STORE_v s3 src ref def
    0x88200619, // TLS l1X2 src num num
    0x00200649, // TRAP x1 src ___ ___
    0x01200652, // VA_START x2 src def ___
    0x01200652, // VA_END x2 src def ___
    0x1120065b, // VA_COPY x3 src def def
    0x9120065a, // VA_ARG x2X1 src def opt
    0x1120021b, // GUARD c3 src def def
    0x1120021b, // GUARD_NOT c3 src def def
    0x11200644, // SNAPSHOT xN src def def
    0x00501208, // START S0X1 ret ___ ___
    0x08201211, // ENTRY S1X1 src num ___
    0x03201211, // BEGIN S1X1 src lbl ___
    0x09201211, // IF_TRUE S1X1 src prb ___
    0x09201211, // IF_FALSE S1X1 src prb ___
    0x9120121a, // CASE_VAL S2X1 src def prb
    0x1120121b, // CASE_RANGE S3 src def def
    0x09201211, // CASE_DEFAULT S1X1 src prb ___
    0x22201204, // MERGE SN src src src
    0x22201204, // LOOP_BEGIN SN src src src
    0x00202209, // END E1 src ___ ___
    0x00202209, // LOOP_END E1 src ___ ___
    0x01202212, // IF E2 src def ___
    0x01202212, // SWITCH E2 src def ___
    0x01202212, // IGOTO E2 src def ___
    0x5120621a, // IJMP T2X1 src def ret
    0x5120621a, // RETURN T2X1 src def ret
    0x50206219, // UNREACHABLE T1X2 src ___ ret
    0x11200644, // ASM xN src def def
    0x00200649, // ASM_OUT x1 src ___ ___
    0x00202209, // ASM_GOTO E1 src ___ ___
    0x01200652, // EXITCALL x2 src def ___
];

static _ir_reg_name: IrPtrTable<36> = IrPtrTable([c"rax".as_ptr(), c"rcx".as_ptr(), c"rdx".as_ptr(), c"rbx".as_ptr(), c"rsp".as_ptr(), c"rbp".as_ptr(), c"rsi".as_ptr(), c"rdi".as_ptr(), c"r8".as_ptr(), c"r9".as_ptr(), c"r10".as_ptr(), c"r11".as_ptr(), c"r12".as_ptr(), c"r13".as_ptr(), c"r14".as_ptr(), c"r15".as_ptr(), c"xmm0".as_ptr(), c"xmm1".as_ptr(), c"xmm2".as_ptr(), c"xmm3".as_ptr(), c"xmm4".as_ptr(), c"xmm5".as_ptr(), c"xmm6".as_ptr(), c"xmm7".as_ptr(), c"xmm8".as_ptr(), c"xmm9".as_ptr(), c"xmm10".as_ptr(), c"xmm11".as_ptr(), c"xmm12".as_ptr(), c"xmm13".as_ptr(), c"xmm14".as_ptr(), c"xmm15".as_ptr(), c"ALL".as_ptr(), c"SCRATCH".as_ptr(), c"SCRATCH_MS".as_ptr(), c"SCRATCH_PN".as_ptr()]);
static _ir_reg_name32: IrPtrTable<32> = IrPtrTable([c"eax".as_ptr(), c"ecx".as_ptr(), c"edx".as_ptr(), c"ebx".as_ptr(), c"esp".as_ptr(), c"ebp".as_ptr(), c"esi".as_ptr(), c"edi".as_ptr(), c"r8d".as_ptr(), c"r9d".as_ptr(), c"r10d".as_ptr(), c"r11d".as_ptr(), c"r12d".as_ptr(), c"r13d".as_ptr(), c"r14d".as_ptr(), c"r15d".as_ptr(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null()]);
static _ir_reg_name16: IrPtrTable<32> = IrPtrTable([c"ax".as_ptr(), c"cx".as_ptr(), c"dx".as_ptr(), c"bx".as_ptr(), c"__".as_ptr(), c"bp".as_ptr(), c"si".as_ptr(), c"di".as_ptr(), c"r8w".as_ptr(), c"r9w".as_ptr(), c"r10w".as_ptr(), c"r11w".as_ptr(), c"r12w".as_ptr(), c"r13w".as_ptr(), c"r14w".as_ptr(), c"r15w".as_ptr(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null()]);
static _ir_reg_name8: IrPtrTable<32> = IrPtrTable([c"al".as_ptr(), c"cl".as_ptr(), c"dl".as_ptr(), c"bl".as_ptr(), c"__".as_ptr(), c"r5b".as_ptr(), c"r6b".as_ptr(), c"r7b".as_ptr(), c"r8b".as_ptr(), c"r9b".as_ptr(), c"r10b".as_ptr(), c"r11b".as_ptr(), c"r12b".as_ptr(), c"r13b".as_ptr(), c"r14b".as_ptr(), c"r15b".as_ptr(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null(), ::core::ptr::null()]);

// ir_rule_name[IR_LAST_OP] = { NULL, IR_RULES(IR_RULE_NAME), NULL } (ir_x86.dasc:1224);
// the declared size is IR_LAST_OP, so entries past the initializer are NULL.
#[no_mangle]
pub static ir_rule_name: IrPtrTable<IR_LAST_OP> = IrPtrTable([
    ::core::ptr::null(),
    c"CMP_INT".as_ptr(),
    c"CMP_FP".as_ptr(),
    c"MUL_INT".as_ptr(),
    c"DIV_INT".as_ptr(),
    c"MOD_INT".as_ptr(),
    c"TEST_INT".as_ptr(),
    c"SETCC_INT".as_ptr(),
    c"TESTCC_INT".as_ptr(),
    c"LEA_OB".as_ptr(),
    c"LEA_SI".as_ptr(),
    c"LEA_SIB".as_ptr(),
    c"LEA_IB".as_ptr(),
    c"LEA_SI_O".as_ptr(),
    c"LEA_SIB_O".as_ptr(),
    c"LEA_IB_O".as_ptr(),
    c"LEA_I_OB".as_ptr(),
    c"LEA_OB_I".as_ptr(),
    c"LEA_OB_SI".as_ptr(),
    c"LEA_SI_OB".as_ptr(),
    c"LEA_B_SI".as_ptr(),
    c"LEA_SI_B".as_ptr(),
    c"LEA_B_SI_O".as_ptr(),
    c"LEA_SI_B_O".as_ptr(),
    c"LEA_SYM_O".as_ptr(),
    c"LEA_O_SYM".as_ptr(),
    c"INC".as_ptr(),
    c"DEC".as_ptr(),
    c"MUL_PWR2".as_ptr(),
    c"DIV_PWR2".as_ptr(),
    c"MOD_PWR2".as_ptr(),
    c"SDIV_PWR2".as_ptr(),
    c"SMOD_PWR2".as_ptr(),
    c"BOOL_NOT".as_ptr(),
    c"BOOL_NOT_INT".as_ptr(),
    c"ABS_INT".as_ptr(),
    c"OP_INT".as_ptr(),
    c"OP_FP".as_ptr(),
    c"IMUL3".as_ptr(),
    c"BINOP_INT".as_ptr(),
    c"BINOP_SSE2".as_ptr(),
    c"BINOP_AVX".as_ptr(),
    c"SHIFT".as_ptr(),
    c"SHIFT_CONST".as_ptr(),
    c"COPY_INT".as_ptr(),
    c"COPY_FP".as_ptr(),
    c"CMP_AND_STORE_INT".as_ptr(),
    c"CMP_AND_BRANCH_INT".as_ptr(),
    c"CMP_AND_BRANCH_FP".as_ptr(),
    c"TEST_AND_BRANCH_INT".as_ptr(),
    c"JCC_INT".as_ptr(),
    c"COND_TEST_INT".as_ptr(),
    c"COND_CMP_INT".as_ptr(),
    c"COND_CMP_FP".as_ptr(),
    c"GUARD_CMP_INT".as_ptr(),
    c"GUARD_CMP_FP".as_ptr(),
    c"GUARD_TEST_INT".as_ptr(),
    c"GUARD_JCC_INT".as_ptr(),
    c"GUARD_OVERFLOW".as_ptr(),
    c"OVERFLOW_AND_BRANCH".as_ptr(),
    c"MIN_MAX_INT".as_ptr(),
    c"MEM_OP_INT".as_ptr(),
    c"MEM_INC".as_ptr(),
    c"MEM_DEC".as_ptr(),
    c"MEM_MUL_PWR2".as_ptr(),
    c"MEM_DIV_PWR2".as_ptr(),
    c"MEM_MOD_PWR2".as_ptr(),
    c"MEM_BINOP_INT".as_ptr(),
    c"MEM_SHIFT".as_ptr(),
    c"MEM_SHIFT_CONST".as_ptr(),
    c"REG_BINOP_INT".as_ptr(),
    c"VSTORE_INT".as_ptr(),
    c"VSTORE_FP".as_ptr(),
    c"LOAD_INT".as_ptr(),
    c"LOAD_FP".as_ptr(),
    c"STORE_INT".as_ptr(),
    c"STORE_FP".as_ptr(),
    c"IF_INT".as_ptr(),
    c"RETURN_VOID".as_ptr(),
    c"RETURN_INT".as_ptr(),
    c"RETURN_FP".as_ptr(),
    c"BIT_COUNT".as_ptr(),
    c"SSE_SQRT".as_ptr(),
    c"SSE_RINT".as_ptr(),
    c"SSE_FLOOR".as_ptr(),
    c"SSE_CEIL".as_ptr(),
    c"SSE_TRUNC".as_ptr(),
    c"SSE_NEARBYINT".as_ptr(),
    c"BIT_OP".as_ptr(),
    c"IGOTO_DUP".as_ptr(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
    ::core::ptr::null(),
]);
// @generated-tables-end

// Type aliases / derived constants (ir.h:156-166, IR_64).
pub const IR_SIZE_T: u8 = IR_U64;
pub const IR_SSIZE_T: u8 = IR_I64;
pub const IR_UINTPTR_T: u8 = IR_U64;
pub const IR_INTPTR_T: u8 = IR_I64;
pub const IR_C_UINTPTR: u8 = IR_U64;
pub const IR_C_INTPTR: u8 = IR_I64;

// IR_IS_TYPE_* (ir.h:143-146).
pub fn ir_is_type_unsigned(t: u8) -> bool {
    t < IR_CHAR
}
pub fn ir_is_type_signed(t: u8) -> bool {
    t >= IR_CHAR && t < IR_DOUBLE
}
pub fn ir_is_type_int(t: u8) -> bool {
    t < IR_DOUBLE
}
pub fn ir_is_type_fp(t: u8) -> bool {
    t >= IR_DOUBLE
}

// References (ir.h:429-439).
pub const IR_UNUSED: ir_ref = 0;
pub const IR_NULL: ir_ref = -1;
pub const IR_FALSE: ir_ref = -2;
pub const IR_TRUE: ir_ref = -3;
pub const IR_LAST_FOLDABLE_OP: u8 = IR_COPY;
pub fn ir_is_const_ref(ref_: ir_ref) -> bool {
    php_zend_type_core::value_is_negative(ref_)
}

/// `typedef enum _ir_type ir_type` (ir.h:150-154): C enum,
/// int-sized at function boundaries; insn.type is uint8_t.
pub type ir_type = c_int;
/// `typedef enum _ir_op ir_op` (ir.h:401-407).
pub type ir_op = c_int;

/// `typedef union _ir_val` (ir.h:448-483), little-endian
/// IR_64 layout: the low 32 bits overlay u32/i32/f/name/str
/// and the u16/u8 sub-unions.
#[repr(C)]
#[derive(Clone, Copy)]
pub union ir_val {
    pub d: f64,
    pub u64_: u64,
    pub i64_: i64,
    pub addr: usize,
    pub ptr: *mut c_void,
    pub u32_: u32,
    pub i32_: i32,
    pub f: f32,
    pub name: ir_ref,
    pub str_: ir_ref,
    pub u16_: u16,
    pub i16_: i16,
    pub u8_: u8,
    pub i8_: i8,
    pub b: bool,
    pub c: c_char,
}

/// `typedef struct _ir_insn` (ir.h:487-520), little-endian:
/// {op, type, inputs_count/proto/prev_insn_offset, op1} then
/// {op2, op3} overlaying val. Extra operands of var-input
/// insns live in the following insn slots, addressed in C as
/// insn->ops[n] (ops[1]=op1, ops[2]=op2, ...).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ir_insn {
    pub op: u8,
    pub type_: u8,
    pub inputs_count: u16,
    pub op1: ir_ref,
    pub op2: ir_ref,
    pub op3: ir_ref,
}

impl ir_insn {
    /// insn->proto overlays inputs_count (ir.h:501).
    pub fn proto(&self) -> u16 {
        self.inputs_count
    }
    /// insn->opt (ir.h:503): op | type<<8.
    pub fn opt(&self) -> u16 {
        (self.op as u16) | ((self.type_ as u16) << 8)
    }
    /// insn->optx (ir.h:504): op | type<<8 | inputs_count<<16.
    pub fn optx(&self) -> u32 {
        (self.op as u32)
            | ((self.type_ as u32) << 8)
            | ((self.inputs_count as u32) << 16)
    }
    /// insn->val (ir.h:518), overlaying op2/op3.
    pub fn val(&self) -> ir_val {
        ir_val {
            u64_: (self.op2 as u32 as u64) | ((self.op3 as u32 as u64) << 32),
        }
    }
    /// insn->ops[n] for n >= 1 (ir.h:505,798-802).
    pub unsafe fn ops(&self, n: i32) -> ir_ref {
        *(self as *const ir_insn as *const ir_ref).add(n as usize)
    }
}

// Context flags used by this round's TUs (ir.h:550-604).
pub const IR_PROTO_MASK: u32 = 0xff;
pub const IR_CALL_CONV_MASK: u32 = 0x0f;
pub const IR_VARARG_FUNC: u32 = 1 << 4;
pub const IR_CONST_FUNC: u32 = 1 << 5;
pub const IR_PURE_FUNC: u32 = 1 << 6;
pub const IR_STATIC: u32 = 1 << 9;
pub const IR_CC_DEFAULT: u32 = 0x00;
pub const IR_CC_BUILTIN: u32 = 0x01;
pub const IR_CC_FASTCALL: u32 = 0x02;
pub const IR_CC_PRESERVE_NONE: u32 = 0x03;
pub const IR_CC_X86_64_SYSV: u32 = 0x08;
pub const IR_CC_X86_64_MS: u32 = 0x09;

// Register flags (ir.h:857-864).
pub const IR_REG_NONE: i8 = -1;
pub const IR_REG_SPILL_LOAD: i8 = 1 << 6;
pub const IR_REG_SPILL_STORE: i8 = 1 << 6;
pub const IR_REG_SPILL_SPECIAL: i8 = -128; // (1<<7) as int8_t
pub fn ir_reg_num(r: i8) -> i8 {
    if r == IR_REG_NONE {
        IR_REG_NONE
    } else {
        r & !(IR_REG_SPILL_LOAD | IR_REG_SPILL_STORE | IR_REG_SPILL_SPECIAL)
    }
}

// x86_64 registers (ir_x86.h: IR_GP_REGS 16 + IR_FP_REGS 16).
pub const IR_REG_FP_FIRST: i8 = 16; // IR_REG_XMM0
pub const IR_REG_NUM: i8 = 32;

/// `typedef struct _ir_code_buffer` (ir.h:627-631).
#[repr(C)]
pub struct ir_code_buffer {
    pub start: *mut c_void,
    pub end: *mut c_void,
    pub pos: *mut c_void,
}

/// `typedef struct {int size, align, offset;} ir_value_param`
/// (ir.h:633-637).
#[repr(C)]
pub struct ir_value_param {
    pub size: c_int,
    pub align: c_int,
    pub offset: c_int,
}

/// `typedef struct _ir_proto_t` (ir.h:755-760). param_types
/// is declared [5] but protos are stored in the strtab with
/// exactly params_count bytes (ir_proto_* in ir.c).
#[repr(C)]
pub struct ir_proto_t {
    pub flags: u8,
    pub ret_type: u8,
    pub params_count: u8,
    pub param_types: [u8; 5],
}

/// `typedef int8_t ir_regs[4]` (ir.h:617).
pub type ir_regs = [i8; 4];

pub type ir_snapshot_create_t =
    php_zend_layout::OptExternFn2<*mut ir_ctx, ir_ref, ()>;

// Live info (ir_private.h:1197-1293).
pub type ir_live_pos = ir_ref;
pub const IR_SUB_REFS_COUNT: ir_ref = 4;
pub fn ir_live_pos_to_ref(pos: ir_live_pos) -> ir_ref {
    pos / IR_SUB_REFS_COUNT
}
pub fn ir_live_pos_to_sub_ref(pos: ir_live_pos) -> ir_ref {
    pos % IR_SUB_REFS_COUNT
}
pub const IR_USE_MUST_BE_IN_REG: u32 = 1 << 0;
pub const IR_FUSED_USE: u32 = 1 << 6;
pub const IR_PHI_USE: u32 = 1 << 7;
pub const IR_LIVE_INTERVAL_SPILL_SPECIAL: u32 = 1 << 6;

#[repr(C)]
pub struct ir_use_pos {
    pub op_num: u16,
    pub hint: i8,
    pub flags: u8,
    pub hint_ref: ir_ref,
    pub pos: ir_live_pos,
    pub next: *mut ir_use_pos,
}

#[repr(C)]
pub struct ir_live_range {
    pub start: ir_live_pos,
    pub end: ir_live_pos,
    pub next: *mut ir_live_range,
}

#[repr(C)]
pub struct ir_live_interval {
    pub type_: u8,
    pub reg: i8,
    pub flags: u16,
    // union { vreg, tmp_ref }
    pub vreg: i32,
    // union { stack_spill_pos, tmp_op_num }
    pub stack_spill_pos: i32,
    pub end: ir_live_pos,
    pub range: ir_live_range,
    pub current_range: *mut ir_live_range,
    pub use_pos: *mut ir_use_pos,
    pub next: *mut ir_live_interval,
    pub list_next: *mut ir_live_interval,
}
impl ir_live_interval {
    pub fn tmp_ref(&self) -> i32 { self.vreg }
    pub fn set_tmp_ref(&mut self, v: i32) { self.vreg = v; }
    pub fn set_vreg(&mut self, v: i32) { self.vreg = v; }
    pub fn stack_spill_pos(&self) -> i32 { self.stack_spill_pos }
    pub fn set_stack_spill_pos(&mut self, v: i32) { self.stack_spill_pos = v; }
    pub fn tmp_op_num(&self) -> ir_ref { self.stack_spill_pos }
    pub fn set_tmp_op_num(&mut self, v: ir_ref) { self.stack_spill_pos = v; }
}
#[repr(C)]
pub struct ir_loader {
    _private: [u8; 0],
}

pub const IR_CONST_HASH_SIZE: usize = 64;

/// `struct _ir_ctx` (ir.h:641-716), x86_64 (no IR_TARGET_X86
/// ret_slot, no AARCH64 fields). The data/control/bb_start/
/// vars union is one pointer-sized slot.
#[repr(C)]
pub struct ir_ctx {
    pub ir_base: *mut ir_insn,
    pub insns_count: ir_ref,
    pub insns_limit: ir_ref,
    pub consts_count: ir_ref,
    pub consts_limit: ir_ref,
    pub const_hash_mask: usize,
    pub const_hash: *mut ir_ref,
    pub flags: u32,
    pub flags2: u32,
    pub ret_type: ir_type,
    pub mflags: u32,
    pub status: i32,
    pub fold_cse_limit: ir_ref,
    pub fold_insn: ir_insn,
    pub value_params: *mut ir_value_param,
    pub binding: *mut ir_hashtab,
    pub use_lists: *mut ir_use_list,
    pub use_edges: *mut ir_ref,
    pub use_edges_count: ir_ref,
    pub cfg_blocks_count: u32,
    pub cfg_edges_count: u32,
    pub cfg_blocks: *mut ir_block,
    pub cfg_edges: *mut u32,
    pub cfg_map: *mut u32,
    pub cfg_schedule: *mut u32,
    pub rules: *mut u32,
    pub vregs: *mut u32,
    pub vregs_count: ir_ref,
    pub spill_base: i32,
    pub fixed_regset: u64,
    pub fixed_stack_red_zone: i32,
    pub fixed_stack_frame_size: i32,
    pub fixed_call_stack_size: i32,
    pub fixed_save_regset: u64,
    pub locals_area_size: u32,
    pub gp_reg_params: u32,
    pub fp_reg_params: u32,
    pub param_stack_size: i32,
    pub live_intervals: *mut *mut ir_live_interval,
    pub arena: *mut ir_arena,
    pub unused_ranges: *mut ir_live_range,
    pub regs: *mut ir_regs,
    pub fused_regs: *mut ir_strtab,
    pub prev_ref: *mut ir_ref,
    pub data: *mut c_void,
    pub snapshot_create: ir_snapshot_create_t,
    pub stack_frame_size: i32,
    pub call_stack_size: i32,
    pub used_preserved_regs: u64,
    pub ret_slot: i32,
    pub rodata_offset: u32,
    pub jmp_table_offset: u32,
    pub entries_count: u32,
    pub entries: *mut u32,
    pub osr_entry_loads: *mut c_void,
    pub code_buffer: *mut ir_code_buffer,
    pub loader: *mut ir_loader,
    pub strtab: ir_strtab,
    pub prev_insn_chain: [ir_ref; IR_LAST_FOLDABLE_OP as usize + 1],
    pub _const_hash: [ir_ref; IR_CONST_HASH_SIZE],
}

/// `struct _ir_use_list` (ir_private.h:1044-1047).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ir_use_list {
    pub refs: ir_ref,
    pub count: ir_ref,
}

/// `struct _ir_block` (ir_private.h:1139-1162); the
/// dom_parent/idom, dom_depth/postnum and loop_depth/
/// next_succ unions share one u32 slot each.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ir_block {
    pub flags: u32,
    pub start: ir_ref,
    pub end: ir_ref,
    pub successors: u32,
    pub successors_count: u32,
    pub predecessors: u32,
    pub predecessors_count: u32,
    pub dom_parent: u32,
    pub dom_depth: u32,
    pub dom_child: u32,
    pub dom_next_child: u32,
    pub loop_header: u32,
    pub loop_depth: u32,
}

// BB flags (ir_private.h:1118-1137); round 562 fixes
// IR_BB_LOOP_HEADER (was 1<<2, the IR_BB_ENTRY bit) and
// adds the remaining flags plus flags2/ctx constants.
pub const IR_BB_UNREACHABLE: u32 = 1 << 0;
pub const IR_BB_START: u32 = 1 << 1;
pub const IR_BB_ENTRY: u32 = 1 << 2;
pub const IR_BB_LOOP_HEADER: u32 = 1 << 3;
pub const IR_BB_IRREDUCIBLE_LOOP: u32 = 1 << 4;
pub const IR_BB_DESSA_MOVES: u32 = 1 << 5;
pub const IR_BB_EMPTY: u32 = 1 << 6;
pub const IR_BB_PREV_EMPTY_ENTRY: u32 = 1 << 7;
pub const IR_BB_OSR_ENTRY_LOADS: u32 = 1 << 8;
pub const IR_BB_LOOP_WITH_ENTRY: u32 = 1 << 9;
pub const IR_BB_ALIGN_LOOP: u32 = 1 << 14;
pub const IR_BB_LOOP_WITH_ENTRY_IN_PREDS: u32 = 1 << 18;
pub const IR_BB_HAS_PHI: u32 = 1 << 10;
pub const IR_BB_HAS_PI: u32 = 1 << 11;
pub const IR_BB_HAS_PARAM: u32 = 1 << 12;
pub const IR_BB_HAS_VAR: u32 = 1 << 13;

pub const IR_CFG_HAS_LOOPS: u32 = 1 << 0;
pub const IR_IRREDUCIBLE_CFG: u32 = 1 << 1;
pub const IR_CFG_REACHABLE: u32 = 1 << 26;
pub const IR_NO_LOOPS: u32 = 1 << 25;
pub const IR_MERGE_EMPTY_ENTRIES: u32 = 1 << 18;
pub const IR_REG_SET_NUM: i32 = 36;

// Private ctx flags (ir_private.h:1009-1014).
pub const IR_LINEAR: u32 = 1 << 5;
// Round 564 (ir_sccp.c): ctx flags / flags2 bits it reads.
pub const IR_OPT_CFG: u32 = 1 << 21; // ir.h:578
pub const IR_OPT_IN_SCCP: u32 = 1 << 4; // ir_private.h:1013
pub const IR_MEM2SSA_VARS: u32 = 1 << 25; // ir_private.h:1026

// Op flags / operand kinds (ir_private.h:926-973).
pub const IR_OP_FLAG_EDGES_MASK: u32 = 0x03;
pub const IR_OP_FLAG_VAR_INPUTS: u32 = 0x04;
pub const IR_OP_FLAG_OPERANDS_MASK: u32 = 0x18;
pub const IR_OP_FLAG_OPERANDS_SHIFT: u32 = 3;
pub const IR_OP_FLAG_DATA: u32 = 1 << 8;
pub const IR_OP_FLAG_CONTROL: u32 = 1 << 9;
pub const IR_OP_FLAG_MEM: u32 = 1 << 10;
pub const IR_OP_FLAG_COMMUTATIVE: u32 = 1 << 11;
pub const IR_OP_FLAG_BB_START: u32 = 1 << 12;
pub const IR_OP_FLAG_BB_END: u32 = 1 << 13;
pub const IR_OP_FLAG_TERMINATOR: u32 = 1 << 14;
pub const IR_OP_FLAG_PINNED: u32 = 1 << 15;
// Memory-op kind bits (ir_private.h:932-947, x86_64 branch).
pub const IR_OP_FLAG_MEM_MASK: u32 = (1 << 6) | (1 << 7);
pub const IR_OP_FLAG_MEM_LOAD: u32 = 0;

pub const IR_OPND_UNUSED: u32 = 0x0;
pub const IR_OPND_DATA: u32 = 0x1;
pub const IR_OPND_CONTROL: u32 = 0x2;
pub const IR_OPND_LABEL_REF: u32 = 0x3;
pub const IR_OPND_CONTROL_DEP: u32 = 0x4;
pub const IR_OPND_CONTROL_REF: u32 = 0x5;
pub const IR_OPND_CONTROL_GUARD: u32 = 0x6;
pub const IR_OPND_STR: u32 = 0x7;
pub const IR_OPND_NUM: u32 = 0x8;
pub const IR_OPND_PROB: u32 = 0x9;
pub const IR_OPND_PROTO: u32 = 0xa;

pub fn ir_opnd_kind(flags: u32, i: ir_ref) -> u32 {
    (flags >> (16 + 4 * if i > 3 { 3 } else { i as u32 })) & 0xf
}
pub fn ir_is_ref_opnd_kind(kind: u32) -> bool {
    kind >= IR_OPND_DATA && kind <= IR_OPND_CONTROL_GUARD
}
pub fn ir_is_const_op(op: u8) -> bool {
    op > IR_NOP && op <= IR_C_FLOAT
}

/// ir_op_flags[op] with a guard: C indexes the table
/// unchecked, which is UB for op >= IR_LAST_OP (ir_check
/// reports the invalid opcode but its use-list helper reads
/// the flags of the invalid insn first). Returning 0 keeps
/// the same diagnostics without the out-of-bounds read.
pub fn ir_op_flags_of(op: u8) -> u32 {
    if (op as usize) < IR_LAST_OP {
        ir_op_flags[op as usize]
    } else {
        0
    }
}

/// ir_operands_count (ir_private.h:975-985, always-inline).
pub unsafe fn ir_operands_count(_ctx: *const ir_ctx, insn: *const ir_insn) -> ir_ref {
    let flags = ir_op_flags_of((*insn).op);
    let mut n = (flags & IR_OP_FLAG_OPERANDS_MASK) >> IR_OP_FLAG_OPERANDS_SHIFT;
    if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_VAR_INPUTS) {
        n = (*insn).inputs_count as u32;
    }
    n as ir_ref
}

/// ir_input_edges_count (ir_private.h:987-996).
pub unsafe fn ir_input_edges_count(_ctx: *const ir_ctx, insn: *const ir_insn) -> ir_ref {
    let flags = ir_op_flags_of((*insn).op);
    let mut n = flags & IR_OP_FLAG_EDGES_MASK;
    if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_VAR_INPUTS) {
        n = (*insn).inputs_count as u32;
    }
    n as ir_ref
}

/// ir_insn_inputs_to_len (ir_private.h:998-1001).
pub fn ir_insn_inputs_to_len(inputs_count: u32) -> u32 {
    1 + (inputs_count >> 2)
}

/// ir_insn_len (ir_private.h:1003-1006).
pub unsafe fn ir_insn_len(insn: *const ir_insn) -> u32 {
    ir_insn_inputs_to_len((*insn).inputs_count as u32)
}

/// ir_insn_op (ir.h:798-802).
pub unsafe fn ir_insn_op(insn: *const ir_insn, n: i32) -> ir_ref {
    (*insn).ops(n)
}

/// ir_phi_input_number (ir_private.h:1169-1180).
pub unsafe fn ir_phi_input_number(ctx: *const ir_ctx, bb: *const ir_block, from: u32) -> u32 {
    let mut n: u32 = 0;
    let mut p = (*ctx).cfg_edges.add((*bb).predecessors as usize);
    while n < (*bb).predecessors_count {
        if *p == from {
            return n + 2; // first input is a reference to MERGE
        }
        p = p.add(1);
        n += 1;
    }
    debug_assert!(false); // IR_ASSERT(0)
    0
}

// Save flags (ir.h:950-955).
pub const IR_SAVE_CFG: u32 = 1 << 0;
pub const IR_SAVE_CFG_MAP: u32 = 1 << 1;
pub const IR_SAVE_USE_LISTS: u32 = 1 << 2;
pub const IR_SAVE_RULES: u32 = 1 << 3;
pub const IR_SAVE_REGS: u32 = 1 << 4;
pub const IR_SAVE_SAFE_NAMES: u32 = 1 << 5;

// Rules flags (ir_private.h:1441-1448).
pub const IR_FUSED: u32 = 1 << 31;
pub const IR_SKIPPED: u32 = 1 << 30;
pub const IR_SIMPLE: u32 = 1 << 29;
pub const IR_RULE_MASK: u32 = 0xff;

/// IR_ALIGNED_SIZE (ir_private.h:60-61).
pub fn ir_aligned_size(size: usize, alignment: usize) -> usize {
    (size + (alignment - 1)) & !(alignment - 1)
}

pub const IR_INVALID_IDX: u32 = 0xffffffff;
pub const IR_INVALID_VAL: u32 = 0x80000000;

/*** Arena (ir_private.h:228-299, always-inline) ***/
#[repr(C)]
pub struct ir_arena {
    pub ptr: *mut c_char,
    pub end: *mut c_char,
    pub prev: *mut ir_arena,
}

pub unsafe fn ir_arena_create(size: usize) -> *mut ir_arena {
    debug_assert!(size >= ir_aligned_size(::core::mem::size_of::<ir_arena>(), 8));
    let arena = ir_mem_malloc(size) as *mut ir_arena;
    if php_zend_type_core::ptr_is_absent(arena.is_null()) {
        return ::core::ptr::null_mut();
    }
    (*arena).ptr = (arena as *mut c_char)
        .add(ir_aligned_size(::core::mem::size_of::<ir_arena>(), 8));
    (*arena).end = (arena as *mut c_char).add(size);
    (*arena).prev = ::core::ptr::null_mut();
    arena
}

pub unsafe fn ir_arena_free(mut arena: *mut ir_arena) {
    loop {
        let prev = (*arena).prev;
        ir_mem_free(arena as *mut c_void);
        arena = prev;
        if php_zend_type_core::ptr_is_absent(arena.is_null()) {
            break;
        }
    }
}

pub unsafe fn ir_arena_alloc(arena_ptr: *mut *mut ir_arena, size: usize) -> *mut c_void {
    let arena = *arena_ptr;
    let mut ptr = ir_aligned_size((*arena).ptr as usize, 8) as *mut c_char;
    if size as isize <= (*arena).end.offset_from(ptr) {
        (*arena).ptr = ptr.add(size);
    } else {
        let arena_size = if size + ir_aligned_size(::core::mem::size_of::<ir_arena>(), 8)
            > (*arena).end.offset_from(arena as *mut c_char) as usize
        {
            size + ir_aligned_size(::core::mem::size_of::<ir_arena>(), 8)
        } else {
            (*arena).end.offset_from(arena as *mut c_char) as usize
        };
        let new_arena = ir_mem_malloc(arena_size) as *mut ir_arena;
        if php_zend_type_core::ptr_is_absent(new_arena.is_null()) {
            return ::core::ptr::null_mut();
        }
        ptr = (new_arena as *mut c_char)
            .add(ir_aligned_size(::core::mem::size_of::<ir_arena>(), 8));
        (*new_arena).ptr = (new_arena as *mut c_char)
            .add(ir_aligned_size(::core::mem::size_of::<ir_arena>(), 8) + size);
        (*new_arena).end = (new_arena as *mut c_char).add(arena_size);
        (*new_arena).prev = arena;
        *arena_ptr = new_arena;
    }
    ptr as *mut c_void
}

/*** Bitsets (ir_private.h:301-343; x86_64: 64-bit base) ***/
pub type ir_bitset_base_t = u64;
pub type ir_bitset = *mut ir_bitset_base_t;
pub const IR_BITSET_BITS: u32 = 64;

pub fn ir_bitset_len(n: u32) -> u32 {
    (n + (IR_BITSET_BITS - 1)) / IR_BITSET_BITS
}
pub unsafe fn ir_bitset_incl(set: ir_bitset, n: u32) {
    *set.add((n / IR_BITSET_BITS) as usize) |= 1u64 << (n % IR_BITSET_BITS);
}
pub unsafe fn ir_bitset_in(mut set: *const ir_bitset_base_t, n: u32) -> bool {
    (*set.wrapping_add((n / IR_BITSET_BITS) as usize) & (1u64 << (n % IR_BITSET_BITS))) != 0
}
pub unsafe fn ir_bitset_malloc(n: u32) -> ir_bitset {
    ir_mem_calloc(ir_bitset_len(n) as usize, (IR_BITSET_BITS / 8) as usize) as ir_bitset
}
pub unsafe fn ir_bitset_excl(set: ir_bitset, n: u32) {
    *set.add((n / IR_BITSET_BITS) as usize) &= !(1u64 << (n % IR_BITSET_BITS));
}
pub unsafe fn ir_bitset_clear(set: ir_bitset, len: u32) {
    ::core::ptr::write_bytes(set, 0, len as usize);
}
pub unsafe fn ir_bitset_union(set1: ir_bitset, set2: *const ir_bitset_base_t, len: u32) {
    let mut i: u32 = 0;
    while i < len {
        *set1.add(i as usize) |= *set2.add(i as usize);
        i += 1;
    }
}

/*** Hash / addr tables (ir_private.h:845-879, ir.c:1570-1805) ***/
#[repr(C)]
pub struct ir_hashtab_bucket {
    pub key: u32,
    pub val: ir_ref,
    pub next: u32,
}

#[repr(C)]
pub struct ir_hashtab {
    pub data: *mut c_void,
    pub mask: u32,
    pub size: u32,
    pub count: u32,
    pub pos: u32,
}

#[repr(C)]
pub struct ir_addrtab_bucket {
    pub key: u64,
    pub val: ir_ref,
    pub next: u32,
}

fn ir_hashtab_hash_size(mut size: u32) -> u32 {
    size -= 1;
    size |= size >> 1;
    size |= size >> 2;
    size |= size >> 4;
    size |= size >> 8;
    size |= size >> 16;
    ::core::cmp::max(size + 1, 4)
}

/// ((uint32_t*)data)[(int32_t)key] slot access.
fn hashtab_slot(data: *mut c_char, key: u32) -> *mut u32 {
    (data as *mut u32).wrapping_offset(key as i32 as isize)
}

unsafe fn ir_hashtab_resize(tab: *mut ir_hashtab) {
    let old_hash_size = (-((*tab).mask as i32)) as u32;
    let old_data = (*tab).data as *mut c_char;
    let size = (*tab).size * 2;
    let hash_size = ir_hashtab_hash_size(size);
    let data = ir_mem_malloc(
        hash_size as usize * ::core::mem::size_of::<u32>()
            + size as usize * ::core::mem::size_of::<ir_hashtab_bucket>(),
    ) as *mut c_char;
    libc::memset(
        data as *mut c_void,
        -1,
        hash_size as usize * ::core::mem::size_of::<u32>(),
    );
    (*tab).data =
        data.add(hash_size as usize * ::core::mem::size_of::<u32>()) as *mut c_void;
    (*tab).mask = (-(hash_size as i32)) as u32;
    (*tab).size = size;
    libc::memcpy(
        (*tab).data,
        old_data as *const c_void,
        (*tab).count as usize * ::core::mem::size_of::<ir_hashtab_bucket>(),
    );
    ir_mem_free(
        old_data.sub(old_hash_size as usize * ::core::mem::size_of::<u32>()) as *mut c_void,
    );
    let mut i = (*tab).count;
    let mut pos: u32 = 0;
    let mut p = (*tab).data as *mut ir_hashtab_bucket;
    loop {
        let key = (*p).key | (*tab).mask;
        (*p).next = *hashtab_slot((*tab).data as *mut c_char, key);
        *hashtab_slot((*tab).data as *mut c_char, key) = pos;
        pos += ::core::mem::size_of::<ir_hashtab_bucket>() as u32;
        p = p.add(1);
        i -= 1;
        if php_zend_type_core::value_is_zero(i) {
            break;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_hashtab_init(tab: *mut ir_hashtab, size: u32) {
    debug_assert!(php_zend_type_core::value_is_positive(size));
    let hash_size = ir_hashtab_hash_size(size);
    let data = ir_mem_malloc(
        hash_size as usize * ::core::mem::size_of::<u32>()
            + size as usize * ::core::mem::size_of::<ir_hashtab_bucket>(),
    ) as *mut c_char;
    libc::memset(
        data as *mut c_void,
        -1,
        hash_size as usize * ::core::mem::size_of::<u32>(),
    );
    (*tab).data =
        data.add(hash_size as usize * ::core::mem::size_of::<u32>()) as *mut c_void;
    (*tab).mask = (-(hash_size as i32)) as u32;
    (*tab).size = size;
    (*tab).count = 0;
    (*tab).pos = 0;
}

#[no_mangle]
pub unsafe extern "C" fn ir_hashtab_free(tab: *mut ir_hashtab) {
    let hash_size = (-((*tab).mask as i32)) as u32;
    let data = ((*tab).data as *mut c_char)
        .sub(hash_size as usize * ::core::mem::size_of::<u32>());
    ir_mem_free(data as *mut c_void);
    (*tab).data = ::core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "C" fn ir_hashtab_find(tab: *const ir_hashtab, key: u32) -> ir_ref {
    let data = (*tab).data as *const c_char;
    let mut pos = *hashtab_slot(data as *mut c_char, key | (*tab).mask);
    while pos != IR_INVALID_IDX {
        let p = data.add(pos as usize) as *mut ir_hashtab_bucket;
        if (*p).key == key {
            return (*p).val;
        }
        pos = (*p).next;
    }
    IR_INVALID_VAL as ir_ref
}

#[no_mangle]
pub unsafe extern "C" fn ir_hashtab_add(
    tab: *mut ir_hashtab,
    mut key: u32,
    val: ir_ref,
) -> bool {
    let mut data = (*tab).data as *mut c_char;
    let mut pos = *hashtab_slot(data, key | (*tab).mask);
    while pos != IR_INVALID_IDX {
        let p = data.add(pos as usize) as *mut ir_hashtab_bucket;
        if (*p).key == key {
            return (*p).val == val;
        }
        pos = (*p).next;
    }
    if (*tab).count >= (*tab).size {
        ir_hashtab_resize(tab);
        data = (*tab).data as *mut c_char;
    }
    pos = (*tab).pos;
    (*tab).pos += ::core::mem::size_of::<ir_hashtab_bucket>() as u32;
    (*tab).count += 1;
    let p = data.add(pos as usize) as *mut ir_hashtab_bucket;
    (*p).key = key;
    (*p).val = val;
    key |= (*tab).mask;
    (*p).next = *hashtab_slot(data, key);
    *hashtab_slot(data, key) = pos;
    true
}

unsafe extern "C" fn ir_hashtab_key_cmp(
    b1: *const c_void,
    b2: *const c_void,
) -> c_int {
    (*(b1 as *const ir_hashtab_bucket))
        .key
        .wrapping_sub((*(b2 as *const ir_hashtab_bucket)).key) as c_int
}

#[no_mangle]
pub unsafe extern "C" fn ir_hashtab_key_sort(tab: *mut ir_hashtab) {
    if php_zend_type_core::value_is_zero((*tab).count) {
        return;
    }
    libc::qsort(
        (*tab).data,
        (*tab).count as usize,
        ::core::mem::size_of::<ir_hashtab_bucket>(),
        Some(ir_hashtab_key_cmp),
    );
    let hash_size = ir_hashtab_hash_size((*tab).size);
    libc::memset(
        ((*tab).data as *mut c_char)
            .sub(hash_size as usize * ::core::mem::size_of::<u32>())
            as *mut c_void,
        -1,
        hash_size as usize * ::core::mem::size_of::<u32>(),
    );
    let mut i = (*tab).count;
    let mut pos: u32 = 0;
    let mut p = (*tab).data as *mut ir_hashtab_bucket;
    loop {
        let key = (*p).key | (*tab).mask;
        (*p).next = *hashtab_slot((*tab).data as *mut c_char, key);
        *hashtab_slot((*tab).data as *mut c_char, key) = pos;
        pos += ::core::mem::size_of::<ir_hashtab_bucket>() as u32;
        p = p.add(1);
        i -= 1;
        if php_zend_type_core::value_is_zero(i) {
            break;
        }
    }
}

unsafe fn ir_addrtab_resize(tab: *mut ir_hashtab) {
    let old_hash_size = (-((*tab).mask as i32)) as u32;
    let old_data = (*tab).data as *mut c_char;
    let size = (*tab).size * 2;
    let hash_size = ir_hashtab_hash_size(size);
    let data = ir_mem_malloc(
        hash_size as usize * ::core::mem::size_of::<u32>()
            + size as usize * ::core::mem::size_of::<ir_addrtab_bucket>(),
    ) as *mut c_char;
    libc::memset(
        data as *mut c_void,
        -1,
        hash_size as usize * ::core::mem::size_of::<u32>(),
    );
    (*tab).data =
        data.add(hash_size as usize * ::core::mem::size_of::<u32>()) as *mut c_void;
    (*tab).mask = (-(hash_size as i32)) as u32;
    (*tab).size = size;
    libc::memcpy(
        (*tab).data,
        old_data as *const c_void,
        (*tab).count as usize * ::core::mem::size_of::<ir_addrtab_bucket>(),
    );
    ir_mem_free(
        old_data.sub(old_hash_size as usize * ::core::mem::size_of::<u32>()) as *mut c_void,
    );
    let mut i = (*tab).count;
    let mut pos: u32 = 0;
    let mut p = (*tab).data as *mut ir_addrtab_bucket;
    loop {
        let key = (*p).key as u32 | (*tab).mask;
        (*p).next = *hashtab_slot((*tab).data as *mut c_char, key);
        *hashtab_slot((*tab).data as *mut c_char, key) = pos;
        pos += ::core::mem::size_of::<ir_addrtab_bucket>() as u32;
        p = p.add(1);
        i -= 1;
        if php_zend_type_core::value_is_zero(i) {
            break;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_addrtab_init(tab: *mut ir_hashtab, size: u32) {
    debug_assert!(php_zend_type_core::value_is_positive(size));
    let hash_size = ir_hashtab_hash_size(size);
    let data = ir_mem_malloc(
        hash_size as usize * ::core::mem::size_of::<u32>()
            + size as usize * ::core::mem::size_of::<ir_addrtab_bucket>(),
    ) as *mut c_char;
    libc::memset(
        data as *mut c_void,
        -1,
        hash_size as usize * ::core::mem::size_of::<u32>(),
    );
    (*tab).data =
        data.add(hash_size as usize * ::core::mem::size_of::<u32>()) as *mut c_void;
    (*tab).mask = (-(hash_size as i32)) as u32;
    (*tab).size = size;
    (*tab).count = 0;
    (*tab).pos = 0;
}

#[no_mangle]
pub unsafe extern "C" fn ir_addrtab_free(tab: *mut ir_hashtab) {
    let hash_size = (-((*tab).mask as i32)) as u32;
    let data = ((*tab).data as *mut c_char)
        .sub(hash_size as usize * ::core::mem::size_of::<u32>());
    ir_mem_free(data as *mut c_void);
    (*tab).data = ::core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "C" fn ir_addrtab_find(tab: *const ir_hashtab, key: u64) -> ir_ref {
    let data = (*tab).data as *const c_char;
    let mut pos = *hashtab_slot(data as *mut c_char, key as u32 | (*tab).mask);
    while pos != IR_INVALID_IDX {
        let p = data.add(pos as usize) as *mut ir_addrtab_bucket;
        if (*p).key == key {
            return (*p).val;
        }
        pos = (*p).next;
    }
    IR_INVALID_VAL as ir_ref
}

#[no_mangle]
pub unsafe extern "C" fn ir_addrtab_set(
    tab: *mut ir_hashtab,
    mut key: u64,
    val: ir_ref,
) {
    let mut data = (*tab).data as *mut c_char;
    let mut pos = *hashtab_slot(data, key as u32 | (*tab).mask);
    while pos != IR_INVALID_IDX {
        let p = data.add(pos as usize) as *mut ir_addrtab_bucket;
        if (*p).key == key {
            (*p).val = val;
            return;
        }
        pos = (*p).next;
    }
    if (*tab).count >= (*tab).size {
        ir_addrtab_resize(tab);
        data = (*tab).data as *mut c_char;
    }
    pos = (*tab).pos;
    (*tab).pos += ::core::mem::size_of::<ir_addrtab_bucket>() as u32;
    (*tab).count += 1;
    let p = data.add(pos as usize) as *mut ir_addrtab_bucket;
    (*p).key = key;
    (*p).val = val;
    key = (key as u32 | (*tab).mask) as u64;
    (*p).next = *hashtab_slot(data, key as u32);
    *hashtab_slot(data, key as u32) = pos;
}

/*** Memory API (ir.c:1868-1975, non-Windows, no pkey) ***/
#[no_mangle]
pub unsafe extern "C" fn ir_mem_mmap(size: usize) -> *mut c_void {
    let prot_flags = libc::PROT_EXEC;
    let mut ret = libc::mmap(
        ::core::ptr::null_mut(),
        size,
        prot_flags,
        libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
        -1,
        0,
    );
    if ret == libc::MAP_FAILED {
        ret = ::core::ptr::null_mut();
    }
    ret
}

#[no_mangle]
pub unsafe extern "C" fn ir_mem_unmap(ptr: *mut c_void, size: usize) -> c_int {
    libc::munmap(ptr, size);
    1
}

#[no_mangle]
pub unsafe extern "C" fn ir_mem_protect(ptr: *mut c_void, size: usize) -> c_int {
    if libc::mprotect(ptr, size, libc::PROT_READ | libc::PROT_EXEC) != 0 {
        return 0;
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn ir_mem_unprotect(ptr: *mut c_void, size: usize) -> c_int {
    if libc::mprotect(ptr, size, libc::PROT_READ | libc::PROT_WRITE) != 0 {
        return 0;
    }
    1
}

#[no_mangle]
pub extern "C" fn ir_mem_flush(ptr: *mut c_void, size: usize) -> c_int {
    // __builtin___clear_cache(ptr, ptr + size) on x86_64 is a
    // no-op (coherent icache); core::arch::x86_64::_mm_mfence
    // would be stronger than C. Keep the exact C semantics:
    // nothing to flush on this target.
    let _ = (ptr, size);
    1
}

/*** String / const printing (ir.c:81-228, 704-733) ***/
#[no_mangle]
pub unsafe extern "C" fn ir_print_escaped_str(
    mut s: *const c_char,
    mut len: usize,
    f: *mut libc::FILE,
) {
    while php_zend_type_core::value_is_positive(len) {
        let ch = *s;
        match ch as u8 {
            b'\\' => {
                fputs(c"\\\\".as_ptr(), f);
            }
            b'\'' => {
                fputs(c"'".as_ptr(), f);
            }
            b'"' => {
                fputs(c"\\\"".as_ptr(), f);
            }
            0x07 => {
                fputs(c"\\a".as_ptr(), f);
            }
            0x08 => {
                fputs(c"\\b".as_ptr(), f);
            }
            0x1b => {
                fputs(c"\\e".as_ptr(), f);
            }
            0x0c => {
                fputs(c"\\f".as_ptr(), f);
            }
            b'\n' => {
                fputs(c"\\n".as_ptr(), f);
            }
            b'\r' => {
                fputs(c"\\r".as_ptr(), f);
            }
            b'\t' => {
                fputs(c"\\t".as_ptr(), f);
            }
            0x0b => {
                fputs(c"\\v".as_ptr(), f);
            }
            b'?' => {
                fputs(c"\\?".as_ptr(), f);
            }
            _ => {
                // x86_64: ch is signed char
                if php_zend_type_core::value_is_nonnegative(ch) && ch < 32 {
                    fprintf(
                        f,
                        c"\\%c%c%c".as_ptr(),
                        (b'0' + ((ch >> 6) % 8) as u8) as c_int,
                        (b'0' + ((ch >> 3) % 8) as u8) as c_int,
                        (b'0' + (ch % 8) as u8) as c_int,
                    );
                } else {
                    fputc(ch as c_int, f);
                }
            }
        }
        s = s.add(1);
        len -= 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_str(ctx: *mut ir_ctx, s: *const c_char) -> ir_ref {
    if php_zend_type_core::ptr_is_absent((*ctx).strtab.data.is_null()) {
        crate::ext_opcache_jit_ir_strtab::ir_strtab_init(&mut (*ctx).strtab, 64, 4096);
    }
    let len = libc::strlen(s);
    debug_assert!(len <= 0xffffffff);
    crate::ext_opcache_jit_ir_strtab::ir_strtab_lookup(
        &mut (*ctx).strtab,
        s,
        len as u32,
        (*ctx).strtab.count as ir_ref + 1,
    )
}

#[no_mangle]
pub unsafe extern "C" fn ir_strl(
    ctx: *mut ir_ctx,
    s: *const c_char,
    len: usize,
) -> ir_ref {
    if php_zend_type_core::ptr_is_absent((*ctx).strtab.data.is_null()) {
        crate::ext_opcache_jit_ir_strtab::ir_strtab_init(&mut (*ctx).strtab, 64, 4096);
    }
    debug_assert!(len <= 0xffffffff);
    crate::ext_opcache_jit_ir_strtab::ir_strtab_lookup(
        &mut (*ctx).strtab,
        s,
        len as u32,
        (*ctx).strtab.count as ir_ref + 1,
    )
}

#[no_mangle]
pub unsafe extern "C" fn ir_get_str(ctx: *const ir_ctx, idx: ir_ref) -> *const c_char {
    debug_assert!(php_zend_type_core::ptr_is_present((*ctx).strtab.data.is_null()));
    crate::ext_opcache_jit_ir_strtab::ir_strtab_str(&(*ctx).strtab, idx - 1)
}

#[no_mangle]
pub unsafe extern "C" fn ir_get_strl(
    ctx: *const ir_ctx,
    idx: ir_ref,
    len: *mut usize,
) -> *const c_char {
    debug_assert!(php_zend_type_core::ptr_is_present((*ctx).strtab.data.is_null()));
    crate::ext_opcache_jit_ir_strtab::ir_strtab_strl(&(*ctx).strtab, idx - 1, len)
}

#[no_mangle]
pub unsafe extern "C" fn ir_print_const(
    ctx: *const ir_ctx,
    insn: *const ir_insn,
    f: *mut libc::FILE,
    quoted: bool,
) {
    let mut buf = [0 as c_char; 128];
    let val = (*insn).val();
    if (*insn).op == IR_FUNC || (*insn).op == IR_SYM || (*insn).op == IR_LABEL {
        fprintf(f, c"%s".as_ptr(), ir_get_str(ctx, val.name));
        return;
    } else if (*insn).op == IR_STR {
        let mut len: usize = 0;
        let str_ = ir_get_strl(ctx, val.str_, &mut len);
        if quoted {
            fprintf(f, c"\"".as_ptr());
            ir_print_escaped_str(str_, len, f);
            fprintf(f, c"\"".as_ptr());
        } else {
            ir_print_escaped_str(str_, len, f);
        }
        return;
    }
    debug_assert!(ir_is_const_op((*insn).op) || (*insn).op == IR_FUNC_ADDR);
    match (*insn).type_ {
        IR_BOOL => {
            fprintf(f, c"%u".as_ptr(), val.b as c_uint);
        }
        IR_U8 => {
            fprintf(f, c"%u".as_ptr(), val.u8_ as c_uint);
        }
        IR_U16 => {
            fprintf(f, c"%u".as_ptr(), val.u16_ as c_uint);
        }
        IR_U32 => {
            fprintf(f, c"%u".as_ptr(), val.u32_ as c_uint);
        }
        IR_U64 => {
            fprintf(f, c"%llu".as_ptr(), val.u64_);
        }
        IR_ADDR => {
            if php_zend_type_core::value_is_nonzero(val.addr) {
                fprintf(f, c"0x%lx".as_ptr(), val.addr);
            } else {
                fprintf(f, c"0".as_ptr());
            }
        }
        IR_CHAR => {
            if val.c == b'\\' as c_char {
                fprintf(f, c"'\\\\'".as_ptr());
            } else if val.c == b'\'' as c_char {
                fprintf(f, c"'\\''".as_ptr());
            } else if val.c >= b' ' as c_char {
                fprintf(f, c"'%c'".as_ptr(), val.c as c_int);
            } else if val.c == b'\t' as c_char {
                fprintf(f, c"'\\t'".as_ptr());
            } else if val.c == b'\r' as c_char {
                fprintf(f, c"'\\r'".as_ptr());
            } else if val.c == b'\n' as c_char {
                fprintf(f, c"'\\n'".as_ptr());
            } else if php_zend_type_core::value_is_zero(val.c) {
                fprintf(f, c"'\\0'".as_ptr());
            } else {
                fprintf(f, c"%u".as_ptr(), val.c as u8 as c_uint);
            }
        }
        IR_I8 => {
            fprintf(f, c"%d".as_ptr(), val.i8_ as c_int);
        }
        IR_I16 => {
            fprintf(f, c"%d".as_ptr(), val.i16_ as c_int);
        }
        IR_I32 => {
            fprintf(f, c"%d".as_ptr(), val.i32_);
        }
        IR_I64 => {
            fprintf(f, c"%lld".as_ptr(), val.i64_);
        }
        IR_DOUBLE => {
            if val.d.is_nan() {
                fprintf(f, c"nan".as_ptr());
            } else {
                snprintf(buf.as_mut_ptr(), buf.len(), c"%g".as_ptr(), val.d);
                if strtod(buf.as_ptr(), ::core::ptr::null_mut()) != val.d {
                    snprintf(buf.as_mut_ptr(), buf.len(), c"%.53e".as_ptr(), val.d);
                    debug_assert!(
                        strtod(buf.as_ptr(), ::core::ptr::null_mut()) == val.d
                    );
                }
                fprintf(f, c"%s".as_ptr(), buf.as_ptr());
            }
        }
        IR_FLOAT => {
            if val.f.is_nan() {
                fprintf(f, c"nan".as_ptr());
            } else {
                snprintf(buf.as_mut_ptr(), buf.len(), c"%g".as_ptr(), val.f as c_double);
                if strtod(buf.as_ptr(), ::core::ptr::null_mut()) != val.f as c_double {
                    snprintf(
                        buf.as_mut_ptr(),
                        buf.len(),
                        c"%.24e".as_ptr(),
                        val.f as c_double,
                    );
                    debug_assert!(
                        strtod(buf.as_ptr(), ::core::ptr::null_mut())
                            == val.f as c_double
                    );
                }
                fprintf(f, c"%s".as_ptr(), buf.as_ptr());
            }
        }
        _ => {
            debug_assert!(false);
        }
    }
}

/// ir_binding_find (ir.c:1190-1194). C dereferences
/// ctx->binding unconditionally; callers check it first.
#[no_mangle]
pub unsafe extern "C" fn ir_binding_find(ctx: *const ir_ctx, ref_: ir_ref) -> ir_ref {
    let var = ir_hashtab_find((*ctx).binding, ref_ as u32);
    if var != IR_INVALID_VAL as ir_ref {
        var
    } else {
        0
    }
}

/// ir_reg_name (ir_x86.dasc:944-965).
#[no_mangle]
pub extern "C" fn ir_reg_name(reg: i8, mut type_: ir_type) -> *const c_char {
    if reg >= IR_REG_NUM {
        debug_assert!(
            (reg as u8 as usize)
                < ::core::mem::size_of_val(&_ir_reg_name)
                    / ::core::mem::size_of::<*const c_char>()
        );
        return _ir_reg_name.0[reg as usize];
    }
    debug_assert!(php_zend_type_core::value_is_nonnegative(reg) && reg < IR_REG_NUM);
    if type_ == IR_VOID as ir_type {
        type_ = if reg < IR_REG_FP_FIRST {
            IR_ADDR as ir_type
        } else {
            IR_DOUBLE as ir_type
        };
    }
    if ir_is_type_fp(type_ as u8) || ir_type_size[type_ as usize] == 8 {
        _ir_reg_name.0[reg as usize]
    } else if ir_type_size[type_ as usize] == 4 {
        _ir_reg_name32.0[reg as usize]
    } else if ir_type_size[type_ as usize] == 2 {
        _ir_reg_name16.0[reg as usize]
    } else {
        debug_assert!(ir_type_size[type_ as usize] == 1);
        _ir_reg_name8.0[reg as usize]
    }
}

/*** Round 560: rest of ir.c except the folding engine ***/

// Opt encoding (ir.h:410-417).
pub const IR_OPT_OP_MASK: u32 = 0x00ff;
pub const IR_OPT_TYPE_MASK: u32 = 0xff00;
pub const IR_OPT_TYPE_SHIFT: u32 = 8;
pub const IR_OPT_INPUTS_SHIFT: u32 = 16;
pub fn ir_opt(op: u32, type_: u32) -> u32 {
    (op as u16 as u32) | ((type_ as u16 as u32) << IR_OPT_TYPE_SHIFT)
}
pub fn ir_optx(op: u32, type_: u32, n: u32) -> u32 {
    op | (type_ << IR_OPT_TYPE_SHIFT) | (n << IR_OPT_INPUTS_SHIFT)
}
pub fn ir_opt_type(opt: u32) -> u32 {
    (opt & IR_OPT_TYPE_MASK) >> IR_OPT_TYPE_SHIFT
}
pub const IR_COPY_HARD: ir_ref = 1 << 0;
pub const IR_OPT_FOLDING: u32 = 1 << 20;
pub const IR_CONSTS_LIMIT_MIN: ir_ref = -(IR_TRUE - 1);
pub const IR_INSNS_LIMIT_MIN: ir_ref = IR_UNUSED + 1;
pub const IR_MAX_PROTO_PARAMS: u32 = 255;

pub fn ir_is_sym_const(op: u8) -> bool {
    op == IR_STR || op == IR_SYM || op == IR_FUNC || op == IR_LABEL
}
pub fn ir_is_bb_start(op: u8) -> bool {
    php_zend_type_core::flags_any_set(ir_op_flags_of(op), IR_OP_FLAG_BB_START)
}

/// ir_const_is_true (ir_private.h:897-912).
pub unsafe fn ir_const_is_true(v: *const ir_insn) -> bool {
    if ir_is_sym_const((*v).op) {
        true
    } else if (*v).type_ == IR_BOOL {
        (*v).val().b
    } else if ir_is_type_int((*v).type_) {
        (*v).val().i64_ != 0
    } else if (*v).type_ == IR_DOUBLE {
        (*v).val().d != 0.0
    } else {
        debug_assert!((*v).type_ == IR_FLOAT);
        (*v).val().f != 0.0
    }
}

/// ir_ref_is_true (ir_private.h:914-924).
pub unsafe fn ir_ref_is_true(ctx: *const ir_ctx, ref_: ir_ref) -> bool {
    if ref_ == IR_TRUE {
        true
    } else if ref_ == IR_FALSE {
        false
    } else {
        debug_assert!(ir_is_const_ref(ref_));
        ir_const_is_true((*ctx).ir_base.offset(ref_ as isize))
    }
}

/// ir_insn_set_op (ir.h:804-808): insn->ops[n] = val.
pub unsafe fn ir_insn_set_op(insn: *mut ir_insn, n: i32, val: ir_ref) {
    *(insn as *mut ir_ref).add(n as usize) = val;
}

/// ir_insn_find_op (ir.h:810-820).
pub unsafe fn ir_insn_find_op(insn: *const ir_insn, val: ir_ref) -> u32 {
    let n = (*insn).inputs_count as i32;
    let mut i = 1;
    while i <= n {
        if ir_insn_op(insn, i) == val {
            return i as u32;
        }
        i += 1;
    }
    0
}

/// MAKE_NOP (ir_private.h:1075-1080).
pub fn make_nop(insn: &mut ir_insn) {
    (*insn).op = IR_NOP;
    (*insn).type_ = 0;
    (*insn).inputs_count = 0;
    (*insn).op1 = IR_UNUSED;
    (*insn).op2 = IR_UNUSED;
    (*insn).op3 = IR_UNUSED;
}

pub fn ir_is_bb_end(op: u8) -> bool {
    php_zend_type_core::flags_any_set(ir_op_flags_of(op), IR_OP_FLAG_BB_END)
}
pub unsafe fn ir_next_control(ctx: *const ir_ctx, ref_: ir_ref) -> ir_ref {
    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    debug_assert!(
        php_zend_type_core::flags_any_set(ir_op_flags[(*(*ctx).ir_base.offset(ref_ as isize)).op as usize], IR_OP_FLAG_CONTROL)
    );
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(n) {
        let next = *p;
        let insn = (*ctx).ir_base.offset(next as isize);
        if php_zend_type_core::flags_any_set(ir_op_flags[(*insn).op as usize], IR_OP_FLAG_CONTROL) && (*insn).op1 == ref_ {
            return next;
        }
        p = p.add(1);
        n -= 1;
    }
    debug_assert!(false);
    IR_UNUSED
}
/// CLEAR_USES (ir_private.h:1082-1085).
pub unsafe fn clear_uses(ctx: *mut ir_ctx, ref_: ir_ref) {
    (*(*ctx).use_lists.offset(ref_ as isize)).count = 0;
}

/// ctx->control (ir.h:688): ir_ref in the data/control union
/// slot; C reads/writes only the low 4 bytes.
pub unsafe fn ctx_control(ctx: *const ir_ctx) -> ir_ref {
    ((*ctx).data as usize) as u32 as ir_ref
}
pub unsafe fn set_ctx_control(ctx: *mut ir_ctx, val: ir_ref) {
    ::core::ptr::write_unaligned(&mut (*ctx).data as *mut *mut c_void as *mut ir_ref, val);
}

/// ir_ntzl (ir_private.h:139-165, __builtin_ctzll branch).
pub fn ir_ntzl(num: u64) -> u32 {
    num.trailing_zeros()
}

pub(crate) fn set_optx(insn: &mut ir_insn, optx: u32) {
    (*insn).op = optx as u8;
    (*insn).type_ = (optx >> 8) as u8;
    (*insn).inputs_count = (optx >> 16) as u16;
}
fn set_val_u64(insn: &mut ir_insn, val: u64) {
    (*insn).op2 = val as u32 as ir_ref;
    (*insn).op3 = (val >> 32) as u32 as ir_ref;
}
pub(crate) fn base_insn(ctx: &ir_ctx, ref_: ir_ref) -> *mut ir_insn {
    (*ctx).ir_base.wrapping_offset(ref_ as isize)
}

/*** Construction: buffer growth, init/free (ir.c:308-487) ***/

unsafe fn ir_grow_bottom(ctx: *mut ir_ctx) {
    let mut buf = (*ctx).ir_base.offset(-((*ctx).consts_limit as isize));
    let old_consts_limit = (*ctx).consts_limit;
    if (*ctx).consts_limit < 1024 * 4 {
        (*ctx).consts_limit *= 2;
    } else if (*ctx).consts_limit < 1024 * 4 * 2 {
        (*ctx).consts_limit = 1024 * 4 * 2;
    } else {
        (*ctx).consts_limit += 1024 * 4;
    }
    buf = ir_mem_realloc(
        buf as *mut c_void,
        ((*ctx).consts_limit + (*ctx).insns_limit) as usize
            * ::core::mem::size_of::<ir_insn>(),
    ) as *mut ir_insn;
    libc::memmove(
        buf.offset(((*ctx).consts_limit - old_consts_limit) as isize) as *mut c_void,
        buf as *const c_void,
        (old_consts_limit + (*ctx).insns_count) as usize
            * ::core::mem::size_of::<ir_insn>(),
    );
    (*ctx).ir_base = buf.offset((*ctx).consts_limit as isize);
}

unsafe fn ir_next_const(ctx: *mut ir_ctx) -> ir_ref {
    let ref_ = (*ctx).consts_count;
    if ref_ >= (*ctx).consts_limit {
        ir_grow_bottom(ctx);
    }
    (*ctx).consts_count = ref_ + 1;
    -ref_
}

unsafe fn ir_grow_top(ctx: *mut ir_ctx) {
    let old_insns_limit = (*ctx).insns_limit;
    let mut buf = (*ctx).ir_base.offset(-((*ctx).consts_limit as isize));
    if (*ctx).insns_limit < 1024 * 4 {
        (*ctx).insns_limit *= 2;
    } else if (*ctx).insns_limit < 1024 * 4 * 2 {
        (*ctx).insns_limit = 1024 * 4 * 2;
    } else {
        (*ctx).insns_limit += 1024 * 4;
    }
    buf = ir_mem_realloc(
        buf as *mut c_void,
        ((*ctx).consts_limit + (*ctx).insns_limit) as usize
            * ::core::mem::size_of::<ir_insn>(),
    ) as *mut ir_insn;
    (*ctx).ir_base = buf.offset((*ctx).consts_limit as isize);
    if php_zend_type_core::ptr_is_present((*ctx).use_lists.is_null()) {
        (*ctx).use_lists = ir_mem_realloc(
            (*ctx).use_lists as *mut c_void,
            (*ctx).insns_limit as usize * ::core::mem::size_of::<ir_use_list>(),
        ) as *mut ir_use_list;
        libc::memset(
            (*ctx).use_lists.offset(old_insns_limit as isize) as *mut c_void,
            0,
            ((*ctx).insns_limit - old_insns_limit) as usize
                * ::core::mem::size_of::<ir_use_list>(),
        );
    }
    if php_zend_type_core::ptr_is_present((*ctx).cfg_map.is_null()) {
        (*ctx).cfg_map = ir_mem_realloc(
            (*ctx).cfg_map as *mut c_void,
            (*ctx).insns_limit as usize * ::core::mem::size_of::<u32>(),
        ) as *mut u32;
        libc::memset(
            (*ctx).cfg_map.offset(old_insns_limit as isize) as *mut c_void,
            0,
            ((*ctx).insns_limit - old_insns_limit) as usize
                * ::core::mem::size_of::<u32>(),
        );
    }
}

unsafe fn ir_next_insn(ctx: *mut ir_ctx) -> ir_ref {
    let ref_ = (*ctx).insns_count;
    if ref_ >= (*ctx).insns_limit {
        ir_grow_top(ctx);
    }
    (*ctx).insns_count = ref_ + 1;
    ref_
}

#[no_mangle]
pub unsafe extern "C" fn ir_truncate(ctx: *mut ir_ctx) {
    let buf = ir_mem_malloc(
        ((*ctx).consts_count + (*ctx).insns_count) as usize
            * ::core::mem::size_of::<ir_insn>(),
    ) as *mut ir_insn;
    libc::memcpy(
        buf as *mut c_void,
        (*ctx).ir_base.offset(-((*ctx).consts_count as isize)) as *const c_void,
        ((*ctx).consts_count + (*ctx).insns_count) as usize
            * ::core::mem::size_of::<ir_insn>(),
    );
    ir_mem_free(
        (*ctx).ir_base.offset(-((*ctx).consts_limit as isize)) as *mut c_void,
    );
    (*ctx).insns_limit = (*ctx).insns_count;
    (*ctx).consts_limit = (*ctx).consts_count;
    (*ctx).ir_base = buf.offset((*ctx).consts_limit as isize);
}

#[no_mangle]
pub unsafe extern "C" fn ir_init(
    ctx: *mut ir_ctx,
    flags: u32,
    consts_limit: ir_ref,
    insns_limit: ir_ref,
) {
    debug_assert!(consts_limit >= IR_CONSTS_LIMIT_MIN);
    debug_assert!(insns_limit >= IR_INSNS_LIMIT_MIN);
    libc::memset(ctx as *mut c_void, 0, ::core::mem::size_of::<ir_ctx>());
    (*ctx).insns_count = IR_UNUSED + 1;
    (*ctx).insns_limit = insns_limit;
    (*ctx).consts_count = -(IR_TRUE - 1);
    (*ctx).consts_limit = consts_limit;
    (*ctx).const_hash = (*ctx)._const_hash.as_mut_ptr();
    (*ctx).const_hash_mask = IR_CONST_HASH_SIZE - 1;
    (*ctx).fold_cse_limit = IR_UNUSED + 1;
    (*ctx).flags = flags;
    (*ctx).spill_base = -1;
    (*ctx).fixed_stack_frame_size = -1;
    let buf = ir_mem_malloc(
        (consts_limit + insns_limit) as usize * ::core::mem::size_of::<ir_insn>(),
    ) as *mut ir_insn;
    (*ctx).ir_base = buf.offset(consts_limit as isize);
    make_nop(&mut *(base_insn(&*(ctx), IR_UNUSED)));
    set_optx(&mut *(base_insn(&*(ctx), IR_NULL)), ir_opt(IR_C_ADDR as u32, IR_ADDR as u32));
    set_val_u64(&mut *(base_insn(&*(ctx), IR_NULL)), 0);
    set_optx(&mut *(base_insn(&*(ctx), IR_FALSE)), ir_opt(IR_C_BOOL as u32, IR_BOOL as u32));
    set_val_u64(&mut *(base_insn(&*(ctx), IR_FALSE)), 0);
    set_optx(&mut *(base_insn(&*(ctx), IR_TRUE)), ir_opt(IR_C_BOOL as u32, IR_BOOL as u32));
    set_val_u64(&mut *(base_insn(&*(ctx), IR_TRUE)), 1);
}

#[no_mangle]
pub unsafe extern "C" fn ir_free(ctx: *mut ir_ctx) {
    let buf = (*ctx).ir_base.offset(-((*ctx).consts_limit as isize));
    ir_mem_free(buf as *mut c_void);
    if php_zend_type_core::ptr_is_present((*ctx).value_params.is_null()) {
        ir_mem_free((*ctx).value_params as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).strtab.data.is_null()) {
        crate::ext_opcache_jit_ir_strtab::ir_strtab_free(&mut (*ctx).strtab);
    }
    if php_zend_type_core::ptr_is_present((*ctx).binding.is_null()) {
        ir_hashtab_free((*ctx).binding);
        ir_mem_free((*ctx).binding as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).use_lists.is_null()) {
        ir_mem_free((*ctx).use_lists as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).use_edges.is_null()) {
        ir_mem_free((*ctx).use_edges as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).cfg_blocks.is_null()) {
        ir_mem_free((*ctx).cfg_blocks as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).cfg_edges.is_null()) {
        ir_mem_free((*ctx).cfg_edges as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).cfg_map.is_null()) {
        ir_mem_free((*ctx).cfg_map as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).cfg_schedule.is_null()) {
        ir_mem_free((*ctx).cfg_schedule as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).rules.is_null()) {
        ir_mem_free((*ctx).rules as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).vregs.is_null()) {
        ir_mem_free((*ctx).vregs as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).live_intervals.is_null()) {
        ir_mem_free((*ctx).live_intervals as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).arena.is_null()) {
        ir_arena_free((*ctx).arena);
    }
    if php_zend_type_core::ptr_is_present((*ctx).regs.is_null()) {
        ir_mem_free((*ctx).regs as *mut c_void);
        if php_zend_type_core::ptr_is_present((*ctx).fused_regs.is_null()) {
            crate::ext_opcache_jit_ir_strtab::ir_strtab_free((*ctx).fused_regs);
            ir_mem_free((*ctx).fused_regs as *mut c_void);
        }
    }
    if php_zend_type_core::ptr_is_present((*ctx).prev_ref.is_null()) {
        ir_mem_free((*ctx).prev_ref as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).entries.is_null()) {
        ir_mem_free((*ctx).entries as *mut c_void);
    }
    if php_zend_type_core::ptr_is_present((*ctx).osr_entry_loads.is_null()) {
        ir_list_free((*ctx).osr_entry_loads as *mut ir_list);
        ir_mem_free((*ctx).osr_entry_loads);
    }
    if (*ctx).const_hash_mask != IR_CONST_HASH_SIZE - 1 {
        ir_mem_free((*ctx).const_hash as *mut c_void);
    }
}

/*** Constants (ir.c:488-702) ***/

#[no_mangle]
pub unsafe extern "C" fn ir_unique_const_addr(ctx: *mut ir_ctx, addr: usize) -> ir_ref {
    let ref_ = ir_next_const(ctx);
    let insn = base_insn(&*(ctx), ref_);
    // C: IR_OPT(IR_ADDR, IR_ADDR) — op 6 is IR_C_ADDR.
    set_optx(&mut *(insn), ir_opt(IR_ADDR as u32, IR_ADDR as u32));
    set_val_u64(&mut *(insn), addr as u64);
    (*insn).op1 = IR_UNUSED; // prev_const: not in the chain
    ref_
}

fn ir_const_hash(val: ir_val, optx: u32) -> usize {
    let u = unsafe { val.u64_ };
    (u ^ (u >> 32) ^ optx as u64) as usize
}

unsafe fn ir_const_hash_rehash(ctx: *mut ir_ctx) {
    if (*ctx).const_hash_mask != IR_CONST_HASH_SIZE - 1 {
        ir_mem_free((*ctx).const_hash as *mut c_void);
    }
    (*ctx).const_hash_mask = ((*ctx).const_hash_mask + 1) * 2 - 1;
    (*ctx).const_hash = ir_mem_calloc(
        (*ctx).const_hash_mask + 1,
        ::core::mem::size_of::<ir_ref>(),
    ) as *mut ir_ref;
    let mut ref_ = IR_TRUE - 1;
    while ref_ > -(*ctx).consts_count {
        let insn = base_insn(&*(ctx), ref_);
        let hash = ir_const_hash((*insn).val(), (*insn).optx()) & (*ctx).const_hash_mask;
        (*insn).op1 = *(*ctx).const_hash.add(hash); // prev_const
        *(*ctx).const_hash.add(hash) = ref_;
        ref_ -= 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_const_ex(
    ctx: *mut ir_ctx,
    val: ir_val,
    type_: u8,
    optx: u32,
) -> ir_ref {
    if type_ == IR_BOOL {
        return if php_zend_type_core::value_is_nonzero(val.u64_) { IR_TRUE } else { IR_FALSE };
    } else if type_ == IR_ADDR && php_zend_type_core::value_is_zero(val.u64_) {
        return IR_NULL;
    }
    let mut hash = ir_const_hash(val, optx) & (*ctx).const_hash_mask;
    let mut ref_ = *(*ctx).const_hash.add(hash);
    while php_zend_type_core::value_is_nonzero(ref_) {
        let insn = base_insn(&*(ctx), ref_);
        if (*insn).val().u64_ == val.u64_ && (*insn).optx() == optx {
            return ref_;
        }
        ref_ = (*insn).op1; // prev_const
    }
    if (*ctx).consts_count as usize > (*ctx).const_hash_mask {
        ir_const_hash_rehash(ctx);
        hash = ir_const_hash(val, optx) & (*ctx).const_hash_mask;
    }
    let prev = *(*ctx).const_hash.add(hash);
    *(*ctx).const_hash.add(hash) = -(*ctx).consts_count;
    ref_ = ir_next_const(ctx);
    let insn = base_insn(&*(ctx), ref_);
    (*insn).op1 = prev; // prev_const
    set_optx(&mut *(insn), optx);
    set_val_u64(&mut *(insn), val.u64_);
    ref_
}

#[no_mangle]
pub unsafe extern "C" fn ir_const(ctx: *mut ir_ctx, val: ir_val, type_: u8) -> ir_ref {
    ir_const_ex(ctx, val, type_, ir_opt(type_ as u32, type_ as u32))
}

macro_rules! ir_const_typed {
    ($name:ident, $t:ty, $ty:expr, $conv:expr) => {
        #[no_mangle]
        pub unsafe extern "C" fn $name(ctx: *mut ir_ctx, c: $t) -> ir_ref {
            let val = ir_val { u64_: $conv(c) };
            ir_const(ctx, val, $ty)
        }
    };
}
ir_const_typed!(ir_const_i8, i8, IR_I8, |c: i8| c as i64 as u64);
ir_const_typed!(ir_const_i16, i16, IR_I16, |c: i16| c as i64 as u64);
ir_const_typed!(ir_const_i32, i32, IR_I32, |c: i32| c as i64 as u64);
ir_const_typed!(ir_const_i64, i64, IR_I64, |c: i64| c as u64);
ir_const_typed!(ir_const_u8, u8, IR_U8, |c: u8| c as u64);
ir_const_typed!(ir_const_u16, u16, IR_U16, |c: u16| c as u64);
ir_const_typed!(ir_const_u32, u32, IR_U32, |c: u32| c as u64);
ir_const_typed!(ir_const_u64, u64, IR_U64, |c: u64| c);
ir_const_typed!(ir_const_char, c_char, IR_CHAR, |c: c_char| c as i64 as u64);
ir_const_typed!(ir_const_double, f64, IR_DOUBLE, |c: f64| c.to_bits());

#[no_mangle]
pub extern "C" fn ir_const_bool(ctx: *mut ir_ctx, c: bool) -> ir_ref {
    let _ = ctx;
    if c { IR_TRUE } else { IR_FALSE }
}

#[no_mangle]
pub unsafe extern "C" fn ir_const_float(ctx: *mut ir_ctx, c: f32) -> ir_ref {
    // C: val.u32_hi = 0; val.f = c;
    let val = ir_val { u64_: c.to_bits() as u64 };
    ir_const(ctx, val, IR_FLOAT)
}

#[no_mangle]
pub unsafe extern "C" fn ir_const_addr(ctx: *mut ir_ctx, c: usize) -> ir_ref {
    if php_zend_type_core::value_is_zero(c) {
        return IR_NULL;
    }
    let val = ir_val { u64_: c as u64 };
    ir_const(ctx, val, IR_ADDR)
}

#[no_mangle]
pub unsafe extern "C" fn ir_const_func_addr(
    ctx: *mut ir_ctx,
    c: usize,
    proto: ir_ref,
) -> ir_ref {
    if php_zend_type_core::value_is_zero(c) {
        return IR_NULL;
    }
    let val = ir_val { u64_: c as u64 };
    debug_assert!(php_zend_type_core::value_is_nonnegative(proto) && proto < 0xffff);
    ir_const_ex(
        ctx,
        val,
        IR_ADDR,
        ir_optx(IR_FUNC_ADDR as u32, IR_ADDR as u32, proto as u32),
    )
}

#[no_mangle]
pub unsafe extern "C" fn ir_const_func(
    ctx: *mut ir_ctx,
    str_: ir_ref,
    proto: ir_ref,
) -> ir_ref {
    let val = ir_val { u64_: str_ as i64 as u64 };
    debug_assert!(php_zend_type_core::value_is_nonnegative(proto) && proto < 0xffff);
    ir_const_ex(
        ctx,
        val,
        IR_ADDR,
        ir_optx(IR_FUNC as u32, IR_ADDR as u32, proto as u32),
    )
}

#[no_mangle]
pub unsafe extern "C" fn ir_const_sym(ctx: *mut ir_ctx, str_: ir_ref) -> ir_ref {
    let val = ir_val { u64_: str_ as i64 as u64 };
    ir_const_ex(ctx, val, IR_ADDR, ir_optx(IR_SYM as u32, IR_ADDR as u32, 0))
}

#[no_mangle]
pub unsafe extern "C" fn ir_const_str(ctx: *mut ir_ctx, str_: ir_ref) -> ir_ref {
    let val = ir_val { u64_: str_ as i64 as u64 };
    ir_const_ex(ctx, val, IR_ADDR, ir_optx(IR_STR as u32, IR_ADDR as u32, 0))
}

#[no_mangle]
pub unsafe extern "C" fn ir_const_label(ctx: *mut ir_ctx, str_: ir_ref) -> ir_ref {
    let val = ir_val { u64_: str_ as i64 as u64 };
    ir_const_ex(ctx, val, IR_ADDR, ir_optx(IR_LABEL as u32, IR_ADDR as u32, 0))
}

/*** Protos (ir.c:736-826); offsetof(param_types) == 3 ***/

unsafe fn ir_proto_bytes(
    ctx: *mut ir_ctx,
    flags: u8,
    ret_type: ir_type,
    params: &[ir_type],
) -> ir_ref {
    let mut proto = [0u8; 3 + 5];
    proto[0] = flags;
    proto[1] = ret_type as u8;
    proto[2] = params.len() as u8;
    for (i, t) in params.iter().enumerate() {
        proto[3 + i] = *t as u8;
    }
    ir_strl(ctx, proto.as_ptr() as *const c_char, 3 + params.len())
}

#[no_mangle]
pub unsafe extern "C" fn ir_proto_0(
    ctx: *mut ir_ctx,
    flags: u8,
    ret_type: ir_type,
) -> ir_ref {
    ir_proto_bytes(ctx, flags, ret_type, &[])
}
#[no_mangle]
pub unsafe extern "C" fn ir_proto_1(
    ctx: *mut ir_ctx,
    flags: u8,
    ret_type: ir_type,
    t1: ir_type,
) -> ir_ref {
    ir_proto_bytes(ctx, flags, ret_type, &[t1])
}
#[no_mangle]
pub unsafe extern "C" fn ir_proto_2(
    ctx: *mut ir_ctx,
    flags: u8,
    ret_type: ir_type,
    t1: ir_type,
    t2: ir_type,
) -> ir_ref {
    ir_proto_bytes(ctx, flags, ret_type, &[t1, t2])
}
#[no_mangle]
pub unsafe extern "C" fn ir_proto_3(
    ctx: *mut ir_ctx,
    flags: u8,
    ret_type: ir_type,
    t1: ir_type,
    t2: ir_type,
    t3: ir_type,
) -> ir_ref {
    ir_proto_bytes(ctx, flags, ret_type, &[t1, t2, t3])
}
#[no_mangle]
pub unsafe extern "C" fn ir_proto_4(
    ctx: *mut ir_ctx,
    flags: u8,
    ret_type: ir_type,
    t1: ir_type,
    t2: ir_type,
    t3: ir_type,
    t4: ir_type,
) -> ir_ref {
    ir_proto_bytes(ctx, flags, ret_type, &[t1, t2, t3, t4])
}
#[no_mangle]
pub unsafe extern "C" fn ir_proto_5(
    ctx: *mut ir_ctx,
    flags: u8,
    ret_type: ir_type,
    t1: ir_type,
    t2: ir_type,
    t3: ir_type,
    t4: ir_type,
    t5: ir_type,
) -> ir_ref {
    ir_proto_bytes(ctx, flags, ret_type, &[t1, t2, t3, t4, t5])
}

#[no_mangle]
pub unsafe extern "C" fn ir_proto(
    ctx: *mut ir_ctx,
    flags: u8,
    ret_type: ir_type,
    params_count: u32,
    param_types: *mut u8,
) -> ir_ref {
    // C: alloca(offsetof(param_types) + params_count)
    debug_assert!(params_count <= IR_MAX_PROTO_PARAMS);
    let mut proto = [0u8; 3 + IR_MAX_PROTO_PARAMS as usize];
    proto[0] = flags;
    proto[1] = ret_type as u8;
    proto[2] = params_count as u8;
    if php_zend_type_core::value_is_nonzero(params_count) {
        libc::memcpy(
            proto.as_mut_ptr().add(3) as *mut c_void,
            param_types as *const c_void,
            params_count as usize,
        );
    }
    ir_strl(ctx, proto.as_ptr() as *const c_char, 3 + params_count as usize)
}

/*** Emit (ir.c:828-859) ***/

#[no_mangle]
pub unsafe extern "C" fn ir_emit(
    ctx: *mut ir_ctx,
    opt: u32,
    op1: ir_ref,
    op2: ir_ref,
    op3: ir_ref,
) -> ir_ref {
    let ref_ = ir_next_insn(ctx);
    let insn = base_insn(&*(ctx), ref_);
    set_optx(&mut *(insn), opt);
    (*insn).op1 = op1;
    (*insn).op2 = op2;
    (*insn).op3 = op3;
    ref_
}
#[no_mangle]
pub unsafe extern "C" fn ir_emit0(ctx: *mut ir_ctx, opt: u32) -> ir_ref {
    ir_emit(ctx, opt, IR_UNUSED, IR_UNUSED, IR_UNUSED)
}
#[no_mangle]
pub unsafe extern "C" fn ir_emit1(ctx: *mut ir_ctx, opt: u32, op1: ir_ref) -> ir_ref {
    ir_emit(ctx, opt, op1, IR_UNUSED, IR_UNUSED)
}
#[no_mangle]
pub unsafe extern "C" fn ir_emit2(
    ctx: *mut ir_ctx,
    opt: u32,
    op1: ir_ref,
    op2: ir_ref,
) -> ir_ref {
    ir_emit(ctx, opt, op1, op2, IR_UNUSED)
}
#[no_mangle]
pub unsafe extern "C" fn ir_emit3(
    ctx: *mut ir_ctx,
    opt: u32,
    op1: ir_ref,
    op2: ir_ref,
    op3: ir_ref,
) -> ir_ref {
    ir_emit(ctx, opt, op1, op2, op3)
}

/*** Var-input emit, operands, param/var/bind (ir.c:1106-1194) ***/

#[export_name = "ir_emit_N"]
pub unsafe extern "C" fn ir_emit_n(ctx: *mut ir_ctx, opt: u32, count: i32) -> ir_ref {
    debug_assert!(php_zend_type_core::value_is_nonnegative(count) && count < 65536);
    let ref_ = (*ctx).insns_count;
    while ref_ + count / 4 >= (*ctx).insns_limit {
        ir_grow_top(ctx);
    }
    (*ctx).insns_count = ref_ + 1 + count / 4;
    let insn = base_insn(&*(ctx), ref_);
    set_optx(&mut *(insn), opt | ((count as u32) << IR_OPT_INPUTS_SHIFT));
    let mut i = 1;
    let mut p = (insn as *mut ir_ref).add(1);
    while i <= (count | 3) {
        *p = IR_UNUSED;
        i += 1;
        p = p.add(1);
    }
    ref_
}

#[no_mangle]
pub unsafe extern "C" fn ir_set_op(ctx: *mut ir_ctx, ref_: ir_ref, n: i32, val: ir_ref) {
    let insn = base_insn(&*(ctx), ref_);
    ir_insn_set_op(insn, n, val);
}

#[no_mangle]
pub unsafe extern "C" fn ir_get_op(ctx: *const ir_ctx, ref_: ir_ref, n: i32) -> ir_ref {
    let insn = base_insn(&*(ctx), ref_);
    ir_insn_op(insn, n)
}

#[no_mangle]
pub unsafe extern "C" fn ir_param(
    ctx: *mut ir_ctx,
    type_: ir_type,
    region: ir_ref,
    name: *const c_char,
    pos: c_int,
) -> ir_ref {
    debug_assert!((*base_insn(&*(ctx), region)).op == IR_START);
    ir_emit(
        ctx,
        ir_opt(IR_PARAM as u32, type_ as u32),
        region,
        ir_str(ctx, name),
        pos,
    )
}

#[no_mangle]
pub unsafe extern "C" fn ir_var(
    ctx: *mut ir_ctx,
    type_: ir_type,
    region: ir_ref,
    name: *const c_char,
) -> ir_ref {
    debug_assert!(ir_is_bb_start((*base_insn(&*(ctx), region)).op));
    ir_emit(
        ctx,
        ir_opt(IR_VAR as u32, type_ as u32),
        region,
        ir_str(ctx, name),
        IR_UNUSED,
    )
}

#[no_mangle]
pub unsafe extern "C" fn ir_bind(
    ctx: *mut ir_ctx,
    var: ir_ref,
    mut def: ir_ref,
) -> ir_ref {
    if ir_is_const_ref(def) {
        return def;
    }
    if php_zend_type_core::ptr_is_absent((*ctx).binding.is_null()) {
        (*ctx).binding =
            ir_mem_malloc(::core::mem::size_of::<ir_hashtab>()) as *mut ir_hashtab;
        ir_hashtab_init((*ctx).binding, 16);
    }
    debug_assert!(php_zend_type_core::value_is_negative(var));
    if !ir_hashtab_add((*ctx).binding, def as u32, var) {
        def = ir_emit2(
            ctx,
            ir_opt(IR_COPY as u32, (*base_insn(&*(ctx), def)).type_ as u32),
            def,
            IR_COPY_HARD,
        );
        ir_hashtab_add((*ctx).binding, def as u32, var);
    }
    def
}

/*** Def-use lists (ir.c:1253-1502, the #else branch) ***/

#[no_mangle]
pub unsafe extern "C" fn ir_build_def_use_lists(ctx: *mut ir_ctx) {
    let lists = ir_mem_calloc(
        (*ctx).insns_limit as usize,
        ::core::mem::size_of::<ir_use_list>(),
    ) as *mut ir_use_list;
    let mut linked_lists_size = ir_aligned_size((*ctx).insns_count as usize, 1024);
    let mut linked_lists_top: usize = 0;
    let mut edges_count: usize = 0;
    let mut linked_lists = ir_mem_malloc(
        linked_lists_size * ::core::mem::size_of::<ir_ref>(),
    ) as *mut ir_ref;
    let mut i = IR_UNUSED + 1;
    let mut insn = base_insn(&*(ctx), i);
    while i < (*ctx).insns_count {
        let flags = ir_op_flags[(*insn).op as usize];
        let n: ir_ref;
        if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_VAR_INPUTS) {
            n = (*insn).inputs_count as ir_ref;
        } else {
            n = (flags & IR_OP_FLAG_EDGES_MASK) as ir_ref;
            (*insn).inputs_count = n as u16;
        }
        let mut j = n;
        let mut p = (insn as *mut ir_ref).add(1);
        while php_zend_type_core::value_is_positive(j) {
            let def = *p;
            if php_zend_type_core::value_is_positive(def) {
                let use_list = lists.offset(def as isize);
                edges_count += 1;
                if php_zend_type_core::value_is_zero((*use_list).refs) {
                    (*use_list).refs = i;
                    (*use_list).count = 1;
                } else {
                    if linked_lists_top >= linked_lists_size {
                        linked_lists_size += 1024;
                        linked_lists = ir_mem_realloc(
                            linked_lists as *mut c_void,
                            linked_lists_size * ::core::mem::size_of::<ir_ref>(),
                        ) as *mut ir_ref;
                    }
                    *linked_lists.add(linked_lists_top) = i;
                    *linked_lists.add(linked_lists_top + 1) = (*use_list).refs;
                    (*use_list).refs = -((linked_lists_top + 1) as ir_ref);
                    linked_lists_top += 2;
                    (*use_list).count += 1;
                }
            }
            j -= 1;
            p = p.add(1);
        }
        let len = ir_insn_inputs_to_len(n as u32) as ir_ref;
        i += len;
        insn = insn.offset(len as isize);
    }
    (*ctx).use_edges_count = edges_count as ir_ref;
    let edges = ir_mem_malloc(ir_aligned_size(
        edges_count * ::core::mem::size_of::<ir_ref>(),
        4096,
    )) as *mut ir_ref;
    let mut use_list = lists.offset(((*ctx).insns_count - 1) as isize);
    while use_list != lists {
        let mut n = (*use_list).refs;
        if php_zend_type_core::value_is_nonzero(n) {
            while php_zend_type_core::value_is_negative(n) {
                n = -n;
                edges_count -= 1;
                *edges.add(edges_count) = *linked_lists.offset((n - 1) as isize);
                n = *linked_lists.offset(n as isize);
            }
            debug_assert!(php_zend_type_core::value_is_positive(n));
            edges_count -= 1;
            *edges.add(edges_count) = n;
            (*use_list).refs = edges_count as ir_ref;
        }
        use_list = use_list.offset(-1);
    }
    (*ctx).use_edges = edges;
    (*ctx).use_lists = lists;
    ir_mem_free(linked_lists as *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn ir_use_list_remove_all(
    ctx: *mut ir_ctx,
    from: ir_ref,
    ref_: ir_ref,
) {
    debug_assert!(php_zend_type_core::value_is_positive(from));
    let use_list = (*ctx).use_lists.offset(from as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    let mut q = p;
    while php_zend_type_core::value_is_positive(n) {
        let use_ = *p;
        if use_ != ref_ {
            if p != q {
                *q = use_;
            }
            q = q.add(1);
        }
        p = p.add(1);
        n -= 1;
    }
    if p != q {
        (*use_list).count -= p.offset_from(q) as ir_ref;
        loop {
            *q = IR_UNUSED;
            q = q.add(1);
            if q == p {
                break;
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_use_list_remove_one(
    ctx: *mut ir_ctx,
    from: ir_ref,
    ref_: ir_ref,
) {
    debug_assert!(php_zend_type_core::value_is_positive(from));
    let use_list = (*ctx).use_lists.offset(from as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(n) {
        if *p == ref_ {
            (*use_list).count -= 1;
            n -= 1;
            while php_zend_type_core::value_is_positive(n) {
                *p = *p.add(1);
                p = p.add(1);
                n -= 1;
            }
            *p = IR_UNUSED;
            break;
        }
        p = p.add(1);
        n -= 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_use_list_replace_one(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    use_: ir_ref,
    new_use: ir_ref,
) {
    debug_assert!(php_zend_type_core::value_is_positive(ref_));
    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(n) {
        if *p == use_ {
            *p = new_use;
            break;
        }
        p = p.add(1);
        n -= 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_use_list_replace_all(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    use_: ir_ref,
    new_use: ir_ref,
) {
    debug_assert!(php_zend_type_core::value_is_positive(ref_));
    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(n) {
        if *p == use_ {
            *p = new_use;
        }
        p = p.add(1);
        n -= 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_use_list_add(
    ctx: *mut ir_ctx,
    to: ir_ref,
    ref_: ir_ref,
) -> bool {
    debug_assert!(php_zend_type_core::value_is_positive(to));
    let use_list = (*ctx).use_lists.offset(to as isize);
    let n = (*use_list).refs + (*use_list).count;
    if n < (*ctx).use_edges_count
        && *(*ctx).use_edges.offset(n as isize) == IR_UNUSED
    {
        *(*ctx).use_edges.offset(n as isize) = ref_;
        (*use_list).count += 1;
        return false;
    }
    let old_size = ir_aligned_size(
        (*ctx).use_edges_count as usize * ::core::mem::size_of::<ir_ref>(),
        4096,
    );
    let new_size = ir_aligned_size(
        ((*ctx).use_edges_count + (*use_list).count + 1) as usize
            * ::core::mem::size_of::<ir_ref>(),
        4096,
    );
    if old_size < new_size {
        (*ctx).use_edges =
            ir_mem_realloc((*ctx).use_edges as *mut c_void, new_size) as *mut ir_ref;
        if n == (*ctx).use_edges_count {
            *(*ctx).use_edges.offset(n as isize) = ref_;
            (*use_list).count += 1;
            (*ctx).use_edges_count += 1;
            return true;
        }
    } else if n == (*ctx).use_edges_count {
        *(*ctx).use_edges.offset(n as isize) = ref_;
        (*use_list).count += 1;
        (*ctx).use_edges_count += 1;
        return false;
    }
    if php_zend_type_core::value_is_nonzero((*use_list).count) {
        libc::memcpy(
            (*ctx).use_edges.offset((*ctx).use_edges_count as isize) as *mut c_void,
            (*ctx).use_edges.offset((*use_list).refs as isize) as *const c_void,
            (*use_list).count as usize * ::core::mem::size_of::<ir_ref>(),
        );
    }
    (*use_list).refs = (*ctx).use_edges_count;
    *(*ctx)
        .use_edges
        .offset(((*use_list).refs + (*use_list).count) as isize) = ref_;
    (*use_list).count += 1;
    (*ctx).use_edges_count += (*use_list).count;
    true
}

#[no_mangle]
pub unsafe extern "C" fn ir_replace(ctx: *mut ir_ctx, ref_: ir_ref, new_ref: ir_ref) {
    debug_assert!(ref_ != new_ref);
    let mut use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    if php_zend_type_core::value_is_nonpositive(new_ref) {
        while php_zend_type_core::value_is_nonzero(n) {
            let use_ = *p;
            debug_assert!(use_ != ref_);
            let insn = base_insn(&*(ctx), use_);
            let j = ir_insn_find_op(insn, ref_) as i32;
            debug_assert!(php_zend_type_core::value_is_positive(j));
            ir_insn_set_op(insn, j, new_ref);
            p = p.add(1);
            n -= 1;
        }
    } else {
        let mut i = 0;
        while i < n {
            let use_ = *p;
            debug_assert!(use_ != ref_);
            let insn = base_insn(&*(ctx), use_);
            let j = ir_insn_find_op(insn, ref_) as i32;
            debug_assert!(php_zend_type_core::value_is_positive(j));
            ir_insn_set_op(insn, j, new_ref);
            if ir_use_list_add(ctx, new_ref, use_) {
                use_list = (*ctx).use_lists.offset(ref_ as isize);
                n = (*use_list).count;
                p = (*ctx)
                    .use_edges
                    .offset(((*use_list).refs + i) as isize);
            }
            p = p.add(1);
            i += 1;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_update_op(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    idx: u32,
    new_val: ir_ref,
) {
    let insn = base_insn(&*(ctx), ref_);
    let old_val = ir_insn_op(insn, idx as i32);
    debug_assert!(old_val != new_val);
    if php_zend_type_core::value_is_positive(new_val) {
        ir_use_list_add(ctx, new_val, ref_);
    }
    ir_insn_set_op(insn, idx as i32, new_val);
    if php_zend_type_core::value_is_positive(old_val) {
        ir_use_list_remove_one(ctx, old_val, ref_);
    }
}

/*** Array / list helpers (ir.c:1504-1568, ir_private.h:653-789) ***/

#[repr(C)]
pub struct ir_array {
    pub refs: *mut ir_ref,
    pub size: u32,
}
#[repr(C)]
pub struct ir_list {
    pub a: ir_array,
    pub len: u32,
}

pub unsafe fn ir_array_init(a: *mut ir_array, size: u32) {
    (*a).refs =
        ir_mem_malloc(size as usize * ::core::mem::size_of::<ir_ref>()) as *mut ir_ref;
    (*a).size = size;
}
pub unsafe fn ir_array_free(a: *mut ir_array) {
    ir_mem_free((*a).refs as *mut c_void);
    (*a).refs = ::core::ptr::null_mut();
    (*a).size = 0;
}
pub unsafe fn ir_array_at(mut a: *const ir_array, i: u32) -> ir_ref {
    debug_assert!(i < (*a).size);
    *(*a).refs.wrapping_add(i as usize)
}
pub unsafe fn ir_list_init(l: *mut ir_list, size: u32) {
    ir_array_init(&mut (*l).a, size);
    (*l).len = 0;
}
pub unsafe fn ir_list_free(l: *mut ir_list) {
    ir_array_free(&mut (*l).a);
    (*l).len = 0;
}
pub fn ir_list_clear(l: &mut ir_list) { (*l).len = 0; }
pub fn ir_list_len(l: &ir_list) -> u32 { (*l).len }
pub fn ir_list_capasity(l: &ir_list) -> u32 { (*l).a.size }
pub unsafe fn ir_array_set(a: *mut ir_array, i: u32, val: ir_ref) {
    if i >= (*a).size { ir_array_grow(a, i + 1); }
    *(*a).refs.add(i as usize) = val;
}
pub unsafe fn ir_list_push(l: *mut ir_list, val: ir_ref) {
    ir_array_set(&mut (*l).a, (*l).len, val);
    (*l).len += 1;
}
pub unsafe fn ir_list_push_unchecked(mut l: *mut ir_list, val: ir_ref) {
    debug_assert!((*l).len < (*l).a.size);
    *(*l).a.refs.wrapping_add((*l).len as usize) = val;
    (*l).len += 1;
}
pub unsafe fn ir_list_pop(l: *mut ir_list) -> ir_ref {
    debug_assert!(php_zend_type_core::value_is_positive((*l).len));
    (*l).len -= 1;
    ir_array_at(&(*l).a, (*l).len)
}
pub unsafe fn ir_list_peek(l: *const ir_list) -> ir_ref {
    debug_assert!(php_zend_type_core::value_is_positive((*l).len));
    ir_array_at(&(*l).a, (*l).len - 1)
}
pub unsafe fn ir_list_at(l: *const ir_list, i: u32) -> ir_ref {
    debug_assert!(i < (*l).len);
    ir_array_at(&(*l).a, i)
}

#[repr(C)]
pub struct ir_worklist {
    pub l: ir_list,
    pub visited: ir_bitset,
}
pub unsafe fn ir_worklist_init(w: *mut ir_worklist, size: u32) {
    ir_list_init(&mut (*w).l, size);
    (*w).visited = ir_bitset_malloc(size);
}
pub unsafe fn ir_worklist_free(w: *mut ir_worklist) {
    ir_list_free(&mut (*w).l);
    ir_mem_free((*w).visited as *mut c_void);
}
pub unsafe fn ir_worklist_len(w: *const ir_worklist) -> u32 { ir_list_len(&*(&(*w).l)) }
pub fn ir_worklist_capasity(w: &ir_worklist) -> u32 { ir_list_capasity(&*(&(*w).l)) }
pub unsafe fn ir_worklist_clear(w: *mut ir_worklist) {
    ir_list_clear(&mut *(&mut (*w).l));
    ir_bitset_clear((*w).visited, ir_bitset_len(ir_worklist_capasity(&*(w))));
}
pub unsafe fn ir_worklist_push(w: *mut ir_worklist, val: ir_ref) -> bool {
    debug_assert!(php_zend_type_core::value_is_nonnegative(val) && (val as u32) < ir_worklist_capasity(&*(w)));
    if ir_bitset_in((*w).visited, val as u32) { return false; }
    ir_bitset_incl((*w).visited, val as u32);
    debug_assert!(ir_list_len(&*(&(*w).l)) < ir_list_capasity(&*(&(*w).l)));
    ir_list_push_unchecked(&mut (*w).l, val);
    true
}
pub unsafe fn ir_worklist_pop(w: *mut ir_worklist) -> ir_ref { ir_list_pop(&mut (*w).l) }
pub unsafe fn ir_worklist_peek(w: *const ir_worklist) -> ir_ref { ir_list_peek(&(*w).l) }

#[repr(C)]
pub struct ir_bitqueue {
    pub len: u32,
    pub pos: u32,
    pub set: ir_bitset,
}
pub unsafe fn ir_bitqueue_init(q: *mut ir_bitqueue, n: u32) {
    (*q).len = ir_bitset_len(n);
    (*q).pos = (*q).len - 1;
    (*q).set = ir_bitset_malloc(n);
}
pub unsafe fn ir_bitqueue_free(q: *mut ir_bitqueue) {
    ir_mem_free((*q).set as *mut c_void);
}
pub unsafe fn ir_bitqueue_pop(q: *mut ir_bitqueue) -> i32 {
    let mut i = (*q).pos;
    let mut p = (*q).set.add(i as usize);
    loop {
        let x = *p;
        if php_zend_type_core::value_is_nonzero(x) {
            let bit = (IR_BITSET_BITS * i + ir_ntzl(x)) as i32;
            *p = x & (x - 1);
            (*q).pos = i;
            return bit;
        }
        p = p.add(1);
        i += 1;
        if i >= (*q).len { break; }
    }
    (*q).pos = (*q).len - 1;
    -1
}
pub unsafe fn ir_bitqueue_add(q: *mut ir_bitqueue, n: u32) {
    let i = n / IR_BITSET_BITS;
    *(*q).set.add(i as usize) |= 1u64 << (n % IR_BITSET_BITS);
    if i < (*q).pos { (*q).pos = i; }
}
/// ir_bitqueue_grow (ir_private.h:592-602).
pub unsafe fn ir_bitqueue_grow(q: *mut ir_bitqueue, n: u32) {
    let len = ir_bitset_len(n);
    debug_assert!(len >= (*q).len);
    if len > (*q).len {
        (*q).set = ir_mem_realloc(
            (*q).set as *mut c_void,
            len as usize * (IR_BITSET_BITS / 8) as usize,
        ) as ir_bitset;
        libc::memset(
            (*q).set.add((*q).len as usize) as *mut c_void,
            0,
            (len - (*q).len) as usize * (IR_BITSET_BITS / 8) as usize,
        );
        (*q).len = len;
    }
}
pub unsafe fn ir_bitqueue_del(q: *mut ir_bitqueue, n: u32) {
    ir_bitset_excl((*q).set, n);
}
pub unsafe fn ir_bitqueue_in(q: *const ir_bitqueue, n: u32) -> bool {
    ir_bitset_in((*q).set, n)
}

/*** Sparse sets (ir_private.h:487-576, always-inline) ***/
#[repr(C)]
pub struct ir_sparse_set {
    pub size: u32,
    pub len: u32,
    pub data: *mut u32,
}

pub unsafe fn ir_sparse_set_init(set: *mut ir_sparse_set, size: u32) {
    let alloc_size = size as usize * 2 * ::core::mem::size_of::<u32>();
    (*set).size = size;
    (*set).len = 0;
    debug_assert!(php_zend_type_core::value_is_zero(size) || alloc_size / size as usize == 2 * ::core::mem::size_of::<u32>());
    (*set).data = (ir_mem_malloc(alloc_size) as *mut u32).add(size as usize);
    // IR_DEBUG sparse-part memset not defined in this build.
}
pub fn ir_sparse_set_clear(set: &mut ir_sparse_set) {
    (*set).len = 0;
}
pub unsafe fn ir_sparse_set_free(set: *mut ir_sparse_set) {
    ir_mem_free((*set).data.sub((*set).size as usize) as *mut c_void);
}
pub fn ir_sparse_set_empty(set: &ir_sparse_set) -> bool {
    php_zend_type_core::value_is_zero((*set).len)
}
pub unsafe fn ir_sparse_set_in(set: *const ir_sparse_set, n: u32) -> bool {
    // IR_SPARSE_SET_SPARSE(set, n) = data[-1 - (int32_t)n]
    let idx = *(*set).data.offset(-1 - n as i32 as isize);
    idx < (*set).len && *(*set).data.add(idx as usize) == n
}
pub unsafe fn ir_sparse_set_add(set: *mut ir_sparse_set, n: u32) {
    debug_assert!(!ir_sparse_set_in(set, n));
    let idx = (*set).len;
    (*set).len += 1;
    *(*set).data.add(idx as usize) = n;
    *(*set).data.offset(-1 - n as i32 as isize) = idx;
}
pub unsafe fn ir_sparse_set_del(set: *mut ir_sparse_set, n: u32) {
    debug_assert!(ir_sparse_set_in(set, n));
    let last = *(*set).data.add(((*set).len - 1) as usize);
    if last != n {
        let idx = *(*set).data.offset(-1 - n as i32 as isize);
        *(*set).data.add(idx as usize) = last;
        *(*set).data.offset(-1 - last as i32 as isize) = idx;
    }
    (*set).len -= 1;
}
pub unsafe fn ir_sparse_set_pop(set: *mut ir_sparse_set) -> u32 {
    if php_zend_type_core::value_is_positive((*set).len) {
        (*set).len -= 1;
        return *(*set).data.add((*set).len as usize);
    }
    u32::MAX // -1: empty set
}

#[no_mangle]
pub unsafe extern "C" fn ir_array_grow(a: *mut ir_array, mut size: u32) {
    debug_assert!(size > (*a).size);
    if size >= 256 {
        size = ir_aligned_size(size as usize, 256) as u32;
    } else {
        size -= 1;
        size |= size >> 1;
        size |= size >> 2;
        size |= size >> 4;
        size += 1;
    }
    (*a).refs = ir_mem_realloc(
        (*a).refs as *mut c_void,
        size as usize * ::core::mem::size_of::<ir_ref>(),
    ) as *mut ir_ref;
    (*a).size = size;
}

#[no_mangle]
pub unsafe extern "C" fn ir_array_insert(a: *mut ir_array, i: u32, val: ir_ref) {
    debug_assert!(i < (*a).size);
    if *(*a).refs.add(((*a).size - 1) as usize) != 0 {
        ir_array_grow(a, (*a).size + 1);
    }
    libc::memmove(
        (*a).refs.add((i + 1) as usize) as *mut c_void,
        (*a).refs.add(i as usize) as *const c_void,
        ((*a).size - i - 1) as usize * ::core::mem::size_of::<ir_ref>(),
    );
    *(*a).refs.add(i as usize) = val;
}

#[no_mangle]
pub unsafe extern "C" fn ir_array_remove(a: *mut ir_array, i: u32) {
    debug_assert!(i < (*a).size);
    libc::memmove(
        (*a).refs.add(i as usize) as *mut c_void,
        (*a).refs.add((i + 1) as usize) as *const c_void,
        ((*a).size - i - 1) as usize * ::core::mem::size_of::<ir_ref>(),
    );
    *(*a).refs.add(((*a).size - 1) as usize) = IR_UNUSED;
}

#[no_mangle]
pub unsafe extern "C" fn ir_list_insert(l: *mut ir_list, i: u32, val: ir_ref) {
    debug_assert!(i < (*l).len);
    if (*l).len >= (*l).a.size {
        ir_array_grow(&mut (*l).a, (*l).a.size + 1);
    }
    libc::memmove(
        (*l).a.refs.add((i + 1) as usize) as *mut c_void,
        (*l).a.refs.add(i as usize) as *const c_void,
        ((*l).len - i) as usize * ::core::mem::size_of::<ir_ref>(),
    );
    *(*l).a.refs.add(i as usize) = val;
    (*l).len += 1;
}

#[no_mangle]
pub unsafe extern "C" fn ir_list_remove(l: *mut ir_list, i: u32) {
    debug_assert!(i < (*l).len);
    libc::memmove(
        (*l).a.refs.add(i as usize) as *mut c_void,
        (*l).a.refs.add((i + 1) as usize) as *const c_void,
        ((*l).len - i) as usize * ::core::mem::size_of::<ir_ref>(),
    );
    (*l).len -= 1;
}

#[no_mangle]
pub unsafe extern "C" fn ir_list_find(l: *const ir_list, val: ir_ref) -> u32 {
    let mut i = 0;
    while i < (*l).len {
        if ir_array_at(&(*l).a, i) == val {
            return i;
        }
        i += 1;
    }
    u32::MAX
}

/*** Alias analyses (ir.c:1977-2448; ir_check_aliasing is #if 0) ***/

pub type ir_alias = c_int;
pub const IR_MAY_ALIAS: ir_alias = -1;
pub const IR_NO_ALIAS: ir_alias = 0;
pub const IR_MUST_ALIAS: ir_alias = 1;

#[no_mangle]
pub unsafe extern "C" fn ir_check_partial_aliasing(
    ctx: *const ir_ctx,
    addr1: ir_ref,
    addr2: ir_ref,
    type1: ir_type,
    type2: ir_type,
) -> ir_alias {
    debug_assert!(addr1 != addr2);
    let mut insn1 = base_insn(&*(ctx), addr1) as *const ir_insn;
    let mut insn2 = base_insn(&*(ctx), addr2) as *const ir_insn;
    let (base1, off1);
    if (*insn1).op != IR_ADD {
        base1 = addr1;
        off1 = IR_UNUSED;
    } else if (*base_insn(&*(ctx), (*insn1).op2)).op == IR_SYM
        || (*base_insn(&*(ctx), (*insn1).op2)).op == IR_ALLOCA
        || (*base_insn(&*(ctx), (*insn1).op2)).op == IR_VADDR
    {
        base1 = (*insn1).op2;
        off1 = (*insn1).op1;
    } else {
        base1 = (*insn1).op1;
        off1 = (*insn1).op2;
    }
    let (base2, off2);
    if (*insn2).op != IR_ADD {
        base2 = addr2;
        off2 = IR_UNUSED;
    } else if (*base_insn(&*(ctx), (*insn2).op2)).op == IR_SYM
        || (*base_insn(&*(ctx), (*insn2).op2)).op == IR_ALLOCA
        || (*base_insn(&*(ctx), (*insn2).op2)).op == IR_VADDR
    {
        base2 = (*insn2).op2;
        off2 = (*insn2).op1;
    } else {
        base2 = (*insn2).op1;
        off2 = (*insn2).op2;
    }
    if base1 == base2 {
        let offset1: usize;
        let offset2: usize;
        if php_zend_type_core::value_is_zero(off1) {
            offset1 = 0;
        } else if ir_is_const_ref(off1)
            && !ir_is_sym_const((*base_insn(&*(ctx), off1)).op)
        {
            offset1 = (*base_insn(&*(ctx), off1)).val().addr;
        } else {
            return IR_MAY_ALIAS;
        }
        if php_zend_type_core::value_is_zero(off2) {
            offset2 = 0;
        } else if ir_is_const_ref(off2)
            && !ir_is_sym_const((*base_insn(&*(ctx), off2)).op)
        {
            offset2 = (*base_insn(&*(ctx), off2)).val().addr;
        } else {
            return IR_MAY_ALIAS;
        }
        if offset1 == offset2 {
            return IR_MUST_ALIAS;
        } else if offset1 < offset2 {
            return if offset1 + ir_type_size[type1 as usize] as usize <= offset2 {
                IR_NO_ALIAS
            } else {
                IR_MUST_ALIAS
            };
        } else {
            return if offset2 + ir_type_size[type2 as usize] as usize <= offset1 {
                IR_NO_ALIAS
            } else {
                IR_MUST_ALIAS
            };
        }
    }
    insn1 = base_insn(&*(ctx), base1) as *const ir_insn;
    insn2 = base_insn(&*(ctx), base2) as *const ir_insn;
    while (*insn1).op == IR_ADD {
        insn1 = base_insn(&*(ctx), (*insn1).op2) as *const ir_insn;
        if (*insn1).op == IR_SYM || (*insn1).op == IR_ALLOCA || (*insn1).op == IR_VADDR
        {
            break;
        }
        insn1 = base_insn(&*(ctx), (*insn1).op1) as *const ir_insn;
    }
    while (*insn2).op == IR_ADD {
        insn2 = base_insn(&*(ctx), (*insn2).op2) as *const ir_insn;
        if (*insn2).op == IR_SYM || (*insn2).op == IR_ALLOCA || (*insn2).op == IR_VADDR
        {
            break;
        }
        insn2 = base_insn(&*(ctx), (*insn2).op1) as *const ir_insn;
    }
    if insn1 == insn2 {
        return IR_MAY_ALIAS;
    }
    if ((*insn1).op == IR_ALLOCA
        && ((*insn2).op == IR_ALLOCA
            || (*insn2).op == IR_VADDR
            || (*insn2).op == IR_SYM
            || (*insn2).op == IR_PARAM))
        || ((*insn1).op == IR_VADDR
            && ((*insn2).op == IR_ALLOCA
                || (*insn2).op == IR_VADDR
                || (*insn2).op == IR_SYM
                || (*insn2).op == IR_PARAM))
        || ((*insn1).op == IR_SYM
            && ((*insn2).op == IR_ALLOCA
                || (*insn2).op == IR_VADDR
                || (*insn2).op == IR_SYM))
        || ((*insn1).op == IR_PARAM
            && ((*insn2).op == IR_ALLOCA || (*insn2).op == IR_VADDR))
    {
        return IR_NO_ALIAS;
    }
    IR_MAY_ALIAS
}

pub unsafe fn ir_find_aliasing_load_i(
    ctx: *const ir_ctx,
    mut ref_: ir_ref,
    type_: ir_type,
    addr: ir_ref,
    limit: ir_ref,
) -> ir_ref {
    let mut modified_regset: u32 = 0;
    while ref_ > limit {
        let insn = base_insn(&*(ctx), ref_) as *const ir_insn;
        if (*insn).op == IR_LOAD {
            if (*insn).op2 == addr {
                if (*insn).type_ as ir_type == type_ {
                    return ref_;
                } else if ir_type_size[(*insn).type_ as usize]
                    == ir_type_size[type_ as usize]
                {
                    return ref_;
                } else if ir_type_size[(*insn).type_ as usize]
                    > ir_type_size[type_ as usize]
                    && ir_is_type_int(type_ as u8)
                    && ir_is_type_int((*insn).type_)
                {
                    return ref_;
                }
            }
        } else if (*insn).op == IR_STORE {
            let type2 = (*base_insn(&*(ctx), (*insn).op3)).type_ as ir_type;
            if (*insn).op2 == addr {
                if (*base_insn(&*(ctx), (*insn).op3)).op == IR_RLOAD
                    && (modified_regset
                        & 1u32.wrapping_shl(
                            (*base_insn(&*(ctx), (*insn).op3)).op2 as u32,
                        ))
                        != 0
                {
                    return IR_UNUSED;
                } else if type2 == type_ {
                    return (*insn).op3;
                } else if ir_type_size[type2 as usize]
                    == ir_type_size[type_ as usize]
                {
                    return (*insn).op3;
                } else if ir_type_size[type2 as usize]
                    > ir_type_size[type_ as usize]
                    && ir_is_type_int(type_ as u8)
                    && ir_is_type_int(type2 as u8)
                {
                    return (*insn).op3;
                } else {
                    return IR_UNUSED;
                }
            } else if ir_check_partial_aliasing(ctx, addr, (*insn).op2, type_, type2)
                != IR_NO_ALIAS
            {
                return IR_UNUSED;
            }
        } else if (*insn).op == IR_RSTORE {
            modified_regset |= 1u32.wrapping_shl((*insn).op3 as u32);
        } else if (*insn).op == IR_CALL {
            let func = base_insn(&*(ctx), (*insn).op2) as *const ir_insn;
            let func_proto: ir_ref;
            if (*func).op == IR_FUNC || (*func).op == IR_FUNC_ADDR {
                func_proto = (*func).proto() as ir_ref;
            } else if (*func).op == IR_PROTO {
                func_proto = (*func).op2;
            } else {
                break;
            }
            if php_zend_type_core::value_is_zero(func_proto) {
                break;
            }
            let proto = ir_get_str(ctx, func_proto) as *const ir_proto_t;
            if (*proto).flags & (IR_CONST_FUNC | IR_PURE_FUNC) as u8 == 0 {
                break;
            }
        } else if (*insn).op == IR_MERGE
            || (*insn).op == IR_LOOP_BEGIN
            || (*insn).op == IR_VSTORE
            || ((*insn).op == IR_BEGIN && php_zend_type_core::value_is_nonzero((*insn).op2))
        {
            return IR_UNUSED;
        }
        ref_ = (*insn).op1;
    }
    IR_UNUSED
}

#[no_mangle]
pub unsafe extern "C" fn ir_find_aliasing_load(
    ctx: *const ir_ctx,
    ref_: ir_ref,
    type_: ir_type,
    addr: ir_ref,
) -> ir_ref {
    ir_find_aliasing_load_i(
        ctx,
        ref_,
        type_,
        addr,
        if php_zend_type_core::value_is_positive(addr) && addr < ref_ { addr } else { 1 },
    )
}

pub unsafe fn ir_find_aliasing_vload_i(
    ctx: *const ir_ctx,
    mut ref_: ir_ref,
    type_: ir_type,
    var: ir_ref,
) -> ir_ref {
    while ref_ > var {
        let insn = base_insn(&*(ctx), ref_) as *const ir_insn;
        if (*insn).op == IR_VLOAD {
            if (*insn).op2 == var {
                if (*insn).type_ as ir_type == type_ {
                    return ref_;
                } else if ir_type_size[(*insn).type_ as usize]
                    == ir_type_size[type_ as usize]
                {
                    return ref_;
                } else if ir_type_size[(*insn).type_ as usize]
                    > ir_type_size[type_ as usize]
                    && ir_is_type_int(type_ as u8)
                    && ir_is_type_int((*insn).type_)
                {
                    return ref_;
                }
            }
        } else if (*insn).op == IR_VSTORE {
            let type2 = (*base_insn(&*(ctx), (*insn).op3)).type_ as ir_type;
            if (*insn).op2 == var {
                if type2 == type_ {
                    return (*insn).op3;
                } else if ir_type_size[type2 as usize]
                    == ir_type_size[type_ as usize]
                {
                    return (*insn).op3;
                } else if ir_type_size[type2 as usize]
                    > ir_type_size[type_ as usize]
                    && ir_is_type_int(type_ as u8)
                    && ir_is_type_int(type2 as u8)
                {
                    return (*insn).op3;
                } else {
                    break;
                }
            }
        } else if (*insn).op == IR_CALL {
            let func = base_insn(&*(ctx), (*insn).op2) as *const ir_insn;
            let func_proto: ir_ref;
            if (*func).op == IR_FUNC || (*func).op == IR_FUNC_ADDR {
                func_proto = (*func).proto() as ir_ref;
            } else if (*func).op == IR_PROTO {
                func_proto = (*func).op2;
            } else {
                break;
            }
            if php_zend_type_core::value_is_zero(func_proto) {
                break;
            }
            let proto = ir_get_str(ctx, func_proto) as *const ir_proto_t;
            if (*proto).flags & (IR_CONST_FUNC | IR_PURE_FUNC) as u8 == 0 {
                break;
            }
        } else if (*insn).op == IR_MERGE
            || (*insn).op == IR_LOOP_BEGIN
            || (*insn).op == IR_STORE
            || ((*insn).op == IR_BEGIN && php_zend_type_core::value_is_nonzero((*insn).op2))
        {
            break;
        }
        ref_ = (*insn).op1;
    }
    IR_UNUSED
}

#[no_mangle]
pub unsafe extern "C" fn ir_find_aliasing_vload(
    ctx: *const ir_ctx,
    ref_: ir_ref,
    type_: ir_type,
    var: ir_ref,
) -> ir_ref {
    ir_find_aliasing_vload_i(ctx, ref_, type_, var)
}

pub unsafe fn ir_find_aliasing_store_i(
    ctx: *mut ir_ctx,
    mut ref_: ir_ref,
    addr: ir_ref,
    val: ir_ref,
    limit: ir_ref,
) -> ir_ref {
    let mut next = IR_UNUSED;
    let type_ = (*base_insn(&*(ctx), val)).type_ as ir_type;
    let mut guarded = false;
    while ref_ > limit {
        let mut insn = base_insn(&*(ctx), ref_);
        let mut check_aliasing: Option<ir_type> = None;
        if (*insn).op == IR_STORE {
            if (*insn).op2 == addr {
                if (*base_insn(&*(ctx), (*insn).op3)).type_ as ir_type == type_ {
                    if (*insn).op3 == val {
                        return ref_;
                    }
                    if !guarded {
                        if php_zend_type_core::ptr_is_absent((*ctx).use_lists.is_null()) {
                            if php_zend_type_core::value_is_nonzero(next) {
                                (*base_insn(&*(ctx), next)).op1 = (*insn).op1;
                            } else {
                                set_ctx_control(ctx, (*insn).op1);
                            }
                        } else {
                            let prev = (*insn).op1;
                            if php_zend_type_core::value_is_zero(next) {
                                debug_assert!(
                                    (*(*ctx).use_lists.offset(ref_ as isize)).count
                                        == 1
                                );
                                next = *(*ctx).use_edges.offset(
                                    (*(*ctx).use_lists.offset(ref_ as isize)).refs
                                        as isize,
                                );
                            }
                            (*base_insn(&*(ctx), next)).op1 = prev;
                            ir_use_list_remove_one(ctx, ref_, next);
                            ir_use_list_replace_one(ctx, prev, ref_, next);
                            if !ir_is_const_ref((*insn).op2) {
                                ir_use_list_remove_one(ctx, (*insn).op2, ref_);
                            }
                            if !ir_is_const_ref((*insn).op3) {
                                ir_use_list_remove_one(ctx, (*insn).op3, ref_);
                            }
                            (*insn).op1 = IR_UNUSED;
                        }
                        make_nop(&mut *(insn));
                    }
                    break;
                } else {
                    break;
                }
            } else {
                check_aliasing =
                    Some((*base_insn(&*(ctx), (*insn).op3)).type_ as ir_type);
            }
        } else if (*insn).op == IR_LOAD {
            if (*insn).op2 == addr {
                if ref_ == val {
                    return ref_;
                }
                break;
            }
            check_aliasing = Some((*insn).type_ as ir_type);
        } else if (*insn).op == IR_GUARD || (*insn).op == IR_GUARD_NOT {
            guarded = true;
        } else if (*insn).op >= IR_START {
            if (*insn).op == IR_BEGIN && php_zend_type_core::value_is_nonzero((*insn).op1) && php_zend_type_core::value_is_zero((*insn).op2) {
                ref_ = (*insn).op1;
                insn = base_insn(&*(ctx), ref_);
            } else {
                break;
            }
        } else if (*insn).op == IR_CALL {
            break;
        }
        if let Some(type2) = check_aliasing {
            if ir_check_partial_aliasing(ctx, addr, (*insn).op2, type_, type2)
                != IR_NO_ALIAS
            {
                break;
            }
        }
        next = ref_;
        ref_ = (*insn).op1;
    }
    IR_UNUSED
}

#[no_mangle]
pub unsafe extern "C" fn ir_find_aliasing_store(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    addr: ir_ref,
    val: ir_ref,
) -> ir_ref {
    ir_find_aliasing_store_i(
        ctx,
        ref_,
        addr,
        val,
        if php_zend_type_core::value_is_positive(addr) && addr < ref_ { addr } else { 1 },
    )
}

pub unsafe fn ir_find_aliasing_vstore_i(
    ctx: *mut ir_ctx,
    mut ref_: ir_ref,
    var: ir_ref,
    val: ir_ref,
) -> ir_ref {
    let limit = var;
    let mut next = IR_UNUSED;
    let mut guarded = false;
    while ref_ > limit {
        let mut insn = base_insn(&*(ctx), ref_);
        if (*insn).op == IR_VSTORE {
            if (*insn).op2 == var {
                if (*insn).op3 == val {
                    return ref_;
                }
                if !guarded {
                    if php_zend_type_core::ptr_is_absent((*ctx).use_lists.is_null()) {
                        if php_zend_type_core::value_is_nonzero(next) {
                            (*base_insn(&*(ctx), next)).op1 = (*insn).op1;
                        } else {
                            set_ctx_control(ctx, (*insn).op1);
                        }
                    } else {
                        let prev = (*insn).op1;
                        if php_zend_type_core::value_is_zero(next) {
                            debug_assert!(
                                (*(*ctx).use_lists.offset(ref_ as isize)).count == 1
                            );
                            next = *(*ctx).use_edges.offset(
                                (*(*ctx).use_lists.offset(ref_ as isize)).refs
                                    as isize,
                            );
                        }
                        (*base_insn(&*(ctx), next)).op1 = prev;
                        ir_use_list_remove_one(ctx, ref_, next);
                        ir_use_list_replace_one(ctx, prev, ref_, next);
                        if !ir_is_const_ref((*insn).op2) {
                            ir_use_list_remove_one(ctx, (*insn).op2, ref_);
                        }
                        if !ir_is_const_ref((*insn).op3) {
                            ir_use_list_remove_one(ctx, (*insn).op3, ref_);
                        }
                        (*insn).op1 = IR_UNUSED;
                    }
                    make_nop(&mut *(insn));
                }
                break;
            }
        } else if (*insn).op == IR_VLOAD {
            if (*insn).op2 == var {
                if ref_ == val {
                    return ref_;
                }
                break;
            }
        } else if (*insn).op == IR_GUARD || (*insn).op == IR_GUARD_NOT {
            guarded = true;
        } else if (*insn).op >= IR_START {
            if (*insn).op == IR_BEGIN && php_zend_type_core::value_is_nonzero((*insn).op1) && php_zend_type_core::value_is_zero((*insn).op2) {
                ref_ = (*insn).op1;
                insn = base_insn(&*(ctx), ref_);
            } else {
                break;
            }
        } else if (*insn).op == IR_CALL
            || (*insn).op == IR_LOAD
            || (*insn).op == IR_STORE
        {
            break;
        }
        next = ref_;
        ref_ = (*insn).op1;
    }
    IR_UNUSED
}

#[no_mangle]
pub unsafe extern "C" fn ir_find_aliasing_vstore(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    var: ir_ref,
    val: ir_ref,
) -> ir_ref {
    ir_find_aliasing_vstore_i(ctx, ref_, var, val)
}

/*** Construction API (ir.c:2450-2882; _ir_DIV/_ir_MOD left
     with the folding engine) ***/

unsafe fn ir_last_guard(ctx: *mut ir_ctx) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let mut ref_ = ctx_control(ctx);
    loop {
        let insn = base_insn(&*(ctx), ref_);
        if ir_is_bb_start((*insn).op)
            || (*insn).op == IR_GUARD
            || (*insn).op == IR_GUARD_NOT
        {
            if (*insn).op == IR_START {
                ref_ = IR_UNUSED;
            }
            break;
        }
        ref_ = (*insn).op1;
    }
    ref_
}

#[export_name = "_ir_PARAM"]
pub unsafe extern "C" fn _ir_param(
    ctx: *mut ir_ctx,
    type_: ir_type,
    name: *const c_char,
    num: ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    debug_assert!((*base_insn(&*(ctx), ctx_control(ctx))).op == IR_START);
    debug_assert!((*ctx).insns_count == num + 1);
    ir_param(ctx, type_, ctx_control(ctx), name, num)
}

#[export_name = "_ir_VAR"]
pub unsafe extern "C" fn _ir_var(
    ctx: *mut ir_ctx,
    type_: ir_type,
    name: *const c_char,
) -> ir_ref {
    let mut ref_ = ctx_control(ctx);
    loop {
        debug_assert!(php_zend_type_core::value_is_nonzero(ref_));
        if ir_is_bb_start((*base_insn(&*(ctx), ref_)).op) {
            break;
        }
        ref_ = (*base_insn(&*(ctx), ref_)).op1;
    }
    ir_var(ctx, type_, ref_, name)
}

#[export_name = "_ir_PHI_2"]
pub unsafe extern "C" fn _ir_phi_2(
    ctx: *mut ir_ctx,
    type_: ir_type,
    src1: ir_ref,
    src2: ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    debug_assert!(
        (*base_insn(&*(ctx), ctx_control(ctx))).op == IR_MERGE
            || (*base_insn(&*(ctx), ctx_control(ctx))).op == IR_LOOP_BEGIN
    );
    if src1 == src2 && src1 != IR_UNUSED {
        return src1;
    }
    ir_emit3(
        ctx,
        ir_optx(IR_PHI as u32, type_ as u32, 3),
        ctx_control(ctx),
        src1,
        src2,
    )
}

#[export_name = "_ir_PHI_N"]
pub unsafe extern "C" fn _ir_phi_n(
    ctx: *mut ir_ctx,
    type_: ir_type,
    n: ir_ref,
    inputs: *mut ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    debug_assert!(php_zend_type_core::value_is_positive(n));
    if php_zend_type_core::value_is_one(n) {
        return *inputs;
    }
    if php_zend_type_core::flags_are_clear((*ctx).flags, IR_OPT_FOLDING) {
        debug_assert!(
            (*base_insn(&*(ctx), ctx_control(ctx))).op == IR_MERGE
                || (*base_insn(&*(ctx), ctx_control(ctx))).op == IR_LOOP_BEGIN
        );
        let ref_ = *inputs;
        if ref_ != IR_UNUSED {
            let mut i = 1;
            while i < n {
                if *inputs.offset(i as isize) != ref_ {
                    break;
                }
                i += 1;
            }
            if i == n {
                return ref_;
            }
        }
    }
    let ref_ = ir_emit_n(ctx, ir_opt(IR_PHI as u32, type_ as u32), n + 1);
    ir_set_op(ctx, ref_, 1, ctx_control(ctx));
    let mut i = 0;
    while i < n {
        ir_set_op(ctx, ref_, i + 2, *inputs.offset(i as isize));
        i += 1;
    }
    ref_
}

#[export_name = "_ir_PHI_SET_OP"]
pub unsafe extern "C" fn _ir_phi_set_op(
    ctx: *mut ir_ctx,
    phi: ir_ref,
    mut pos: ir_ref,
    src: ir_ref,
) {
    let insn = base_insn(&*(ctx), phi);
    debug_assert!((*insn).op == IR_PHI);
    debug_assert!(
        (*base_insn(&*(ctx), (*insn).op1)).op == IR_MERGE
            || (*base_insn(&*(ctx), (*insn).op1)).op == IR_LOOP_BEGIN
    );
    debug_assert!(php_zend_type_core::value_is_positive(pos) && pos < (*insn).inputs_count as ir_ref);
    pos += 1;
    *(insn as *mut ir_ref).add(pos as usize) = src;
}

#[export_name = "_ir_START"]
pub unsafe extern "C" fn _ir_start(ctx: *mut ir_ctx) {
    debug_assert!(ctx_control(ctx) == 0);
    debug_assert!(php_zend_type_core::value_is_one((*ctx).insns_count));
    let ref_ = ir_emit0(ctx, IR_START as u32);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_ENTRY"]
pub unsafe extern "C" fn _ir_entry(ctx: *mut ir_ctx, src: ir_ref, num: ir_ref) {
    debug_assert!(ctx_control(ctx) == 0);
    debug_assert!(
        php_zend_type_core::flags_any_set(ir_op_flags[(*base_insn(&*(ctx), src)).op as usize], IR_OP_FLAG_TERMINATOR)
            || (*base_insn(&*(ctx), src)).op == IR_END
            || (*base_insn(&*(ctx), src)).op == IR_LOOP_END
    );
    let ref_ = ir_emit2(ctx, IR_ENTRY as u32, src, num);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_BEGIN"]
pub unsafe extern "C" fn _ir_begin(ctx: *mut ir_ctx, src: ir_ref) {
    debug_assert!(ctx_control(ctx) == 0);
    if php_zend_type_core::flags_any_set((*ctx).flags, IR_OPT_FOLDING)
        && php_zend_type_core::value_is_nonzero(src)
        && src + 1 == (*ctx).insns_count
        && (*base_insn(&*(ctx), src)).op == IR_END
    {
        let control = (*base_insn(&*(ctx), src)).op1;
        set_ctx_control(ctx, control);
        (*ctx).insns_count -= 1;
    } else {
        let ref_ = ir_emit1(ctx, IR_BEGIN as u32, src);
        set_ctx_control(ctx, ref_);
    }
}

unsafe fn _ir_fold_condition(ctx: *const ir_ctx, mut ref_: ir_ref) -> ir_ref {
    let mut insn = base_insn(&*(ctx), ref_) as *const ir_insn;
    if (*insn).op == IR_NE && ir_is_const_ref((*insn).op2) {
        let op2_insn = base_insn(&*(ctx), (*insn).op2) as *const ir_insn;
        if ir_is_type_int((*op2_insn).type_) && (*op2_insn).val().u64_ == 0 {
            ref_ = (*insn).op1;
            insn = base_insn(&*(ctx), ref_) as *const ir_insn;
            if (*insn).op == IR_ALLOCA || (*insn).op == IR_VADDR {
                return IR_TRUE;
            }
        }
    } else if (*insn).op == IR_EQ && (*insn).op2 == IR_TRUE {
        ref_ = (*insn).op1;
    } else if (*insn).op == IR_EQ && (*insn).op2 == IR_NULL {
        let op1_insn = base_insn(&*(ctx), (*insn).op1) as *const ir_insn;
        if (*op1_insn).op == IR_ALLOCA || (*op1_insn).op == IR_VADDR {
            return IR_FALSE;
        }
    }
    ref_
}

pub unsafe fn ir_check_dominating_predicates_i(
    ctx: *const ir_ctx,
    mut ref_: ir_ref,
    condition: ir_ref,
    limit: ir_ref,
) -> ir_ref {
    let mut prev: *const ir_insn = ::core::ptr::null();
    while ref_ > limit {
        let insn = base_insn(&*(ctx), ref_) as *const ir_insn;
        if (*insn).op == IR_GUARD_NOT {
            if (*insn).op2 == condition {
                return IR_FALSE;
            }
        } else if (*insn).op == IR_GUARD {
            if (*insn).op2 == condition {
                return IR_TRUE;
            }
        } else if (*insn).op == IR_IF {
            if (*insn).op2 == condition {
                if (*prev).op == IR_IF_TRUE {
                    return IR_TRUE;
                } else if (*prev).op == IR_IF_FALSE {
                    return IR_FALSE;
                }
            }
        } else if (*insn).op == IR_START
            || (*insn).op == IR_MERGE
            || (*insn).op == IR_LOOP_BEGIN
        {
            break;
        }
        prev = insn;
        ref_ = (*insn).op1;
    }
    condition
}

#[no_mangle]
pub unsafe extern "C" fn ir_check_dominating_predicates(
    ctx: *const ir_ctx,
    ref_: ir_ref,
    condition: ir_ref,
) -> ir_ref {
    debug_assert!(!ir_is_const_ref(condition));
    ir_check_dominating_predicates_i(
        ctx,
        ref_,
        condition,
        if condition < ref_ { condition } else { 1 },
    )
}

#[export_name = "_ir_IF"]
pub unsafe extern "C" fn _ir_if(ctx: *mut ir_ctx, mut condition: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    if php_zend_type_core::flags_are_clear((*ctx).flags, IR_OPT_FOLDING) {
        let if_ref = ir_emit2(ctx, IR_IF as u32, ctx_control(ctx), condition);
        set_ctx_control(ctx, IR_UNUSED);
        return if_ref;
    }
    condition = _ir_fold_condition(ctx, condition);
    if ir_is_const_ref(condition) {
        condition = if ir_ref_is_true(ctx, condition) {
            IR_TRUE
        } else {
            IR_FALSE
        };
    } else {
        condition = ir_check_dominating_predicates_i(
            ctx,
            ctx_control(ctx),
            condition,
            condition,
        );
    }
    let if_ref = ir_emit2(ctx, IR_IF as u32, ctx_control(ctx), condition);
    set_ctx_control(ctx, IR_UNUSED);
    if_ref
}

macro_rules! ir_if_branch {
    ($name:ident, $cname:literal, $op:expr, $cold:expr) => {
        #[export_name = $cname]
        pub unsafe extern "C" fn $name(ctx: *mut ir_ctx, if_ref: ir_ref) {
            debug_assert!(ctx_control(ctx) == 0);
            debug_assert!(php_zend_type_core::value_is_nonzero(if_ref));
            debug_assert!((*base_insn(&*(ctx), if_ref)).op == IR_IF);
            let ref_ = if $cold {
                ir_emit2(ctx, $op as u32, if_ref, 1)
            } else {
                ir_emit1(ctx, $op as u32, if_ref)
            };
            set_ctx_control(ctx, ref_);
        }
    };
}
ir_if_branch!(_ir_if_true, "_ir_IF_TRUE", IR_IF_TRUE, false);
ir_if_branch!(_ir_if_true_cold, "_ir_IF_TRUE_cold", IR_IF_TRUE, true);
ir_if_branch!(_ir_if_false, "_ir_IF_FALSE", IR_IF_FALSE, false);
ir_if_branch!(_ir_if_false_cold, "_ir_IF_FALSE_cold", IR_IF_FALSE, true);

#[export_name = "_ir_END"]
pub unsafe extern "C" fn _ir_end(ctx: *mut ir_ctx) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit1(ctx, IR_END as u32, ctx_control(ctx));
    set_ctx_control(ctx, IR_UNUSED);
    ref_
}

#[export_name = "_ir_MERGE_2"]
pub unsafe extern "C" fn _ir_merge_2(ctx: *mut ir_ctx, src1: ir_ref, src2: ir_ref) {
    debug_assert!(ctx_control(ctx) == 0);
    let ref_ = ir_emit2(
        ctx,
        ir_optx(IR_MERGE as u32, IR_VOID as u32, 2),
        src1,
        src2,
    );
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_MERGE_N"]
pub unsafe extern "C" fn _ir_merge_n(
    ctx: *mut ir_ctx,
    mut n: ir_ref,
    inputs: *mut ir_ref,
) {
    debug_assert!(ctx_control(ctx) == 0);
    debug_assert!(php_zend_type_core::value_is_positive(n));
    if php_zend_type_core::value_is_one(n) {
        _ir_begin(ctx, *inputs);
    } else {
        let control = ir_emit_n(ctx, IR_MERGE as u32, n);
        set_ctx_control(ctx, control);
        let ops = base_insn(&*(ctx), control) as *mut ir_ref;
        while php_zend_type_core::value_is_nonzero(n) {
            n -= 1;
            *ops.add((n + 1) as usize) = *inputs.offset(n as isize);
        }
    }
}

#[export_name = "_ir_MERGE_SET_OP"]
pub unsafe extern "C" fn _ir_merge_set_op(
    ctx: *mut ir_ctx,
    merge: ir_ref,
    pos: ir_ref,
    src: ir_ref,
) {
    let insn = base_insn(&*(ctx), merge);
    debug_assert!((*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN);
    debug_assert!(php_zend_type_core::value_is_positive(pos) && pos <= (*insn).inputs_count as ir_ref);
    *(insn as *mut ir_ref).add(pos as usize) = src;
}

#[export_name = "_ir_END_LIST"]
pub unsafe extern "C" fn _ir_end_list(ctx: *mut ir_ctx, list: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    debug_assert!(php_zend_type_core::value_is_zero(list) || (*base_insn(&*(ctx), list)).op == IR_END);
    let ref_ = ir_emit2(ctx, IR_END as u32, ctx_control(ctx), list);
    set_ctx_control(ctx, IR_UNUSED);
    ref_
}

#[export_name = "_ir_END_PHI_LIST"]
pub unsafe extern "C" fn _ir_end_phi_list(
    ctx: *mut ir_ctx,
    list: ir_ref,
    val: ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    debug_assert!(php_zend_type_core::value_is_zero(list) || (*base_insn(&*(ctx), list)).op == IR_END);
    let ref_ = ir_emit3(ctx, IR_END as u32, ctx_control(ctx), list, val);
    set_ctx_control(ctx, IR_UNUSED);
    ref_
}

#[export_name = "_ir_MERGE_LIST"]
pub unsafe extern "C" fn _ir_merge_list(ctx: *mut ir_ctx, list: ir_ref) {
    if list != IR_UNUSED {
        let mut ref_ = list;
        let mut n: u32 = 0;
        debug_assert!(ctx_control(ctx) == 0);
        loop {
            let insn = base_insn(&*(ctx), ref_);
            debug_assert!((*insn).op == IR_END);
            ref_ = (*insn).op2;
            n += 1;
            if ref_ == IR_UNUSED {
                break;
            }
        }
        debug_assert!(php_zend_type_core::value_is_positive(n));
        if php_zend_type_core::value_is_one(n) {
            (*base_insn(&*(ctx), list)).op2 = IR_UNUSED;
            _ir_begin(ctx, list);
        } else {
            let control = ir_emit_n(ctx, IR_MERGE as u32, n as i32);
            set_ctx_control(ctx, control);
            ref_ = list;
            while php_zend_type_core::value_is_nonzero(n) {
                let insn = base_insn(&*(ctx), ref_);
                ir_set_op(ctx, control, n as i32, ref_);
                ref_ = (*insn).op2;
                (*insn).op2 = IR_UNUSED;
                n -= 1;
            }
        }
    }
}

#[export_name = "_ir_PHI_LIST"]
pub unsafe extern "C" fn _ir_phi_list(ctx: *mut ir_ctx, list: ir_ref) -> ir_ref {
    if list == IR_UNUSED {
        return IR_UNUSED;
    }
    let end = base_insn(&*(ctx), list);
    let phi: ir_ref;
    if php_zend_type_core::value_is_zero((*end).op2) {
        phi = (*end).op3;
        (*end).op3 = IR_UNUSED;
        _ir_begin(ctx, list);
    } else if php_zend_type_core::value_is_zero((*end).op3) {
        _ir_merge_list(ctx, list);
        phi = IR_UNUSED;
    } else {
        let type_ = (*base_insn(&*(ctx), (*end).op3)).type_;
        _ir_merge_list(ctx, list);
        let merge = base_insn(&*(ctx), ctx_control(ctx));
        debug_assert!((*merge).op == IR_MERGE);
        phi = ir_emit_n(
            ctx,
            ir_opt(IR_PHI as u32, type_ as u32),
            (*merge).inputs_count as i32 + 1,
        );
        let merge = base_insn(&*(ctx), ctx_control(ctx));
        let ops = merge as *const ir_ref;
        ir_set_op(ctx, phi, 1, ctx_control(ctx));
        let mut i = 0;
        while i < (*merge).inputs_count as i32 {
            let end = base_insn(&*(ctx), *ops.add((i + 1) as usize));
            ir_set_op(ctx, phi, i + 2, (*end).op3);
            (*end).op3 = IR_END as ir_ref;
            i += 1;
        }
    }
    phi
}

#[export_name = "_ir_LOOP_BEGIN"]
pub unsafe extern "C" fn _ir_loop_begin(ctx: *mut ir_ctx, src1: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) == 0);
    let ref_ = ir_emit2(
        ctx,
        ir_optx(IR_LOOP_BEGIN as u32, IR_VOID as u32, 2),
        src1,
        IR_UNUSED,
    );
    set_ctx_control(ctx, ref_);
    ref_
}

#[export_name = "_ir_LOOP_END"]
pub unsafe extern "C" fn _ir_loop_end(ctx: *mut ir_ctx) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit1(ctx, IR_LOOP_END as u32, ctx_control(ctx));
    set_ctx_control(ctx, IR_UNUSED);
    ref_
}

/*** Construction API cont. (ir.c:2883-3444; _ir_ADD_OFFSET,
     _ir_VLOAD and _ir_LOAD left with the folding engine) ***/

unsafe fn ir_call_n_impl(
    ctx: *mut ir_ctx,
    op: u8,
    type_: ir_type,
    func: ir_ref,
    args: &[ir_ref],
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let call = ir_emit_n(
        ctx,
        ir_opt(op as u32, type_ as u32),
        args.len() as i32 + 2,
    );
    ir_set_op(ctx, call, 1, ctx_control(ctx));
    ir_set_op(ctx, call, 2, func);
    for (i, arg) in args.iter().enumerate() {
        ir_set_op(ctx, call, i as i32 + 3, *arg);
    }
    set_ctx_control(ctx, call);
    call
}

#[export_name = "_ir_CALL"]
pub unsafe extern "C" fn _ir_call(
    ctx: *mut ir_ctx,
    type_: ir_type,
    func: ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(
        ctx,
        ir_optx(IR_CALL as u32, type_ as u32, 2),
        ctx_control(ctx),
        func,
    );
    set_ctx_control(ctx, ref_);
    ref_
}
#[export_name = "_ir_CALL_1"]
pub unsafe extern "C" fn _ir_call_1(
    ctx: *mut ir_ctx,
    type_: ir_type,
    func: ir_ref,
    arg1: ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit3(
        ctx,
        ir_optx(IR_CALL as u32, type_ as u32, 3),
        ctx_control(ctx),
        func,
        arg1,
    );
    set_ctx_control(ctx, ref_);
    ref_
}
macro_rules! ir_call_args {
    ($name:ident, $cname:literal, $($arg:ident),+) => {
        #[export_name = $cname]
        pub unsafe extern "C" fn $name(
            ctx: *mut ir_ctx,
            type_: ir_type,
            func: ir_ref,
            $($arg: ir_ref),+
        ) -> ir_ref {
            ir_call_n_impl(ctx, IR_CALL, type_, func, &[$($arg),+])
        }
    };
}
ir_call_args!(_ir_call_2, "_ir_CALL_2", arg1, arg2);
ir_call_args!(_ir_call_3, "_ir_CALL_3", arg1, arg2, arg3);
ir_call_args!(_ir_call_4, "_ir_CALL_4", arg1, arg2, arg3, arg4);
ir_call_args!(_ir_call_5, "_ir_CALL_5", arg1, arg2, arg3, arg4, arg5);
ir_call_args!(_ir_call_6, "_ir_CALL_6", arg1, arg2, arg3, arg4, arg5, arg6);

#[export_name = "_ir_CALL_N"]
pub unsafe extern "C" fn _ir_call_n(
    ctx: *mut ir_ctx,
    type_: ir_type,
    func: ir_ref,
    count: u32,
    args: *mut ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let call = ir_emit_n(ctx, ir_opt(IR_CALL as u32, type_ as u32), count as i32 + 2);
    ir_set_op(ctx, call, 1, ctx_control(ctx));
    ir_set_op(ctx, call, 2, func);
    let mut i = 0;
    while i < count {
        ir_set_op(ctx, call, i as i32 + 3, *args.add(i as usize));
        i += 1;
    }
    set_ctx_control(ctx, call);
    call
}

#[export_name = "_ir_UNREACHABLE"]
pub unsafe extern "C" fn _ir_unreachable(ctx: *mut ir_ctx) {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit3(
        ctx,
        IR_UNREACHABLE as u32,
        ctx_control(ctx),
        IR_UNUSED,
        (*base_insn(&*(ctx), 1)).op1,
    );
    set_ctx_control(ctx, ref_);
    (*base_insn(&*(ctx), 1)).op1 = ref_;
    set_ctx_control(ctx, IR_UNUSED);
}

unsafe fn ir_tailcall_ret_type(ctx: *mut ir_ctx, type_: ir_type) {
    debug_assert!(ctx_control(ctx) != 0);
    if (*ctx).ret_type == -1 {
        (*ctx).ret_type = type_;
    }
    debug_assert!((*ctx).ret_type == type_);
}

#[export_name = "_ir_TAILCALL"]
pub unsafe extern "C" fn _ir_tailcall(ctx: *mut ir_ctx, type_: ir_type, func: ir_ref) {
    ir_tailcall_ret_type(ctx, type_);
    let ref_ = ir_emit2(
        ctx,
        ir_optx(IR_TAILCALL as u32, type_ as u32, 2),
        ctx_control(ctx),
        func,
    );
    set_ctx_control(ctx, ref_);
    _ir_unreachable(ctx);
}
#[export_name = "_ir_TAILCALL_1"]
pub unsafe extern "C" fn _ir_tailcall_1(
    ctx: *mut ir_ctx,
    type_: ir_type,
    func: ir_ref,
    arg1: ir_ref,
) {
    ir_tailcall_ret_type(ctx, type_);
    let ref_ = ir_emit3(
        ctx,
        ir_optx(IR_TAILCALL as u32, type_ as u32, 3),
        ctx_control(ctx),
        func,
        arg1,
    );
    set_ctx_control(ctx, ref_);
    _ir_unreachable(ctx);
}
macro_rules! ir_tailcall_args {
    ($name:ident, $cname:literal, $($arg:ident),+) => {
        #[export_name = $cname]
        pub unsafe extern "C" fn $name(
            ctx: *mut ir_ctx,
            type_: ir_type,
            func: ir_ref,
            $($arg: ir_ref),+
        ) {
            ir_tailcall_ret_type(ctx, type_);
            ir_call_n_impl(ctx, IR_TAILCALL, type_, func, &[$($arg),+]);
            _ir_unreachable(ctx);
        }
    };
}
ir_tailcall_args!(_ir_tailcall_2, "_ir_TAILCALL_2", arg1, arg2);
ir_tailcall_args!(_ir_tailcall_3, "_ir_TAILCALL_3", arg1, arg2, arg3);
ir_tailcall_args!(_ir_tailcall_4, "_ir_TAILCALL_4", arg1, arg2, arg3, arg4);
ir_tailcall_args!(_ir_tailcall_5, "_ir_TAILCALL_5", arg1, arg2, arg3, arg4, arg5);
ir_tailcall_args!(_ir_tailcall_6, "_ir_TAILCALL_6", arg1, arg2, arg3, arg4, arg5, arg6);

#[export_name = "_ir_TAILCALL_N"]
pub unsafe extern "C" fn _ir_tailcall_n(
    ctx: *mut ir_ctx,
    type_: ir_type,
    func: ir_ref,
    count: u32,
    args: *mut ir_ref,
) {
    ir_tailcall_ret_type(ctx, type_);
    let call = ir_emit_n(
        ctx,
        ir_opt(IR_TAILCALL as u32, type_ as u32),
        count as i32 + 2,
    );
    ir_set_op(ctx, call, 1, ctx_control(ctx));
    ir_set_op(ctx, call, 2, func);
    let mut i = 0;
    while i < count {
        ir_set_op(ctx, call, i as i32 + 3, *args.add(i as usize));
        i += 1;
    }
    set_ctx_control(ctx, call);
    _ir_unreachable(ctx);
}

#[export_name = "_ir_SWITCH"]
pub unsafe extern "C" fn _ir_switch(ctx: *mut ir_ctx, val: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(ctx, IR_SWITCH as u32, ctx_control(ctx), val);
    set_ctx_control(ctx, IR_UNUSED);
    ref_
}
#[export_name = "_ir_CASE_VAL"]
pub unsafe extern "C" fn _ir_case_val(
    ctx: *mut ir_ctx,
    switch_ref: ir_ref,
    val: ir_ref,
) {
    debug_assert!(ctx_control(ctx) == 0);
    let ref_ = ir_emit2(ctx, IR_CASE_VAL as u32, switch_ref, val);
    set_ctx_control(ctx, ref_);
}
#[export_name = "_ir_CASE_RANGE"]
pub unsafe extern "C" fn _ir_case_range(
    ctx: *mut ir_ctx,
    switch_ref: ir_ref,
    v1: ir_ref,
    v2: ir_ref,
) {
    debug_assert!(ctx_control(ctx) == 0);
    let ref_ = ir_emit3(ctx, IR_CASE_RANGE as u32, switch_ref, v1, v2);
    set_ctx_control(ctx, ref_);
}
#[export_name = "_ir_CASE_DEFAULT"]
pub unsafe extern "C" fn _ir_case_default(ctx: *mut ir_ctx, switch_ref: ir_ref) {
    debug_assert!(ctx_control(ctx) == 0);
    let ref_ = ir_emit1(ctx, IR_CASE_DEFAULT as u32, switch_ref);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_RETURN"]
pub unsafe extern "C" fn _ir_return(ctx: *mut ir_ctx, val: ir_ref) {
    let type_ = if val != IR_UNUSED {
        (*base_insn(&*(ctx), val)).type_ as ir_type
    } else {
        IR_VOID as ir_type
    };
    debug_assert!(ctx_control(ctx) != 0);
    if (*ctx).ret_type == -1 {
        (*ctx).ret_type = type_;
    }
    debug_assert!((*ctx).ret_type == type_);
    let ref_ = ir_emit3(
        ctx,
        IR_RETURN as u32,
        ctx_control(ctx),
        val,
        (*base_insn(&*(ctx), 1)).op1,
    );
    set_ctx_control(ctx, ref_);
    (*base_insn(&*(ctx), 1)).op1 = ref_;
    set_ctx_control(ctx, IR_UNUSED);
}

#[export_name = "_ir_IJMP"]
pub unsafe extern "C" fn _ir_ijmp(ctx: *mut ir_ctx, addr: ir_ref) {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit3(
        ctx,
        IR_IJMP as u32,
        ctx_control(ctx),
        addr,
        (*base_insn(&*(ctx), 1)).op1,
    );
    set_ctx_control(ctx, ref_);
    (*base_insn(&*(ctx), 1)).op1 = ref_;
    set_ctx_control(ctx, IR_UNUSED);
}

#[export_name = "_ir_IGOTO"]
pub unsafe extern "C" fn _ir_igoto(ctx: *mut ir_ctx, addr: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(ctx, IR_IGOTO as u32, ctx_control(ctx), addr);
    set_ctx_control(ctx, IR_UNUSED);
    ref_
}

#[export_name = "_ir_GUARD"]
pub unsafe extern "C" fn _ir_guard(
    ctx: *mut ir_ctx,
    mut condition: ir_ref,
    addr: ir_ref,
) {
    debug_assert!(ctx_control(ctx) != 0);
    if ir_is_const_ref(condition) {
        if ir_ref_is_true(ctx, condition) {
            return;
        }
        condition = IR_FALSE;
    } else if php_zend_type_core::flags_any_set((*ctx).flags, IR_OPT_FOLDING) {
        condition = ir_check_dominating_predicates_i(
            ctx,
            ctx_control(ctx),
            condition,
            condition,
        );
        if condition == IR_TRUE {
            return;
        }
    }
    if let Some(snapshot_create) = (*ctx).snapshot_create {
        snapshot_create(ctx, addr);
    }
    let ref_ = ir_emit3(ctx, IR_GUARD as u32, ctx_control(ctx), condition, addr);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_GUARD_NOT"]
pub unsafe extern "C" fn _ir_guard_not(
    ctx: *mut ir_ctx,
    mut condition: ir_ref,
    addr: ir_ref,
) {
    debug_assert!(ctx_control(ctx) != 0);
    if ir_is_const_ref(condition) {
        if !ir_ref_is_true(ctx, condition) {
            return;
        }
        condition = IR_TRUE;
    } else if php_zend_type_core::flags_any_set((*ctx).flags, IR_OPT_FOLDING) {
        condition = ir_check_dominating_predicates_i(
            ctx,
            ctx_control(ctx),
            condition,
            condition,
        );
        if condition == IR_FALSE {
            return;
        }
    }
    if let Some(snapshot_create) = (*ctx).snapshot_create {
        snapshot_create(ctx, addr);
    }
    let ref_ = ir_emit3(ctx, IR_GUARD_NOT as u32, ctx_control(ctx), condition, addr);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_SNAPSHOT"]
pub unsafe extern "C" fn _ir_snapshot(ctx: *mut ir_ctx, n: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let snapshot = ir_emit_n(ctx, IR_SNAPSHOT as u32, 1 + n);
    (*base_insn(&*(ctx), snapshot)).op1 = ctx_control(ctx);
    set_ctx_control(ctx, snapshot);
    snapshot
}

#[export_name = "_ir_SNAPSHOT_SET_OP"]
pub unsafe extern "C" fn _ir_snapshot_set_op(
    ctx: *mut ir_ctx,
    snapshot: ir_ref,
    mut pos: ir_ref,
    val: ir_ref,
) {
    let insn = base_insn(&*(ctx), snapshot);
    debug_assert!(val < snapshot);
    debug_assert!((*insn).op == IR_SNAPSHOT);
    pos += 1;
    debug_assert!(pos > 1 && pos <= (*insn).inputs_count as ir_ref);
    *(insn as *mut ir_ref).add(pos as usize) = val;
}

#[export_name = "_ir_EXITCALL"]
pub unsafe extern "C" fn _ir_exitcall(ctx: *mut ir_ctx, func: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(
        ctx,
        ir_opt(IR_EXITCALL as u32, IR_I32 as u32),
        ctx_control(ctx),
        func,
    );
    set_ctx_control(ctx, ref_);
    ref_
}

#[export_name = "_ir_ALLOCA"]
pub unsafe extern "C" fn _ir_alloca(ctx: *mut ir_ctx, size: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(
        ctx,
        ir_opt(IR_ALLOCA as u32, IR_ADDR as u32),
        ctx_control(ctx),
        size,
    );
    set_ctx_control(ctx, ref_);
    ref_
}

#[export_name = "_ir_AFREE"]
pub unsafe extern "C" fn _ir_afree(ctx: *mut ir_ctx, size: ir_ref) {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(ctx, IR_AFREE as u32, ctx_control(ctx), size);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_VSTORE"]
pub unsafe extern "C" fn _ir_vstore(ctx: *mut ir_ctx, var: ir_ref, val: ir_ref) {
    debug_assert!(ctx_control(ctx) != 0);
    if php_zend_type_core::flags_any_set((*ctx).flags, IR_OPT_FOLDING)
        && ir_find_aliasing_vstore_i(ctx, ctx_control(ctx), var, val) != 0
    {
        return;
    }
    let ref_ = ir_emit3(ctx, IR_VSTORE as u32, ctx_control(ctx), var, val);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_VLOAD_v"]
pub unsafe extern "C" fn _ir_vload_v(
    ctx: *mut ir_ctx,
    type_: ir_type,
    var: ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(
        ctx,
        ir_opt(IR_VLOAD_v as u32, type_ as u32),
        ctx_control(ctx),
        var,
    );
    set_ctx_control(ctx, ref_);
    ref_
}

#[export_name = "_ir_VSTORE_v"]
pub unsafe extern "C" fn _ir_vstore_v(ctx: *mut ir_ctx, var: ir_ref, val: ir_ref) {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit3(ctx, IR_VSTORE_v as u32, ctx_control(ctx), var, val);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_TLS"]
pub unsafe extern "C" fn _ir_tls(
    ctx: *mut ir_ctx,
    index: ir_ref,
    offset: ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit3(
        ctx,
        ir_opt(IR_TLS as u32, IR_ADDR as u32),
        ctx_control(ctx),
        index,
        offset,
    );
    set_ctx_control(ctx, ref_);
    ref_
}

#[export_name = "_ir_RLOAD"]
pub unsafe extern "C" fn _ir_rload(
    ctx: *mut ir_ctx,
    type_: ir_type,
    reg: ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(
        ctx,
        ir_opt(IR_RLOAD as u32, type_ as u32),
        ctx_control(ctx),
        reg,
    );
    set_ctx_control(ctx, ref_);
    ref_
}

#[export_name = "_ir_RSTORE"]
pub unsafe extern "C" fn _ir_rstore(ctx: *mut ir_ctx, reg: ir_ref, val: ir_ref) {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit3(ctx, IR_RSTORE as u32, ctx_control(ctx), val, reg);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_STORE"]
pub unsafe extern "C" fn _ir_store(ctx: *mut ir_ctx, addr: ir_ref, val: ir_ref) {
    debug_assert!(ctx_control(ctx) != 0);
    if php_zend_type_core::flags_any_set((*ctx).flags, IR_OPT_FOLDING) {
        if (*base_insn(&*(ctx), addr)).op == IR_VADDR {
            _ir_vstore(ctx, (*base_insn(&*(ctx), addr)).op1, val);
            return;
        }
        if ir_find_aliasing_store_i(
            ctx,
            ctx_control(ctx),
            addr,
            val,
            if php_zend_type_core::value_is_positive(addr) { addr } else { 1 },
        ) != 0
        {
            return;
        }
    }
    let ref_ = ir_emit3(ctx, IR_STORE as u32, ctx_control(ctx), addr, val);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_LOAD_v"]
pub unsafe extern "C" fn _ir_load_v(
    ctx: *mut ir_ctx,
    type_: ir_type,
    addr: ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(
        ctx,
        ir_opt(IR_LOAD_v as u32, type_ as u32),
        ctx_control(ctx),
        addr,
    );
    set_ctx_control(ctx, ref_);
    ref_
}

#[export_name = "_ir_STORE_v"]
pub unsafe extern "C" fn _ir_store_v(ctx: *mut ir_ctx, addr: ir_ref, val: ir_ref) {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit3(ctx, IR_STORE_v as u32, ctx_control(ctx), addr, val);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_VA_START"]
pub unsafe extern "C" fn _ir_va_start(ctx: *mut ir_ctx, list: ir_ref) {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(ctx, IR_VA_START as u32, ctx_control(ctx), list);
    set_ctx_control(ctx, ref_);
}
#[export_name = "_ir_VA_END"]
pub unsafe extern "C" fn _ir_va_end(ctx: *mut ir_ctx, list: ir_ref) {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(ctx, IR_VA_END as u32, ctx_control(ctx), list);
    set_ctx_control(ctx, ref_);
}
#[export_name = "_ir_VA_COPY"]
pub unsafe extern "C" fn _ir_va_copy(ctx: *mut ir_ctx, dst: ir_ref, src: ir_ref) {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit3(ctx, IR_VA_COPY as u32, ctx_control(ctx), dst, src);
    set_ctx_control(ctx, ref_);
}
#[export_name = "_ir_VA_ARG"]
pub unsafe extern "C" fn _ir_va_arg(
    ctx: *mut ir_ctx,
    type_: ir_type,
    list: ir_ref,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit2(
        ctx,
        ir_opt(IR_VA_ARG as u32, type_ as u32),
        ctx_control(ctx),
        list,
    );
    set_ctx_control(ctx, ref_);
    ref_
}
#[export_name = "_ir_VA_ARG_EX"]
pub unsafe extern "C" fn _ir_va_arg_ex(
    ctx: *mut ir_ctx,
    type_: ir_type,
    list: ir_ref,
    size: usize,
    align: usize,
) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    debug_assert!(size <= 0x0fffffff);
    debug_assert!(php_zend_type_core::value_is_nonzero(align) && (align & (align - 1)) == 0 && align <= 128);
    // IR_VA_ARG_OP3(size, align) = (size << 3) | ir_ntzl(align)
    let ref_ = ir_emit3(
        ctx,
        ir_opt(IR_VA_ARG as u32, type_ as u32),
        ctx_control(ctx),
        list,
        ((size << 3) | ir_ntzl(align as u64) as usize) as ir_ref,
    );
    set_ctx_control(ctx, ref_);
    ref_
}

#[export_name = "_ir_BLOCK_BEGIN"]
pub unsafe extern "C" fn _ir_block_begin(ctx: *mut ir_ctx) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    let ref_ = ir_emit1(
        ctx,
        ir_opt(IR_BLOCK_BEGIN as u32, IR_ADDR as u32),
        ctx_control(ctx),
    );
    set_ctx_control(ctx, ref_);
    ref_
}

/*** Round 561: folding engine (ir.c:861-1105 + ir_fold.h +
 * ir_fold_hash.h), script-generated from the C patterns
 * (tmp/r561/gen_fold.py, local only; anchored counts:
 * 993 patterns = 995 IR_FOLD lines minus 2 commented out,
 * 3614-entry semi-perfect hash table). ***/

// ir_rol*/ir_ror* (ir_private.h:70-111), C semantics incl.
// shift-by-width masking on x86_64 (wrapping_shl/shr).
pub fn ir_rol8(op1: u8, op2: u8) -> u8 {
    ((op1 as i32).wrapping_shl(op2 as u32) | (op1 as i32).wrapping_shr((8i32).wrapping_sub(op2 as i32) as u32)) as u8
}
pub fn ir_rol16(op1: u16, op2: u16) -> u16 {
    ((op1 as i32).wrapping_shl(op2 as u32) | (op1 as i32).wrapping_shr((16i32).wrapping_sub(op2 as i32) as u32)) as u16
}
pub fn ir_rol32(op1: u32, op2: u32) -> u32 {
    op1.wrapping_shl(op2) | op1.wrapping_shr(32u32.wrapping_sub(op2))
}
pub fn ir_rol64(op1: u64, op2: u64) -> u64 {
    op1.wrapping_shl(op2 as u32) | op1.wrapping_shr(64u32.wrapping_sub(op2 as u32))
}
pub fn ir_ror8(op1: u8, op2: u8) -> u8 {
    ((op1 as i32).wrapping_shr(op2 as u32) | (op1 as i32).wrapping_shl((8i32).wrapping_sub(op2 as i32) as u32)) as u8
}
pub fn ir_ror16(op1: u16, op2: u16) -> u16 {
    ((op1 as i32).wrapping_shr(op2 as u32) | (op1 as i32).wrapping_shl((16i32).wrapping_sub(op2 as i32) as u32)) as u16
}
pub fn ir_ror32(op1: u32, op2: u32) -> u32 {
    op1.wrapping_shr(op2) | op1.wrapping_shl(32u32.wrapping_sub(op2))
}
pub fn ir_ror64(op1: u64, op2: u64) -> u64 {
    op1.wrapping_shr(op2 as u32) | op1.wrapping_shl(64u32.wrapping_sub(op2 as u32))
}

// _ir_fold_hash (ir_fold_hash.h:1000-4615), generated table,
// verbatim values; rule id = ordinal of IR_RULE_<line> in the
// high 11 bits (IR_FOLD_RULE), key in the low 21 bits.
static _IR_FOLD_HASH: [u32; 3614] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x268142b2, 0x31a00324,
    0x00000000, 0x60228035, 0x07620412, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1643061b,
    0x00000000, 0x00000000, 0x4560cd8f, 0x00000000, 0x00000000, 0x00000000, 0x44814d8e, 0x1e22852a,
    0x44000cad, 0x00000000, 0x00000000, 0x5e80c034, 0x72e6c31b, 0x00000000, 0x0401c390, 0x5dc14033,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x5c024031,
    0x6f20cd1b, 0x00000000, 0x00000000, 0x5b42c030, 0x6d214d1a, 0x4bc0059a, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x33e0023c, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x5a408030, 0x2a81023a, 0x00000000, 0x1362c31a, 0x5861002f, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x66221011, 0x00000000, 0x00000000, 0x1cc142a9, 0x65a29010,
    0x00000000, 0x00000000, 0x00000000, 0x262244b2, 0x00000000, 0x01c0810f, 0x00000000, 0x07e30612,
    0x2d4346bb, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x620004b2, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x4a21402a,
    0x00000000, 0x00000000, 0x00000000, 0x0482c590, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x63a001b5, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x63e00233, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x25210231, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x0ea04097, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x1d0244a9, 0x00000000, 0x00000000, 0x2260c1af, 0x00000000,
    0x00000000, 0x00000000, 0x0241830f, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x6a0110af, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x74e117af, 0x00000000, 0x00000000,
    0x15a1829b, 0x51c6801b, 0x00000000, 0x5702c01e, 0x00000000, 0x00000000, 0x00000000, 0x5743401d,
    0x63000435, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x5620801e, 0x00000000, 0x6c631395, 0x00000000, 0x5561001d, 0x00000000, 0x24c20431,
    0x40e89114, 0x0000408e, 0x5441801c, 0x00000000, 0x2b83063a, 0x4802001b, 0x0f214297, 0x00000000,
    0x00000000, 0x4722801a, 0x00000000, 0x00000000, 0x2d0145bb, 0x12a30019, 0x00000000, 0x00000000,
    0x3cc29117, 0x00000000, 0x00000000, 0x2221c3af, 0x00000000, 0x00000000, 0x00000000, 0x02c2850f,
    0x00000000, 0x1bc004a0, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x3b60d116, 0x00000000, 0x00000000, 0x00000000, 0x3ac15115, 0x50824016,
    0x2fc001a3, 0x00000000, 0x00000000, 0x4d62c015, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x2e400221, 0x00000000, 0x00000000, 0x7bc00016, 0x00000000, 0x00000000,
    0x00000000, 0x4c808015, 0x00000000, 0x00000000, 0x00000000, 0x4f010014, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x2100812e, 0x00000000, 0x00000000, 0x00000000, 0x0081428e, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x0fa24497, 0x00000000, 0x11e30010, 0x1880c19d, 0x00000000,
    0x36a2910e, 0x00000000, 0x00000000, 0x430008ad, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x2322c5af, 0x75e0d72e, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x4b00019a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x42085093, 0x00000000, 0x00000000, 0x00000000,
    0x34a0053c, 0x00000000, 0x0d610216, 0x74220e1c, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x2b41053a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x0102448e, 0x71a14d9b, 0x00000000, 0x0a00c194, 0x00000000,
    0x10234697, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x6b61592f, 0x00000000, 0x00000000, 0x00000000, 0x40819093, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3e829091, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x4b60041a,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x3d20d090, 0x64000533, 0x00000000, 0x00000000, 0x3901508f, 0x00000000, 0x00000000, 0x0de20416,
    0x00000000, 0x00000000, 0x1680811c, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x21c2852e, 0x00000000, 0x00000000, 0x00000000,
    0x0183468e, 0x64e002b4, 0x00000000, 0x0a81c394, 0x00000000, 0x00000000, 0x00000000, 0x4622cd8f,
    0x1962c59d, 0x00000000, 0x00000000, 0x00000000, 0x60024035, 0x00000000, 0x00000000, 0x00000000,
    0x5f42c034, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x45408d8f, 0x67c01224, 0x00000000,
    0x00000000, 0x44610d8e, 0x78401d3a, 0x00000000, 0x00000000, 0x7002cd1b, 0x1581859b, 0x5e608034,
    0x70a6831b, 0x00000000, 0x5da10033, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x5be20031, 0x6f008d1b, 0x00000000, 0x6981912f, 0x5b028030, 0x6d010d1a,
    0x00000000, 0x00000000, 0x08408113, 0x00000000, 0x0e630616, 0x00000000, 0x00000000, 0x1701831c,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x5a204030, 0x00000000, 0x00000000, 0x00000000,
    0x5820c02f, 0x00000000, 0x00000000, 0x00000000, 0x59e1402e, 0x00000000, 0x00000000, 0x00000000,
    0x0b02c594, 0x00000000, 0x65825010, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x1f60002c, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x29a10235,
    0x00000000, 0x00000000, 0x4a01002a, 0x00000000, 0x00000000, 0x00000000, 0x49a18029, 0x00000000,
    0x2e200521, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x2720c1b3, 0x00000000, 0x00000000, 0x00000000, 0x08c18313,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x17e2851c, 0x00000000, 0x202004ad, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x43c00bad, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x77e19830, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x69c0d0af, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x33a0013c, 0x29420435, 0x00000000, 0x06804092, 0x2be0813b,
    0x74c0d7af, 0x00000000, 0x00000000, 0x1501429b, 0x00000000, 0x00000000, 0x56e2801e, 0x00000000,
    0x5186c01a, 0x00000000, 0x5723001d, 0x1d80c1aa, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x26e1c3b3, 0x00000000, 0x00000000, 0x00000000, 0x09428513, 0x00000000, 0x304004a4, 0x00000000,
    0x5540c01d, 0x00000000, 0x00000000, 0x00000000, 0x5421401c, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x4702401a, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x3ca25117, 0x11834018, 0x7326c49b, 0x00000000, 0x32800225,
    0x3c02d116, 0x00000000, 0x79c0001a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x6bc31390, 0x00000000, 0x00000000, 0x62600133, 0x00000000, 0x40c8910f, 0x4ea18017, 0x25a08132,
    0x00000000, 0x3aa11115, 0x50620016, 0x07014292, 0x2c61833b, 0x3a619114, 0x4d428015, 0x00000000,
    0x15e2449b, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x674010a3,
    0x00000000, 0x00000000, 0x00000000, 0x32c006a6, 0x00000000, 0x27c2c5b3, 0x4c20049b, 0x00000000,
    0x4ee0c014, 0x00000000, 0x68a017a3, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x650005b4,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x76a2d72e, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x3682510e, 0x1163400f, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x7b200011, 0x2a2040ba, 0x75c0972e, 0x00000000, 0x00000000, 0x1301021a,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1c608129,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x07824492, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1663469b, 0x00000000, 0x00000000,
    0x00000000, 0x78601dbb, 0x00000000, 0x00000000, 0x00000000, 0x1e42c5aa, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x71810d9b, 0x00000000,
    0x00000000, 0x00000000, 0x6e618d9a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x4168508e, 0x00000000, 0x00000000, 0x00000000, 0x6b21192f, 0x00000000, 0x05410211,
    0x2aa142ba, 0x40015093, 0x5787cf9d, 0x2d800121, 0x13e2041a, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x3e625091, 0x00000000, 0x00000000, 0x00000000, 0x3dc2d090, 0x00000000, 0x00000000,
    0x00000000, 0x26628532, 0x00000000, 0x01e0c18f, 0x00000000, 0x08034692, 0x00000000, 0x00000000,
    0x00000000, 0x1f8000ad, 0x00000000, 0x00000000, 0x00000000, 0x53634f9d, 0x00000000, 0x38e1108f,
    0x00000000, 0x00000000, 0x00000000, 0x35800f9f, 0x37c1908e, 0x42c007ad, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x1c200620, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x46028d8f, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x5fe20035,
    0x256142b1, 0x00000000, 0x00000000, 0x5f228034, 0x05c20411, 0x00000000, 0x00000000, 0x0ec08117,
    0x00000000, 0x1463061a, 0x00000000, 0x00000000, 0x4440cd8e, 0x00000000, 0x00000000, 0x00000000,
    0x6fe28d1b, 0x1d228529, 0x00000000, 0x00000000, 0x00000000, 0x5d80c033, 0x00000000, 0x00000000,
    0x0261c38f, 0x316000a4, 0x5cc14032, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x6961512f, 0x5ac24030, 0x6ce0cd1a, 0x00000000, 0x00000000, 0x58c2c02f, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x1741431c, 0x43600a2d, 0x00000000, 0x00000000, 0x00000000, 0x7aa00030,
    0x00000000, 0x00000000, 0x00000000, 0x57c0802f, 0x00000000, 0x00000000, 0x00000000, 0x59a1002e,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x32000525, 0x65621010, 0x00000000,
    0x4be0031a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x250244b1, 0x00000000, 0x0020810e,
    0x00000000, 0x06430611, 0x2ba346ba, 0x00000000, 0x0f418317, 0x00000000, 0x00000000, 0x00000000,
    0x350006bc, 0x00000000, 0x00000000, 0x610004b1, 0x00000000, 0x49e0c02a, 0x00000000, 0x00000000,
    0x00000000, 0x49014029, 0x00000000, 0x00000000, 0x00000000, 0x02e2c58f, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x636001b4, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x61a00232, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x24010230, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x0d004096, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x6a22d0af, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x2120c1ae, 0x00000000, 0x00000000, 0x77415830, 0x00a1830e, 0x7582d7af, 0x00000000, 0x00000000,
    0x00000000, 0x0fc28517, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x74a097af, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x56c2401e, 0x13c1829a, 0x00000000, 0x00000000, 0x5602c01d, 0x00000000, 0x00000000,
    0x00000000, 0x5503401c, 0x62c00434, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x5520801d, 0x00000000, 0x6c431394, 0x00000000, 0x5401001c,
    0x00000000, 0x23a20430, 0x42889113, 0x4881801b, 0x00000000, 0x00000000, 0x00000000, 0x46e2001a,
    0x0d814296, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x2b6145ba, 0x12830018,
    0x70e6849b, 0x00000000, 0x3be29116, 0x00000000, 0x00000000, 0x20e1c3ae, 0x00000000, 0x00000000,
    0x00000000, 0x0122850e, 0x00000000, 0x1b00049f, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x4e014017, 0x00000000, 0x00000000, 0x3a80d115, 0x00000000, 0x00000000, 0x1fc003ad,
    0x39e15114, 0x4d224015, 0x2f0001a2, 0x00000000, 0x00000000, 0x4fa2c014, 0x00000000, 0x00000000,
    0x00000000, 0x11434013, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x7ba00015,
    0x00000000, 0x00000000, 0x00000000, 0x4ec08014, 0x1a01021e, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x7682972e, 0x38a1910f, 0x00000000, 0x00000000, 0x0e024496, 0x00000000, 0x1263000f,
    0x16a0c19c, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x21e2c5ae, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x318003a4,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x2e600422, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x41e85092, 0x00000000,
    0x00000000, 0x74018e1c, 0x00000000, 0x00000000, 0x0bc10215, 0x00000000, 0x00000000, 0x00000000,
    0x32400125, 0x1a62041e, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x7160cd9b, 0x00000000, 0x00000000, 0x00000000, 0x6e414d9a, 0x00000000, 0x00000000,
    0x0860c193, 0x00000000, 0x0e834696, 0x340002bc, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x6ae0d92f, 0x00000000, 0x00000000, 0x00000000, 0x3fe11093, 0x00000000, 0x00000000, 0x00000000,
    0x3fa19092, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x3da29090, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x31400624, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x53a30f9d, 0x00000000, 0x38c0d08f, 0x62200532, 0x00000000, 0x29e142b5, 0x3741508e, 0x00000000,
    0x00000000, 0x0c420415, 0x00000000, 0x00000000, 0x14a0811b, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x35a016ad, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x64a002b3, 0x00000000, 0x08e1c393, 0x45e24d8f, 0x00000000,
    0x00000000, 0x4502cd8e, 0x1802c59c, 0x00000000, 0x00000000, 0x00000000, 0x5f024034, 0x00000000,
    0x51000f9a, 0x00000000, 0x5e42c033, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x44208d8e,
    0x67601223, 0x00000000, 0x00000000, 0x6fc24d1b, 0x00000000, 0x00000000, 0x00000000, 0x6dc2cd1a,
    0x13a1859a, 0x5d608033, 0x00000000, 0x00000000, 0x5ca10032, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x51a00d1b, 0x00000000, 0x6921112f, 0x5a620030, 0x6cc08d1a, 0x00000000, 0x00000000,
    0x5882802f, 0x00000000, 0x298244b5, 0x00000000, 0x06a08112, 0x2c00c1bb, 0x0cc30615, 0x00000000,
    0x00000000, 0x1521831b, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x57a0402f, 0x00000000,
    0x63c004b5, 0x00000000, 0x5960c02e, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x0962c593, 0x66e013a7, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x4aa2c02a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x79a0002b, 0x00000000, 0x00000000, 0x00000000,
    0x49c0802a, 0x28810234, 0x00000000, 0x00000000, 0x48e10029, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x1be00520, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x2600c1b2, 0x00000000, 0x00000000,
    0x00000000, 0x07218312, 0x2c81c3bb, 0x00000000, 0x00000000, 0x00000000, 0x1602851b, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x69e290af, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x77211830, 0x00000000,
    0x756297af, 0x2040022d, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x1ea1022b, 0x00000000, 0x00000000, 0x4320092d, 0x00000000, 0x28220434, 0x41489117,
    0x04e04091, 0x2a40813a, 0x00000000, 0x00000000, 0x56a2001e, 0x1321429a, 0x00000000, 0x00000000,
    0x55e2801d, 0x00000000, 0x00000000, 0x00000000, 0x54e3001c, 0x1c80c1a9, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x25c1c3b2, 0x00000000, 0x00000000, 0x00000000, 0x07a28512, 0x00000000,
    0x2f6004a3, 0x00000000, 0x53e0c01c, 0x00000000, 0x00000000, 0x00000000, 0x47e1401b, 0x00000000,
    0x00000000, 0x34c005bc, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3bc25116, 0x00000000, 0x00000000,
    0x00000000, 0x30e00224, 0x3b22d115, 0x00000000, 0x79600019, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x6ba3138f, 0x00000000, 0x4de10017, 0x61600132, 0x1ee2042b, 0x40a8910e,
    0x50e18016, 0x24808131, 0x00000000, 0x39c11114, 0x4d020015, 0x05614291, 0x2ac1833a, 0x72a6c21b,
    0x4f828014, 0x00000000, 0x1402449a, 0x00000000, 0x12430013, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x26a2c5b2,
    0x4b80049a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x64c005b3, 0x00000000, 0x00000000, 0x7662572e, 0x3821510f, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x10c3400e, 0x00000000,
    0x00000000, 0x78cc592e, 0x7820172e, 0x00000000, 0x7b000010, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x05e24491, 0x00000000, 0x00000000, 0x0ee0c197, 0x00000000, 0x1483469a,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x73e14e1c, 0x00000000, 0x7242cd9b, 0x1d42c5a9,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x71408d9b, 0x6b42d92f, 0x00000000, 0x00000000,
    0x6e210d9a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x6aa0992f, 0x00000000, 0x234040b0, 0x00000000, 0x3fc0d093,
    0x00000000, 0x03a10210, 0x00000000, 0x3f215092, 0x5767cf9c, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x3d825090, 0x00000000, 0x00000000, 0x00000000, 0x3962d08f,
    0x00000000, 0x00000000, 0x00000000, 0x25428531, 0x00000000, 0x0040c18e, 0x00000000, 0x06634691,
    0x00000000, 0x00000000, 0x0f61c397, 0x5322cf9d, 0x00000000, 0x00000000, 0x00000000, 0x53434f9c,
    0x00000000, 0x3721108e, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x52268d1b, 0x1b60061f, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x45c20d8f, 0x00000000, 0x00000000, 0x00000000, 0x44e28d8e, 0x00000000, 0x00000000, 0x2060052d,
    0x00000000, 0x5ee20034, 0x244142b0, 0x00000000, 0x00000000, 0x5e228033, 0x04220410, 0x00000000,
    0x00000000, 0x0d208116, 0x00000000, 0x10a30619, 0x00000000, 0x00000000, 0x6fa20d1b, 0x00000000,
    0x00000000, 0x00000000, 0x6da28d1a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x5c80c032,
    0x00000000, 0x00000000, 0x00c1c38e, 0x5bc14031, 0x00000000, 0x00000000, 0x68e0d12f, 0x0fe2c597,
    0x5a81c030, 0x00000000, 0x00000000, 0x5842402f, 0x33c001bc, 0x00000000, 0x00000000, 0x5a02c02e,
    0x00000000, 0x66a35011, 0x00000000, 0x00000000, 0x1561431b, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x7a20002f, 0x00000000, 0x00000000, 0x00000000, 0x5900802e, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x30600524,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x4a82802a, 0x00000000, 0x23e244b0,
    0x00000000, 0x00000000, 0x00000000, 0x04a30610, 0x00000000, 0x00000000, 0x0da18316, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x7346c51b, 0x00000000, 0x48c0c029,
    0x32a002a5, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0142c58e,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x632001b3, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x3460043c, 0x00000000, 0x00000000, 0x60a00231, 0x2ca0843b,
    0x00000000, 0x78ec989a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x2281022f, 0x00000000,
    0x67201123, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0b604095, 0x00000000, 0x4c40051b,
    0x69a250af, 0x00000000, 0x1a21429e, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x7700d830, 0x00000000, 0x754257af, 0x00000000, 0x00000000, 0x00000000, 0x5147c01b,
    0x00000000, 0x00000000, 0x00000000, 0x0e228516, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x780017af, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x55c2401d, 0x00000000, 0x00000000, 0x00000000, 0x54c2c01c,
    0x00000000, 0x00000000, 0x00000000, 0x62800433, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x53c0801c, 0x00000000, 0x6c231393,
    0x00000000, 0x47c1001b, 0x00000000, 0x22c2042f, 0x42689112, 0x4761801a, 0x29008135, 0x00000000,
    0x00000000, 0x00000000, 0x0be14295, 0x00000000, 0x3d019117, 0x00000000, 0x00000000, 0x1a82449e,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3b029115, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x4dc0c017,
    0x00000000, 0x00000000, 0x00000000, 0x50414016, 0x00000000, 0x00000000, 0x39a0d114, 0x00000000,
    0x00000000, 0x00000000, 0x7066821b, 0x4f624014, 0x2e0001a1, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x11234012, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x7b800014, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x18a1021d, 0x00000000,
    0x00000000, 0x00000000, 0x1fa0012d, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x7642172e,
    0x3801110f, 0x00000000, 0x00000000, 0x00000000, 0x36e1910e, 0x00000000, 0x00000000, 0x0c624495,
    0x00000000, 0x11c3000e, 0x14c0c19b, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x1c4006a0, 0x3600400f, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x2d600421, 0x00000000, 0x00000000, 0x00000000, 0x73c10e1c,
    0x41c85091, 0x72228d9b, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0a210214, 0x00000000,
    0x00000000, 0x00000000, 0x30a00124, 0x1902041d, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x6b02992f, 0x00000000, 0x00000000, 0x6e00cd9a, 0x4062d093, 0x00000000, 0x00000000, 0x00000000,
    0x29c28535, 0x00000000, 0x06c0c192, 0x00000000, 0x0ce34695, 0x43800aad, 0x00000000, 0x00000000,
    0x7266c11b, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3f011092, 0x00000000,
    0x00000000, 0x00000000, 0x3ec19091, 0x00000000, 0x00000000, 0x00000000, 0x322005a5, 0x00000000,
    0x00000000, 0x00000000, 0x3942908f, 0x00000000, 0x35401020, 0x00000000, 0x7c00003c, 0x00000000,
    0x00000000, 0x35c01b36, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x53028f9d, 0x00000000,
    0x00000000, 0x00000000, 0x53830f9c, 0x00000000, 0x3700d08e, 0x61200531, 0x00000000, 0x28c142b4,
    0x00000000, 0x00000000, 0x00000000, 0x0aa20414, 0x00000000, 0x00000000, 0x12c0811a, 0x00000000,
    0x1983061d, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x61c002b2, 0x00000000, 0x0741c392,
    0x44c24d8e, 0x5fc14035, 0x00000000, 0x00000000, 0x1622c59b, 0x00000000, 0x00000000, 0x00000000,
    0x5e024033, 0x00000000, 0x00000000, 0x00000000, 0x5d42c032, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x67801222, 0x00000000, 0x6942d12f, 0x00000000, 0x6d824d1a, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x5c608032, 0x00000000, 0x00000000, 0x1722c31c, 0x5ba10031, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x57e2002f, 0x1ec142ab,
    0x00000000, 0x00000000, 0x59c2802e, 0x00000000, 0x286244b4, 0x66c31011, 0x05008111, 0x2a60c1ba,
    0x0b230614, 0x00000000, 0x00000000, 0x1341831a, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x58e0402e, 0x00000000, 0x638004b4, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x07c2c592, 0x00000000, 0x00000000, 0x00000000,
    0x4a62402a, 0x00000000, 0x00000000, 0x00000000, 0x4982c029, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x64600235, 0x00000000, 0x00000000, 0x7a00002a, 0x00000000,
    0x7106851b, 0x00000000, 0x48a08029, 0x27610233, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1b20051f, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1f0244ab, 0x00000000, 0x00000000, 0x24e0c1b1,
    0x00000000, 0x00000000, 0x00000000, 0x05818311, 0x2ae1c3ba, 0x00000000, 0x00000000, 0x00000000,
    0x1422851a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x77c2d830, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x76e09830, 0x00000000, 0x752217af, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x1da1022a, 0x6ca31397, 0x00000000, 0x00000000, 0x00000000,
    0x27020433, 0x41289116, 0x03404090, 0x00000000, 0x00000000, 0x00000000, 0x55a2001d, 0x00000000,
    0x00000000, 0x00000000, 0x54a2801c, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x24a1c3b1, 0x00000000, 0x00000000, 0x00000000,
    0x06028511, 0x00000000, 0x2ee004a2, 0x00000000, 0x47a0c01b, 0x00000000, 0x00000000, 0x00000000,
    0x46c1401a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3c815117,
    0x00000000, 0x326001a5, 0x00000000, 0x00000000, 0x4e82c017, 0x00000000, 0x00000000, 0x3ae25115,
    0x00000000, 0x00000000, 0x00000000, 0x2fe00223, 0x3a42d114, 0x00000000, 0x79400018, 0x00000000,
    0x00000000, 0x00000000, 0x4da08017, 0x00000000, 0x3420033c, 0x6b83138e, 0x50210016, 0x60600131,
    0x1de2042a, 0x00000000, 0x4d818015, 0x23608130, 0x00000000, 0x00000000, 0x4f420014, 0x03c14290,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x12230012, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x682010a1, 0x00000000, 0x00000000, 0x00000000, 0x312006a4,
    0x00000000, 0x2582c5b1, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x686017a1, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x37e0d10f, 0x624005b2, 0x00000000, 0x00000000, 0x3661510e,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x31c00425, 0x00000000, 0x00000000, 0x4b20021a, 0x00000000, 0x00000000, 0x7ae0000f, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x04424490, 0x00000000, 0x00000000, 0x0d40c196,
    0x00000000, 0x10834699, 0x73a0ce1c, 0x00000000, 0x72024d9b, 0x00000000, 0x00000000, 0x00000000,
    0x6ee2cd9a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x51e00d9b, 0x6ac2592f, 0x00000000, 0x00000000, 0x6de08d9a, 0x40429093,
    0x00000000, 0x00000000, 0x00000000, 0x33400040, 0x00000000, 0x33200627, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x7026811b, 0x00000000, 0x00000000, 0x00000000, 0x220040af,
    0x00000000, 0x3ee0d092, 0x64800535, 0x0201020f, 0x00000000, 0x3e415091, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x19c0811e, 0x00000000, 0x3922508f, 0x00000000, 0x00000000,
    0x00000000, 0x37a2d08e, 0x00000000, 0x00000000, 0x00000000, 0x24228530, 0x00000000, 0x00000000,
    0x00000000, 0x04c34690, 0x52e24f9d, 0x00000000, 0x0dc1c396, 0x52a2cf9c, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x1c0005a0, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x46418d8f, 0x00000000,
    0x00000000, 0x00000000, 0x44a20d8e, 0x5fa10035, 0x00000000, 0x2cc0c4bb, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x5de20033, 0x22a142af, 0x00000000, 0x00000000, 0x5d228032,
    0x0282040f, 0x00000000, 0x00000000, 0x0b808115, 0x6f818d1b, 0x10630618, 0x6902912f, 0x00000000,
    0x1a41831e, 0x6d620d1a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x5b80c031, 0x208002ad, 0x00000000, 0x00000000, 0x2ea000a2, 0x5b214030, 0x00000000,
    0x00000000, 0x0e42c596, 0x5801c02f, 0x00000000, 0x00000000, 0x434009ad, 0x5982402e, 0x6682d011,
    0x00000000, 0x00000000, 0x00000000, 0x65e35010, 0x00000000, 0x00000000, 0x1381431a, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x7a40002e, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x2f800523, 0x00000000, 0x4a42002a, 0x00000000, 0x00000000, 0x00000000, 0x49628029,
    0x00000000, 0x22e244af, 0x00000000, 0x00000000, 0x2960c1b5, 0x0303060f, 0x00000000, 0x00000000,
    0x0c018315, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1aa2851e, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x310002a4, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x618001b2, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x43e00c2d, 0x00000000, 0x00000000, 0x00000000,
    0x72c6c29b, 0x2b00843a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x2141022e, 0x77a29830, 0x68001122, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x09c04094,
    0x00000000, 0x4ba0051a, 0x00000000, 0x00000000, 0x18c1429d, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x2921c3b5, 0x5127c01a, 0x00000000, 0x00000000, 0x0c828515, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x5681401e, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x5482401c, 0x00000000, 0x00000000,
    0x00000000, 0x4862c01b, 0x00000000, 0x00000000, 0x00000000, 0x61e00432, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x7920001c, 0x00000000, 0x00000000, 0x00000000, 0x4780801b,
    0x00000000, 0x6c031392, 0x00000000, 0x46a1001a, 0x62e00135, 0x2182042e, 0x42489111, 0x00000000,
    0x27e08134, 0x00000000, 0x3c611117, 0x00000000, 0x0a414294, 0x00000000, 0x3c219116, 0x4e628017,
    0x00000000, 0x1922449d, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3a229114, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x2a02c5b5, 0x00000000,
    0x00000000, 0x5000c016, 0x00000000, 0x00000000, 0x00000000, 0x4ce14015, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x11034011, 0x00000000, 0x00000000,
    0x3882d10f, 0x00000000, 0x00000000, 0x7b600013, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x16c1021c, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x76c1972e, 0x00000000, 0x00000000,
    0x1e60812b, 0x00000000, 0x3641110e, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x0ac24494, 0x00000000, 0x00000000, 0x12e0c19a, 0x00000000, 0x19a3469d, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1b80069f, 0x35e0400e, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x7482ce1c,
    0x20a005ad, 0x00000000, 0x00000000, 0x2ec003a2, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1ba00420, 0x73808e1c, 0x71e20d9b,
    0x00000000, 0x00000000, 0x41a85090, 0x6ec28d9a, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x08810213, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x17a2041c, 0x6a82192f, 0x00000000,
    0x00000000, 0x00000000, 0x40225093, 0x00000000, 0x00000000, 0x00000000, 0x3f82d092, 0x00000000,
    0x00000000, 0x00000000, 0x28a28534, 0x00000000, 0x0520c191, 0x00000000, 0x0b434694, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x3e211091, 0x00000000, 0x00000000, 0x00000000, 0x3de19090, 0x00000000, 0x00000000, 0x00000000,
    0x308005a4, 0x00000000, 0x00000000, 0x00000000, 0x3782908e, 0x00000000, 0x00000000, 0x42e0082d,
    0x7a80003b, 0x00000000, 0x00000000, 0x00000000, 0x52c20f9d, 0x00000000, 0x00000000, 0x00000000,
    0x52828f9c, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x7366c59b, 0x00000000,
    0x00000000, 0x27a142b3, 0x00000000, 0x00000000, 0x4ae0011a, 0x09020413, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x1823061c, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x45a14d8f, 0x1f22852b, 0x00000000, 0x348004bc, 0x00000000, 0x5f80c035, 0x60c002b1,
    0x00000000, 0x05a1c391, 0x5ec14034, 0x00000000, 0x00000000, 0x00000000, 0x1442c59a, 0x00000000,
    0x00000000, 0x67e011a3, 0x5d024032, 0x00000000, 0x00000000, 0x00000000, 0x5c42c031, 0x6f614d1b,
    0x4c60059b, 0x68c2512f, 0x00000000, 0x67a01221, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x5b608031, 0x2c21023b, 0x68801921, 0x1542c31b,
    0x5ae10030, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x5922002e, 0x1dc142aa, 0x66629011, 0x00000000, 0x00000000, 0x00000000, 0x274244b3, 0x66031010,
    0x03608110, 0x00000000, 0x09830613, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x634004b3, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0622c591, 0x00000000,
    0x00000000, 0x00000000, 0x49424029, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x64200234, 0x00000000, 0x00000000,
    0x79800029, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x26410232, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1e0244aa, 0x00000000,
    0x00000000, 0x23c0c1b0, 0x00000000, 0x7086829b, 0x00000000, 0x03e18310, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x77825830, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x6a6190af, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x78801830, 0x1781829c, 0x200001ad, 0x75a197af, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1ca10229, 0x6c831396, 0x00000000,
    0x5661001e, 0x00000000, 0x25e20432, 0x41089115, 0x01a0408f, 0x00000000, 0x00000000, 0x2d23063b,
    0x5462001c, 0x00000000, 0x00000000, 0x00000000, 0x4842801b, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x2381c3b0, 0x00000000,
    0x00000000, 0x00000000, 0x04628510, 0x00000000, 0x2de004a1, 0x00000000, 0x4680c01a, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3c40d117, 0x00000000, 0x00000000,
    0x00000000, 0x3ba15116, 0x4e424017, 0x30c001a4, 0x00000000, 0x00000000, 0x50c2c016, 0x00000000,
    0x00000000, 0x3a025114, 0x1fe0042d, 0x00000000, 0x00000000, 0x2f400222, 0x00000000, 0x00000000,
    0x7be00017, 0x00000000, 0x00000000, 0x00000000, 0x4fe08016, 0x43a00b2d, 0x00000000, 0x00000000,
    0x4cc10015, 0x7286c19b, 0x1ce20429, 0x00000000, 0x4fc18014, 0x2240812f, 0x00000000, 0x00000000,
    0x00000000, 0x0221428f, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x12030011, 0x19e0c19e, 0x00000000, 0x3862910f, 0x00000000, 0x00000000, 0x00000000, 0x338000bc,
    0x00000000, 0x00000000, 0x00000000, 0x2462c5b0, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x7621572e, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3620d10e, 0x614005b1, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x30200424, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x7ac0000e, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0f010217, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x74628e1c, 0x2ce1053b, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x7306c41b, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x02a2448f, 0x00000000,
    0x00000000, 0x0ba0c195, 0x00000000, 0x10434698, 0x00000000, 0x00000000, 0x6ea24d9a, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x51600d9a, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x3f629092, 0x00000000, 0x00000000, 0x00000000, 0x3360003f, 0x00000000, 0x32e00626,
    0x00000000, 0x00000000, 0x4c00041b, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x20c040ae, 0x00000000, 0x3e00d091, 0x64400534, 0x0061020e, 0x00000000, 0x3d615090,
    0x00000000, 0x00000000, 0x0f820417, 0x00000000, 0x00000000, 0x1860811d, 0x00000000, 0x3762508e,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x2302852f,
    0x00000000, 0x00000000, 0x00000000, 0x0323468f, 0x52624f9c, 0x652002b5, 0x0c21c395, 0x00000000,
    0x00000000, 0x7126859b, 0x00000000, 0x1ac2c59e, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x6042c035, 0x00000000, 0x1b40059f, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x45810d8f, 0x00000000, 0x00000000, 0x00000000,
    0x45218d8e, 0x1761859c, 0x5f608035, 0x00000000, 0x00000000, 0x5ea10034, 0x790c591a, 0x2b20c4ba,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x5ce20032, 0x216142ae, 0x00000000,
    0x00000000, 0x5c228031, 0x00e2040e, 0x6f410d1b, 0x00000000, 0x09e08114, 0x6d418d1a, 0x10030617,
    0x00000000, 0x00000000, 0x18e1831d, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x5aa0c030, 0x00000000, 0x00000000, 0x00000000, 0x2da000a1,
    0x58a1402f, 0x00000000, 0x00000000, 0x0ca2c595, 0x5941c02e, 0x66425011, 0x00000000, 0x00000000,
    0x00000000, 0x65c2d010, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x42a0072d, 0x4ac1802a, 0x00000000, 0x2f200522, 0x00000000, 0x49220029, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x21a244ae, 0x00000000, 0x00000000, 0x2840c1b4, 0x0163060e,
    0x00000000, 0x00000000, 0x0a618314, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x1942851d,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x300002a3, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x344003bc, 0x00000000, 0x00000000,
    0x608001b1, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x35200024, 0x00000000, 0x77621830,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x68401121, 0x6a4150af, 0x00000000, 0x00000000,
    0x00000000, 0x08204093, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x16e1429c, 0x750157af,
    0x00000000, 0x00000000, 0x00000000, 0x5206c01b, 0x00000000, 0x00000000, 0x1e80c1ab, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x2801c3b4, 0x00000000, 0x00000000, 0x00000000, 0x0ae28514,
    0x00000000, 0x31e004a5, 0x00000000, 0x5640c01e, 0x4b40029a, 0x00000000, 0x00000000, 0x5581401d,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x4822401b,
    0x00000000, 0x00000000, 0x00000000, 0x4742c01a, 0x34e0063c, 0x00000000, 0x00000000, 0x11a34019,
    0x60e00431, 0x00000000, 0x3ce2d117, 0x00000000, 0x00000000, 0x79e0001b, 0x00000000, 0x00000000,
    0x00000000, 0x4660801a, 0x00000000, 0x6be31391, 0x00000000, 0x00000000, 0x62a00134, 0x00000000,
    0x42289110, 0x00000000, 0x26c08133, 0x00000000, 0x3b811116, 0x4e220017, 0x08a14293, 0x00000000,
    0x3b419115, 0x50a28016, 0x00000000, 0x17c2449c, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x330006a7, 0x00000000,
    0x28e2c5b4, 0x00000000, 0x00000000, 0x4ca0c015, 0x7046819b, 0x00000000, 0x00000000, 0x4f214014,
    0x00000000, 0x00000000, 0x654005b5, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3842510f, 0x10e34010,
    0x00000000, 0x00000000, 0x36c2d10e, 0x00000000, 0x00000000, 0x7b400012, 0x2bc040bb, 0x00000000,
    0x00000000, 0x00000000, 0x14e1021b, 0x7601172e, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x1d60812a, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x09224493, 0x00000000, 0x00000000, 0x00000000, 0x670012a6,
    0x1843469c, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x1f42c5ab, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x74424e1c, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x70c6841b, 0x00000000, 0x2dc003a1, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x71c18d9b, 0x00000000, 0x1ae0041f,
    0x00000000, 0x6e820d9a, 0x00000000, 0x00000000, 0x4188508f, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x06e10212, 0x2c4142bb, 0x00000000, 0x00000000, 0x2e800122, 0x15c2041b,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3f425092, 0x00000000, 0x00000000, 0x00000000,
    0x3ea2d091, 0x00000000, 0x00000000, 0x00000000, 0x27828533, 0x00000000, 0x0380c190, 0x00000000,
    0x09a34693, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x3d411090, 0x00000000, 0x00000000, 0x00000000, 0x35600fa0, 0x3981908f,
    0x00000000, 0x00000000, 0x2fa005a3, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x78ac98ae, 0x7a60003a, 0x00000000, 0x00000000, 0x52420f9c, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000
];

// _ir_fold_hashkey (ir_fold_hash.h:4619-4622).
fn _ir_fold_hashkey(h: u32) -> u32 {
    (((h << 18).wrapping_sub(h)) << 5) % 3613
}

// IR_FOLD_DO_* (ir_private.h:1183-1189).
pub const IR_FOLD_DO_RESTART: ir_ref = 0;
pub const IR_FOLD_DO_CSE: ir_ref = 1;
pub const IR_FOLD_DO_EMIT: ir_ref = 2;
pub const IR_FOLD_DO_COPY: ir_ref = 3;
pub const IR_FOLD_DO_CONST: ir_ref = 4;

/// Outcome of one ir_folding pass over the pattern table.
/// Restart/Cse carry the (possibly rewritten) opt/ops back
/// to ir_folding's tail handling (ir.c:1005-1047); Done is
/// a final ref (const/copy/emit already resolved, or the
/// IR_FOLD_DO_* code when use_lists is set).
enum FoldOutcome {
    Next(u32, ir_ref, ir_ref, ir_ref),
    Restart(u32, ir_ref, ir_ref, ir_ref),
    Cse(u32, ir_ref, ir_ref, ir_ref),
    Done(ir_ref),
}

// ir_fold_const tail (ir.c:1065-1072).
unsafe fn fold_const(ctx: *mut ir_ctx, opt: u32, val: ir_val) -> FoldOutcome {
    if php_zend_type_core::ptr_is_absent((*ctx).use_lists.is_null()) {
        FoldOutcome::Done(ir_const(ctx, val, ir_opt_type(opt) as u8))
    } else {
        // C: ctx->fold_insn.opt = IR_OPT(IR_OPT_TYPE(opt),
        // IR_OPT_TYPE(opt)); ctx->fold_insn.val.u64 = val.u64;
        let t = ir_opt_type(opt);
        (*ctx).fold_insn.op = t as u8;
        (*ctx).fold_insn.type_ = t as u8;
        set_val_u64(&mut *(&mut (*ctx).fold_insn), val.u64_);
        FoldOutcome::Done(IR_FOLD_DO_CONST)
    }
}

// ir_fold_copy tail (ir.c:1058-1064).
unsafe fn fold_copy(ctx: *mut ir_ctx, ref_: ir_ref) -> FoldOutcome {
    if php_zend_type_core::ptr_is_absent((*ctx).use_lists.is_null()) {
        FoldOutcome::Done(ref_)
    } else {
        (*ctx).fold_insn.op1 = ref_;
        FoldOutcome::Done(IR_FOLD_DO_COPY)
    }
}

// ir_fold_emit tail (ir.c:1048-1057).
unsafe fn fold_emit(ctx: *mut ir_ctx, opt: u32, op1: ir_ref, op2: ir_ref, op3: ir_ref) -> FoldOutcome {
    if php_zend_type_core::ptr_is_absent((*ctx).use_lists.is_null()) {
        FoldOutcome::Done(ir_emit(ctx, opt, op1, op2, op3))
    } else {
        set_optx(&mut *(&mut (*ctx).fold_insn), opt);
        (*ctx).fold_insn.op1 = op1;
        (*ctx).fold_insn.op2 = op2;
        (*ctx).fold_insn.op3 = op3;
        FoldOutcome::Done(IR_FOLD_DO_EMIT)
    }
}

// _ir_fold_cse (ir.c:861-891).
unsafe fn _ir_fold_cse(ctx: *mut ir_ctx, opt: u32, op1: ir_ref, op2: ir_ref, op3: ir_ref) -> ir_ref {
    let mut ref_ = (*ctx).prev_insn_chain[(opt & IR_OPT_OP_MASK) as usize];
    if php_zend_type_core::value_is_nonzero(ref_) {
        let mut limit = (*ctx).fold_cse_limit;
        if op1 > limit {
            limit = op1;
        }
        if op2 > limit {
            limit = op2;
        }
        if op3 > limit {
            limit = op3;
        }
        while ref_ >= limit {
            let insn = base_insn(&*(ctx), ref_);
            if ((*insn).op as u32 | (((*insn).type_ as u32) << 8)) == opt && (*insn).op1 == op1 && (*insn).op2 == op2 && (*insn).op3 == op3 {
                return ref_;
            }
            if php_zend_type_core::value_is_zero((*insn).inputs_count) {
                // prev_insn_offset == 0
                break;
            }
            ref_ = ref_.wrapping_sub((*insn).inputs_count as u32 as ir_ref);
        }
    }
    IR_UNUSED
}

// _ir_fold_cast (ir.c:893-902).
unsafe fn _ir_fold_cast(ctx: *mut ir_ctx, ref_: ir_ref, type_: ir_type) -> ir_ref {
    if (*base_insn(&*(ctx), ref_)).type_ as ir_type == type_ {
        ref_
    } else if ir_is_const_ref(ref_) && !ir_is_sym_const((*base_insn(&*(ctx), ref_)).op) {
        ir_const(ctx, (*base_insn(&*(ctx), ref_)).val(), type_ as u8)
    } else {
        ir_emit1(ctx, ir_opt(IR_BITCAST as u32, type_ as u32), ref_)
    }
}

/// One pass over the ir_fold.h pattern table (the switch in
/// ir_folding, ir.c:981-985): 993 patterns in 306
/// shared bodies, generated verbatim from ir_fold.h.
/// IR_FOLD_NEXT / fallthrough returns Next (next mask),
/// IR_FOLD_* exits return a FoldOutcome.
#[allow(unreachable_code, unused_assignments, unused_variables, unused_mut)]
unsafe fn ir_fold_patterns(
    ctx: *mut ir_ctx,
    mut opt: u32,
    mut op1: ir_ref,
    mut op2: ir_ref,
    mut op3: ir_ref,
    op1_insn: *const ir_insn,
    op2_insn: *const ir_insn,
    op3_insn: *const ir_insn,
    rule: u32,
) -> FoldOutcome {
    // C: ir_val val; (uninitialized; zero here — every
    // FOLD_CONST_* writes the full u64 except F, which
    // zeroes u32_hi; val.f-only paths into ir_const get a
    // deterministic zero high half instead of garbage.)
    let mut val = ir_val { u64_: 0 };
    match rule {
        // IR_FOLD(EQ(C_BOOL, C_BOOL)) IR_FOLD(EQ(C_U8, C_U8)) IR_FOLD(EQ(C_U16, C_U16)) IR_FOLD(EQ(C_U32, C_U32)) IR_FOLD(EQ(C_U64, C_U64)) IR_FOLD(EQ(C_ADDR, C_ADDR)) IR_FOLD(EQ(C_CHAR, C_CHAR)) IR_FOLD(EQ(C_I8, C_I8)) IR_FOLD(EQ(C_I16, C_I16)) IR_FOLD(EQ(C_I32, C_I32)) IR_FOLD(EQ(C_I64, C_I64))
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 => { { return fold_copy(ctx, if ((*op1_insn).val().u64_ == (*op2_insn).val().u64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(EQ(C_DOUBLE, C_DOUBLE))
        11 => { { return fold_copy(ctx, if ((*op1_insn).val().d == (*op2_insn).val().d) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(EQ(C_FLOAT, C_FLOAT))
        12 => { { return fold_copy(ctx, if ((*op1_insn).val().d == (*op2_insn).val().d) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(NE(C_BOOL, C_BOOL)) IR_FOLD(NE(C_U8, C_U8)) IR_FOLD(NE(C_U16, C_U16)) IR_FOLD(NE(C_U32, C_U32)) IR_FOLD(NE(C_U64, C_U64)) IR_FOLD(NE(C_ADDR, C_ADDR)) IR_FOLD(NE(C_CHAR, C_CHAR)) IR_FOLD(NE(C_I8, C_I8)) IR_FOLD(NE(C_I16, C_I16)) IR_FOLD(NE(C_I32, C_I32)) IR_FOLD(NE(C_I64, C_I64))
        13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 => { { return fold_copy(ctx, if ((*op1_insn).val().u64_ != (*op2_insn).val().u64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(NE(C_DOUBLE, C_DOUBLE))
        24 => { { return fold_copy(ctx, if ((*op1_insn).val().d != (*op2_insn).val().d) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(NE(C_FLOAT, C_FLOAT))
        25 => { { return fold_copy(ctx, if ((*op1_insn).val().f != (*op2_insn).val().f) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(LT(C_BOOL, C_BOOL)) IR_FOLD(LT(C_U8, C_U8)) IR_FOLD(LT(C_U16, C_U16)) IR_FOLD(LT(C_U32, C_U32)) IR_FOLD(LT(C_U64, C_U64)) IR_FOLD(LT(C_ADDR, C_ADDR))
        26 | 27 | 28 | 29 | 30 | 31 => { { return fold_copy(ctx, if ((*op1_insn).val().u64_ < (*op2_insn).val().u64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(LT(C_CHAR, C_CHAR)) IR_FOLD(LT(C_I8, C_I8)) IR_FOLD(LT(C_I16, C_I16)) IR_FOLD(LT(C_I32, C_I32)) IR_FOLD(LT(C_I64, C_I64))
        32 | 33 | 34 | 35 | 36 => { { return fold_copy(ctx, if ((*op1_insn).val().i64_ < (*op2_insn).val().i64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(LT(C_DOUBLE, C_DOUBLE))
        37 => { { return fold_copy(ctx, if ((*op1_insn).val().d < (*op2_insn).val().d) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(LT(C_FLOAT, C_FLOAT))
        38 => { { return fold_copy(ctx, if ((*op1_insn).val().f < (*op2_insn).val().f) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(GE(C_BOOL, C_BOOL)) IR_FOLD(GE(C_U8, C_U8)) IR_FOLD(GE(C_U16, C_U16)) IR_FOLD(GE(C_U32, C_U32)) IR_FOLD(GE(C_U64, C_U64)) IR_FOLD(GE(C_ADDR, C_ADDR))
        39 | 40 | 41 | 42 | 43 | 44 => { { return fold_copy(ctx, if ((*op1_insn).val().u64_ >= (*op2_insn).val().u64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(GE(C_CHAR, C_CHAR)) IR_FOLD(GE(C_I8, C_I8)) IR_FOLD(GE(C_I16, C_I16)) IR_FOLD(GE(C_I32, C_I32)) IR_FOLD(GE(C_I64, C_I64))
        45 | 46 | 47 | 48 | 49 => { { return fold_copy(ctx, if ((*op1_insn).val().i64_ >= (*op2_insn).val().i64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(GE(C_DOUBLE, C_DOUBLE))
        50 => { { return fold_copy(ctx, if ((*op1_insn).val().d >= (*op2_insn).val().d) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(GE(C_FLOAT, C_FLOAT))
        51 => { { return fold_copy(ctx, if ((*op1_insn).val().f >= (*op2_insn).val().f) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(LE(C_BOOL, C_BOOL)) IR_FOLD(LE(C_U8, C_U8)) IR_FOLD(LE(C_U16, C_U16)) IR_FOLD(LE(C_U32, C_U32)) IR_FOLD(LE(C_U64, C_U64)) IR_FOLD(LE(C_ADDR, C_ADDR))
        52 | 53 | 54 | 55 | 56 | 57 => { { return fold_copy(ctx, if ((*op1_insn).val().u64_ <= (*op2_insn).val().u64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(LE(C_CHAR, C_CHAR)) IR_FOLD(LE(C_I8, C_I8)) IR_FOLD(LE(C_I16, C_I16)) IR_FOLD(LE(C_I32, C_I32)) IR_FOLD(LE(C_I64, C_I64))
        58 | 59 | 60 | 61 | 62 => { { return fold_copy(ctx, if ((*op1_insn).val().i64_ <= (*op2_insn).val().i64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(LE(C_DOUBLE, C_DOUBLE))
        63 => { { return fold_copy(ctx, if ((*op1_insn).val().d <= (*op2_insn).val().d) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(LE(C_FLOAT, C_FLOAT))
        64 => { { return fold_copy(ctx, if ((*op1_insn).val().f <= (*op2_insn).val().f) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(GT(C_BOOL, C_BOOL)) IR_FOLD(GT(C_U8, C_U8)) IR_FOLD(GT(C_U16, C_U16)) IR_FOLD(GT(C_U32, C_U32)) IR_FOLD(GT(C_U64, C_U64)) IR_FOLD(GT(C_ADDR, C_ADDR))
        65 | 66 | 67 | 68 | 69 | 70 => { { return fold_copy(ctx, if ((*op1_insn).val().u64_ > (*op2_insn).val().u64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(GT(C_CHAR, C_CHAR)) IR_FOLD(GT(C_I8, C_I8)) IR_FOLD(GT(C_I16, C_I16)) IR_FOLD(GT(C_I32, C_I32)) IR_FOLD(GT(C_I64, C_I64))
        71 | 72 | 73 | 74 | 75 => { { return fold_copy(ctx, if ((*op1_insn).val().i64_ > (*op2_insn).val().i64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(GT(C_DOUBLE, C_DOUBLE))
        76 => { { return fold_copy(ctx, if ((*op1_insn).val().d > (*op2_insn).val().d) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(GT(C_FLOAT, C_FLOAT))
        77 => { { return fold_copy(ctx, if ((*op1_insn).val().f > (*op2_insn).val().f) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(ULT(C_BOOL, C_BOOL)) IR_FOLD(ULT(C_U8, C_U8)) IR_FOLD(ULT(C_U16, C_U16)) IR_FOLD(ULT(C_U32, C_U32)) IR_FOLD(ULT(C_U64, C_U64)) IR_FOLD(ULT(C_ADDR, C_ADDR)) IR_FOLD(ULT(C_CHAR, C_CHAR)) IR_FOLD(ULT(C_I8, C_I8)) IR_FOLD(ULT(C_I16, C_I16)) IR_FOLD(ULT(C_I32, C_I32)) IR_FOLD(ULT(C_I64, C_I64))
        78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 => { { return fold_copy(ctx, if ((*op1_insn).val().u64_ < (*op2_insn).val().u64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(ULT(C_DOUBLE, C_DOUBLE))
        89 => { { return fold_copy(ctx, if (!(((*op1_insn).val().d >= (*op2_insn).val().d))) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(ULT(C_FLOAT, C_FLOAT))
        90 => { { return fold_copy(ctx, if (!(((*op1_insn).val().f >= (*op2_insn).val().f))) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(UGE(C_BOOL, C_BOOL)) IR_FOLD(UGE(C_U8, C_U8)) IR_FOLD(UGE(C_U16, C_U16)) IR_FOLD(UGE(C_U32, C_U32)) IR_FOLD(UGE(C_U64, C_U64)) IR_FOLD(UGE(C_ADDR, C_ADDR)) IR_FOLD(UGE(C_CHAR, C_CHAR)) IR_FOLD(UGE(C_I8, C_I8)) IR_FOLD(UGE(C_I16, C_I16)) IR_FOLD(UGE(C_I32, C_I32)) IR_FOLD(UGE(C_I64, C_I64))
        91 | 92 | 93 | 94 | 95 | 96 | 97 | 98 | 99 | 100 | 101 => { { return fold_copy(ctx, if ((*op1_insn).val().u64_ >= (*op2_insn).val().u64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(UGE(C_DOUBLE, C_DOUBLE))
        102 => { { return fold_copy(ctx, if (!(((*op1_insn).val().d < (*op2_insn).val().d))) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(UGE(C_FLOAT, C_FLOAT))
        103 => { { return fold_copy(ctx, if (!(((*op1_insn).val().f < (*op2_insn).val().f))) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(ULE(C_BOOL, C_BOOL)) IR_FOLD(ULE(C_U8, C_U8)) IR_FOLD(ULE(C_U16, C_U16)) IR_FOLD(ULE(C_U32, C_U32)) IR_FOLD(ULE(C_U64, C_U64)) IR_FOLD(ULE(C_ADDR, C_ADDR)) IR_FOLD(ULE(C_CHAR, C_CHAR)) IR_FOLD(ULE(C_I8, C_I8)) IR_FOLD(ULE(C_I16, C_I16)) IR_FOLD(ULE(C_I32, C_I32)) IR_FOLD(ULE(C_I64, C_I64))
        104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 => { { return fold_copy(ctx, if ((*op1_insn).val().u64_ <= (*op2_insn).val().u64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(ULE(C_DOUBLE, C_DOUBLE))
        115 => { { return fold_copy(ctx, if (!(((*op1_insn).val().d > (*op2_insn).val().d))) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(ULE(C_FLOAT, C_FLOAT))
        116 => { { return fold_copy(ctx, if (!(((*op1_insn).val().f > (*op2_insn).val().f))) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(UGT(C_BOOL, C_BOOL)) IR_FOLD(UGT(C_U8, C_U8)) IR_FOLD(UGT(C_U16, C_U16)) IR_FOLD(UGT(C_U32, C_U32)) IR_FOLD(UGT(C_U64, C_U64)) IR_FOLD(UGT(C_ADDR, C_ADDR)) IR_FOLD(UGT(C_CHAR, C_CHAR)) IR_FOLD(UGT(C_I8, C_I8)) IR_FOLD(UGT(C_I16, C_I16)) IR_FOLD(UGT(C_I32, C_I32)) IR_FOLD(UGT(C_I64, C_I64))
        117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => { { return fold_copy(ctx, if ((*op1_insn).val().u64_ > (*op2_insn).val().u64_) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(UGT(C_DOUBLE, C_DOUBLE))
        128 => { { return fold_copy(ctx, if (!(((*op1_insn).val().d <= (*op2_insn).val().d))) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(UGT(C_FLOAT, C_FLOAT))
        129 => { { return fold_copy(ctx, if (!(((*op1_insn).val().f <= (*op2_insn).val().f))) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(ORDERED(C_FLOAT, C_FLOAT))
        130 => { { return fold_copy(ctx, if ((!((*op1_insn).val().f).is_nan()) && (!((*op2_insn).val().f).is_nan())) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(ORDERED(C_DOUBLE, C_DOUBLE))
        131 => { { return fold_copy(ctx, if ((!((*op1_insn).val().d).is_nan()) && (!((*op2_insn).val().d).is_nan())) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(UNORDERED(C_FLOAT, C_FLOAT))
        132 => { { return fold_copy(ctx, if (((*op1_insn).val().f).is_nan() || ((*op2_insn).val().f).is_nan()) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(UNORDERED(C_DOUBLE, C_DOUBLE))
        133 => { { return fold_copy(ctx, if (((*op1_insn).val().d).is_nan() || ((*op2_insn).val().d).is_nan()) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(EQ(_, C_FLOAT)) IR_FOLD(LT(_, C_FLOAT)) IR_FOLD(GE(_, C_FLOAT)) IR_FOLD(LE(_, C_FLOAT)) IR_FOLD(GT(_, C_FLOAT))
        134 | 135 | 136 | 137 | 138 => { if ((*op2_insn).val().f).is_nan() { { return fold_copy(ctx, IR_FALSE); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(NE(_, C_FLOAT))
        139 => { if ((*op2_insn).val().f).is_nan() { { return fold_copy(ctx, IR_TRUE); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ORDERED(_, C_FLOAT))
        140 => { if ((*op2_insn).val().f).is_nan() { { return fold_copy(ctx, IR_FALSE); } } else { (op2 = op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } }
        // IR_FOLD(UNORDERED(_, C_FLOAT))
        141 => { if ((*op2_insn).val().f).is_nan() { { return fold_copy(ctx, IR_TRUE); } } else { (op2 = op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } }
        // IR_FOLD(EQ(_, C_DOUBLE)) IR_FOLD(LT(_, C_DOUBLE)) IR_FOLD(GE(_, C_DOUBLE)) IR_FOLD(LE(_, C_DOUBLE)) IR_FOLD(GT(_, C_DOUBLE))
        142 | 143 | 144 | 145 | 146 => { if ((*op2_insn).val().d).is_nan() { { return fold_copy(ctx, IR_FALSE); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(NE(_, C_DOUBLE))
        147 => { if ((*op2_insn).val().d).is_nan() { { return fold_copy(ctx, IR_TRUE); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ORDERED(_, C_DOUBLE))
        148 => { if ((*op2_insn).val().d).is_nan() { { return fold_copy(ctx, IR_FALSE); } } else { (op2 = op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } }
        // IR_FOLD(UNORDERED(_, C_DOUBLE))
        149 => { if ((*op2_insn).val().d).is_nan() { { return fold_copy(ctx, IR_TRUE); } } else { (op2 = op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } }
        // IR_FOLD(ADD(C_U8, C_U8))
        150 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u8_) as i32)).wrapping_add((((*op2_insn).val().u8_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD(C_U16, C_U16))
        151 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u16_) as i32)).wrapping_add((((*op2_insn).val().u16_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD(C_U32, C_U32))
        152 => { debug_assert!(((ir_opt_type(opt) == (((*op1_insn).type_) as u32)) || (((8usize == ((4i32) as usize)) && (ir_opt_type(opt) == ((IR_ADDR) as u32)))))); { val.u64_ = ((((*op1_insn).val().u32_).wrapping_add((*op2_insn).val().u32_)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD(C_U64, C_U64))
        153 => { debug_assert!(((ir_opt_type(opt) == (((*op1_insn).type_) as u32)) || (((8usize == ((8i32) as usize)) && (ir_opt_type(opt) == ((IR_ADDR) as u32)))))); { val.u64_ = ((*op1_insn).val().u64_).wrapping_add((*op2_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD(C_ADDR, C_ADDR)) IR_FOLD(ADD(C_ADDR, C_INTPTR)) IR_FOLD(ADD(C_ADDR, C_UINTPTR)) IR_FOLD(ADD(C_INTPTR, C_ADDR)) IR_FOLD(ADD(C_UINTPTR, C_ADDR))
        154 | 155 | 156 | 157 | 158 => { { val.u64_ = ((((*op1_insn).val().addr).wrapping_add((*op2_insn).val().addr)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD(C_I8, C_I8))
        159 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((*op1_insn).val().i8_) as i32)).wrapping_add((((*op2_insn).val().i8_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD(C_I16, C_I16))
        160 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((*op1_insn).val().i16_) as i32)).wrapping_add((((*op2_insn).val().i16_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD(C_I32, C_I32))
        161 => { debug_assert!(((ir_opt_type(opt) == (((*op1_insn).type_) as u32)) || (((8usize == ((4i32) as usize)) && (ir_opt_type(opt) == ((IR_ADDR) as u32)))))); { val.i64_ = (((((((*op1_insn).val().u32_).wrapping_add((*op2_insn).val().u32_))) as i32)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD(C_I64, C_I64))
        162 => { debug_assert!(((ir_opt_type(opt) == (((*op1_insn).type_) as u32)) || (((8usize == ((8i32) as usize)) && (ir_opt_type(opt) == ((IR_ADDR) as u32)))))); { val.i64_ = ((((*op1_insn).val().u64_).wrapping_add((*op2_insn).val().u64_)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD(C_DOUBLE, C_DOUBLE))
        163 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.d = ((*op1_insn).val().d + (*op2_insn).val().d); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD(C_FLOAT, C_FLOAT))
        164 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.f = ((*op1_insn).val().f + (*op2_insn).val().f); val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_U8, C_U8))
        165 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u8_) as i32)).wrapping_sub((((*op2_insn).val().u8_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_U16, C_U16))
        166 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u16_) as i32)).wrapping_sub((((*op2_insn).val().u16_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_U32, C_U32))
        167 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((*op1_insn).val().u32_).wrapping_sub((*op2_insn).val().u32_)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_U64, C_U64))
        168 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((*op1_insn).val().u64_).wrapping_sub((*op2_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_ADDR, C_ADDR)) IR_FOLD(SUB(C_ADDR, C_INTPTR)) IR_FOLD(SUB(C_ADDR, C_UINTPTR)) IR_FOLD(SUB(C_INTPTR, C_ADDR)) IR_FOLD(SUB(C_UINTPTR, C_ADDR))
        169 | 170 | 171 | 172 | 173 => { { val.u64_ = ((((*op1_insn).val().addr).wrapping_sub((*op2_insn).val().addr)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_I8, C_I8))
        174 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((*op1_insn).val().i8_) as i32)).wrapping_sub((((*op2_insn).val().i8_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_I16, C_I16))
        175 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((*op1_insn).val().i16_) as i32)).wrapping_sub((((*op2_insn).val().i16_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_I32, C_I32))
        176 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((((((*op1_insn).val().u32_).wrapping_sub((*op2_insn).val().u32_))) as i32)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_I64, C_I64))
        177 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((*op1_insn).val().u64_).wrapping_sub((*op2_insn).val().u64_)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_DOUBLE, C_DOUBLE))
        178 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.d = ((*op1_insn).val().d - (*op2_insn).val().d); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB(C_FLOAT, C_FLOAT))
        179 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.f = ((*op1_insn).val().f - (*op2_insn).val().f); val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_U8, C_U8))
        180 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u8_) as i32)).wrapping_mul((((*op2_insn).val().u8_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_U16, C_U16))
        181 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u16_) as i32)).wrapping_mul((((*op2_insn).val().u16_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_U32, C_U32))
        182 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((*op1_insn).val().u32_).wrapping_mul((*op2_insn).val().u32_)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_U64, C_U64))
        183 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((*op1_insn).val().u64_).wrapping_mul((*op2_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_ADDR, C_ADDR)) IR_FOLD(MUL(C_ADDR, C_INTPTR)) IR_FOLD(MUL(C_ADDR, C_UINTPTR)) IR_FOLD(MUL(C_INTPTR, C_ADDR)) IR_FOLD(MUL(C_UINTPTR, C_ADDR))
        184 | 185 | 186 | 187 | 188 => { { val.u64_ = ((((*op1_insn).val().addr).wrapping_mul((*op2_insn).val().addr)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_I8, C_I8))
        189 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((*op1_insn).val().i8_) as i32)).wrapping_mul((((*op2_insn).val().i8_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_I16, C_I16))
        190 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((*op1_insn).val().i16_) as i32)).wrapping_mul((((*op2_insn).val().i16_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_I32, C_I32))
        191 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((((((*op1_insn).val().u32_).wrapping_mul((*op2_insn).val().u32_))) as i32)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_I64, C_I64))
        192 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((*op1_insn).val().u64_).wrapping_mul((*op2_insn).val().u64_)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_DOUBLE, C_DOUBLE))
        193 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.d = ((*op1_insn).val().d * (*op2_insn).val().d); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL(C_FLOAT, C_FLOAT))
        194 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.f = ((*op1_insn).val().f * (*op2_insn).val().f); val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_U8, C_U8))
        195 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.u64_ = ((((((*op1_insn).val().u8_) as i32)).wrapping_div((((*op2_insn).val().u8_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_U16, C_U16))
        196 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.u64_ = ((((((*op1_insn).val().u16_) as i32)).wrapping_div((((*op2_insn).val().u16_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_U32, C_U32))
        197 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.u64_ = ((((*op1_insn).val().u32_).wrapping_div((*op2_insn).val().u32_)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_U64, C_U64))
        198 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.u64_ = ((*op1_insn).val().u64_).wrapping_div((*op2_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_ADDR, C_ADDR))
        199 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.u64_ = ((((*op1_insn).val().addr).wrapping_div((*op2_insn).val().addr)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_I8, C_I8))
        200 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if (((*op2_insn).val().i64_ == ((0i32) as i64)) || ((((*op2_insn).val().i64_ == (((1i32).wrapping_neg()) as i64)) && ((((*op1_insn).val().u8_) as i32) == 0x80i32)))) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.i64_ = ((((((*op1_insn).val().i8_) as i32)).wrapping_div((((*op2_insn).val().i8_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_I16, C_I16))
        201 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if (((*op2_insn).val().i64_ == ((0i32) as i64)) || ((((*op2_insn).val().i64_ == (((1i32).wrapping_neg()) as i64)) && ((((*op1_insn).val().u16_) as i32) == 0x8000i32)))) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.i64_ = ((((((*op1_insn).val().i16_) as i32)).wrapping_div((((*op2_insn).val().i16_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_I32, C_I32))
        202 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if (((*op2_insn).val().i64_ == ((0i32) as i64)) || ((((*op2_insn).val().i64_ == (((1i32).wrapping_neg()) as i64)) && ((*op1_insn).val().u32_ == 0x80000000u32)))) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.i64_ = ((((*op1_insn).val().i32_).wrapping_div((*op2_insn).val().i32_)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_I64, C_I64))
        203 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if (((*op2_insn).val().i64_ == ((0i32) as i64)) || ((((*op2_insn).val().i64_ == (((1i32).wrapping_neg()) as i64)) && ((*op1_insn).val().u64_ == 0x8000000000000000u64)))) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.i64_ = ((*op1_insn).val().i64_).wrapping_div((*op2_insn).val().i64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_DOUBLE, C_DOUBLE))
        204 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.d = ((*op1_insn).val().d / (*op2_insn).val().d); return fold_const(ctx, opt, val); } }
        // IR_FOLD(DIV(C_FLOAT, C_FLOAT))
        205 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.f = ((*op1_insn).val().f / (*op2_insn).val().f); val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } }
        // IR_FOLD(MOD(C_U8, C_U8)) IR_FOLD(MOD(C_U16, C_U16)) IR_FOLD(MOD(C_U32, C_U32)) IR_FOLD(MOD(C_U64, C_U64)) IR_FOLD(MOD(C_ADDR, C_ADDR))
        206 | 207 | 208 | 209 | 210 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.u64_ = ((*op1_insn).val().u64_).wrapping_rem((*op2_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MOD(C_I8, C_I8)) IR_FOLD(MOD(C_I16, C_I16)) IR_FOLD(MOD(C_I32, C_I32)) IR_FOLD(MOD(C_I64, C_I64))
        211 | 212 | 213 | 214 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op2_insn).val().i64_ == ((0i32) as i64)) { { return fold_emit(ctx, opt, op1, op2, op3); } } { val.i64_ = ((*op1_insn).val().i64_).wrapping_rem((*op2_insn).val().i64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NEG(C_I8))
        215 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((0i32).wrapping_sub((((*op1_insn).val().u8_) as i32)))) as i8)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NEG(C_I16))
        216 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((0i32).wrapping_sub((((*op1_insn).val().u16_) as i32)))) as i16)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NEG(C_I32))
        217 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((((0i32) as u32)).wrapping_sub((*op1_insn).val().u32_))) as i32)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NEG(C_I64))
        218 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((((0i32) as u64)).wrapping_sub((*op1_insn).val().u64_)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NEG(C_DOUBLE))
        219 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.d = (-(*op1_insn).val().d); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NEG(C_FLOAT))
        220 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.f = (-(*op1_insn).val().f); val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } }
        // IR_FOLD(ABS(C_I8))
        221 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op1_insn).val().i64_ >= ((0i32) as i64)) { { return fold_copy(ctx, op1); } } else { { val.i64_ = ((((((*op1_insn).val().i8_) as i32)).wrapping_neg()) as i64); return fold_const(ctx, opt, val); } } }
        // IR_FOLD(ABS(C_I16))
        222 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op1_insn).val().i64_ >= ((0i32) as i64)) { { return fold_copy(ctx, op1); } } else { { val.i64_ = ((((((*op1_insn).val().i16_) as i32)).wrapping_neg()) as i64); return fold_const(ctx, opt, val); } } }
        // IR_FOLD(ABS(C_I32))
        223 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op1_insn).val().i64_ >= ((0i32) as i64)) { { return fold_copy(ctx, op1); } } else { { val.i64_ = ((((((*op1_insn).val().u32_).wrapping_neg()) as i32)) as i64); return fold_const(ctx, opt, val); } } }
        // IR_FOLD(ABS(C_I64))
        224 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op1_insn).val().i64_ >= ((0i32) as i64)) { { return fold_copy(ctx, op1); } } else { { val.i64_ = ((((*op1_insn).val().u64_).wrapping_neg()) as i64); return fold_const(ctx, opt, val); } } }
        // IR_FOLD(ABS(C_DOUBLE))
        225 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.d = ((*op1_insn).val().d).abs(); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ABS(C_FLOAT))
        226 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.f = ((*op1_insn).val().f).abs(); val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD_OV(C_U8, C_U8)) IR_FOLD(ADD_OV(C_U16, C_U16)) IR_FOLD(ADD_OV(C_U32, C_U32)) IR_FOLD(ADD_OV(C_U64, C_U64))
        227 | 228 | 229 | 230 => { let mut type_: i32 = ((ir_opt_type(opt)) as i32); let mut max: u64 = ((0xffffffffffffffffu64)).wrapping_shr(((((64i32).wrapping_sub((((ir_type_size[((type_) as usize)]) as i32)).wrapping_mul(8i32)))) as u32)); debug_assert!((type_ == (((*op1_insn).type_) as i32))); if ((*op1_insn).val().u64_ > (max).wrapping_sub((*op2_insn).val().u64_)) { { return FoldOutcome::Next(opt, op1, op2, op3); } } { val.u64_ = ((*op1_insn).val().u64_).wrapping_add((*op2_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ADD_OV(C_I8, C_I8)) IR_FOLD(ADD_OV(C_I16, C_I16)) IR_FOLD(ADD_OV(C_I32, C_I32)) IR_FOLD(ADD_OV(C_I64, C_I64))
        231 | 232 | 233 | 234 => { let mut type_: i32 = ((ir_opt_type(opt)) as i32); let mut max: i64 = ((((0x7fffffffffffffffu64)).wrapping_shr(((((64i32).wrapping_sub((((ir_type_size[((type_) as usize)]) as i32)).wrapping_mul(8i32)))) as u32))) as i64); let mut min: i64 = ((max).wrapping_neg()).wrapping_sub(((1i32) as i64)); debug_assert!((type_ == (((*op1_insn).type_) as i32))); if (((((*op2_insn).val().i64_ > ((0i32) as i64)) && ((*op1_insn).val().i64_ > (max).wrapping_sub((*op2_insn).val().i64_)))) || ((((*op2_insn).val().i64_ < ((0i32) as i64)) && ((*op1_insn).val().i64_ < (min).wrapping_sub((*op2_insn).val().i64_))))) { { return FoldOutcome::Next(opt, op1, op2, op3); } } { val.i64_ = ((*op1_insn).val().i64_).wrapping_add((*op2_insn).val().i64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB_OV(C_U8, C_U8)) IR_FOLD(SUB_OV(C_U16, C_U16)) IR_FOLD(SUB_OV(C_U32, C_U32)) IR_FOLD(SUB_OV(C_U64, C_U64))
        235 | 236 | 237 | 238 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if ((*op2_insn).val().u64_ > (*op1_insn).val().u64_) { { return FoldOutcome::Next(opt, op1, op2, op3); } } { val.u64_ = ((*op1_insn).val().u64_).wrapping_sub((*op2_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SUB_OV(C_I8, C_I8)) IR_FOLD(SUB_OV(C_I16, C_I16)) IR_FOLD(SUB_OV(C_I32, C_I32)) IR_FOLD(SUB_OV(C_I64, C_I64))
        239 | 240 | 241 | 242 => { let mut type_: i32 = ((ir_opt_type(opt)) as i32); let mut max: i64 = ((((0x7fffffffffffffffu64)).wrapping_shr(((((64i32).wrapping_sub((((ir_type_size[((type_) as usize)]) as i32)).wrapping_mul(8i32)))) as u32))) as i64); let mut min: i64 = ((max).wrapping_neg()).wrapping_sub(((1i32) as i64)); debug_assert!((type_ == (((*op1_insn).type_) as i32))); if (((((*op2_insn).val().i64_ > ((0i32) as i64)) && ((*op1_insn).val().i64_ < (min).wrapping_add((*op2_insn).val().i64_)))) || ((((*op2_insn).val().i64_ < ((0i32) as i64)) && ((*op1_insn).val().i64_ > (max).wrapping_add((*op2_insn).val().i64_))))) { { return FoldOutcome::Next(opt, op1, op2, op3); } } { val.i64_ = ((*op1_insn).val().i64_).wrapping_sub((*op2_insn).val().i64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL_OV(C_U8, C_U8)) IR_FOLD(MUL_OV(C_U16, C_U16)) IR_FOLD(MUL_OV(C_U32, C_U32)) IR_FOLD(MUL_OV(C_U64, C_U64))
        243 | 244 | 245 | 246 => { let mut type_: i32 = ((ir_opt_type(opt)) as i32); let mut max: u64 = ((0xffffffffffffffffu64)).wrapping_shr(((((64i32).wrapping_sub((((ir_type_size[((type_) as usize)]) as i32)).wrapping_mul(8i32)))) as u32)); let mut res: u64 = 0; debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); (res = ((*op1_insn).val().u64_).wrapping_mul((*op2_insn).val().u64_)); if (((((*op1_insn).val().u64_ != ((0i32) as u64)) && ((res).wrapping_div((*op1_insn).val().u64_) != (*op2_insn).val().u64_))) || (res > max)) { { return FoldOutcome::Next(opt, op1, op2, op3); } } { val.u64_ = res; return fold_const(ctx, opt, val); } }
        // IR_FOLD(MUL_OV(C_I8, C_I8)) IR_FOLD(MUL_OV(C_I16, C_I16)) IR_FOLD(MUL_OV(C_I32, C_I32)) IR_FOLD(MUL_OV(C_I64, C_I64))
        247 | 248 | 249 | 250 => { let mut type_: i32 = ((ir_opt_type(opt)) as i32); let mut max: i64 = ((((0x7fffffffffffffffu64)).wrapping_shr(((((64i32).wrapping_sub((((ir_type_size[((type_) as usize)]) as i32)).wrapping_mul(8i32)))) as u32))) as i64); let mut min: i64 = ((max).wrapping_neg()).wrapping_sub(((1i32) as i64)); let mut res: i64 = 0; debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); (res = ((((*op1_insn).val().u64_).wrapping_mul((*op2_insn).val().u64_)) as i64)); if (((((((*op1_insn).val().i64_ == (((1i32).wrapping_neg()) as i64)) && (res == i64::MIN))) || ((((*op1_insn).val().i64_ != ((0i32) as i64)) && ((res).wrapping_div((*op1_insn).val().i64_) != (*op2_insn).val().i64_)))) || (res < min)) || (res > max)) { { return FoldOutcome::Next(opt, op1, op2, op3); } } { val.u64_ = ((res) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(OVERFLOW(_))
        251 => { if ((((((*op1_insn).op) as i32) != ((IR_ADD_OV) as i32)) && ((((*op1_insn).op) as i32) != ((IR_SUB_OV) as i32))) && ((((*op1_insn).op) as i32) != ((IR_MUL_OV) as i32))) { { return fold_copy(ctx, IR_FALSE); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(NOT(C_BOOL))
        252 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { return fold_copy(ctx, if (!(((*op1_insn).val().u64_) != 0)) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(NOT(C_U8)) IR_FOLD(NOT(C_CHAR))
        253 | 254 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = (((!(((*op1_insn).val().u8_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NOT(C_I8))
        255 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((!(((*op1_insn).val().i8_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NOT(C_U16))
        256 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = (((!(((*op1_insn).val().u16_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NOT(C_I16))
        257 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((!(((*op1_insn).val().i16_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NOT(C_U32))
        258 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = (((!(*op1_insn).val().u32_)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NOT(C_I32))
        259 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((!(*op1_insn).val().i32_)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(NOT(C_U64)) IR_FOLD(NOT(C_I64))
        260 | 261 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = (!(*op1_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(OR(C_BOOL, C_BOOL))
        262 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { return fold_copy(ctx, if ((*op1_insn).val().b || (*op2_insn).val().b) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(OR(C_CHAR, C_CHAR)) IR_FOLD(OR(C_U8, C_U8)) IR_FOLD(OR(C_U16, C_U16)) IR_FOLD(OR(C_U32, C_U32)) IR_FOLD(OR(C_U64, C_U64))
        263 | 264 | 265 | 266 | 267 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((*op1_insn).val().u64_ | (*op2_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(OR(C_I8, C_I8)) IR_FOLD(OR(C_I16, C_I16)) IR_FOLD(OR(C_I32, C_I32)) IR_FOLD(OR(C_I64, C_I64))
        268 | 269 | 270 | 271 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((*op1_insn).val().i64_ | (*op2_insn).val().i64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(AND(C_BOOL, C_BOOL))
        272 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { return fold_copy(ctx, if ((*op1_insn).val().b && (*op2_insn).val().b) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(AND(C_CHAR, C_CHAR)) IR_FOLD(AND(C_U8, C_U8)) IR_FOLD(AND(C_U16, C_U16)) IR_FOLD(AND(C_U32, C_U32)) IR_FOLD(AND(C_U64, C_U64))
        273 | 274 | 275 | 276 | 277 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((*op1_insn).val().u64_ & (*op2_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(AND(C_I8, C_I8)) IR_FOLD(AND(C_I16, C_I16)) IR_FOLD(AND(C_I32, C_I32)) IR_FOLD(AND(C_I64, C_I64))
        278 | 279 | 280 | 281 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((*op1_insn).val().i64_ & (*op2_insn).val().i64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(XOR(C_BOOL, C_BOOL))
        282 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { return fold_copy(ctx, if ((((*op1_insn).val().b) as i32) != (((*op2_insn).val().b) as i32)) { IR_TRUE } else { IR_FALSE }); } }
        // IR_FOLD(XOR(C_U8, C_U8)) IR_FOLD(XOR(C_CHAR, C_CHAR))
        283 | 284 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u8_) as i32) ^ (((*op2_insn).val().u8_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(XOR(C_I8, C_I8))
        285 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((*op1_insn).val().i8_) as i32) ^ (((*op2_insn).val().i8_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(XOR(C_U16, C_U16))
        286 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u16_) as i32) ^ (((*op2_insn).val().u16_) as i32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(XOR(C_I16, C_I16))
        287 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((*op1_insn).val().i16_) as i32) ^ (((*op2_insn).val().i16_) as i32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(XOR(C_U32, C_U32))
        288 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((*op1_insn).val().u32_ ^ (*op2_insn).val().u32_)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(XOR(C_I32, C_I32))
        289 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((*op1_insn).val().i32_ ^ (*op2_insn).val().i32_)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(XOR(C_U64, C_U64))
        290 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((*op1_insn).val().u64_ ^ (*op2_insn).val().u64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(XOR(C_I64, C_I64))
        291 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((*op1_insn).val().i64_ ^ (*op2_insn).val().i64_); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHL(C_U8, C_U8)) IR_FOLD(SHL(C_CHAR, C_CHAR))
        292 | 293 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u8_) as i32)).wrapping_shl((((((((*op2_insn).val().u8_) as i32) & 0x7i32))) as u32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHL(C_I8, C_I8))
        294 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((((((((*op1_insn).val().u8_) as i32)).wrapping_shl((((((((*op2_insn).val().u8_) as i32) & 0x7i32))) as u32)))) as i8)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHL(C_U16, C_U16))
        295 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u16_) as i32)).wrapping_shl((((((((*op2_insn).val().u16_) as i32) & 0xfi32))) as u32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHL(C_I16, C_I16))
        296 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((((((((*op1_insn).val().u16_) as i32)).wrapping_shl((((((((*op2_insn).val().u16_) as i32) & 0xfi32))) as u32)))) as i16)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHL(C_U32, C_U32))
        297 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((*op1_insn).val().u32_).wrapping_shl((((*op2_insn).val().u32_ & ((0x1fi32) as u32))))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHL(C_I32, C_I32))
        298 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((((((*op1_insn).val().u32_).wrapping_shl((((*op2_insn).val().u32_ & ((0x1fi32) as u32)))))) as i32)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHL(C_U64, C_U64)) IR_FOLD(SHL(C_I64, C_I64))
        299 | 300 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((*op1_insn).val().u64_).wrapping_shl((((((*op2_insn).val().u64_ & ((0x3fi32) as u64)))) as u32)); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHR(C_U8, C_U8)) IR_FOLD(SHR(C_CHAR, C_CHAR))
        301 | 302 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u8_) as i32)).wrapping_shr((((((((*op2_insn).val().u8_) as i32) & 0x7i32))) as u32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHR(C_I8, C_I8))
        303 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((((((((*op1_insn).val().u8_) as i32)).wrapping_shr((((((((*op2_insn).val().u8_) as i32) & 0x7i32))) as u32)))) as i8)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHR(C_U16, C_U16))
        304 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((((*op1_insn).val().u16_) as i32)).wrapping_shr((((((((*op2_insn).val().u16_) as i32) & 0xfi32))) as u32))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHR(C_I16, C_I16))
        305 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((((((((*op1_insn).val().u16_) as i32)).wrapping_shr((((((((*op2_insn).val().u16_) as i32) & 0xfi32))) as u32)))) as i16)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHR(C_U32, C_U32))
        306 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((((*op1_insn).val().u32_).wrapping_shr((((*op2_insn).val().u32_ & ((0x1fi32) as u32))))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHR(C_I32, C_I32))
        307 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = (((((((*op1_insn).val().u32_).wrapping_shr((((*op2_insn).val().u32_ & ((0x1fi32) as u32)))))) as i32)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SHR(C_U64, C_U64)) IR_FOLD(SHR(C_I64, C_I64))
        308 | 309 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((*op1_insn).val().u64_).wrapping_shr((((((*op2_insn).val().u64_ & ((0x3fi32) as u64)))) as u32)); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SAR(C_U8, C_U8)) IR_FOLD(SAR(C_CHAR, C_CHAR))
        310 | 311 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = (((((((((*op1_insn).val().i8_) as i32)).wrapping_shr((((((((*op2_insn).val().i8_) as i32) & 0x7i32))) as u32)))) as u8)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SAR(C_I8, C_I8))
        312 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((*op1_insn).val().i8_) as i32)).wrapping_shr((((((((*op2_insn).val().i8_) as i32) & 0x7i32))) as u32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SAR(C_U16, C_U16))
        313 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = (((((((((*op1_insn).val().i16_) as i32)).wrapping_shr((((((((*op2_insn).val().i16_) as i32) & 0xfi32))) as u32)))) as u16)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SAR(C_I16, C_I16))
        314 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((((*op1_insn).val().i16_) as i32)).wrapping_shr((((((((*op2_insn).val().i16_) as i32) & 0xfi32))) as u32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SAR(C_U32, C_U32))
        315 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = (((((((*op1_insn).val().i32_).wrapping_shr((((((*op2_insn).val().i32_ & 0x1fi32))) as u32)))) as u32)) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SAR(C_I32, C_I32))
        316 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((*op1_insn).val().i32_).wrapping_shr((((((*op2_insn).val().i32_ & 0x1fi32))) as u32))) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SAR(C_U64, C_U64)) IR_FOLD(SAR(C_I64, C_I64))
        317 | 318 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((*op1_insn).val().i64_).wrapping_shr((((((*op2_insn).val().i64_ & ((0x3fi32) as i64)))) as u32)); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROL(C_U8, C_U8)) IR_FOLD(ROL(C_CHAR, C_CHAR))
        319 | 320 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((ir_rol8((*op1_insn).val().u8_, (((((((*op2_insn).val().u8_) as i32) & 0x7i32))) as u8))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROL(C_I8, C_I8))
        321 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((ir_rol8((*op1_insn).val().u8_, (((((((*op2_insn).val().u8_) as i32) & 0x7i32))) as u8))) as i8)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROL(C_U16, C_U16))
        322 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((ir_rol16((*op1_insn).val().u16_, (((((((*op2_insn).val().u16_) as i32) & 0xfi32))) as u16))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROL(C_I16, C_I16))
        323 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((ir_rol16((*op1_insn).val().u16_, (((((((*op2_insn).val().u16_) as i32) & 0xfi32))) as u16))) as i16)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROL(C_U32, C_U32))
        324 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((ir_rol32((*op1_insn).val().u32_, (((*op2_insn).val().u32_ & ((0x1fi32) as u32))))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROL(C_I32, C_I32))
        325 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((ir_rol32((*op1_insn).val().u32_, (((*op2_insn).val().u32_ & ((0x1fi32) as u32))))) as i32)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROL(C_U64, C_U64)) IR_FOLD(ROL(C_I64, C_I64))
        326 | 327 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ir_rol64((*op1_insn).val().u64_, (((*op2_insn).val().u64_ & ((0x3fi32) as u64)))); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROR(C_U8, C_U8)) IR_FOLD(ROR(C_CHAR, C_CHAR))
        328 | 329 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((ir_ror8((*op1_insn).val().u8_, (((((((*op2_insn).val().u8_) as i32) & 0x7i32))) as u8))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROR(C_I8, C_I8))
        330 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((ir_ror8((*op1_insn).val().u8_, (((((((*op2_insn).val().u8_) as i32) & 0x7i32))) as u8))) as i8)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROR(C_U16, C_U16))
        331 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((ir_ror16((*op1_insn).val().u16_, (((((((*op2_insn).val().u16_) as i32) & 0xfi32))) as u16))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROR(C_I16, C_I16))
        332 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((ir_ror16((*op1_insn).val().u16_, (((((((*op2_insn).val().u16_) as i32) & 0xfi32))) as u16))) as i16)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROR(C_U32, C_U32))
        333 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ((ir_ror32((*op1_insn).val().u32_, (((*op2_insn).val().u32_ & ((0x1fi32) as u32))))) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROR(C_I32, C_I32))
        334 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.i64_ = ((((ir_ror32((*op1_insn).val().u32_, (((*op2_insn).val().u32_ & ((0x1fi32) as u32))))) as i32)) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ROR(C_U64, C_U64)) IR_FOLD(ROR(C_I64, C_I64))
        335 | 336 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); { val.u64_ = ir_ror64((*op1_insn).val().u64_, (((*op2_insn).val().u64_ & ((0x3fi32) as u64)))); return fold_const(ctx, opt, val); } }
        // IR_FOLD(MIN(C_BOOL, C_BOOL)) IR_FOLD(MIN(C_U8, C_U8)) IR_FOLD(MIN(C_U16, C_U16)) IR_FOLD(MIN(C_U32, C_U32)) IR_FOLD(MIN(C_U64, C_U64)) IR_FOLD(MIN(C_ADDR, C_ADDR))
        337 | 338 | 339 | 340 | 341 | 342 => { { return fold_copy(ctx, (if ((*op1_insn).val().u64_ <= (*op2_insn).val().u64_) { op1 } else { op2 })); } }
        // IR_FOLD(MIN(C_CHAR, C_CHAR)) IR_FOLD(MIN(C_I8, C_U8)) IR_FOLD(MIN(C_I16, C_U16)) IR_FOLD(MIN(C_I32, C_U32)) IR_FOLD(MIN(C_I64, C_U64))
        343 | 344 | 345 | 346 | 347 => { { return fold_copy(ctx, (if ((*op1_insn).val().i64_ <= (*op2_insn).val().i64_) { op1 } else { op2 })); } }
        // IR_FOLD(MIN(C_DOUBLE, C_DOUBLE))
        348 => { { return fold_copy(ctx, (if ((*op1_insn).val().d <= (*op2_insn).val().d) { op1 } else { op2 })); } }
        // IR_FOLD(MIN(C_FLOAT, C_FLOAT))
        349 => { { return fold_copy(ctx, (if ((*op1_insn).val().f <= (*op2_insn).val().f) { op1 } else { op2 })); } }
        // IR_FOLD(MAX(C_BOOL, C_BOOL)) IR_FOLD(MAX(C_U8, C_U8)) IR_FOLD(MAX(C_U16, C_U16)) IR_FOLD(MAX(C_U32, C_U32)) IR_FOLD(MAX(C_U64, C_U64)) IR_FOLD(MAX(C_ADDR, C_ADDR))
        350 | 351 | 352 | 353 | 354 | 355 => { { return fold_copy(ctx, (if ((*op1_insn).val().u64_ >= (*op2_insn).val().u64_) { op1 } else { op2 })); } }
        // IR_FOLD(MAX(C_CHAR, C_CHAR)) IR_FOLD(MAX(C_I8, C_U8)) IR_FOLD(MAX(C_I16, C_U16)) IR_FOLD(MAX(C_I32, C_U32)) IR_FOLD(MAX(C_I64, C_U64))
        356 | 357 | 358 | 359 | 360 => { { return fold_copy(ctx, (if ((*op1_insn).val().i64_ >= (*op2_insn).val().i64_) { op1 } else { op2 })); } }
        // IR_FOLD(MAX(C_DOUBLE, C_DOUBLE))
        361 => { { return fold_copy(ctx, (if ((*op1_insn).val().d >= (*op2_insn).val().d) { op1 } else { op2 })); } }
        // IR_FOLD(MAX(C_FLOAT, C_FLOAT))
        362 => { { return fold_copy(ctx, (if ((*op1_insn).val().f >= (*op2_insn).val().f) { op1 } else { op2 })); } }
        // IR_FOLD(SEXT(C_I8)) IR_FOLD(SEXT(C_U8)) IR_FOLD(SEXT(C_BOOL)) IR_FOLD(SEXT(C_CHAR))
        363 | 364 | 365 | 366 => { debug_assert!(ir_is_type_int(((ir_opt_type(opt)) as u8))); debug_assert!((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32) > ((ir_type_size[(((*op1_insn).type_) as usize)]) as i32))); { val.i64_ = (((*op1_insn).val().i8_) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SEXT(C_I16)) IR_FOLD(SEXT(C_U16))
        367 | 368 => { debug_assert!(ir_is_type_int(((ir_opt_type(opt)) as u8))); debug_assert!((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32) > ((ir_type_size[(((*op1_insn).type_) as usize)]) as i32))); { val.i64_ = (((*op1_insn).val().i16_) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(SEXT(C_I32)) IR_FOLD(SEXT(C_U32))
        369 | 370 => { debug_assert!(ir_is_type_int(((ir_opt_type(opt)) as u8))); debug_assert!((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32) > ((ir_type_size[(((*op1_insn).type_) as usize)]) as i32))); { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ZEXT(C_I8)) IR_FOLD(ZEXT(C_U8)) IR_FOLD(ZEXT(C_BOOL)) IR_FOLD(ZEXT(C_CHAR))
        371 | 372 | 373 | 374 => { debug_assert!(ir_is_type_int(((ir_opt_type(opt)) as u8))); debug_assert!((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32) > ((ir_type_size[(((*op1_insn).type_) as usize)]) as i32))); { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ZEXT(C_I16)) IR_FOLD(ZEXT(C_U16))
        375 | 376 => { debug_assert!(ir_is_type_int(((ir_opt_type(opt)) as u8))); debug_assert!((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32) > ((ir_type_size[(((*op1_insn).type_) as usize)]) as i32))); { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(ZEXT(C_I32)) IR_FOLD(ZEXT(C_U32))
        377 | 378 => { debug_assert!(ir_is_type_int(((ir_opt_type(opt)) as u8))); debug_assert!((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32) > ((ir_type_size[(((*op1_insn).type_) as usize)]) as i32))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } }
        // IR_FOLD(TRUNC(C_I16)) IR_FOLD(TRUNC(C_I32)) IR_FOLD(TRUNC(C_I64)) IR_FOLD(TRUNC(C_U16)) IR_FOLD(TRUNC(C_U32)) IR_FOLD(TRUNC(C_U64))
        379 | 380 | 381 | 382 | 383 | 384 => { debug_assert!(ir_is_type_int(((ir_opt_type(opt)) as u8))); debug_assert!((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32) < ((ir_type_size[(((*op1_insn).type_) as usize)]) as i32))); match ir_opt_type(opt) { 8 => { { val.i64_ = (((*op1_insn).val().i8_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i16_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } debug_assert!((8usize == ((4i32) as usize))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } } 7 => { { val.i64_ = (((*op1_insn).val().i8_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i16_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } debug_assert!((8usize == ((4i32) as usize))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } } 9 => { { val.i64_ = (((*op1_insn).val().i16_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } debug_assert!((8usize == ((4i32) as usize))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } } 10 => { { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } debug_assert!((8usize == ((4i32) as usize))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } } 2 => { { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } debug_assert!((8usize == ((4i32) as usize))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } } 1 => { { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } debug_assert!((8usize == ((4i32) as usize))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } } 3 => { { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } debug_assert!((8usize == ((4i32) as usize))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } } 4 => { { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } debug_assert!((8usize == ((4i32) as usize))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } } 6 => { debug_assert!((8usize == ((4i32) as usize))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } } _ => { debug_assert!(false); { val.i64_ = (((*op1_insn).val().i8_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i16_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } debug_assert!((8usize == ((4i32) as usize))); { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } } } }
        // IR_FOLD(BITCAST(C_I8)) IR_FOLD(BITCAST(C_I16)) IR_FOLD(BITCAST(C_I32)) IR_FOLD(BITCAST(C_I64)) IR_FOLD(BITCAST(C_U8)) IR_FOLD(BITCAST(C_U16)) IR_FOLD(BITCAST(C_U32)) IR_FOLD(BITCAST(C_U64)) IR_FOLD(BITCAST(C_FLOAT)) IR_FOLD(BITCAST(C_DOUBLE)) IR_FOLD(BITCAST(C_BOOL)) IR_FOLD(BITCAST(C_CHAR)) IR_FOLD(BITCAST(C_ADDR))
        385 | 386 | 387 | 388 | 389 | 390 | 391 | 392 | 393 | 394 | 395 | 396 | 397 => { debug_assert!((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32) == ((ir_type_size[(((*op1_insn).type_) as usize)]) as i32))); match ir_opt_type(opt) { 1 => { { return fold_copy(ctx, if ((((*op1_insn).val().i8_) as i32) != 0i32) { IR_TRUE } else { IR_FALSE }); } { val.i64_ = (((*op1_insn).val().i8_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i16_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (*op1_insn).val().i64_; return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (*op1_insn).val().u64_; return fold_const(ctx, opt, val); } { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 8 => { { val.i64_ = (((*op1_insn).val().i8_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i16_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (*op1_insn).val().i64_; return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (*op1_insn).val().u64_; return fold_const(ctx, opt, val); } { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 9 => { { val.i64_ = (((*op1_insn).val().i16_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (*op1_insn).val().i64_; return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (*op1_insn).val().u64_; return fold_const(ctx, opt, val); } { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 10 => { { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (*op1_insn).val().i64_; return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (*op1_insn).val().u64_; return fold_const(ctx, opt, val); } { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 11 => { { val.i64_ = (*op1_insn).val().i64_; return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (*op1_insn).val().u64_; return fold_const(ctx, opt, val); } { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 2 => { { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (*op1_insn).val().u64_; return fold_const(ctx, opt, val); } { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 3 => { { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (*op1_insn).val().u64_; return fold_const(ctx, opt, val); } { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 4 => { { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (*op1_insn).val().u64_; return fold_const(ctx, opt, val); } { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 5 => { { val.u64_ = (*op1_insn).val().u64_; return fold_const(ctx, opt, val); } { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 13 => { { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 12 => { { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 7 => { { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } 6 => { { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } _ => { debug_assert!(false); { return fold_copy(ctx, if ((((*op1_insn).val().i8_) as i32) != 0i32) { IR_TRUE } else { IR_FALSE }); } { val.i64_ = (((*op1_insn).val().i8_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i16_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().i32_) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (*op1_insn).val().i64_; return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u8_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u16_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().u32_) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (*op1_insn).val().u64_; return fold_const(ctx, opt, val); } { val.f = (*op1_insn).val().f; val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } { val.d = (*op1_insn).val().d; return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().c) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().addr) as u64); return fold_const(ctx, opt, val); } } } }
        // IR_FOLD(INT2FP(C_I8)) IR_FOLD(INT2FP(C_I16)) IR_FOLD(INT2FP(C_I32)) IR_FOLD(INT2FP(C_I64))
        398 | 399 | 400 | 401 => { if (ir_opt_type(opt) == ((IR_DOUBLE) as u32)) { { val.d = (((*op1_insn).val().i64_) as f64); return fold_const(ctx, opt, val); } } else { debug_assert!((ir_opt_type(opt) == ((IR_FLOAT) as u32))); { val.f = (((*op1_insn).val().i64_) as f32); val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } } }
        // IR_FOLD(INT2FP(C_U8)) IR_FOLD(INT2FP(C_U16)) IR_FOLD(INT2FP(C_U32)) IR_FOLD(INT2FP(C_U64))
        402 | 403 | 404 | 405 => { if (ir_opt_type(opt) == ((IR_DOUBLE) as u32)) { { val.d = (((*op1_insn).val().u64_) as f64); return fold_const(ctx, opt, val); } } else { debug_assert!((ir_opt_type(opt) == ((IR_FLOAT) as u32))); { val.f = (((*op1_insn).val().u64_) as f32); val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } } }
        // IR_FOLD(FP2INT(C_FLOAT))
        406 => { debug_assert!(ir_is_type_int(((ir_opt_type(opt)) as u8))); match ir_opt_type(opt) { 8 => { { val.i64_ = (((((*op1_insn).val().f) as i8)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((((*op1_insn).val().f) as i16)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((((*op1_insn).val().f) as i32)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().f) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().f) as u64); return fold_const(ctx, opt, val); } } 9 => { { val.i64_ = (((((*op1_insn).val().f) as i16)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((((*op1_insn).val().f) as i32)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().f) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().f) as u64); return fold_const(ctx, opt, val); } } 10 => { { val.i64_ = (((((*op1_insn).val().f) as i32)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().f) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().f) as u64); return fold_const(ctx, opt, val); } } 11 => { { val.i64_ = (((*op1_insn).val().f) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().f) as u64); return fold_const(ctx, opt, val); } } 2 => { { val.u64_ = (((((*op1_insn).val().f) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().f) as u64); return fold_const(ctx, opt, val); } } 3 => { { val.u64_ = (((((*op1_insn).val().f) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().f) as u64); return fold_const(ctx, opt, val); } } 4 => { { val.u64_ = (((((*op1_insn).val().f) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().f) as u64); return fold_const(ctx, opt, val); } } 5 => { { val.u64_ = (((*op1_insn).val().f) as u64); return fold_const(ctx, opt, val); } } _ => { debug_assert!(false); { val.i64_ = (((((*op1_insn).val().f) as i8)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((((*op1_insn).val().f) as i16)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((((*op1_insn).val().f) as i32)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().f) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().f) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().f) as u64); return fold_const(ctx, opt, val); } } } }
        // IR_FOLD(FP2INT(C_DOUBLE))
        407 => { debug_assert!(ir_is_type_int(((ir_opt_type(opt)) as u8))); match ir_opt_type(opt) { 8 => { { val.i64_ = (((((*op1_insn).val().d) as i8)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((((*op1_insn).val().d) as i16)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((((*op1_insn).val().d) as i32)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().d) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().d) as u64); return fold_const(ctx, opt, val); } } 9 => { { val.i64_ = (((((*op1_insn).val().d) as i16)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((((*op1_insn).val().d) as i32)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().d) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().d) as u64); return fold_const(ctx, opt, val); } } 10 => { { val.i64_ = (((((*op1_insn).val().d) as i32)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().d) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().d) as u64); return fold_const(ctx, opt, val); } } 11 => { { val.i64_ = (((*op1_insn).val().d) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().d) as u64); return fold_const(ctx, opt, val); } } 2 => { { val.u64_ = (((((*op1_insn).val().d) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().d) as u64); return fold_const(ctx, opt, val); } } 3 => { { val.u64_ = (((((*op1_insn).val().d) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().d) as u64); return fold_const(ctx, opt, val); } } 4 => { { val.u64_ = (((((*op1_insn).val().d) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().d) as u64); return fold_const(ctx, opt, val); } } 5 => { { val.u64_ = (((*op1_insn).val().d) as u64); return fold_const(ctx, opt, val); } } _ => { debug_assert!(false); { val.i64_ = (((((*op1_insn).val().d) as i8)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((((*op1_insn).val().d) as i16)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((((*op1_insn).val().d) as i32)) as i64); return fold_const(ctx, opt, val); } { val.i64_ = (((*op1_insn).val().d) as i64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u8)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u16)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((((*op1_insn).val().d) as u32)) as u64); return fold_const(ctx, opt, val); } { val.u64_ = (((*op1_insn).val().d) as u64); return fold_const(ctx, opt, val); } } } }
        // IR_FOLD(FP2FP(C_FLOAT))
        408 => { if (ir_opt_type(opt) == ((IR_DOUBLE) as u32)) { { val.d = (((*op1_insn).val().f) as f64); return fold_const(ctx, opt, val); } } else { debug_assert!((ir_opt_type(opt) == ((IR_FLOAT) as u32))); { return fold_copy(ctx, op1); } } }
        // IR_FOLD(FP2FP(C_DOUBLE))
        409 => { if (ir_opt_type(opt) == ((IR_DOUBLE) as u32)) { { return fold_copy(ctx, op1); } } else { debug_assert!((ir_opt_type(opt) == ((IR_FLOAT) as u32))); { val.f = (((*op1_insn).val().d) as f32); val.u32_ = val.f.to_bits(); val.u64_ = val.u32_ as u64; return fold_const(ctx, opt, val); } } }
        // IR_FOLD(COPY(_))
        410 => { debug_assert!((ir_opt_type(opt) == (((*op1_insn).type_) as u32))); if (!((((op2 & IR_COPY_HARD))) != 0)) { { return fold_copy(ctx, op1); } } { return fold_emit(ctx, opt, op1, op2, op3); } }
        // IR_FOLD(PHI(_, _)) // TODO: PHI(_, _, _)
        411 => { if ((op2 == op3) && (op3 != IR_UNUSED)) { { return fold_copy(ctx, op2); } } (opt = (opt | ((((3i32).wrapping_shl(IR_OPT_INPUTS_SHIFT))) as u32))); { return fold_emit(ctx, opt, op1, op2, op3); } }
        // IR_FOLD(COND(C_BOOL, _)) // TODO: COND(CONST, _, _) IR_FOLD(COND(C_U8, _)) IR_FOLD(COND(C_U16, _)) IR_FOLD(COND(C_U32, _)) IR_FOLD(COND(C_U64, _)) IR_FOLD(COND(C_ADDR, _)) IR_FOLD(COND(C_CHAR, _)) IR_FOLD(COND(C_I8, _)) IR_FOLD(COND(C_I16, _)) IR_FOLD(COND(C_I32, _)) IR_FOLD(COND(C_I64, _)) IR_FOLD(COND(C_DOUBLE, _)) IR_FOLD(COND(C_FLOAT, _))
        412 | 413 | 414 | 415 | 416 | 417 | 418 | 419 | 420 | 421 | 422 | 423 | 424 => { if ir_const_is_true(op1_insn) { { return fold_copy(ctx, op2); } } else { { return fold_copy(ctx, op3); } } }
        // IR_FOLD(BITCAST(_))
        425 => { if (ir_opt_type(opt) == (((*op1_insn).type_) as u32)) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ABS(ABS))
        426 => { { return fold_copy(ctx, op1); } }
        // IR_FOLD(ABS(NEG))
        427 => { (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } }
        // IR_FOLD(NEG(NEG)) IR_FOLD(NOT(NOT)) IR_FOLD(BSWAP(BSWAP))
        428 | 429 | 430 => { { return fold_copy(ctx, (*op1_insn).op1); } }
        // IR_FOLD(EQ(_, C_BOOL))
        431 => { if (op2 == IR_TRUE) { { return fold_copy(ctx, op1); } } else { (opt = ir_opt(((IR_NOT) as u32), ((IR_BOOL) as u32))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } }
        // IR_FOLD(NE(_, C_BOOL))
        432 => { if (op2 != IR_TRUE) { { return fold_copy(ctx, op1); } } else { (opt = ir_opt(((IR_NOT) as u32), ((IR_BOOL) as u32))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } }
        // IR_FOLD(EQ(ZEXT, C_U16)) IR_FOLD(EQ(ZEXT, C_U32)) IR_FOLD(EQ(ZEXT, C_U64)) IR_FOLD(EQ(ZEXT, C_I16)) IR_FOLD(EQ(ZEXT, C_I32)) IR_FOLD(EQ(ZEXT, C_I64)) IR_FOLD(EQ(ZEXT, C_ADDR)) IR_FOLD(EQ(SEXT, C_U16)) IR_FOLD(EQ(SEXT, C_U32)) IR_FOLD(EQ(SEXT, C_U64)) IR_FOLD(EQ(SEXT, C_I16)) IR_FOLD(EQ(SEXT, C_I32)) IR_FOLD(EQ(SEXT, C_I64)) IR_FOLD(EQ(SEXT, C_ADDR)) IR_FOLD(NE(ZEXT, C_U16)) IR_FOLD(NE(ZEXT, C_U32)) IR_FOLD(NE(ZEXT, C_U64)) IR_FOLD(NE(ZEXT, C_I16)) IR_FOLD(NE(ZEXT, C_I32)) IR_FOLD(NE(ZEXT, C_I64)) IR_FOLD(NE(ZEXT, C_ADDR)) IR_FOLD(NE(SEXT, C_U16)) IR_FOLD(NE(SEXT, C_U32)) IR_FOLD(NE(SEXT, C_U64)) IR_FOLD(NE(SEXT, C_I16)) IR_FOLD(NE(SEXT, C_I32)) IR_FOLD(NE(SEXT, C_I64)) IR_FOLD(NE(SEXT, C_ADDR)) IR_FOLD(ULT(ZEXT, C_U16)) IR_FOLD(ULT(ZEXT, C_U32)) IR_FOLD(ULT(ZEXT, C_U64)) IR_FOLD(ULT(ZEXT, C_I16)) IR_FOLD(ULT(ZEXT, C_I32)) IR_FOLD(ULT(ZEXT, C_I64)) IR_FOLD(ULT(ZEXT, C_ADDR)) IR_FOLD(UGE(ZEXT, C_U16)) IR_FOLD(UGE(ZEXT, C_U32)) IR_FOLD(UGE(ZEXT, C_U64)) IR_FOLD(UGE(ZEXT, C_I16)) IR_FOLD(UGE(ZEXT, C_I32)) IR_FOLD(UGE(ZEXT, C_I64)) IR_FOLD(UGE(ZEXT, C_ADDR)) IR_FOLD(ULE(ZEXT, C_U16)) IR_FOLD(ULE(ZEXT, C_U32)) IR_FOLD(ULE(ZEXT, C_U64)) IR_FOLD(ULE(ZEXT, C_I16)) IR_FOLD(ULE(ZEXT, C_I32)) IR_FOLD(ULE(ZEXT, C_I64)) IR_FOLD(ULE(ZEXT, C_ADDR)) IR_FOLD(UGT(ZEXT, C_U16)) IR_FOLD(UGT(ZEXT, C_U32)) IR_FOLD(UGT(ZEXT, C_U64)) IR_FOLD(UGT(ZEXT, C_I16)) IR_FOLD(UGT(ZEXT, C_I32)) IR_FOLD(UGT(ZEXT, C_I64)) IR_FOLD(UGT(ZEXT, C_ADDR)) IR_FOLD(LT(SEXT, C_U16)) IR_FOLD(LT(SEXT, C_U32)) IR_FOLD(LT(SEXT, C_U64)) IR_FOLD(LT(SEXT, C_I16)) IR_FOLD(LT(SEXT, C_I32)) IR_FOLD(LT(SEXT, C_I64)) IR_FOLD(LT(SEXT, C_ADDR)) IR_FOLD(GE(SEXT, C_U16)) IR_FOLD(GE(SEXT, C_U32)) IR_FOLD(GE(SEXT, C_U64)) IR_FOLD(GE(SEXT, C_I16)) IR_FOLD(GE(SEXT, C_I32)) IR_FOLD(GE(SEXT, C_I64)) IR_FOLD(GE(SEXT, C_ADDR)) IR_FOLD(LE(SEXT, C_U16)) IR_FOLD(LE(SEXT, C_U32)) IR_FOLD(LE(SEXT, C_U64)) IR_FOLD(LE(SEXT, C_I16)) IR_FOLD(LE(SEXT, C_I32)) IR_FOLD(LE(SEXT, C_I64)) IR_FOLD(LE(SEXT, C_ADDR)) IR_FOLD(GT(SEXT, C_U16)) IR_FOLD(GT(SEXT, C_U32)) IR_FOLD(GT(SEXT, C_U64)) IR_FOLD(GT(SEXT, C_I16)) IR_FOLD(GT(SEXT, C_I32)) IR_FOLD(GT(SEXT, C_I64)) IR_FOLD(GT(SEXT, C_ADDR))
        433 | 434 | 435 | 436 | 437 | 438 | 439 | 440 | 441 | 442 | 443 | 444 | 445 | 446 | 447 | 448 | 449 | 450 | 451 | 452 | 453 | 454 | 455 | 456 | 457 | 458 | 459 | 460 | 461 | 462 | 463 | 464 | 465 | 466 | 467 | 468 | 469 | 470 | 471 | 472 | 473 | 474 | 475 | 476 | 477 | 478 | 479 | 480 | 481 | 482 | 483 | 484 | 485 | 486 | 487 | 488 | 489 | 490 | 491 | 492 | 493 | 494 | 495 | 496 | 497 | 498 | 499 | 500 | 501 | 502 | 503 | 504 | 505 | 506 | 507 | 508 | 509 | 510 | 511 | 512 | 513 | 514 | 515 | 516 => { if ((!((*ctx).use_lists).is_null()) && ((*(*ctx).use_lists.offset(((op1) as isize))).count != 1i32)) {  } else { let mut type_: i32 = (((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as i32); if ((type_ == ((IR_BOOL) as i32)) && ((*op2_insn).val().u64_ == ((0i32) as u64))) { if (((opt & IR_OPT_OP_MASK)) == ((IR_EQ) as u32)) { (opt = ir_opt(((IR_NOT) as u32), ((IR_BOOL) as u32))); (op1 = (*op1_insn).op1); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if (((opt & IR_OPT_OP_MASK)) == ((IR_NE) as u32)) { { return fold_copy(ctx, (*op1_insn).op1); } } } if (((((*op2_insn).val().u64_).wrapping_shr(((((((ir_type_size[((type_) as usize)]) as i32)).wrapping_mul(8i32))) as u32))) != ((0i32) as u64)) && ((((((*op1_insn).op) as i32) != ((IR_SEXT) as i32)) || ((((*op2_insn).val().i64_).wrapping_shr(((((((ir_type_size[((type_) as usize)]) as i32)).wrapping_mul(8i32))) as u32))) != (((1i32).wrapping_neg()) as i64))))) { if (((((opt & IR_OPT_OP_MASK)) == ((IR_EQ) as u32)) || (((opt & IR_OPT_OP_MASK)) == ((IR_UGT) as u32))) || (((opt & IR_OPT_OP_MASK)) == ((IR_UGE) as u32))) { { return fold_copy(ctx, IR_FALSE); } } else if (((((opt & IR_OPT_OP_MASK)) == ((IR_NE) as u32)) || (((opt & IR_OPT_OP_MASK)) == ((IR_ULT) as u32))) || (((opt & IR_OPT_OP_MASK)) == ((IR_ULE) as u32))) { { return fold_copy(ctx, IR_TRUE); } } else if ((((opt & IR_OPT_OP_MASK)) == ((IR_GT) as u32)) || (((opt & IR_OPT_OP_MASK)) == ((IR_GE) as u32))) { { return fold_copy(ctx, (if ((*op2_insn).val().i64_ >= ((0i32) as i64)) { IR_FALSE } else { IR_TRUE })); } } else if ((((opt & IR_OPT_OP_MASK)) == ((IR_LT) as u32)) || (((opt & IR_OPT_OP_MASK)) == ((IR_LE) as u32))) { { return fold_copy(ctx, (if ((*op2_insn).val().i64_ >= ((0i32) as i64)) { IR_TRUE } else { IR_FALSE })); } } { return FoldOutcome::Next(opt, op1, op2, op3); } } if ir_is_type_signed(((type_) as u8)) { match ir_type_size[((type_) as usize)] { 1 => { val.i64_ = (((*op2_insn).val().i8_) as i64); } 2 => { val.i64_ = (((*op2_insn).val().i16_) as i64); } 4 => { val.i64_ = (((*op2_insn).val().i32_) as i64); } _ => { val.u64_ = (*op2_insn).val().u64_; } } } else { match ir_type_size[((type_) as usize)] { 1 => { val.u64_ = (((*op2_insn).val().u8_) as u64); } 2 => { val.u64_ = (((*op2_insn).val().u16_) as u64); } 4 => { val.u64_ = (((*op2_insn).val().u32_) as u64); } _ => { val.u64_ = (*op2_insn).val().u64_; } } } (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, ((type_) as u8))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(EQ(ZEXT, ZEXT)) IR_FOLD(NE(ZEXT, ZEXT)) IR_FOLD(ULT(ZEXT, ZEXT)) IR_FOLD(UGE(ZEXT, ZEXT)) IR_FOLD(ULE(ZEXT, ZEXT)) IR_FOLD(UGT(ZEXT, ZEXT)) IR_FOLD(EQ(SEXT, SEXT)) IR_FOLD(NE(SEXT, SEXT)) IR_FOLD(LT(SEXT, SEXT)) IR_FOLD(GE(SEXT, SEXT)) IR_FOLD(LE(SEXT, SEXT)) IR_FOLD(GT(SEXT, SEXT))
        517 | 518 | 519 | 520 | 521 | 522 | 523 | 524 | 525 | 526 | 527 | 528 => { if (((((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as i32) == (((*(*ctx).ir_base.offset((((*op2_insn).op1) as isize))).type_) as i32)) && (((!(!((*ctx).use_lists).is_null())) || ((((*(*ctx).use_lists.offset(((op1) as isize))).count == 1i32) && ((*(*ctx).use_lists.offset(((op2) as isize))).count == 1i32)))))) { (op1 = (*op1_insn).op1); (op2 = (*op2_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(LT(ZEXT, ZEXT)) IR_FOLD(GE(ZEXT, ZEXT)) IR_FOLD(LE(ZEXT, ZEXT)) IR_FOLD(GT(ZEXT, ZEXT))
        529 | 530 | 531 | 532 => { if (((((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as i32) == (((*(*ctx).ir_base.offset((((*op2_insn).op1) as isize))).type_) as i32)) && (((!(!((*ctx).use_lists).is_null())) || ((((*(*ctx).use_lists.offset(((op1) as isize))).count == 1i32) && ((*(*ctx).use_lists.offset(((op2) as isize))).count == 1i32)))))) { (op1 = (*op1_insn).op1); (op2 = (*op2_insn).op1); (opt = (opt).wrapping_add(((4i32) as u32))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(NOT(EQ)) IR_FOLD(NOT(NE)) IR_FOLD(NOT(LT)) IR_FOLD(NOT(GE)) IR_FOLD(NOT(LE)) IR_FOLD(NOT(GT)) IR_FOLD(NOT(ULT)) IR_FOLD(NOT(UGE)) IR_FOLD(NOT(ULE)) IR_FOLD(NOT(UGT)) IR_FOLD(NOT(ORDERED)) IR_FOLD(NOT(UNORDERED))
        533 | 534 | 535 | 536 | 537 | 538 | 539 | 540 | 541 | 542 | 543 | 544 => { if ir_is_type_int((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) { (opt = (((((((*op1_insn).op as u16 | (((*op1_insn).type_ as u16) << 8))) as i32) ^ 1i32)) as u32)); (op1 = (*op1_insn).op1); (op2 = (*op1_insn).op2); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(EQ(SUB, C_U8)) IR_FOLD(EQ(SUB, C_U16)) IR_FOLD(EQ(SUB, C_U32)) IR_FOLD(EQ(SUB, C_U64)) IR_FOLD(EQ(SUB, C_I8)) IR_FOLD(EQ(SUB, C_I16)) IR_FOLD(EQ(SUB, C_I32)) IR_FOLD(EQ(SUB, C_I64)) IR_FOLD(EQ(SUB, C_ADDR)) IR_FOLD(NE(SUB, C_U8)) IR_FOLD(NE(SUB, C_U16)) IR_FOLD(NE(SUB, C_U32)) IR_FOLD(NE(SUB, C_U64)) IR_FOLD(NE(SUB, C_I8)) IR_FOLD(NE(SUB, C_I16)) IR_FOLD(NE(SUB, C_I32)) IR_FOLD(NE(SUB, C_I64)) IR_FOLD(NE(SUB, C_ADDR))
        545 | 546 | 547 | 548 | 549 | 550 | 551 | 552 | 553 | 554 | 555 | 556 | 557 | 558 | 559 | 560 | 561 | 562 => { if (((!((*ctx).use_lists).is_null()) && ((*(*ctx).use_lists.offset(((op1) as isize))).count == 1i32)) && ((*op2_insn).val().u64_ == ((0i32) as u64))) { (op1 = (*op1_insn).op1); (op2 = (*op1_insn).op2); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ADD(_, C_U8)) IR_FOLD(ADD(_, C_U16)) IR_FOLD(ADD(_, C_U32)) IR_FOLD(ADD(_, C_U64)) IR_FOLD(ADD(_, C_I8)) IR_FOLD(ADD(_, C_I16)) IR_FOLD(ADD(_, C_I32)) IR_FOLD(ADD(_, C_I64)) IR_FOLD(ADD(_, C_ADDR)) IR_FOLD(SUB(_, C_U8)) IR_FOLD(SUB(_, C_U16)) IR_FOLD(SUB(_, C_U32)) IR_FOLD(SUB(_, C_U64)) IR_FOLD(SUB(_, C_I8)) IR_FOLD(SUB(_, C_I16)) IR_FOLD(SUB(_, C_I32)) IR_FOLD(SUB(_, C_I64)) IR_FOLD(SUB(_, C_ADDR)) IR_FOLD(ADD_OV(_, C_U8)) IR_FOLD(ADD_OV(_, C_U16)) IR_FOLD(ADD_OV(_, C_U32)) IR_FOLD(ADD_OV(_, C_U64)) IR_FOLD(ADD_OV(_, C_I8)) IR_FOLD(ADD_OV(_, C_I16)) IR_FOLD(ADD_OV(_, C_I32)) IR_FOLD(ADD_OV(_, C_I64)) IR_FOLD(ADD_OV(_, C_ADDR)) IR_FOLD(SUB_OV(_, C_U8)) IR_FOLD(SUB_OV(_, C_U16)) IR_FOLD(SUB_OV(_, C_U32)) IR_FOLD(SUB_OV(_, C_U64)) IR_FOLD(SUB_OV(_, C_I8)) IR_FOLD(SUB_OV(_, C_I16)) IR_FOLD(SUB_OV(_, C_I32)) IR_FOLD(SUB_OV(_, C_I64)) IR_FOLD(SUB_OV(_, C_ADDR))
        563 | 564 | 565 | 566 | 567 | 568 | 569 | 570 | 571 | 572 | 573 | 574 | 575 | 576 | 577 | 578 | 579 | 580 | 581 | 582 | 583 | 584 | 585 | 586 | 587 | 588 | 589 | 590 | 591 | 592 | 593 | 594 | 595 | 596 | 597 | 598 => { if ((*op2_insn).val().u64_ == ((0i32) as u64)) { if ((((*op1_insn).type_) as u32) != ir_opt_type(opt)) { (opt = (((IR_BITCAST) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ADD(C_U8, _)) IR_FOLD(ADD(C_U16, _)) IR_FOLD(ADD(C_U32, _)) IR_FOLD(ADD(C_U64, _)) IR_FOLD(ADD(C_I8, _)) IR_FOLD(ADD(C_I16, _)) IR_FOLD(ADD(C_I32, _)) IR_FOLD(ADD(C_I64, _)) IR_FOLD(ADD(C_ADDR, _))
        599 | 600 | 601 | 602 | 603 | 604 | 605 | 606 | 607 => { if ((*op1_insn).val().u64_ == ((0i32) as u64)) { if ((((*op2_insn).type_) as u32) != ir_opt_type(opt)) { (opt = (((IR_BITCAST) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op1 = op2); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return fold_copy(ctx, op2); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(C_I8, _)) IR_FOLD(SUB(C_I16, _)) IR_FOLD(SUB(C_I32, _)) IR_FOLD(SUB(C_I64, _))
        608 | 609 | 610 | 611 => { if ((*op1_insn).val().u64_ == ((0i32) as u64)) { (opt = (((IR_NEG) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op1 = op2); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(UGE(_, C_U8)) IR_FOLD(UGE(_, C_U16)) IR_FOLD(UGE(_, C_U32)) IR_FOLD(UGE(_, C_U64)) IR_FOLD(UGE(_, C_I8)) IR_FOLD(UGE(_, C_I16)) IR_FOLD(UGE(_, C_I32)) IR_FOLD(UGE(_, C_I64)) IR_FOLD(UGE(_, C_ADDR))
        612 | 613 | 614 | 615 | 616 | 617 | 618 | 619 | 620 => { if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_copy(ctx, IR_TRUE); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(UGT(_, C_U8)) IR_FOLD(UGT(_, C_U16)) IR_FOLD(UGT(_, C_U32)) IR_FOLD(UGT(_, C_U64)) IR_FOLD(UGT(_, C_I8)) IR_FOLD(UGT(_, C_I16)) IR_FOLD(UGT(_, C_I32)) IR_FOLD(UGT(_, C_I64)) IR_FOLD(UGT(_, C_ADDR))
        621 | 622 | 623 | 624 | 625 | 626 | 627 | 628 | 629 => { if ((*op2_insn).val().u64_ == ((0i32) as u64)) { (opt = ir_opt(((IR_NE) as u32), ((IR_BOOL) as u32))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ULT(_, C_U8)) IR_FOLD(ULT(_, C_U16)) IR_FOLD(ULT(_, C_U32)) IR_FOLD(ULT(_, C_U64)) IR_FOLD(ULT(_, C_I8)) IR_FOLD(ULT(_, C_I16)) IR_FOLD(ULT(_, C_I32)) IR_FOLD(ULT(_, C_I64)) IR_FOLD(ULT(_, C_ADDR))
        630 | 631 | 632 | 633 | 634 | 635 | 636 | 637 | 638 => { if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_copy(ctx, IR_FALSE); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ULE(_, C_U8)) IR_FOLD(ULE(_, C_U16)) IR_FOLD(ULE(_, C_U32)) IR_FOLD(ULE(_, C_U64)) IR_FOLD(ULE(_, C_I8)) IR_FOLD(ULE(_, C_I16)) IR_FOLD(ULE(_, C_I32)) IR_FOLD(ULE(_, C_I64)) IR_FOLD(ULE(_, C_ADDR))
        639 | 640 | 641 | 642 | 643 | 644 | 645 | 646 | 647 => { if ((*op2_insn).val().u64_ == ((0i32) as u64)) { (opt = ir_opt(((IR_EQ) as u32), ((IR_BOOL) as u32))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ADD(NEG, _))
        648 => { { let _old = opt; opt = (opt).wrapping_add(1); _old }; (op1 = op2); (op2 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } }
        // IR_FOLD(ADD(_, NEG)) IR_FOLD(SUB(_,NEG))
        649 | 650 => { (opt = (opt ^ ((1i32) as u32))); (op2 = (*op2_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } }
        // IR_FOLD(ADD(SUB, _))
        651 => { if ir_is_type_int(((ir_opt_type(opt)) as u8)) { if ((*op1_insn).op2 == op2) { if ((((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as u32) != ir_opt_type(opt)) { (opt = (((IR_BITCAST) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op1 = (*op1_insn).op1); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return fold_copy(ctx, (*op1_insn).op1); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ADD(_, SUB))
        652 => { if ir_is_type_int(((ir_opt_type(opt)) as u8)) { if ((*op2_insn).op2 == op1) { if ((((*(*ctx).ir_base.offset((((*op2_insn).op1) as isize))).type_) as u32) != ir_opt_type(opt)) { (opt = (((IR_BITCAST) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op1 = (*op2_insn).op1); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return fold_copy(ctx, (*op2_insn).op1); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(ADD, _))
        653 => { if ir_is_type_int(((ir_opt_type(opt)) as u8)) { if ((*op1_insn).op1 == op2) { if ((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).type_) as u32) != ir_opt_type(opt)) { (opt = (((IR_BITCAST) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op1 = (*op1_insn).op2); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return fold_copy(ctx, (*op1_insn).op2); } } else if ((*op1_insn).op2 == op2) { if ((((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as u32) != ir_opt_type(opt)) { (opt = (((IR_BITCAST) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op1 = (*op1_insn).op1); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return fold_copy(ctx, (*op1_insn).op1); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(_, ADD))
        654 => { if ir_is_type_int(((ir_opt_type(opt)) as u8)) { if ((*op2_insn).op1 == op1) { (opt = (((IR_NEG) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op1 = (*op2_insn).op2); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if ((*op2_insn).op2 == op1) { (opt = (((IR_NEG) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op1 = (*op2_insn).op1); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(SUB, _))
        655 => { if ir_is_type_int(((ir_opt_type(opt)) as u8)) { if ((*op1_insn).op1 == op2) { (opt = (((IR_NEG) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op1 = (*op1_insn).op2); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(_, SUB))
        656 => { if ir_is_type_int(((ir_opt_type(opt)) as u8)) { if ((*op2_insn).op1 == op1) { if ((((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).type_) as u32) != ir_opt_type(opt)) { (opt = (((IR_BITCAST) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op1 = (*op2_insn).op2); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return fold_copy(ctx, (*op2_insn).op2); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(ADD, ADD))
        657 => { if ir_is_type_int(((ir_opt_type(opt)) as u8)) { if (op1 == op2) { { val.u64_ = ((0i32) as u64); return fold_const(ctx, opt, val); } } else if ((*op1_insn).op1 == (*op2_insn).op1) { (op1 = _ir_fold_cast(ctx, (*op1_insn).op2, ((ir_opt_type(opt)) as i32))); (op2 = _ir_fold_cast(ctx, (*op2_insn).op2, ((ir_opt_type(opt)) as i32))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if ((*op1_insn).op1 == (*op2_insn).op2) { (op1 = _ir_fold_cast(ctx, (*op1_insn).op2, ((ir_opt_type(opt)) as i32))); (op2 = _ir_fold_cast(ctx, (*op2_insn).op1, ((ir_opt_type(opt)) as i32))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if ((*op1_insn).op2 == (*op2_insn).op1) { (op1 = _ir_fold_cast(ctx, (*op1_insn).op1, ((ir_opt_type(opt)) as i32))); (op2 = _ir_fold_cast(ctx, (*op2_insn).op2, ((ir_opt_type(opt)) as i32))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if ((*op1_insn).op2 == (*op2_insn).op2) { (op1 = _ir_fold_cast(ctx, (*op1_insn).op1, ((ir_opt_type(opt)) as i32))); (op2 = _ir_fold_cast(ctx, (*op2_insn).op1, ((ir_opt_type(opt)) as i32))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(NEG, C_I8)) IR_FOLD(MUL(NEG, C_I16)) IR_FOLD(MUL(NEG, C_I32)) IR_FOLD(MUL(NEG, C_I64)) IR_FOLD(DIV(NEG, C_I8)) IR_FOLD(DIV(NEG, C_I16)) IR_FOLD(DIV(NEG, C_I32)) IR_FOLD(DIV(NEG, C_I64))
        658 | 659 | 660 | 661 | 662 | 663 | 664 | 665 => { (op1 = (*op1_insn).op1); val.i64_ = ((*op2_insn).val().i64_).wrapping_neg(); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(NEG, C_FLOAT)) IR_FOLD(DIV(NEG, C_FLOAT))
        666 | 667 => { (op1 = (*op1_insn).op1); val.f = (-(*op2_insn).val().f); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(NEG, C_DOUBLE)) IR_FOLD(DIV(NEG, C_DOUBLE))
        668 | 669 => { (op1 = (*op1_insn).op1); val.d = (-(*op2_insn).val().d); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(_, C_U8)) IR_FOLD(MUL(_, C_U16)) IR_FOLD(MUL(_, C_U32)) IR_FOLD(MUL(_, C_U64)) IR_FOLD(MUL(_, C_ADDR))
        670 | 671 | 672 | 673 | 674 => { if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_copy(ctx, op2); } } else if ((*op2_insn).val().u64_ == ((1i32) as u64)) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(_, C_I8)) IR_FOLD(MUL(_, C_I16)) IR_FOLD(MUL(_, C_I32)) IR_FOLD(MUL(_, C_I64))
        675 | 676 | 677 | 678 => { if ((*op2_insn).val().i64_ == ((0i32) as i64)) { { return fold_copy(ctx, op2); } } else if ((*op2_insn).val().i64_ == ((1i32) as i64)) { { return fold_copy(ctx, op1); } } else if ((*op2_insn).val().i64_ == (((1i32).wrapping_neg()) as i64)) { (opt = (((IR_NEG) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(_, C_DOUBLE))
        679 => { if ((*op2_insn).val().d == 1.0f64) { { return fold_copy(ctx, op1); } } else if ((*op2_insn).val().d == 2.0f64) { (opt = (((IR_ADD) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if ((*op2_insn).val().d == (-1.0f64)) { (opt = (((IR_NEG) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(_, C_FLOAT))
        680 => { if ((((*op2_insn).val().f) as f64) == 1.0f64) { { return fold_copy(ctx, op1); } } else if ((((*op2_insn).val().f) as f64) == 2.0f64) { (opt = (((IR_ADD) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if ((((*op2_insn).val().f) as f64) == (-1.0f64)) { (opt = (((IR_NEG) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(DIV(_, C_U8)) IR_FOLD(DIV(_, C_U16)) IR_FOLD(DIV(_, C_U32)) IR_FOLD(DIV(_, C_U64))
        681 | 682 | 683 | 684 => { if ((*op2_insn).val().u64_ == ((1i32) as u64)) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(DIV(_, C_I8)) IR_FOLD(DIV(_, C_I16)) IR_FOLD(DIV(_, C_I32)) IR_FOLD(DIV(_, C_I64))
        685 | 686 | 687 | 688 => { if ((*op2_insn).val().i64_ == ((1i32) as i64)) { { return fold_copy(ctx, op1); } } else if ((*op2_insn).val().i64_ == (((1i32).wrapping_neg()) as i64)) { (opt = (((IR_NEG) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(MOD(_, C_U8)) IR_FOLD(MOD(_, C_U16)) IR_FOLD(MOD(_, C_U32)) IR_FOLD(MOD(_, C_U64)) IR_FOLD(MOD(_, C_I8)) IR_FOLD(MOD(_, C_I16)) IR_FOLD(MOD(_, C_I32)) IR_FOLD(MOD(_, C_I64))
        689 | 690 | 691 | 692 | 693 | 694 | 695 | 696 => { if ((*op2_insn).val().i64_ == ((1i32) as i64)) { { val.u64_ = ((0i32) as u64); return fold_const(ctx, opt, val); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(DIV(_, C_DOUBLE))
        697 => { if ((*op2_insn).val().d == 1.0f64) { { return fold_copy(ctx, op1); } } else if ((*op2_insn).val().d == (-1.0f64)) { (opt = (((IR_NEG) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(DIV(_, C_FLOAT))
        698 => { if ((((*op2_insn).val().f) as f64) == 1.0f64) { { return fold_copy(ctx, op1); } } else if ((((*op2_insn).val().f) as f64) == (-1.0f64)) { (opt = (((IR_NEG) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(NEG, NEG)) IR_FOLD(DIV(NEG, NEG))
        699 | 700 => { (op1 = (*op1_insn).op1); (op2 = (*op2_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } }
        // IR_FOLD(AND(_, C_BOOL))
        701 => { { return fold_copy(ctx, (if (*op2_insn).val().b { op1 } else { op2 })); } }
        // IR_FOLD(AND(_, C_U8)) IR_FOLD(AND(_, C_I8)) IR_FOLD(AND(_, C_CHAR))
        702 | 703 | 704 => { if ((((*op2_insn).val().i8_) as i32) == 0i32) { { return fold_copy(ctx, op2); } } else if ((((*op2_insn).val().i8_) as i32) == (1i32).wrapping_neg()) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(_, C_U16)) IR_FOLD(AND(_, C_I16))
        705 | 706 => { if ((((*op2_insn).val().i16_) as i32) == 0i32) { { return fold_copy(ctx, op2); } } else if ((((*op2_insn).val().i16_) as i32) == (1i32).wrapping_neg()) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(_, C_U32)) IR_FOLD(AND(_, C_I32))
        707 | 708 => { if ((*op2_insn).val().i32_ == 0i32) { { return fold_copy(ctx, op2); } } else if ((*op2_insn).val().i32_ == (1i32).wrapping_neg()) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(_, C_U64)) IR_FOLD(AND(_, C_I64))
        709 | 710 => { if ((*op2_insn).val().i64_ == ((0i32) as i64)) { { return fold_copy(ctx, op2); } } else if ((*op2_insn).val().i64_ == (((1i32).wrapping_neg()) as i64)) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(OR(_, C_BOOL))
        711 => { { return fold_copy(ctx, (if (*op2_insn).val().b { op2 } else { op1 })); } }
        // IR_FOLD(OR(_, C_U8)) IR_FOLD(OR(_, C_I8)) IR_FOLD(OR(_, C_CHAR))
        712 | 713 | 714 => { if ((((*op2_insn).val().i8_) as i32) == (1i32).wrapping_neg()) { { return fold_copy(ctx, op2); } } else if ((((*op2_insn).val().i8_) as i32) == 0i32) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(OR(_, C_U16)) IR_FOLD(OR(_, C_I16))
        715 | 716 => { if ((((*op2_insn).val().i16_) as i32) == (1i32).wrapping_neg()) { { return fold_copy(ctx, op2); } } else if ((((*op2_insn).val().i16_) as i32) == 0i32) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(OR(_, C_U32)) IR_FOLD(OR(_, C_I32))
        717 | 718 => { if ((*op2_insn).val().i32_ == (1i32).wrapping_neg()) { { return fold_copy(ctx, op2); } } else if ((*op2_insn).val().i32_ == (0i32).wrapping_neg()) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(OR(_, C_U64)) IR_FOLD(OR(_, C_I64))
        719 | 720 => { if ((*op2_insn).val().i64_ == (((1i32).wrapping_neg()) as i64)) { { return fold_copy(ctx, op2); } } else if ((*op2_insn).val().i64_ == ((0i32) as i64)) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(XOR(_, C_BOOL))
        721 => { if (!(*op2_insn).val().b) { { return fold_copy(ctx, op1); } } else { (opt = (((IR_NOT) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } }
        // IR_FOLD(XOR(_, C_U8)) IR_FOLD(XOR(_, C_I8)) IR_FOLD(XOR(_, C_CHAR))
        722 | 723 | 724 => { if ((((*op2_insn).val().i8_) as i32) == 0i32) { { return fold_copy(ctx, op1); } } else if ((((*op2_insn).val().i8_) as i32) == (1i32).wrapping_neg()) { (opt = (((IR_NOT) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(XOR(_, C_U16)) IR_FOLD(XOR(_, C_I16))
        725 | 726 => { if ((((*op2_insn).val().i16_) as i32) == 0i32) { { return fold_copy(ctx, op1); } } else if ((((*op2_insn).val().i16_) as i32) == (1i32).wrapping_neg()) { (opt = (((IR_NOT) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(XOR(_, C_U32)) IR_FOLD(XOR(_, C_I32))
        727 | 728 => { if ((*op2_insn).val().i32_ == 0i32) { { return fold_copy(ctx, op1); } } else if ((*op2_insn).val().i32_ == (1i32).wrapping_neg()) { (opt = (((IR_NOT) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(XOR(_, C_U64)) IR_FOLD(XOR(_, C_I64))
        729 | 730 => { if ((*op2_insn).val().i64_ == ((0i32) as i64)) { { return fold_copy(ctx, op1); } } else if ((*op2_insn).val().i64_ == (((1i32).wrapping_neg()) as i64)) { (opt = (((IR_NOT) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SHL(_, C_U8)) IR_FOLD(SHL(_, C_U16)) IR_FOLD(SHL(_, C_U32)) IR_FOLD(SHL(_, C_U64)) IR_FOLD(SHL(_, C_I8)) IR_FOLD(SHL(_, C_I16)) IR_FOLD(SHL(_, C_I32)) IR_FOLD(SHL(_, C_I64))
        731 | 732 | 733 | 734 | 735 | 736 | 737 | 738 => { if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_copy(ctx, op1); } } else if ((*op2_insn).val().u64_ == ((1i32) as u64)) { (opt = (((IR_ADD) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SHR(_, C_U8)) IR_FOLD(SHR(_, C_U16)) IR_FOLD(SHR(_, C_U32)) IR_FOLD(SHR(_, C_U64)) IR_FOLD(SHR(_, C_I8)) IR_FOLD(SHR(_, C_I16)) IR_FOLD(SHR(_, C_I32)) IR_FOLD(SHR(_, C_I64)) IR_FOLD(SAR(_, C_U8)) IR_FOLD(SAR(_, C_U16)) IR_FOLD(SAR(_, C_U32)) IR_FOLD(SAR(_, C_U64)) IR_FOLD(SAR(_, C_I8)) IR_FOLD(SAR(_, C_I16)) IR_FOLD(SAR(_, C_I32)) IR_FOLD(SAR(_, C_I64)) IR_FOLD(ROL(_, C_U8)) IR_FOLD(ROL(_, C_U16)) IR_FOLD(ROL(_, C_U32)) IR_FOLD(ROL(_, C_U64)) IR_FOLD(ROL(_, C_I8)) IR_FOLD(ROL(_, C_I16)) IR_FOLD(ROL(_, C_I32)) IR_FOLD(ROL(_, C_I64)) IR_FOLD(ROR(_, C_U8)) IR_FOLD(ROR(_, C_U16)) IR_FOLD(ROR(_, C_U32)) IR_FOLD(ROR(_, C_U64)) IR_FOLD(ROR(_, C_I8)) IR_FOLD(ROR(_, C_I16)) IR_FOLD(ROR(_, C_I32)) IR_FOLD(ROR(_, C_I64))
        739 | 740 | 741 | 742 | 743 | 744 | 745 | 746 | 747 | 748 | 749 | 750 | 751 | 752 | 753 | 754 | 755 | 756 | 757 | 758 | 759 | 760 | 761 | 762 | 763 | 764 | 765 | 766 | 767 | 768 | 769 | 770 => { if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SHL(C_U8, _)) IR_FOLD(SHL(C_U16, _)) IR_FOLD(SHL(C_U32, _)) IR_FOLD(SHL(C_U64, _)) IR_FOLD(SHL(C_I8, _)) IR_FOLD(SHL(C_I16, _)) IR_FOLD(SHL(C_I32, _)) IR_FOLD(SHL(C_I64, _)) IR_FOLD(SHR(C_U8, _)) IR_FOLD(SHR(C_U16, _)) IR_FOLD(SHR(C_U32, _)) IR_FOLD(SHR(C_U64, _)) IR_FOLD(SHR(C_I8, _)) IR_FOLD(SHR(C_I16, _)) IR_FOLD(SHR(C_I32, _)) IR_FOLD(SHR(C_I64, _))
        771 | 772 | 773 | 774 | 775 | 776 | 777 | 778 | 779 | 780 | 781 | 782 | 783 | 784 | 785 | 786 => { if ((*op1_insn).val().u64_ == ((0i32) as u64)) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SAR(C_U8, _)) IR_FOLD(SAR(C_I8, _)) IR_FOLD(ROL(C_U8, _)) IR_FOLD(ROL(C_I8, _)) IR_FOLD(ROR(C_U8, _)) IR_FOLD(ROR(C_I8, _))
        787 | 788 | 789 | 790 | 791 | 792 => { if (((((*op1_insn).val().i8_) as i32) == 0i32) || ((((*op1_insn).val().i8_) as i32) == (1i32).wrapping_neg())) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SAR(C_U16, _)) IR_FOLD(SAR(C_I16, _)) IR_FOLD(ROL(C_U16, _)) IR_FOLD(ROL(C_I16, _)) IR_FOLD(ROR(C_U16, _)) IR_FOLD(ROR(C_I16, _))
        793 | 794 | 795 | 796 | 797 | 798 => { if (((((*op1_insn).val().i16_) as i32) == 0i32) || ((((*op1_insn).val().i16_) as i32) == (1i32).wrapping_neg())) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SAR(C_U32, _)) IR_FOLD(SAR(C_I32, _)) IR_FOLD(ROL(C_U32, _)) IR_FOLD(ROL(C_I32, _)) IR_FOLD(ROR(C_U32, _)) IR_FOLD(ROR(C_I32, _))
        799 | 800 | 801 | 802 | 803 | 804 => { if (((*op1_insn).val().i32_ == 0i32) || ((*op1_insn).val().i32_ == (1i32).wrapping_neg())) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SAR(C_U64, _)) IR_FOLD(SAR(C_I64, _)) IR_FOLD(ROL(C_U64, _)) IR_FOLD(ROL(C_I64, _)) IR_FOLD(ROR(C_U64, _)) IR_FOLD(ROR(C_I64, _))
        805 | 806 | 807 | 808 | 809 | 810 => { if (((*op1_insn).val().i64_ == ((0i32) as i64)) || ((*op1_insn).val().i64_ == (((1i32).wrapping_neg()) as i64))) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(LT(ABS, C_I8)) IR_FOLD(LT(ABS, C_I16)) IR_FOLD(LT(ABS, C_I32)) IR_FOLD(LT(ABS, C_I64)) IR_FOLD(LT(ABS, C_FLOAT)) IR_FOLD(LT(ABS, C_DOUBLE))
        811 | 812 | 813 | 814 | 815 | 816 => { if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_copy(ctx, IR_FALSE); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(GE(ABS, C_I8)) IR_FOLD(GE(ABS, C_I16)) IR_FOLD(GE(ABS, C_I32)) IR_FOLD(GE(ABS, C_I64)) IR_FOLD(GE(ABS, C_FLOAT)) IR_FOLD(GE(ABS, C_DOUBLE))
        817 | 818 | 819 | 820 | 821 | 822 => { if ((*op2_insn).val().u64_ == ((0i32) as u64)) { { return fold_copy(ctx, IR_TRUE); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(FP2FP(FP2FP))
        823 => { if (ir_opt_type(opt) == ((IR_FLOAT) as u32)) { debug_assert!(((((*op1_insn).type_) as i32) == ((IR_DOUBLE) as i32))); debug_assert!(((((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as i32) == ((IR_FLOAT) as i32))); { return fold_copy(ctx, (*op1_insn).op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(FP2INT(INT2FP))
        824 => { let mut dst_type: i32 = ((ir_opt_type(opt)) as i32); let mut src_type: i32 = (((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as i32); if (((ir_type_size[((src_type) as usize)]) as i32) >= ((ir_type_size[(((*op1_insn).type_) as usize)]) as i32)) { { return FoldOutcome::Next(opt, op1, op2, op3); } } if (src_type == dst_type) { { return fold_copy(ctx, (*op1_insn).op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(TRUNC(ZEXT)) IR_FOLD(TRUNC(SEXT))
        825 | 826 => { let mut dst_type: i32 = ((ir_opt_type(opt)) as i32); let mut src_type: i32 = (((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as i32); if (src_type == dst_type) { { return fold_copy(ctx, (*op1_insn).op1); } } else if (((ir_type_size[((src_type) as usize)]) as i32) == ((ir_type_size[((dst_type) as usize)]) as i32)) { (opt = ir_opt(((IR_BITCAST) as u32), ((dst_type) as u32))); (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if (((ir_type_size[((src_type) as usize)]) as i32) > ((ir_type_size[((dst_type) as usize)]) as i32)) { (opt = ir_opt(((IR_TRUNC) as u32), ((dst_type) as u32))); (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else { (opt = ir_opt((((*op1_insn).op) as u32), ((dst_type) as u32))); (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(TRUNC(BITCAST)) IR_FOLD(ZEXT(BITCAST)) IR_FOLD(SEXT(BITCAST))
        827 | 828 | 829 => { if ir_is_type_int((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) { (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(BITCAST(BITCAST))
        830 => { let mut dst_type: i32 = ((ir_opt_type(opt)) as i32); let mut src_type: i32 = (((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as i32); if (src_type == dst_type) { { return fold_copy(ctx, (*op1_insn).op1); } } else if (((ir_is_type_int(((src_type) as u8))) as i32) == ((ir_is_type_int(((dst_type) as u8))) as i32)) { (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(TRUNC(TRUNC)) IR_FOLD(ZEXT(ZEXT)) IR_FOLD(SEXT(SEXT))
        831 | 832 | 833 => { (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } }
        // IR_FOLD(SEXT(ZEXT))
        834 => { (op1 = (*op1_insn).op1); (opt = ir_opt(((IR_ZEXT) as u32), ir_opt_type(opt))); { return FoldOutcome::Restart(opt, op1, op2, op3); } }
        // IR_FOLD(SEXT(AND))
        835 => { if ((ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) && (!(((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_ & ((1u64).wrapping_shl(((((((((ir_type_size[(((*op1_insn).type_) as usize)]) as i32)).wrapping_mul(8i32))).wrapping_sub(1i32))) as u32)))))) != 0))) { (opt = ir_opt(((IR_ZEXT) as u32), ir_opt_type(opt))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SEXT(SHR))
        836 => { if ((ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) && ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_ != ((0i32) as u64))) { (opt = ir_opt(((IR_ZEXT) as u32), ir_opt_type(opt))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(TRUNC(AND))
        837 => { if ir_is_const_ref((*op1_insn).op2) { let mut size: usize = ((ir_type_size[((ir_opt_type(opt)) as usize)]) as usize); let mut mask: u64 = (*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_; if (size == ((1i32) as usize)) { if (mask == ((0xffi32) as u64)) { (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } else if (size == ((2i32) as usize)) { if (mask == ((0xffffi32) as u64)) { (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } else if (size == ((4i32) as usize)) { if (mask == ((0xffffffffu32) as u64)) { (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(ZEXT, C_I16)) IR_FOLD(AND(ZEXT, C_U16)) IR_FOLD(AND(ZEXT, C_I32)) IR_FOLD(AND(ZEXT, C_U32)) IR_FOLD(AND(ZEXT, C_I64)) IR_FOLD(AND(ZEXT, C_U64)) IR_FOLD(AND(ZEXT, C_ADDR))
        838 | 839 | 840 | 841 | 842 | 843 | 844 => { let mut src_size: i32 = ((ir_type_size[(((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as usize)]) as i32); if (((((src_size == 1i32) && ((*op2_insn).val().u64_ == ((0xffi32) as u64)))) || (((src_size == 2i32) && ((*op2_insn).val().u64_ == ((0xffffi32) as u64))))) || (((src_size == 4i32) && ((*op2_insn).val().u64_ == ((0xffffffffu32) as u64))))) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(SEXT, C_I16)) IR_FOLD(AND(SEXT, C_U16)) IR_FOLD(AND(SEXT, C_I32)) IR_FOLD(AND(SEXT, C_U32)) IR_FOLD(AND(SEXT, C_I64)) IR_FOLD(AND(SEXT, C_U64)) IR_FOLD(AND(SEXT, C_ADDR))
        845 | 846 | 847 | 848 | 849 | 850 | 851 => { let mut src_size: i32 = ((ir_type_size[(((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as usize)]) as i32); if (((((src_size == 1i32) && ((*op2_insn).val().u64_ == ((0xffi32) as u64)))) || (((src_size == 2i32) && ((*op2_insn).val().u64_ == ((0xffffi32) as u64))))) || (((src_size == 4i32) && ((*op2_insn).val().u64_ == ((0xffffffffu32) as u64))))) { (opt = ir_opt(((IR_ZEXT) as u32), ir_opt_type(opt))); (op1 = (*op1_insn).op1); (op2 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(SHR, C_I8)) IR_FOLD(AND(SHR, C_U8))
        852 | 853 => { if ir_is_const_ref((*op1_insn).op2) { if ((((((((1i32).wrapping_neg()) as u8))) as i32)).wrapping_shr((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u8_) as u32)) == (((*op2_insn).val().u8_) as i32)) { { return fold_copy(ctx, op1); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(SHR, C_I16)) IR_FOLD(AND(SHR, C_U16))
        854 | 855 => { if ir_is_const_ref((*op1_insn).op2) { if ((((((((1i32).wrapping_neg()) as u16))) as i32)).wrapping_shr((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u16_) as u32)) == (((*op2_insn).val().u16_) as i32)) { { return fold_copy(ctx, op1); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(SHR, C_I32)) IR_FOLD(AND(SHR, C_U32))
        856 | 857 => { if ir_is_const_ref((*op1_insn).op2) { if ((((((1i32).wrapping_neg()) as u32))).wrapping_shr((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u32_) == (*op2_insn).val().u32_) { { return fold_copy(ctx, op1); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(SHR, C_I64)) IR_FOLD(AND(SHR, C_U64))
        858 | 859 => { if ir_is_const_ref((*op1_insn).op2) { if ((((((1i32).wrapping_neg()) as u64))).wrapping_shr((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_) as u32)) == (*op2_insn).val().u64_) { { return fold_copy(ctx, op1); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(EQ(FP2FP, C_DOUBLE)) IR_FOLD(NE(FP2FP, C_DOUBLE)) IR_FOLD(LT(FP2FP, C_DOUBLE)) IR_FOLD(GE(FP2FP, C_DOUBLE)) IR_FOLD(LE(FP2FP, C_DOUBLE)) IR_FOLD(GT(FP2FP, C_DOUBLE)) IR_FOLD(ULT(FP2FP, C_DOUBLE)) IR_FOLD(UGE(FP2FP, C_DOUBLE)) IR_FOLD(ULE(FP2FP, C_DOUBLE)) IR_FOLD(UGT(FP2FP, C_DOUBLE))
        860 | 861 | 862 | 863 | 864 | 865 | 866 | 867 | 868 | 869 => { debug_assert!(((((*op1_insn).type_) as i32) == ((IR_DOUBLE) as i32))); debug_assert!(((((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).type_) as i32) == ((IR_FLOAT) as i32))); if ((*op2_insn).val().d == (((((*op2_insn).val().d) as f32)) as f64)) { (op1 = (*op1_insn).op1); (op2 = ir_const_float(ctx, (((*op2_insn).val().d) as f32))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ADD(ADD, C_U8)) IR_FOLD(ADD(ADD, C_U16)) IR_FOLD(ADD(ADD, C_U32)) IR_FOLD(ADD(ADD, C_U64)) IR_FOLD(ADD(ADD, C_ADDR))
        870 | 871 | 872 | 873 | 874 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.u64_ = ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_).wrapping_add((*op2_insn).val().u64_); (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ADD(ADD, C_I8)) IR_FOLD(ADD(ADD, C_I16)) IR_FOLD(ADD(ADD, C_I32)) IR_FOLD(ADD(ADD, C_I64))
        875 | 876 | 877 | 878 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.i64_ = ((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_).wrapping_add((*op2_insn).val().u64_)) as i64); (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ADD(SUB, C_U8)) IR_FOLD(ADD(SUB, C_U16)) IR_FOLD(ADD(SUB, C_U32)) IR_FOLD(ADD(SUB, C_U64)) IR_FOLD(ADD(SUB, C_ADDR))
        879 | 880 | 881 | 882 | 883 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.u64_ = ((*op2_insn).val().u64_).wrapping_sub((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_); (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if (ir_is_const_ref((*op1_insn).op1) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).op))) { val.u64_ = ((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).val().u64_).wrapping_add((*op2_insn).val().u64_); { let _old = opt; opt = (opt).wrapping_add(1); _old }; (op2 = (*op1_insn).op2); (op1 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ADD(SUB, C_I8)) IR_FOLD(ADD(SUB, C_I16)) IR_FOLD(ADD(SUB, C_I32)) IR_FOLD(ADD(SUB, C_I64))
        884 | 885 | 886 | 887 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.i64_ = ((((*op2_insn).val().u64_).wrapping_sub((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_)) as i64); if ((val.i64_ < ((0i32) as i64)) && (val.i64_ != i64::MIN)) { val.i64_ = (val.i64_).wrapping_neg(); { let _old = opt; opt = (opt).wrapping_add(1); _old }; } (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if (ir_is_const_ref((*op1_insn).op1) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).op))) { val.i64_ = ((((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).val().u64_).wrapping_add((*op2_insn).val().u64_)) as i64); { let _old = opt; opt = (opt).wrapping_add(1); _old }; (op2 = (*op1_insn).op2); (op1 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(ADD, C_U8)) IR_FOLD(SUB(ADD, C_U16)) IR_FOLD(SUB(ADD, C_U32)) IR_FOLD(SUB(ADD, C_U64)) IR_FOLD(SUB(ADD, C_ADDR))
        888 | 889 | 890 | 891 | 892 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.u64_ = ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_).wrapping_sub((*op2_insn).val().u64_); { let _old = opt; opt = (opt).wrapping_sub(1); _old }; (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(ADD, C_I8)) IR_FOLD(SUB(ADD, C_I16)) IR_FOLD(SUB(ADD, C_I32)) IR_FOLD(SUB(ADD, C_I64))
        893 | 894 | 895 | 896 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.i64_ = ((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_).wrapping_sub((*op2_insn).val().u64_)) as i64); if ((val.i64_ < ((0i32) as i64)) && (val.i64_ != i64::MIN)) { val.i64_ = (val.i64_).wrapping_neg(); } else { { let _old = opt; opt = (opt).wrapping_sub(1); _old }; } (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(C_U8, ADD)) IR_FOLD(SUB(C_U16, ADD)) IR_FOLD(SUB(C_U32, ADD)) IR_FOLD(SUB(C_U64, ADD)) IR_FOLD(SUB(C_ADDR, ADD))
        897 | 898 | 899 | 900 | 901 => { if (ir_is_const_ref((*op2_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).op))) { val.u64_ = ((*op1_insn).val().u64_).wrapping_sub((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).val().u64_); (op2 = (*op2_insn).op1); (op1 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(C_I8, ADD)) IR_FOLD(SUB(C_I16, ADD)) IR_FOLD(SUB(C_I32, ADD)) IR_FOLD(SUB(C_I64, ADD))
        902 | 903 | 904 | 905 => { if (ir_is_const_ref((*op2_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).op))) { val.i64_ = ((((*op1_insn).val().u64_).wrapping_sub((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).val().u64_)) as i64); (op2 = (*op2_insn).op1); (op1 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(SUB, C_U8)) IR_FOLD(SUB(SUB, C_U16)) IR_FOLD(SUB(SUB, C_U32)) IR_FOLD(SUB(SUB, C_U64)) IR_FOLD(SUB(SUB, C_ADDR))
        906 | 907 | 908 | 909 | 910 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.u64_ = ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_).wrapping_add((*op2_insn).val().u64_); if ((val.i64_ < ((0i32) as i64)) && (val.i64_ != i64::MIN)) { val.i64_ = (val.i64_).wrapping_neg(); { let _old = opt; opt = (opt).wrapping_sub(1); _old }; } (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if (ir_is_const_ref((*op1_insn).op1) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).op))) { val.u64_ = ((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).val().u64_).wrapping_sub((*op2_insn).val().u64_); (op2 = (*op1_insn).op2); (op1 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(SUB, C_I8)) IR_FOLD(SUB(SUB, C_I16)) IR_FOLD(SUB(SUB, C_I32)) IR_FOLD(SUB(SUB, C_I64))
        911 | 912 | 913 | 914 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.i64_ = ((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_).wrapping_add((*op2_insn).val().u64_)) as i64); if ((val.i64_ < ((0i32) as i64)) && (val.i64_ != i64::MIN)) { val.i64_ = (val.i64_).wrapping_neg(); { let _old = opt; opt = (opt).wrapping_sub(1); _old }; } (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if (ir_is_const_ref((*op1_insn).op1) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).op))) { val.i64_ = ((((*(*ctx).ir_base.offset((((*op1_insn).op1) as isize))).val().u64_).wrapping_sub((*op2_insn).val().u64_)) as i64); (op2 = (*op1_insn).op2); (op1 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(C_U8, SUB)) IR_FOLD(SUB(C_U16, SUB)) IR_FOLD(SUB(C_U32, SUB)) IR_FOLD(SUB(C_U64, SUB)) IR_FOLD(SUB(C_ADDR, SUB))
        915 | 916 | 917 | 918 | 919 => { if (ir_is_const_ref((*op2_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).op))) { val.u64_ = ((*op1_insn).val().u64_).wrapping_add((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).val().u64_); (op2 = (*op2_insn).op1); (op1 = ir_const(ctx, val, (*op1_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if (ir_is_const_ref((*op2_insn).op1) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op2_insn).op1) as isize))).op))) { val.u64_ = ((*op1_insn).val().u64_).wrapping_sub((*(*ctx).ir_base.offset((((*op2_insn).op1) as isize))).val().u64_); if ((val.i64_ < ((0i32) as i64)) && (val.i64_ != i64::MIN)) { val.i64_ = (val.i64_).wrapping_neg(); { let _old = opt; opt = (opt).wrapping_add(1); _old }; } (op1 = (*op2_insn).op2); (op2 = ir_const(ctx, val, (*op1_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB(C_I8, SUB)) IR_FOLD(SUB(C_I16, SUB)) IR_FOLD(SUB(C_I32, SUB)) IR_FOLD(SUB(C_I64, SUB))
        920 | 921 | 922 | 923 => { if (ir_is_const_ref((*op2_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).op))) { val.i64_ = ((((*op1_insn).val().u64_).wrapping_add((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).val().u64_)) as i64); (op2 = (*op2_insn).op1); (op1 = ir_const(ctx, val, (*op1_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if (ir_is_const_ref((*op2_insn).op1) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op2_insn).op1) as isize))).op))) { val.i64_ = ((((*op1_insn).val().u64_).wrapping_sub((*(*ctx).ir_base.offset((((*op2_insn).op1) as isize))).val().u64_)) as i64); if ((val.i64_ < ((0i32) as i64)) && (val.i64_ != i64::MIN)) { val.i64_ = (val.i64_).wrapping_neg(); { let _old = opt; opt = (opt).wrapping_add(1); _old }; } (op1 = (*op2_insn).op2); (op2 = ir_const(ctx, val, (*op1_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(MUL, C_U8)) IR_FOLD(MUL(MUL, C_U16)) IR_FOLD(MUL(MUL, C_U32)) IR_FOLD(MUL(MUL, C_U64)) IR_FOLD(MUL(MUL, C_ADDR))
        924 | 925 | 926 | 927 | 928 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.u64_ = ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_).wrapping_mul((*op2_insn).val().u64_); (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(MUL, C_I8)) IR_FOLD(MUL(MUL, C_I16)) IR_FOLD(MUL(MUL, C_I32)) IR_FOLD(MUL(MUL, C_I64))
        929 | 930 | 931 | 932 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.i64_ = ((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_).wrapping_mul((*op2_insn).val().u64_)) as i64); (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(AND, C_U8)) IR_FOLD(AND(AND, C_U16)) IR_FOLD(AND(AND, C_U32)) IR_FOLD(AND(AND, C_U64)) IR_FOLD(AND(AND, C_I8)) IR_FOLD(AND(AND, C_I16)) IR_FOLD(AND(AND, C_I32)) IR_FOLD(AND(AND, C_I64)) IR_FOLD(AND(AND, C_ADDR))
        933 | 934 | 935 | 936 | 937 | 938 | 939 | 940 | 941 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.u64_ = ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_ & (*op2_insn).val().u64_); (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(OR(OR, C_U8)) IR_FOLD(OR(OR, C_U16)) IR_FOLD(OR(OR, C_U32)) IR_FOLD(OR(OR, C_U64)) IR_FOLD(OR(OR, C_I8)) IR_FOLD(OR(OR, C_I16)) IR_FOLD(OR(OR, C_I32)) IR_FOLD(OR(OR, C_I64)) IR_FOLD(OR(OR, C_ADDR))
        942 | 943 | 944 | 945 | 946 | 947 | 948 | 949 | 950 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.u64_ = ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_ | (*op2_insn).val().u64_); (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(XOR(XOR, C_U8)) IR_FOLD(XOR(XOR, C_U16)) IR_FOLD(XOR(XOR, C_U32)) IR_FOLD(XOR(XOR, C_U64)) IR_FOLD(XOR(XOR, C_I8)) IR_FOLD(XOR(XOR, C_I16)) IR_FOLD(XOR(XOR, C_I32)) IR_FOLD(XOR(XOR, C_I64)) IR_FOLD(XOR(XOR, C_ADDR))
        951 | 952 | 953 | 954 | 955 | 956 | 957 | 958 | 959 => { if (ir_is_const_ref((*op1_insn).op2) && (!ir_is_sym_const((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op))) { val.u64_ = ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_ ^ (*op2_insn).val().u64_); (op1 = (*op1_insn).op1); (op2 = ir_const(ctx, val, (*op2_insn).type_)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(AND(AND, _)) IR_FOLD(OR(OR, _)) IR_FOLD(MIN(MIN, _)) IR_FOLD(MAX(MAX, _))
        960 | 961 | 962 | 963 => { if (((*op1_insn).op1 == op2) || ((*op1_insn).op2 == op2)) { { return fold_copy(ctx, op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(XOR(XOR, _))
        964 => { if ((*op1_insn).op1 == op2) { { return fold_copy(ctx, (*op1_insn).op2); } } else if ((*op1_insn).op2 == op2) { { return fold_copy(ctx, (*op1_insn).op1); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(OR(SHL, SHR)) IR_FOLD(OR(SHR, SHL)) IR_FOLD(ADD(SHL, SHR)) IR_FOLD(ADD(SHR, SHL))
        965 | 966 | 967 | 968 => { if ((*op1_insn).op1 == (*op2_insn).op1) { if (ir_is_const_ref((*op1_insn).op2) && ir_is_const_ref((*op2_insn).op2)) { if (((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_).wrapping_add((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).val().u64_) == (((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32)).wrapping_mul(8i32)) as u64)) { (op1 = (*op1_insn).op1); (op2 = (*op1_insn).op2); (opt = (((((((*op1_insn).op as u16 | (((*op1_insn).type_ as u16) << 8))) as i32)).wrapping_add(3i32)) as u32)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } else if (((((((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).op) as i32) == ((IR_SUB) as i32)) && ir_is_const_ref((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).op1)) && ((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).op2 == (*op1_insn).op2)) && ((*(*ctx).ir_base.offset((((*(*ctx).ir_base.offset((((*op2_insn).op2) as isize))).op1) as isize))).val().u64_ == (((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32)).wrapping_mul(8i32)) as u64))) { (op1 = (*op1_insn).op1); (op2 = (*op1_insn).op2); (opt = (((((((*op1_insn).op as u16 | (((*op1_insn).type_ as u16) << 8))) as i32)).wrapping_add(3i32)) as u32)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if (((((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op) as i32) == ((IR_SUB) as i32)) && ir_is_const_ref((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op1)) && ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op2 == (*op2_insn).op2)) && ((*(*ctx).ir_base.offset((((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).op1) as isize))).val().u64_ == (((((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32)).wrapping_mul(8i32)) as u64))) { (op1 = (*op2_insn).op1); (op2 = (*op2_insn).op2); (opt = (((((((*op2_insn).op as u16 | (((*op2_insn).type_ as u16) << 8))) as i32)).wrapping_add(3i32)) as u32)); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(MUL(_, _)) IR_FOLD(ORDERED(_, _)) IR_FOLD(UNORDERED(_, _))
        969 | 970 | 971 => { if (op1 < op2) { std::mem::swap(&mut op1, &mut op2); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ADD_OV(_, _)) IR_FOLD(MUL_OV(_, _))
        972 | 973 => { if (op1 < op2) { std::mem::swap(&mut op1, &mut op2); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return fold_emit(ctx, opt, op1, op2, op3); } }
        // IR_FOLD(ADD(_, _))
        974 => { if (ir_is_type_int(((ir_opt_type(opt)) as u8)) && (op1 == op2)) { debug_assert!((!ir_is_const_ref(op1))); val.u64_ = ((2i32) as u64); (opt = (((IR_MUL) as u32) | ((opt & IR_OPT_TYPE_MASK)))); (op2 = ir_const(ctx, val, ((ir_opt_type(opt)) as u8))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { if (op1 < op2) { std::mem::swap(&mut op1, &mut op2); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } } }
        // IR_FOLD(SUB(_, _))
        975 => { if (ir_is_type_int(((ir_opt_type(opt)) as u8)) && (op1 == op2)) { { val.u64_ = ((0i32) as u64); return fold_const(ctx, opt, val); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(SUB_OV(_, _))
        976 => { if (op1 == op2) { { val.u64_ = ((0i32) as u64); return fold_const(ctx, opt, val); } } { return fold_emit(ctx, opt, op1, op2, op3); } }
        // IR_FOLD(AND(_,_)) IR_FOLD(OR(_,_)) IR_FOLD(MIN(_, _)) IR_FOLD(MAX(_, _))
        977 | 978 | 979 | 980 => { if (op1 == op2) { { return fold_copy(ctx, op1); } } { if (op1 < op2) { std::mem::swap(&mut op1, &mut op2); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } } }
        // IR_FOLD(XOR(_,_))
        981 => { if (op1 == op2) { { val.u64_ = ((0i32) as u64); return fold_const(ctx, opt, val); } } { if (op1 < op2) { std::mem::swap(&mut op1, &mut op2); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } } }
        // IR_FOLD(EQ(_, _)) IR_FOLD(NE(_, _))
        982 | 983 => { if (op1 != op2) { { if (op1 < op2) { std::mem::swap(&mut op1, &mut op2); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } } } else if ir_is_type_int((*op1_insn).type_) { { return fold_copy(ctx, if (((opt & IR_OPT_OP_MASK)) == ((IR_EQ) as u32)) { IR_TRUE } else { IR_FALSE }); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(LT(_, _)) IR_FOLD(GE(_, _)) IR_FOLD(LE(_, _)) IR_FOLD(GT(_, _))
        984 | 985 | 986 | 987 => { if (op1 == op2) { if ir_is_type_int((*op1_insn).type_) { { return fold_copy(ctx, if (((((opt ^ ((opt).wrapping_shr(((1i32) as u32))))) & ((1i32) as u32))) != 0) { IR_TRUE } else { IR_FALSE }); } } } else if (op1 < op2) { std::mem::swap(&mut op1, &mut op2); (opt = (opt ^ ((3i32) as u32))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(ULT(_, _)) IR_FOLD(UGE(_, _)) IR_FOLD(ULE(_, _)) IR_FOLD(UGT(_, _))
        988 | 989 | 990 | 991 => { if (op1 == op2) { { return fold_copy(ctx, if (((((opt ^ ((opt).wrapping_shr(((1i32) as u32))))) & ((1i32) as u32))) != 0) { IR_TRUE } else { IR_FALSE }); } } else if (op1 < op2) { std::mem::swap(&mut op1, &mut op2); (opt = (opt ^ ((3i32) as u32))); { return FoldOutcome::Restart(opt, op1, op2, op3); } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        // IR_FOLD(COND(_, _)) // TODO: COND(_, _, _)
        992 => { if (op2 == op3) { { return fold_copy(ctx, op2); } } if ((((*op1_insn).type_) as i32) == ((IR_BOOL) as i32)) { if (op2 == IR_TRUE) { if (op3 == IR_FALSE) { { return fold_copy(ctx, op1); } } else { (opt = ir_opt(((IR_OR) as u32), ((IR_BOOL) as u32))); (op2 = op3); (op3 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } else if (op3 == IR_FALSE) { (opt = ir_opt(((IR_AND) as u32), ((IR_BOOL) as u32))); (op3 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } else if (op2 == IR_FALSE) { if (op3 == IR_TRUE) { (opt = ir_opt(((IR_NOT) as u32), ((IR_BOOL) as u32))); (op2 = IR_UNUSED); (op3 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } else if ((((ir_is_type_int(((ir_opt_type(opt)) as u8)) && ir_is_const_ref(op2)) && ir_is_const_ref(op3)) && ((*op2_insn).val().u64_ == ((1i32) as u64))) && ((*op3_insn).val().u64_ == ((0i32) as u64))) { if (((ir_type_size[((ir_opt_type(opt)) as usize)]) as i32) > 1i32) { (opt = ir_opt(((IR_ZEXT) as u32), ir_opt_type(opt))); } else { (opt = ir_opt(((IR_BITCAST) as u32), ir_opt_type(opt))); } (op2 = IR_UNUSED); (op3 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } else if ir_is_type_int((*op1_insn).type_) { if (op2 == IR_TRUE) { if (op3 == IR_FALSE) { (opt = ir_opt(((IR_NE) as u32), ((IR_BOOL) as u32))); val.u64_ = ((0i32) as u64); (op2 = ir_const(ctx, val, (*op1_insn).type_)); (op3 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } else if (op2 == IR_FALSE) { if (op3 == IR_TRUE) { (opt = ir_opt(((IR_EQ) as u32), ((IR_BOOL) as u32))); val.u64_ = ((0i32) as u64); (op2 = ir_const(ctx, val, (*op1_insn).type_)); (op3 = IR_UNUSED); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } } if ((((*op1_insn).op) as i32) == ((IR_NE) as i32)) { if ((ir_is_const_ref((*op1_insn).op2) && ir_is_type_int((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).type_)) && ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_ == ((0i32) as u64))) { (op1 = (*op1_insn).op1); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } else if ((((*op1_insn).op) as i32) == ((IR_EQ) as i32)) { if ((ir_is_const_ref((*op1_insn).op2) && ir_is_type_int((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).type_)) && ((*(*ctx).ir_base.offset((((*op1_insn).op2) as isize))).val().u64_ == ((0i32) as u64))) { (op1 = (*op1_insn).op1); std::mem::swap(&mut op2, &mut op3); { return FoldOutcome::Restart(opt, op1, op2, op3); } } } { return FoldOutcome::Next(opt, op1, op2, op3); } }
        _ => {}
    }
    // Fell out of the switch: C break -> next mask, with
    // any opt/op mutations the pattern made kept.
    FoldOutcome::Next(opt, op1, op2, op3)
}

// ir_folding (ir.c:960-1073): mask-walking hash lookup over
// the pattern table, then the restart/CSE/emit/copy/const
// tails. Key = op | op1.op<<7 | op2.op<<14; masks walk
// 0x1fffff -> 0x1fc07f -> 0x003fff -> 0x00007f.
#[no_mangle]
pub unsafe extern "C" fn ir_folding(
    ctx: *mut ir_ctx,
    mut opt: u32,
    mut op1: ir_ref,
    mut op2: ir_ref,
    mut op3: ir_ref,
    mut op1_insn: *const ir_insn,
    mut op2_insn: *const ir_insn,
    mut op3_insn: *const ir_insn,
) -> ir_ref {
    let _ = op3_insn;
    'restart: loop {
        let key = (opt & IR_OPT_OP_MASK)
            + (((*op1_insn).op as u32) << 7)
            + (((*op2_insn).op as u32) << 14);
        let mut any: u32 = 0x1fffff;
        loop {
            let k = key & any;
            let h = _ir_fold_hashkey(k) as usize;
            let mut fh = _IR_FOLD_HASH[h];
            let mut rule: Option<u32> = None;
            if fh & 0x1fffff == k {
                rule = Some(fh >> 21);
            } else {
                // IR_FOLD_SEMI_PERFECT_HASH second slot.
                fh = _IR_FOLD_HASH[h + 1];
                if fh & 0x1fffff == k {
                    rule = Some(fh >> 21);
                }
            }
            if let Some(rule) = rule {
                match ir_fold_patterns(ctx, opt, op1, op2, op3, op1_insn, op2_insn, op3_insn, rule) {
                    FoldOutcome::Next(o, a, b, c) => {
                        opt = o;
                        op1 = a;
                        op2 = b;
                        op3 = c;
                    }
                    FoldOutcome::Restart(o, a, b, c) => {
                        opt = o;
                        op1 = a;
                        op2 = b;
                        op3 = c;
                        // ir_fold_restart (ir.c:1005-1017)
                        if php_zend_type_core::ptr_is_absent((*ctx).use_lists.is_null()) {
                            op1_insn = (*ctx).ir_base.offset(op1 as isize);
                            op2_insn = (*ctx).ir_base.offset(op2 as isize);
                            op3_insn = (*ctx).ir_base.offset(op3 as isize);
                            continue 'restart;
                        } else {
                            set_optx(&mut *(&mut (*ctx).fold_insn), opt);
                            (*ctx).fold_insn.op1 = op1;
                            (*ctx).fold_insn.op2 = op2;
                            (*ctx).fold_insn.op3 = op3;
                            return IR_FOLD_DO_RESTART;
                        }
                    }
                    FoldOutcome::Cse(o, a, b, c) => {
                        opt = o;
                        op1 = a;
                        op2 = b;
                        op3 = c;
                        break;
                    }
                    FoldOutcome::Done(r) => return r,
                }
            }
            if any == 0x7f {
                // All patterns checked. Pass on to CSE.
                break;
            }
            any = ((any & (any << 7)) & 0x1fc000) | (!any & 0x3f80) | 0x7f;
        }
        // ir_fold_cse (ir.c:1018-1047)
        if php_zend_type_core::ptr_is_absent((*ctx).use_lists.is_null()) {
            let mut ref_ = _ir_fold_cse(ctx, opt, op1, op2, op3);
            if php_zend_type_core::value_is_nonzero(ref_) {
                return ref_;
            }
            ref_ = ir_emit(ctx, opt, op1, op2, op3);
            let op = opt & IR_OPT_OP_MASK;
            let prev = (*ctx).prev_insn_chain[op as usize];
            let insn = base_insn(&*(ctx), ref_);
            if php_zend_type_core::value_is_zero(prev) || ref_.wrapping_sub(prev) > 0xffff {
                (*insn).inputs_count = 0; // prev_insn_offset
            } else {
                (*insn).inputs_count = ref_.wrapping_sub(prev) as u16;
            }
            (*ctx).prev_insn_chain[op as usize] = ref_;
            return ref_;
        } else {
            set_optx(&mut *(&mut (*ctx).fold_insn), opt);
            (*ctx).fold_insn.op1 = op1;
            (*ctx).fold_insn.op2 = op2;
            (*ctx).fold_insn.op3 = op3;
            return IR_FOLD_DO_CSE;
        }
    }
}

// ir_fold / ir_fold0-3 (ir.c:1075-1104).
#[no_mangle]
pub unsafe extern "C" fn ir_fold(
    ctx: *mut ir_ctx,
    mut opt: u32,
    op1: ir_ref,
    op2: ir_ref,
    op3: ir_ref,
) -> ir_ref {
    if php_zend_type_core::flags_are_clear((*ctx).flags, IR_OPT_FOLDING) {
        if opt & IR_OPT_OP_MASK == IR_PHI as u32 {
            opt |= 3 << IR_OPT_INPUTS_SHIFT;
        }
        return ir_emit(ctx, opt, op1, op2, op3);
    }
    ir_folding(
        ctx,
        opt,
        op1,
        op2,
        op3,
        (*ctx).ir_base.offset(op1 as isize),
        (*ctx).ir_base.offset(op2 as isize),
        (*ctx).ir_base.offset(op3 as isize),
    )
}

#[no_mangle]
pub unsafe extern "C" fn ir_fold0(ctx: *mut ir_ctx, opt: u32) -> ir_ref {
    ir_fold(ctx, opt, IR_UNUSED, IR_UNUSED, IR_UNUSED)
}

#[no_mangle]
pub unsafe extern "C" fn ir_fold1(ctx: *mut ir_ctx, opt: u32, op1: ir_ref) -> ir_ref {
    ir_fold(ctx, opt, op1, IR_UNUSED, IR_UNUSED)
}

#[no_mangle]
pub unsafe extern "C" fn ir_fold2(ctx: *mut ir_ctx, opt: u32, op1: ir_ref, op2: ir_ref) -> ir_ref {
    ir_fold(ctx, opt, op1, op2, IR_UNUSED)
}

#[no_mangle]
pub unsafe extern "C" fn ir_fold3(
    ctx: *mut ir_ctx,
    opt: u32,
    op1: ir_ref,
    op2: ir_ref,
    op3: ir_ref,
) -> ir_ref {
    ir_fold(ctx, opt, op1, op2, op3)
}

// The five ir_fold dependents left from stage 3:
// _ir_DIV/_ir_MOD (ir.c:2468-2480), _ir_ADD_OFFSET
// (ir.c:3201-3207), _ir_VLOAD (ir.c:3290-3310),
// _ir_LOAD (ir.c:3354-3377).
#[export_name = "_ir_DIV"]
pub unsafe extern "C" fn _ir_div(ctx: *mut ir_ctx, type_: ir_type, op1: ir_ref, op2: ir_ref) -> ir_ref {
    let guard = if ir_is_type_fp(type_ as u8)
        || (ir_is_const_ref(op2) && (*base_insn(&*(ctx), op2)).val().u64_ != 0)
    {
        IR_UNUSED
    } else {
        ir_last_guard(ctx)
    };
    ir_fold3(ctx, ir_opt(IR_DIV as u32, type_ as u32), op1, op2, guard)
}

#[export_name = "_ir_MOD"]
pub unsafe extern "C" fn _ir_mod(ctx: *mut ir_ctx, type_: ir_type, op1: ir_ref, op2: ir_ref) -> ir_ref {
    let guard = if ir_is_const_ref(op2) && (*base_insn(&*(ctx), op2)).val().u64_ != 0 {
        IR_UNUSED
    } else {
        ir_last_guard(ctx)
    };
    ir_fold3(ctx, ir_opt(IR_MOD as u32, type_ as u32), op1, op2, guard)
}

#[export_name = "_ir_ADD_OFFSET"]
pub unsafe extern "C" fn _ir_add_offset(ctx: *mut ir_ctx, mut addr: ir_ref, offset: usize) -> ir_ref {
    if php_zend_type_core::value_is_nonzero(offset) {
        addr = ir_fold2(
            ctx,
            ir_opt(IR_ADD as u32, IR_ADDR as u32),
            addr,
            ir_const_addr(ctx, offset),
        );
    }
    addr
}

#[export_name = "_ir_VLOAD"]
pub unsafe extern "C" fn _ir_vload(ctx: *mut ir_ctx, type_: ir_type, var: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    if php_zend_type_core::flags_any_set((*ctx).flags, IR_OPT_FOLDING) {
        let ref_ = ir_find_aliasing_vload_i(ctx, ctx_control(ctx), type_, var);
        if php_zend_type_core::value_is_nonzero(ref_) {
            let insn = base_insn(&*(ctx), ref_);
            if (*insn).type_ as ir_type == type_ {
                return ref_;
            } else if ir_type_size[(*insn).type_ as usize] == ir_type_size[type_ as usize] {
                // load forwarding with bitcast (L2L)
                return ir_fold1(ctx, ir_opt(IR_BITCAST as u32, type_ as u32), ref_);
            } else {
                // partial load forwarding (L2L)
                return ir_fold1(ctx, ir_opt(IR_TRUNC as u32, type_ as u32), ref_);
            }
        }
    }
    let ref_ = ir_emit2(
        ctx,
        ir_opt(IR_VLOAD as u32, type_ as u32),
        ctx_control(ctx),
        var,
    );
    set_ctx_control(ctx, ref_);
    ref_
}

#[export_name = "_ir_LOAD"]
pub unsafe extern "C" fn _ir_load(ctx: *mut ir_ctx, type_: ir_type, addr: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    if php_zend_type_core::flags_any_set((*ctx).flags, IR_OPT_FOLDING) {
        if (*base_insn(&*(ctx), addr)).op == IR_VADDR {
            return _ir_vload(ctx, type_, (*base_insn(&*(ctx), addr)).op1);
        }
        let ref_ = ir_find_aliasing_load_i(
            ctx,
            ctx_control(ctx),
            type_,
            addr,
            if php_zend_type_core::value_is_positive(addr) { addr } else { 1 },
        );
        if php_zend_type_core::value_is_nonzero(ref_) {
            let insn = base_insn(&*(ctx), ref_);
            if (*insn).type_ as ir_type == type_ {
                return ref_;
            } else if ir_type_size[(*insn).type_ as usize] == ir_type_size[type_ as usize] {
                // load forwarding with bitcast (L2L)
                return ir_fold1(ctx, ir_opt(IR_BITCAST as u32, type_ as u32), ref_);
            } else {
                // partial load forwarding (L2L)
                return ir_fold1(ctx, ir_opt(IR_TRUNC as u32, type_ as u32), ref_);
            }
        }
    }
    let ref_ = ir_emit2(
        ctx,
        ir_opt(IR_LOAD as u32, type_ as u32),
        ctx_control(ctx),
        addr,
    );
    set_ctx_control(ctx, ref_);
    ref_
}
