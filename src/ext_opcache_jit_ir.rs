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
//! The rest of ir.c (construction/folding/alias/predicates,
//! ~2,600 of its 3,444 lines) is JIT stage 3. Nothing here is
//! called yet and nothing enables the JIT: it stays
//! degraded-disabled behind zend_jit_check_support FAILURE,
//! exactly as in round 558.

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
