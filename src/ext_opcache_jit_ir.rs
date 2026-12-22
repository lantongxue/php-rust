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
//! 1977-3444). Left for stage 3b, honestly: ir_folding /
//! ir_fold / ir_fold0-3 with _ir_fold_cse / _ir_fold_cast
//! (ir.c:861-1105, which #includes ir_fold.h, 3,599 lines,
//! plus the generated ir_fold_hash.h table), and the direct
//! ir_fold dependents _ir_DIV, _ir_MOD, _ir_ADD_OFFSET,
//! _ir_VLOAD and _ir_LOAD. Nothing here is called yet and
//! nothing enables the JIT: it stays degraded-disabled
//! behind zend_jit_check_support FAILURE, as in round 558.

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
    ref_ < 0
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
    Option<unsafe extern "C" fn(ctx: *mut ir_ctx, addr: ir_ref)>;

// Opaque forward-declared structs (ir.h:610-616); only
// pointers to them appear in ir_ctx.
#[repr(C)]
pub struct ir_live_interval {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ir_live_range {
    _private: [u8; 0],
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

// BB flags (ir_private.h:1118-1128).
pub const IR_BB_UNREACHABLE: u32 = 1 << 0;
pub const IR_BB_LOOP_HEADER: u32 = 1 << 2;
pub const IR_BB_IRREDUCIBLE_LOOP: u32 = 1 << 4;
pub const IR_BB_DESSA_MOVES: u32 = 1 << 5;

// Private ctx flags (ir_private.h:1009-1014).
pub const IR_LINEAR: u32 = 1 << 5;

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
    if flags & IR_OP_FLAG_VAR_INPUTS != 0 {
        n = (*insn).inputs_count as u32;
    }
    n as ir_ref
}

/// ir_input_edges_count (ir_private.h:987-996).
pub unsafe fn ir_input_edges_count(_ctx: *const ir_ctx, insn: *const ir_insn) -> ir_ref {
    let flags = ir_op_flags_of((*insn).op);
    let mut n = flags & IR_OP_FLAG_EDGES_MASK;
    if flags & IR_OP_FLAG_VAR_INPUTS != 0 {
        n = (*insn).inputs_count as u32;
    }
    n as ir_ref
}

/// ir_insn_inputs_to_len (ir_private.h:998-1001).
pub fn ir_insn_inputs_to_len(inputs_count: u32) -> u32 {
    1 + (inputs_count >> 2)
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
    if arena.is_null() {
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
        if arena.is_null() {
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
        if new_arena.is_null() {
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
pub unsafe fn ir_bitset_in(set: *const ir_bitset_base_t, n: u32) -> bool {
    (*set.add((n / IR_BITSET_BITS) as usize) & (1u64 << (n % IR_BITSET_BITS))) != 0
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
unsafe fn hashtab_slot(data: *mut c_char, key: u32) -> *mut u32 {
    (data as *mut u32).offset(key as i32 as isize)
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
        if i == 0 {
            break;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_hashtab_init(tab: *mut ir_hashtab, size: u32) {
    debug_assert!(size > 0);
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
    if (*tab).count == 0 {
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
        if i == 0 {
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
        if i == 0 {
            break;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn ir_addrtab_init(tab: *mut ir_hashtab, size: u32) {
    debug_assert!(size > 0);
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
pub unsafe extern "C" fn ir_mem_flush(ptr: *mut c_void, size: usize) -> c_int {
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
    while len > 0 {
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
                if ch >= 0 && ch < 32 {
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
    if (*ctx).strtab.data.is_null() {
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
    if (*ctx).strtab.data.is_null() {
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
    debug_assert!(!(*ctx).strtab.data.is_null());
    crate::ext_opcache_jit_ir_strtab::ir_strtab_str(&(*ctx).strtab, idx - 1)
}

#[no_mangle]
pub unsafe extern "C" fn ir_get_strl(
    ctx: *const ir_ctx,
    idx: ir_ref,
    len: *mut usize,
) -> *const c_char {
    debug_assert!(!(*ctx).strtab.data.is_null());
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
            if val.addr != 0 {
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
            } else if val.c == 0 {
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
pub unsafe extern "C" fn ir_reg_name(reg: i8, mut type_: ir_type) -> *const c_char {
    if reg >= IR_REG_NUM {
        debug_assert!(
            (reg as u8 as usize)
                < ::core::mem::size_of_val(&_ir_reg_name)
                    / ::core::mem::size_of::<*const c_char>()
        );
        return _ir_reg_name.0[reg as usize];
    }
    debug_assert!(reg >= 0 && reg < IR_REG_NUM);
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
    ir_op_flags_of(op) & IR_OP_FLAG_BB_START != 0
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
pub unsafe fn make_nop(insn: *mut ir_insn) {
    (*insn).op = IR_NOP;
    (*insn).type_ = 0;
    (*insn).inputs_count = 0;
    (*insn).op1 = IR_UNUSED;
    (*insn).op2 = IR_UNUSED;
    (*insn).op3 = IR_UNUSED;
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

unsafe fn set_optx(insn: *mut ir_insn, optx: u32) {
    (*insn).op = optx as u8;
    (*insn).type_ = (optx >> 8) as u8;
    (*insn).inputs_count = (optx >> 16) as u16;
}
unsafe fn set_val_u64(insn: *mut ir_insn, val: u64) {
    (*insn).op2 = val as u32 as ir_ref;
    (*insn).op3 = (val >> 32) as u32 as ir_ref;
}
unsafe fn base_insn(ctx: *const ir_ctx, ref_: ir_ref) -> *mut ir_insn {
    (*ctx).ir_base.offset(ref_ as isize)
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
    if !(*ctx).use_lists.is_null() {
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
    if !(*ctx).cfg_map.is_null() {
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
    make_nop(base_insn(ctx, IR_UNUSED));
    set_optx(base_insn(ctx, IR_NULL), ir_opt(IR_C_ADDR as u32, IR_ADDR as u32));
    set_val_u64(base_insn(ctx, IR_NULL), 0);
    set_optx(base_insn(ctx, IR_FALSE), ir_opt(IR_C_BOOL as u32, IR_BOOL as u32));
    set_val_u64(base_insn(ctx, IR_FALSE), 0);
    set_optx(base_insn(ctx, IR_TRUE), ir_opt(IR_C_BOOL as u32, IR_BOOL as u32));
    set_val_u64(base_insn(ctx, IR_TRUE), 1);
}

#[no_mangle]
pub unsafe extern "C" fn ir_free(ctx: *mut ir_ctx) {
    let buf = (*ctx).ir_base.offset(-((*ctx).consts_limit as isize));
    ir_mem_free(buf as *mut c_void);
    if !(*ctx).value_params.is_null() {
        ir_mem_free((*ctx).value_params as *mut c_void);
    }
    if !(*ctx).strtab.data.is_null() {
        crate::ext_opcache_jit_ir_strtab::ir_strtab_free(&mut (*ctx).strtab);
    }
    if !(*ctx).binding.is_null() {
        ir_hashtab_free((*ctx).binding);
        ir_mem_free((*ctx).binding as *mut c_void);
    }
    if !(*ctx).use_lists.is_null() {
        ir_mem_free((*ctx).use_lists as *mut c_void);
    }
    if !(*ctx).use_edges.is_null() {
        ir_mem_free((*ctx).use_edges as *mut c_void);
    }
    if !(*ctx).cfg_blocks.is_null() {
        ir_mem_free((*ctx).cfg_blocks as *mut c_void);
    }
    if !(*ctx).cfg_edges.is_null() {
        ir_mem_free((*ctx).cfg_edges as *mut c_void);
    }
    if !(*ctx).cfg_map.is_null() {
        ir_mem_free((*ctx).cfg_map as *mut c_void);
    }
    if !(*ctx).cfg_schedule.is_null() {
        ir_mem_free((*ctx).cfg_schedule as *mut c_void);
    }
    if !(*ctx).rules.is_null() {
        ir_mem_free((*ctx).rules as *mut c_void);
    }
    if !(*ctx).vregs.is_null() {
        ir_mem_free((*ctx).vregs as *mut c_void);
    }
    if !(*ctx).live_intervals.is_null() {
        ir_mem_free((*ctx).live_intervals as *mut c_void);
    }
    if !(*ctx).arena.is_null() {
        ir_arena_free((*ctx).arena);
    }
    if !(*ctx).regs.is_null() {
        ir_mem_free((*ctx).regs as *mut c_void);
        if !(*ctx).fused_regs.is_null() {
            crate::ext_opcache_jit_ir_strtab::ir_strtab_free((*ctx).fused_regs);
            ir_mem_free((*ctx).fused_regs as *mut c_void);
        }
    }
    if !(*ctx).prev_ref.is_null() {
        ir_mem_free((*ctx).prev_ref as *mut c_void);
    }
    if !(*ctx).entries.is_null() {
        ir_mem_free((*ctx).entries as *mut c_void);
    }
    if !(*ctx).osr_entry_loads.is_null() {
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
    let insn = base_insn(ctx, ref_);
    // C: IR_OPT(IR_ADDR, IR_ADDR) — op 6 is IR_C_ADDR.
    set_optx(insn, ir_opt(IR_ADDR as u32, IR_ADDR as u32));
    set_val_u64(insn, addr as u64);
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
        let insn = base_insn(ctx, ref_);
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
        return if val.u64_ != 0 { IR_TRUE } else { IR_FALSE };
    } else if type_ == IR_ADDR && val.u64_ == 0 {
        return IR_NULL;
    }
    let mut hash = ir_const_hash(val, optx) & (*ctx).const_hash_mask;
    let mut ref_ = *(*ctx).const_hash.add(hash);
    while ref_ != 0 {
        let insn = base_insn(ctx, ref_);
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
    let insn = base_insn(ctx, ref_);
    (*insn).op1 = prev; // prev_const
    set_optx(insn, optx);
    set_val_u64(insn, val.u64_);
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
pub unsafe extern "C" fn ir_const_bool(ctx: *mut ir_ctx, c: bool) -> ir_ref {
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
    if c == 0 {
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
    if c == 0 {
        return IR_NULL;
    }
    let val = ir_val { u64_: c as u64 };
    debug_assert!(proto >= 0 && proto < 0xffff);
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
    debug_assert!(proto >= 0 && proto < 0xffff);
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
    if params_count != 0 {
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
    let insn = base_insn(ctx, ref_);
    set_optx(insn, opt);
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
    debug_assert!(count >= 0 && count < 65536);
    let ref_ = (*ctx).insns_count;
    while ref_ + count / 4 >= (*ctx).insns_limit {
        ir_grow_top(ctx);
    }
    (*ctx).insns_count = ref_ + 1 + count / 4;
    let insn = base_insn(ctx, ref_);
    set_optx(insn, opt | ((count as u32) << IR_OPT_INPUTS_SHIFT));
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
    let insn = base_insn(ctx, ref_);
    ir_insn_set_op(insn, n, val);
}

#[no_mangle]
pub unsafe extern "C" fn ir_get_op(ctx: *const ir_ctx, ref_: ir_ref, n: i32) -> ir_ref {
    let insn = base_insn(ctx, ref_);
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
    debug_assert!((*base_insn(ctx, region)).op == IR_START);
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
    debug_assert!(ir_is_bb_start((*base_insn(ctx, region)).op));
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
    if (*ctx).binding.is_null() {
        (*ctx).binding =
            ir_mem_malloc(::core::mem::size_of::<ir_hashtab>()) as *mut ir_hashtab;
        ir_hashtab_init((*ctx).binding, 16);
    }
    debug_assert!(var < 0);
    if !ir_hashtab_add((*ctx).binding, def as u32, var) {
        def = ir_emit2(
            ctx,
            ir_opt(IR_COPY as u32, (*base_insn(ctx, def)).type_ as u32),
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
    let mut insn = base_insn(ctx, i);
    while i < (*ctx).insns_count {
        let flags = ir_op_flags[(*insn).op as usize];
        let n: ir_ref;
        if flags & IR_OP_FLAG_VAR_INPUTS != 0 {
            n = (*insn).inputs_count as ir_ref;
        } else {
            n = (flags & IR_OP_FLAG_EDGES_MASK) as ir_ref;
            (*insn).inputs_count = n as u16;
        }
        let mut j = n;
        let mut p = (insn as *mut ir_ref).add(1);
        while j > 0 {
            let def = *p;
            if def > 0 {
                let use_list = lists.offset(def as isize);
                edges_count += 1;
                if (*use_list).refs == 0 {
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
        if n != 0 {
            while n < 0 {
                n = -n;
                edges_count -= 1;
                *edges.add(edges_count) = *linked_lists.offset((n - 1) as isize);
                n = *linked_lists.offset(n as isize);
            }
            debug_assert!(n > 0);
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
    debug_assert!(from > 0);
    let use_list = (*ctx).use_lists.offset(from as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    let mut q = p;
    while n > 0 {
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
    debug_assert!(from > 0);
    let use_list = (*ctx).use_lists.offset(from as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while n > 0 {
        if *p == ref_ {
            (*use_list).count -= 1;
            n -= 1;
            while n > 0 {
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
    debug_assert!(ref_ > 0);
    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while n > 0 {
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
    debug_assert!(ref_ > 0);
    let use_list = (*ctx).use_lists.offset(ref_ as isize);
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while n > 0 {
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
    debug_assert!(to > 0);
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
    if (*use_list).count != 0 {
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
    if new_ref <= 0 {
        while n != 0 {
            let use_ = *p;
            debug_assert!(use_ != ref_);
            let insn = base_insn(ctx, use_);
            let j = ir_insn_find_op(insn, ref_) as i32;
            debug_assert!(j > 0);
            ir_insn_set_op(insn, j, new_ref);
            p = p.add(1);
            n -= 1;
        }
    } else {
        let mut i = 0;
        while i < n {
            let use_ = *p;
            debug_assert!(use_ != ref_);
            let insn = base_insn(ctx, use_);
            let j = ir_insn_find_op(insn, ref_) as i32;
            debug_assert!(j > 0);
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
    let insn = base_insn(ctx, ref_);
    let old_val = ir_insn_op(insn, idx as i32);
    debug_assert!(old_val != new_val);
    if new_val > 0 {
        ir_use_list_add(ctx, new_val, ref_);
    }
    ir_insn_set_op(insn, idx as i32, new_val);
    if old_val > 0 {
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
pub unsafe fn ir_array_at(a: *const ir_array, i: u32) -> ir_ref {
    debug_assert!(i < (*a).size);
    *(*a).refs.add(i as usize)
}
pub unsafe fn ir_list_init(l: *mut ir_list, size: u32) {
    ir_array_init(&mut (*l).a, size);
    (*l).len = 0;
}
pub unsafe fn ir_list_free(l: *mut ir_list) {
    ir_array_free(&mut (*l).a);
    (*l).len = 0;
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
    let mut insn1 = base_insn(ctx, addr1) as *const ir_insn;
    let mut insn2 = base_insn(ctx, addr2) as *const ir_insn;
    let (base1, off1);
    if (*insn1).op != IR_ADD {
        base1 = addr1;
        off1 = IR_UNUSED;
    } else if (*base_insn(ctx, (*insn1).op2)).op == IR_SYM
        || (*base_insn(ctx, (*insn1).op2)).op == IR_ALLOCA
        || (*base_insn(ctx, (*insn1).op2)).op == IR_VADDR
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
    } else if (*base_insn(ctx, (*insn2).op2)).op == IR_SYM
        || (*base_insn(ctx, (*insn2).op2)).op == IR_ALLOCA
        || (*base_insn(ctx, (*insn2).op2)).op == IR_VADDR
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
        if off1 == 0 {
            offset1 = 0;
        } else if ir_is_const_ref(off1)
            && !ir_is_sym_const((*base_insn(ctx, off1)).op)
        {
            offset1 = (*base_insn(ctx, off1)).val().addr;
        } else {
            return IR_MAY_ALIAS;
        }
        if off2 == 0 {
            offset2 = 0;
        } else if ir_is_const_ref(off2)
            && !ir_is_sym_const((*base_insn(ctx, off2)).op)
        {
            offset2 = (*base_insn(ctx, off2)).val().addr;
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
    insn1 = base_insn(ctx, base1) as *const ir_insn;
    insn2 = base_insn(ctx, base2) as *const ir_insn;
    while (*insn1).op == IR_ADD {
        insn1 = base_insn(ctx, (*insn1).op2) as *const ir_insn;
        if (*insn1).op == IR_SYM || (*insn1).op == IR_ALLOCA || (*insn1).op == IR_VADDR
        {
            break;
        }
        insn1 = base_insn(ctx, (*insn1).op1) as *const ir_insn;
    }
    while (*insn2).op == IR_ADD {
        insn2 = base_insn(ctx, (*insn2).op2) as *const ir_insn;
        if (*insn2).op == IR_SYM || (*insn2).op == IR_ALLOCA || (*insn2).op == IR_VADDR
        {
            break;
        }
        insn2 = base_insn(ctx, (*insn2).op1) as *const ir_insn;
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
        let insn = base_insn(ctx, ref_) as *const ir_insn;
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
            let type2 = (*base_insn(ctx, (*insn).op3)).type_ as ir_type;
            if (*insn).op2 == addr {
                if (*base_insn(ctx, (*insn).op3)).op == IR_RLOAD
                    && (modified_regset
                        & 1u32.wrapping_shl(
                            (*base_insn(ctx, (*insn).op3)).op2 as u32,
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
            let func = base_insn(ctx, (*insn).op2) as *const ir_insn;
            let func_proto: ir_ref;
            if (*func).op == IR_FUNC || (*func).op == IR_FUNC_ADDR {
                func_proto = (*func).proto() as ir_ref;
            } else if (*func).op == IR_PROTO {
                func_proto = (*func).op2;
            } else {
                break;
            }
            if func_proto == 0 {
                break;
            }
            let proto = ir_get_str(ctx, func_proto) as *const ir_proto_t;
            if (*proto).flags & (IR_CONST_FUNC | IR_PURE_FUNC) as u8 == 0 {
                break;
            }
        } else if (*insn).op == IR_MERGE
            || (*insn).op == IR_LOOP_BEGIN
            || (*insn).op == IR_VSTORE
            || ((*insn).op == IR_BEGIN && (*insn).op2 != 0)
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
        if addr > 0 && addr < ref_ { addr } else { 1 },
    )
}

pub unsafe fn ir_find_aliasing_vload_i(
    ctx: *const ir_ctx,
    mut ref_: ir_ref,
    type_: ir_type,
    var: ir_ref,
) -> ir_ref {
    while ref_ > var {
        let insn = base_insn(ctx, ref_) as *const ir_insn;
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
            let type2 = (*base_insn(ctx, (*insn).op3)).type_ as ir_type;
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
            let func = base_insn(ctx, (*insn).op2) as *const ir_insn;
            let func_proto: ir_ref;
            if (*func).op == IR_FUNC || (*func).op == IR_FUNC_ADDR {
                func_proto = (*func).proto() as ir_ref;
            } else if (*func).op == IR_PROTO {
                func_proto = (*func).op2;
            } else {
                break;
            }
            if func_proto == 0 {
                break;
            }
            let proto = ir_get_str(ctx, func_proto) as *const ir_proto_t;
            if (*proto).flags & (IR_CONST_FUNC | IR_PURE_FUNC) as u8 == 0 {
                break;
            }
        } else if (*insn).op == IR_MERGE
            || (*insn).op == IR_LOOP_BEGIN
            || (*insn).op == IR_STORE
            || ((*insn).op == IR_BEGIN && (*insn).op2 != 0)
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
    let type_ = (*base_insn(ctx, val)).type_ as ir_type;
    let mut guarded = false;
    while ref_ > limit {
        let mut insn = base_insn(ctx, ref_);
        let mut check_aliasing: Option<ir_type> = None;
        if (*insn).op == IR_STORE {
            if (*insn).op2 == addr {
                if (*base_insn(ctx, (*insn).op3)).type_ as ir_type == type_ {
                    if (*insn).op3 == val {
                        return ref_;
                    }
                    if !guarded {
                        if (*ctx).use_lists.is_null() {
                            if next != 0 {
                                (*base_insn(ctx, next)).op1 = (*insn).op1;
                            } else {
                                set_ctx_control(ctx, (*insn).op1);
                            }
                        } else {
                            let prev = (*insn).op1;
                            if next == 0 {
                                debug_assert!(
                                    (*(*ctx).use_lists.offset(ref_ as isize)).count
                                        == 1
                                );
                                next = *(*ctx).use_edges.offset(
                                    (*(*ctx).use_lists.offset(ref_ as isize)).refs
                                        as isize,
                                );
                            }
                            (*base_insn(ctx, next)).op1 = prev;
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
                        make_nop(insn);
                    }
                    break;
                } else {
                    break;
                }
            } else {
                check_aliasing =
                    Some((*base_insn(ctx, (*insn).op3)).type_ as ir_type);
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
            if (*insn).op == IR_BEGIN && (*insn).op1 != 0 && (*insn).op2 == 0 {
                ref_ = (*insn).op1;
                insn = base_insn(ctx, ref_);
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
        if addr > 0 && addr < ref_ { addr } else { 1 },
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
        let mut insn = base_insn(ctx, ref_);
        if (*insn).op == IR_VSTORE {
            if (*insn).op2 == var {
                if (*insn).op3 == val {
                    return ref_;
                }
                if !guarded {
                    if (*ctx).use_lists.is_null() {
                        if next != 0 {
                            (*base_insn(ctx, next)).op1 = (*insn).op1;
                        } else {
                            set_ctx_control(ctx, (*insn).op1);
                        }
                    } else {
                        let prev = (*insn).op1;
                        if next == 0 {
                            debug_assert!(
                                (*(*ctx).use_lists.offset(ref_ as isize)).count == 1
                            );
                            next = *(*ctx).use_edges.offset(
                                (*(*ctx).use_lists.offset(ref_ as isize)).refs
                                    as isize,
                            );
                        }
                        (*base_insn(ctx, next)).op1 = prev;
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
                    make_nop(insn);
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
            if (*insn).op == IR_BEGIN && (*insn).op1 != 0 && (*insn).op2 == 0 {
                ref_ = (*insn).op1;
                insn = base_insn(ctx, ref_);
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
        let insn = base_insn(ctx, ref_);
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
    debug_assert!((*base_insn(ctx, ctx_control(ctx))).op == IR_START);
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
        debug_assert!(ref_ != 0);
        if ir_is_bb_start((*base_insn(ctx, ref_)).op) {
            break;
        }
        ref_ = (*base_insn(ctx, ref_)).op1;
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
        (*base_insn(ctx, ctx_control(ctx))).op == IR_MERGE
            || (*base_insn(ctx, ctx_control(ctx))).op == IR_LOOP_BEGIN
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
    debug_assert!(n > 0);
    if n == 1 {
        return *inputs;
    }
    if (*ctx).flags & IR_OPT_FOLDING == 0 {
        debug_assert!(
            (*base_insn(ctx, ctx_control(ctx))).op == IR_MERGE
                || (*base_insn(ctx, ctx_control(ctx))).op == IR_LOOP_BEGIN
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
    let insn = base_insn(ctx, phi);
    debug_assert!((*insn).op == IR_PHI);
    debug_assert!(
        (*base_insn(ctx, (*insn).op1)).op == IR_MERGE
            || (*base_insn(ctx, (*insn).op1)).op == IR_LOOP_BEGIN
    );
    debug_assert!(pos > 0 && pos < (*insn).inputs_count as ir_ref);
    pos += 1;
    *(insn as *mut ir_ref).add(pos as usize) = src;
}

#[export_name = "_ir_START"]
pub unsafe extern "C" fn _ir_start(ctx: *mut ir_ctx) {
    debug_assert!(ctx_control(ctx) == 0);
    debug_assert!((*ctx).insns_count == 1);
    let ref_ = ir_emit0(ctx, IR_START as u32);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_ENTRY"]
pub unsafe extern "C" fn _ir_entry(ctx: *mut ir_ctx, src: ir_ref, num: ir_ref) {
    debug_assert!(ctx_control(ctx) == 0);
    debug_assert!(
        ir_op_flags[(*base_insn(ctx, src)).op as usize] & IR_OP_FLAG_TERMINATOR != 0
            || (*base_insn(ctx, src)).op == IR_END
            || (*base_insn(ctx, src)).op == IR_LOOP_END
    );
    let ref_ = ir_emit2(ctx, IR_ENTRY as u32, src, num);
    set_ctx_control(ctx, ref_);
}

#[export_name = "_ir_BEGIN"]
pub unsafe extern "C" fn _ir_begin(ctx: *mut ir_ctx, src: ir_ref) {
    debug_assert!(ctx_control(ctx) == 0);
    if (*ctx).flags & IR_OPT_FOLDING != 0
        && src != 0
        && src + 1 == (*ctx).insns_count
        && (*base_insn(ctx, src)).op == IR_END
    {
        let control = (*base_insn(ctx, src)).op1;
        set_ctx_control(ctx, control);
        (*ctx).insns_count -= 1;
    } else {
        let ref_ = ir_emit1(ctx, IR_BEGIN as u32, src);
        set_ctx_control(ctx, ref_);
    }
}

unsafe fn _ir_fold_condition(ctx: *const ir_ctx, mut ref_: ir_ref) -> ir_ref {
    let mut insn = base_insn(ctx, ref_) as *const ir_insn;
    if (*insn).op == IR_NE && ir_is_const_ref((*insn).op2) {
        let op2_insn = base_insn(ctx, (*insn).op2) as *const ir_insn;
        if ir_is_type_int((*op2_insn).type_) && (*op2_insn).val().u64_ == 0 {
            ref_ = (*insn).op1;
            insn = base_insn(ctx, ref_) as *const ir_insn;
            if (*insn).op == IR_ALLOCA || (*insn).op == IR_VADDR {
                return IR_TRUE;
            }
        }
    } else if (*insn).op == IR_EQ && (*insn).op2 == IR_TRUE {
        ref_ = (*insn).op1;
    } else if (*insn).op == IR_EQ && (*insn).op2 == IR_NULL {
        let op1_insn = base_insn(ctx, (*insn).op1) as *const ir_insn;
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
        let insn = base_insn(ctx, ref_) as *const ir_insn;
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
    if (*ctx).flags & IR_OPT_FOLDING == 0 {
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
            debug_assert!(if_ref != 0);
            debug_assert!((*base_insn(ctx, if_ref)).op == IR_IF);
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
    debug_assert!(n > 0);
    if n == 1 {
        _ir_begin(ctx, *inputs);
    } else {
        let control = ir_emit_n(ctx, IR_MERGE as u32, n);
        set_ctx_control(ctx, control);
        let ops = base_insn(ctx, control) as *mut ir_ref;
        while n != 0 {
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
    let insn = base_insn(ctx, merge);
    debug_assert!((*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN);
    debug_assert!(pos > 0 && pos <= (*insn).inputs_count as ir_ref);
    *(insn as *mut ir_ref).add(pos as usize) = src;
}

#[export_name = "_ir_END_LIST"]
pub unsafe extern "C" fn _ir_end_list(ctx: *mut ir_ctx, list: ir_ref) -> ir_ref {
    debug_assert!(ctx_control(ctx) != 0);
    debug_assert!(list == 0 || (*base_insn(ctx, list)).op == IR_END);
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
    debug_assert!(list == 0 || (*base_insn(ctx, list)).op == IR_END);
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
            let insn = base_insn(ctx, ref_);
            debug_assert!((*insn).op == IR_END);
            ref_ = (*insn).op2;
            n += 1;
            if ref_ == IR_UNUSED {
                break;
            }
        }
        debug_assert!(n > 0);
        if n == 1 {
            (*base_insn(ctx, list)).op2 = IR_UNUSED;
            _ir_begin(ctx, list);
        } else {
            let control = ir_emit_n(ctx, IR_MERGE as u32, n as i32);
            set_ctx_control(ctx, control);
            ref_ = list;
            while n != 0 {
                let insn = base_insn(ctx, ref_);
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
    let end = base_insn(ctx, list);
    let phi: ir_ref;
    if (*end).op2 == 0 {
        phi = (*end).op3;
        (*end).op3 = IR_UNUSED;
        _ir_begin(ctx, list);
    } else if (*end).op3 == 0 {
        _ir_merge_list(ctx, list);
        phi = IR_UNUSED;
    } else {
        let type_ = (*base_insn(ctx, (*end).op3)).type_;
        _ir_merge_list(ctx, list);
        let merge = base_insn(ctx, ctx_control(ctx));
        debug_assert!((*merge).op == IR_MERGE);
        phi = ir_emit_n(
            ctx,
            ir_opt(IR_PHI as u32, type_ as u32),
            (*merge).inputs_count as i32 + 1,
        );
        let merge = base_insn(ctx, ctx_control(ctx));
        let ops = merge as *const ir_ref;
        ir_set_op(ctx, phi, 1, ctx_control(ctx));
        let mut i = 0;
        while i < (*merge).inputs_count as i32 {
            let end = base_insn(ctx, *ops.add((i + 1) as usize));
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
        (*base_insn(ctx, 1)).op1,
    );
    set_ctx_control(ctx, ref_);
    (*base_insn(ctx, 1)).op1 = ref_;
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
        (*base_insn(ctx, val)).type_ as ir_type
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
        (*base_insn(ctx, 1)).op1,
    );
    set_ctx_control(ctx, ref_);
    (*base_insn(ctx, 1)).op1 = ref_;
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
        (*base_insn(ctx, 1)).op1,
    );
    set_ctx_control(ctx, ref_);
    (*base_insn(ctx, 1)).op1 = ref_;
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
    } else if (*ctx).flags & IR_OPT_FOLDING != 0 {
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
    } else if (*ctx).flags & IR_OPT_FOLDING != 0 {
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
    (*base_insn(ctx, snapshot)).op1 = ctx_control(ctx);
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
    let insn = base_insn(ctx, snapshot);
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
    if (*ctx).flags & IR_OPT_FOLDING != 0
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
    if (*ctx).flags & IR_OPT_FOLDING != 0 {
        if (*base_insn(ctx, addr)).op == IR_VADDR {
            _ir_vstore(ctx, (*base_insn(ctx, addr)).op1, val);
            return;
        }
        if ir_find_aliasing_store_i(
            ctx,
            ctx_control(ctx),
            addr,
            val,
            if addr > 0 { addr } else { 1 },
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
    debug_assert!(align != 0 && (align & (align - 1)) == 0 && align <= 128);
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
