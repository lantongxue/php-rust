//! Round 565 (JIT stage 7): faithful hand translation of
//! `ext/opcache/jit/ir/ir_ra.c` (4,111 lines: virtual
//! register assignment, liveness/live-range construction,
//! coalescing + operand swapping, SSA deconstruction
//! parallel-copy sequentialization, and the linear-scan
//! register allocator with interval splitting/spilling),
//! compile-wired behind the existing JIT degrade; not yet
//! called by the JIT itself. IR_BITSET_LIVENESS is not
//! defined in this build (ir_private.h:1484, commented
//! out), so the bitset liveness variant (ir_ra.c:437-961)
//! maps to nothing and the linked-list variant
//! (ir_ra.c:962-1564) is the one translated; IR_DEBUG is
//! not defined, so the IR_LOG_LSRA trace macros and the
//! IR_DEBUG_RA dumps map to nothing; #if 0 blocks map to
//! nothing; IR_ASSERT maps to debug_assert!, matching the
//! non-debug C build. x86_64 target: IR_REGSET_64BIT is 0
//! (ir_x86.h), so ir_regset is u32 and IR_REG_NUM is 32.
//!
//! ir_ra.c calls four symbols defined by the not yet
//! translated ir_emit TU (ir_get_call_conv_dsc,
//! ir_scratch_regset, ir_get_target_constraints,
//! ir_fix_stack_frame). Rather than stub them, the exact
//! dependency closure is translated here faithfully from
//! ir_emit.c / ir_emit_x86.h ahead of the ir_emit stage:
//! the x86_64 calling-convention descriptors + scratch
//! regsets, ir_call_proto, ir_get_param_reg,
//! ir_get_args_regs, ir_may_fuse_addr/imm,
//! ir_add_const_tmp_reg, ir_get_target_constraints
//! (510 lines), ir_resolve_sym_name + ir_sym_addr,
//! ir_call_used_stack, ir_preallocate_call_stack,
//! ir_fix_param_spills and ir_fix_stack_frame. The rest
//! of ir_emit (matcher, DynASM emitter) remains for the
//! next stage; no new gen-shim stubs.

#![allow(non_camel_case_types, dead_code, unused_assignments)]

use ::core::ffi::{c_char, c_int, c_void};
use php_zend_helpers::sys::{dlsym};
use php_zend_helpers::sys::{exit};

use crate::ext_opcache_jit_ir::*;

unsafe extern "C" {
    fn fprintf(stream: *mut c_void, format: *const c_char, ...) -> c_int;
    fn qsort(
        base: *mut c_void,
        nmemb: usize,
        size: usize,
        compar: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
    static mut stderr: *mut c_void;
}

// x86_64 registers (ir_x86.h:65-112).
pub type ir_reg = i8;
pub const IR_REG_RAX: i8 = 0;
pub const IR_REG_RCX: i8 = 1;
pub const IR_REG_RDX: i8 = 2;
pub const IR_REG_RBX: i8 = 3;
pub const IR_REG_RSP: i8 = 4;
pub const IR_REG_RBP: i8 = 5;
pub const IR_REG_RSI: i8 = 6;
pub const IR_REG_RDI: i8 = 7;
pub const IR_REG_R8: i8 = 8;
pub const IR_REG_R9: i8 = 9;

pub const IR_REG_R11: i8 = 11;
pub const IR_REG_R12: i8 = 12;
pub const IR_REG_R13: i8 = 13;
pub const IR_REG_R14: i8 = 14;
pub const IR_REG_R15: i8 = 15;
pub const IR_REG_XMM0: i8 = 16;
pub const IR_REG_XMM1: i8 = 17;
pub const IR_REG_XMM2: i8 = 18;
pub const IR_REG_XMM3: i8 = 19;
pub const IR_REG_XMM4: i8 = 20;
pub const IR_REG_XMM5: i8 = 21;
pub const IR_REG_XMM6: i8 = 22;
pub const IR_REG_XMM7: i8 = 23;







pub const IR_REG_XMM15: i8 = 31;
pub const IR_REG_GP_FIRST: i8 = 0;
pub const IR_REG_GP_LAST: i8 = 15;
pub const IR_REG_FP_LAST: i8 = 31;

pub const IR_REG_SET_1: i8 = 33;
pub const IR_REG_SET_2: i8 = 34;
pub const IR_REG_SET_3: i8 = 35;
pub const IR_REG_STACK_POINTER: i8 = IR_REG_RSP;
pub const IR_REG_FRAME_POINTER: i8 = IR_REG_RBP;

// Register sets (ir_private.h:1295-1377, IR_REGSET_64BIT=0).
pub type ir_regset = u32;
pub const IR_REGSET_EMPTY: ir_regset = 0;
pub fn ir_regset_of(reg: i32) -> ir_regset {
    1u32 << reg
}
pub fn ir_regset_interval(reg1: i32, reg2: i32) -> ir_regset {
    (((1u32 << (reg2 - reg1 + 1)) - 1) << reg1) as ir_regset
}
pub fn ir_regset_in(regset: ir_regset, reg: i32) -> bool {
    (regset & ir_regset_of(reg)) != 0
}
pub fn ir_regset_first(set: ir_regset) -> ir_reg {
    set.trailing_zeros() as ir_reg
}
pub fn ir_regset_pop_first(set: *mut ir_regset) -> ir_reg {
    unsafe {
    debug_assert!(*set != IR_REGSET_EMPTY);
    let reg = ir_regset_first(*set);
    *set = *set & (*set - 1);
    reg
    }
}
pub const IR_REGSET_FIXED: ir_regset = 1 << IR_REG_RSP;
pub fn ir_regset_gp() -> ir_regset {
    ir_regset_interval(IR_REG_GP_FIRST as i32, IR_REG_GP_LAST as i32) & !IR_REGSET_FIXED
}
pub fn ir_regset_fp() -> ir_regset {
    ir_regset_interval(IR_REG_FP_FIRST as i32, IR_REG_FP_LAST as i32) & !IR_REGSET_FIXED
}

// Live positions (ir_private.h:1204-1243).
pub const IR_LOAD_SUB_REF: ir_ref = 0;
pub const IR_USE_SUB_REF: ir_ref = 1;
pub const IR_DEF_SUB_REF: ir_ref = 2;
pub const IR_SAVE_SUB_REF: ir_ref = 3;
pub fn live_pos_from_ref(ref_: ir_ref) -> ir_live_pos {
    ref_ * IR_SUB_REFS_COUNT
}
pub fn load_live_pos(ref_: ir_ref) -> ir_live_pos {
    ref_ * IR_SUB_REFS_COUNT + IR_LOAD_SUB_REF
}
pub fn use_live_pos(ref_: ir_ref) -> ir_live_pos {
    ref_ * IR_SUB_REFS_COUNT + IR_USE_SUB_REF
}
pub fn def_live_pos(ref_: ir_ref) -> ir_live_pos {
    ref_ * IR_SUB_REFS_COUNT + IR_DEF_SUB_REF
}
pub fn save_live_pos(ref_: ir_ref) -> ir_live_pos {
    ref_ * IR_SUB_REFS_COUNT + IR_SAVE_SUB_REF
}
pub fn end_live_pos(ref_: ir_ref) -> ir_live_pos {
    ref_ * IR_SUB_REFS_COUNT + IR_SUB_REFS_COUNT
}
pub const IR_USE_SHOULD_BE_IN_REG: u32 = 1 << 1;
pub const IR_DEF_REUSES_OP1_REG: u32 = 1 << 2;
pub const IR_DEF_CONFLICTS_WITH_INPUT_REGS: u32 = 1 << 3;
pub const IR_EXTEND_INPUTS_TO_NEXT: u32 = 1 << 4;
pub const IR_OP1_MUST_BE_IN_REG: u32 = 1 << 8;
pub const IR_OP1_SHOULD_BE_IN_REG: u32 = 1 << 9;
pub const IR_OP2_MUST_BE_IN_REG: u32 = 1 << 10;
pub const IR_OP2_SHOULD_BE_IN_REG: u32 = 1 << 11;
pub const IR_OP3_MUST_BE_IN_REG: u32 = 1 << 12;
pub const IR_OP3_SHOULD_BE_IN_REG: u32 = 1 << 13;
pub fn ir_use_flags(def_flags: u32, op_num: i32) -> u8 {
    ((def_flags >> (6 + (core::cmp::min(op_num, 3) * 2))) & 3) as u8
}

// ir_live_interval.flags (ir_private.h:1260-1269).
pub const IR_LIVE_INTERVAL_FIXED: u16 = 1 << 0;
pub const IR_LIVE_INTERVAL_TEMP: u16 = 1 << 1;
pub const IR_LIVE_INTERVAL_HAS_HINT_REGS: u16 = 1 << 2;
pub const IR_LIVE_INTERVAL_HAS_HINT_REFS: u16 = 1 << 3;
pub const IR_LIVE_INTERVAL_MEM_PARAM: u16 = 1 << 4;
pub const IR_LIVE_INTERVAL_COALESCED: u16 = 1 << 5;
pub const IR_LIVE_INTERVAL_SPILLED: u16 = 1 << 7;
pub const IR_LIVE_INTERVAL_SPLIT_CHILD: u16 = 1 << 8;

// ctx flags / flags2 bits read here (ir.h:550-604,
// ir_private.h:1009-1042).
pub const IR_FUNCTION: u32 = 1 << 8;
pub const IR_USE_FRAME_POINTER: u32 = 1 << 11;
pub const IR_NO_STACK_COMBINE: u32 = 1 << 12;
pub const IR_HAS_VA_START: u32 = 1 << 6;
pub const IR_HAS_VA_COPY: u32 = 1 << 7;
pub const IR_HAS_VA_ARG_GP: u32 = 1 << 8;
pub const IR_HAS_VA_ARG_FP: u32 = 1 << 9;
pub const IR_16B_FRAME_ALIGNMENT: u32 = 1 << 11;
pub const IR_PREALLOCATED_STACK: u32 = 1 << 13;
pub const IR_LR_HAVE_DESSA_MOVES: u32 = 1 << 25;
pub const IR_RA_HAVE_SPLITS: u32 = 1 << 25;
pub const IR_RA_HAVE_SPILLS: u32 = 1 << 26;

// Rules flags (ir_private.h:1441-1448).
pub const IR_FUSED_REG: u32 = 1 << 28;
pub const IR_MAY_SWAP: u32 = 1 << 27;
pub const IR_MAY_REUSE: u32 = 1 << 26;

// Rule enum (ir_emit_x86.h IR_RULES, IR_FIRST_RULE =
// IR_LAST_OP = 121, so CMP_INT = 122), in macro order.
pub const IR_CMP_INT: u32 = 122;
pub const IR_CMP_FP: u32 = 123;
pub const IR_MUL_INT: u32 = 124;
pub const IR_DIV_INT: u32 = 125;
pub const IR_MOD_INT: u32 = 126;
pub const IR_TEST_INT: u32 = 127;
pub const IR_SETCC_INT: u32 = 128;
pub const IR_TESTCC_INT: u32 = 129;
pub const IR_LEA_OB: u32 = 130;
pub const IR_LEA_SI: u32 = 131;
pub const IR_LEA_SIB: u32 = 132;
pub const IR_LEA_IB: u32 = 133;
pub const IR_LEA_SI_O: u32 = 134;
pub const IR_LEA_SIB_O: u32 = 135;
pub const IR_LEA_IB_O: u32 = 136;
pub const IR_LEA_I_OB: u32 = 137;
pub const IR_LEA_OB_I: u32 = 138;
pub const IR_LEA_OB_SI: u32 = 139;
pub const IR_LEA_SI_OB: u32 = 140;
pub const IR_LEA_B_SI: u32 = 141;
pub const IR_LEA_SI_B: u32 = 142;
pub const IR_LEA_B_SI_O: u32 = 143;
pub const IR_LEA_SI_B_O: u32 = 144;
pub const IR_LEA_SYM_O: u32 = 145;
pub const IR_LEA_O_SYM: u32 = 146;
pub const IR_INC: u32 = 147;
pub const IR_DEC: u32 = 148;
pub const IR_MUL_PWR2: u32 = 149;
pub const IR_DIV_PWR2: u32 = 150;
pub const IR_MOD_PWR2: u32 = 151;
pub const IR_SDIV_PWR2: u32 = 152;
pub const IR_SMOD_PWR2: u32 = 153;
pub const IR_BOOL_NOT: u32 = 154;
pub const IR_BOOL_NOT_INT: u32 = 155;
pub const IR_ABS_INT: u32 = 156;
pub const IR_OP_INT: u32 = 157;
pub const IR_OP_FP: u32 = 158;
pub const IR_IMUL3: u32 = 159;
pub const IR_BINOP_INT: u32 = 160;
pub const IR_BINOP_SSE2: u32 = 161;
pub const IR_BINOP_AVX: u32 = 162;
pub const IR_SHIFT: u32 = 163;
pub const IR_SHIFT_CONST: u32 = 164;
pub const IR_COPY_INT: u32 = 165;
pub const IR_COPY_FP: u32 = 166;
pub const IR_CMP_AND_STORE_INT: u32 = 167;
pub const IR_CMP_AND_BRANCH_INT: u32 = 168;
pub const IR_CMP_AND_BRANCH_FP: u32 = 169;
pub const IR_TEST_AND_BRANCH_INT: u32 = 170;
pub const IR_JCC_INT: u32 = 171;
pub const IR_COND_TEST_INT: u32 = 172;
pub const IR_COND_CMP_INT: u32 = 173;
pub const IR_COND_CMP_FP: u32 = 174;
pub const IR_GUARD_CMP_INT: u32 = 175;
pub const IR_GUARD_CMP_FP: u32 = 176;
pub const IR_GUARD_TEST_INT: u32 = 177;
pub const IR_GUARD_JCC_INT: u32 = 178;
pub const IR_GUARD_OVERFLOW: u32 = 179;
pub const IR_OVERFLOW_AND_BRANCH: u32 = 180;
pub const IR_MIN_MAX_INT: u32 = 181;
pub const IR_MEM_OP_INT: u32 = 182;
pub const IR_MEM_INC: u32 = 183;
pub const IR_MEM_DEC: u32 = 184;
pub const IR_MEM_MUL_PWR2: u32 = 185;
pub const IR_MEM_DIV_PWR2: u32 = 186;
pub const IR_MEM_MOD_PWR2: u32 = 187;
pub const IR_MEM_BINOP_INT: u32 = 188;
pub const IR_MEM_SHIFT: u32 = 189;
pub const IR_MEM_SHIFT_CONST: u32 = 190;
pub const IR_REG_BINOP_INT: u32 = 191;
pub const IR_VSTORE_INT: u32 = 192;
pub const IR_VSTORE_FP: u32 = 193;
pub const IR_LOAD_INT: u32 = 194;
pub const IR_LOAD_FP: u32 = 195;
pub const IR_STORE_INT: u32 = 196;
pub const IR_STORE_FP: u32 = 197;
pub const IR_IF_INT: u32 = 198;
pub const IR_RETURN_VOID: u32 = 199;
pub const IR_RETURN_INT: u32 = 200;
pub const IR_RETURN_FP: u32 = 201;
pub const IR_BIT_COUNT: u32 = 202;
pub const IR_SSE_SQRT: u32 = 203;
pub const IR_SSE_RINT: u32 = 204;
pub const IR_SSE_FLOOR: u32 = 205;
pub const IR_SSE_CEIL: u32 = 206;
pub const IR_SSE_TRUNC: u32 = 207;
pub const IR_SSE_NEARBYINT: u32 = 208;
pub const IR_BIT_OP: u32 = 209;
pub const IR_IGOTO_DUP: u32 = 210;

pub const IR_STATIC_ALLOCA: u32 = IR_SKIPPED | IR_FUSED | IR_SIMPLE | IR_ALLOCA as u32;

pub const IR_MAX_REG_ARGS: usize = 64;

/// `typedef struct _ir_tmp_reg` (ir_private.h:1454-1462);
/// num/reg union in the first byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ir_tmp_reg {
    pub num: u8,
    pub type_: u8,
    pub start: i8,
    pub end: i8,
}
impl ir_tmp_reg {
    pub fn reg(&self) -> i8 {
        self.num as i8
    }
}
pub fn ir_tmp_reg_new(num: u8, type_: u8, start: i8, end: i8) -> ir_tmp_reg {
    ir_tmp_reg { num, type_, start, end }
}
pub fn ir_scratch_reg_new(reg: i8, start: i8, end: i8) -> ir_tmp_reg {
    ir_tmp_reg { num: reg as u8, type_: IR_VOID, start, end }
}

/// `typedef struct { ... } ir_target_constraints`
/// (ir_private.h:1464-1470).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ir_target_constraints {
    pub def_reg: i8,
    pub tmps_count: u8,
    pub hints_count: u8,
    pub tmp_regs: [ir_tmp_reg; 3],
    pub hints: [i8; IR_MAX_REG_ARGS + 3],
}
impl ir_target_constraints {
    pub fn zeroed() -> Self {
        ir_target_constraints {
            def_reg: 0,
            tmps_count: 0,
            hints_count: 0,
            tmp_regs: [ir_tmp_reg { num: 0, type_: 0, start: 0, end: 0 }; 3],
            hints: [0; IR_MAX_REG_ARGS + 3],
        }
    }
}

/// `struct _ir_call_conv_dsc` (ir_private.h:1381-1397):
/// four bool bitfields in the first byte, then the byte
/// fields, pointers and the preserved regset.
#[repr(C)]
pub struct ir_call_conv_dsc {
    pub flags: u8,
    pub shadow_store_size: u8,
    pub int_param_regs_count: u8,
    pub fp_param_regs_count: u8,
    pub int_ret_reg: i8,
    pub fp_ret_reg: i8,
    pub fp_varargs_reg: i8,
    pub scratch_reg: i8,
    pub int_param_regs: *const i8,
    pub fp_param_regs: *const i8,
    pub preserved_regs: ir_regset,
}
impl ir_call_conv_dsc {
    pub fn cleanup_stack_by_callee(&self) -> bool { self.flags & 1 != 0 }
    pub fn pass_struct_by_val(&self) -> bool { self.flags & 2 != 0 }
    pub fn sysv_varargs(&self) -> bool { self.flags & 4 != 0 }
    pub fn shadow_param_regs(&self) -> bool { self.flags & 8 != 0 }
}
unsafe impl Sync for ir_call_conv_dsc {}

/// `typedef struct _ir_reg_alloc_data`
/// (ir_private.h:1408-1414).
#[repr(C)]
pub struct ir_reg_alloc_data {
    pub cc: *const ir_call_conv_dsc,
    pub unused_slot_4: i32,
    pub unused_slot_2: i32,
    pub unused_slot_1: i32,
    pub handled: *mut *mut ir_live_interval,
}

pub type emit_copy_t = php_zend_layout::OptRustFn5<*mut ir_ctx, u8, ir_ref, ir_ref, *mut c_void, c_int>;

use crate::ext_opcache_jit_ir::base_insn as base;
fn bb_at(ctx: &ir_ctx, b: u32) -> *mut ir_block {
    (*ctx).cfg_blocks.wrapping_add(b as usize)
}
fn ival_at(mut ctx: *const ir_ctx, v: u32) -> *mut ir_live_interval {
    unsafe {
    *(*ctx).live_intervals.wrapping_add(v as usize)
    }
}
fn set_ival_at(ctx: *mut ir_ctx, v: u32, ival: *mut ir_live_interval) {
    unsafe {
    *(*ctx).live_intervals.add(v as usize) = ival;
    }
}
fn vreg_of(mut ctx: *const ir_ctx, ref_: ir_ref) -> u32 {
    unsafe {
    *(*ctx).vregs.wrapping_offset(ref_ as isize)
    }
}
fn set_vreg_of(mut ctx: *mut ir_ctx, ref_: ir_ref, v: u32) {
    unsafe {
    *(*ctx).vregs.wrapping_offset(ref_ as isize) = v;
    }
}
fn rule_of(mut ctx: *const ir_ctx, ref_: ir_ref) -> u32 {
    unsafe {
    *(*ctx).rules.wrapping_offset(ref_ as isize)
    }
}
fn ops_of(mut insn: *const ir_insn, n: i32) -> ir_ref {
    unsafe {
    *(insn as *const ir_ref).wrapping_offset(n as isize)
    }
}
fn op_flags(op: u8) -> u32 {
    ir_op_flags[op as usize]
}
/// ctx->vars (ir.h:688 union): ir_ref in the low 4 bytes
/// of the data/control/vars slot, as ctx_control.
fn ctx_vars(ctx: *const ir_ctx) -> ir_ref {
    ctx_control(ctx)
    }
fn set_ctx_vars(ctx: *mut ir_ctx, val: ir_ref) {
    set_ctx_control(ctx, val);
    }
/// ir_set_alocated_reg / ir_get_alocated_reg
/// (ir_private.h:1418-1434; spelling as in C).
fn ir_set_alocated_reg(ctx: *mut ir_ctx, ref_: ir_ref, op_num: i32, reg: i8) {
    unsafe {
    if php_zend_type_core::value_is_positive(op_num) {
        debug_assert!(op_num <= core::cmp::max(3, (*base(&*(ctx), ref_)).inputs_count as i32));
    }
    *((*ctx).regs.offset(ref_ as isize) as *mut i8).offset(op_num as isize) = reg;
    }
}
fn ir_get_alocated_reg(ctx: *const ir_ctx, ref_: ir_ref, op_num: i32) -> i8 {
    unsafe {
    debug_assert!(op_num <= core::cmp::max(3, (*base(&*(ctx), ref_)).inputs_count as i32));
    *((*ctx).regs.offset(ref_ as isize) as *const i8).offset(op_num as isize)
    }
}
/// ir_list_set (ir_private.h list helpers).
fn ir_list_set(l: *mut ir_list, i: u32, val: ir_ref) {
    unsafe {
    debug_assert!(i < (*l).len);
    *(*l).a.refs.add(i as usize) = val;
    }
}
/// ir_bitset_pop_first (ir_private.h:446-460).
fn ir_bitset_pop_first(set: ir_bitset, len: u32) -> i32 {
    unsafe {
    let mut i: u32 = 0;
    while i < len {
        let x = *set.add(i as usize);
        if php_zend_type_core::value_is_nonzero(x) {
            let bit = (IR_BITSET_BITS * i) as i32 + x.trailing_zeros() as i32;
            *set.add(i as usize) = x & (x - 1);
            return bit;
        }
        i += 1;
    }
    -1
    }
}

// ---- ir_emit dependency closure (see module doc) ----

// Calling conventions (ir_emit_x86.h:2423-2580, x86_64
// non-WIN64 branch).
const IR_REG_SCRATH_X86_64_SYSV: i8 = IR_REG_SET_1;
const IR_REG_SCRATH_X86_64_MS: i8 = IR_REG_SET_2;
const IR_REG_SCRATH_X86_64_PN: i8 = IR_REG_SET_3;

const fn regset_interval_c(reg1: i32, reg2: i32) -> ir_regset {
    (((1u32 << (reg2 - reg1 + 1)) - 1) << reg1) as ir_regset
}
const IR_REGSET_GP_C: ir_regset =
    regset_interval_c(0, 15) & !(1 << IR_REG_RSP);
const IR_REGSET_FP_C: ir_regset =
    regset_interval_c(16, 31) & !(1 << IR_REG_RSP);

/// `const ir_regset ir_scratch_regset[]`
/// (ir_emit_x86.h:2451-2462).
pub static ir_scratch_regset: [ir_regset; 4] = [
    IR_REGSET_GP_C | IR_REGSET_FP_C,
    // IR_REGSET_SCRATCH_X86_64_SYSV
    regset_interval_c(IR_REG_RAX as i32, IR_REG_RDX as i32)
        | regset_interval_c(IR_REG_RSI as i32, IR_REG_RDI as i32)
        | regset_interval_c(IR_REG_R8 as i32, IR_REG_R11 as i32)
        | IR_REGSET_FP_C,
    // IR_REGSET_SCRATCH_X86_64_WIN
    regset_interval_c(IR_REG_RAX as i32, IR_REG_RDX as i32)
        | regset_interval_c(IR_REG_R8 as i32, IR_REG_R11 as i32)
        | regset_interval_c(IR_REG_XMM0 as i32, IR_REG_XMM5 as i32),
    // IR_REGSET_SCRATCH_X86_64_PN
    (IR_REGSET_GP_C & !(1 << IR_REG_RBP)) | IR_REGSET_FP_C,
];

static IR_CALL_CONV_X86_64_MS_INT_PARAMS: [i8; 4] =
    [IR_REG_RCX, IR_REG_RDX, IR_REG_R8, IR_REG_R9];
static IR_CALL_CONV_X86_64_MS_FP_PARAMS: [i8; 4] =
    [IR_REG_XMM0, IR_REG_XMM1, IR_REG_XMM2, IR_REG_XMM3];
pub static ir_call_conv_x86_64_ms: ir_call_conv_dsc = ir_call_conv_dsc {
    flags: 0b1000, // shadow_param_regs
    shadow_store_size: 32,
    int_param_regs_count: 4,
    fp_param_regs_count: 4,
    int_ret_reg: IR_REG_RAX,
    fp_ret_reg: IR_REG_XMM0,
    fp_varargs_reg: IR_REG_NONE,
    scratch_reg: IR_REG_SCRATH_X86_64_MS,
    int_param_regs: IR_CALL_CONV_X86_64_MS_INT_PARAMS.as_ptr(),
    fp_param_regs: IR_CALL_CONV_X86_64_MS_FP_PARAMS.as_ptr(),
    preserved_regs: (1 << IR_REG_RBX)
        | (1 << IR_REG_RBP)
        | (1 << IR_REG_RSI)
        | (1 << IR_REG_RDI)
        | regset_interval_c(IR_REG_R12 as i32, IR_REG_R15 as i32)
        | regset_interval_c(IR_REG_XMM6 as i32, IR_REG_XMM15 as i32),
};

static IR_CALL_CONV_X86_64_SYSV_INT_PARAMS: [i8; 6] =
    [IR_REG_RDI, IR_REG_RSI, IR_REG_RDX, IR_REG_RCX, IR_REG_R8, IR_REG_R9];
static IR_CALL_CONV_X86_64_SYSV_FP_PARAMS: [i8; 8] = [
    IR_REG_XMM0, IR_REG_XMM1, IR_REG_XMM2, IR_REG_XMM3,
    IR_REG_XMM4, IR_REG_XMM5, IR_REG_XMM6, IR_REG_XMM7,
];
pub static ir_call_conv_x86_64_sysv: ir_call_conv_dsc = ir_call_conv_dsc {
    flags: 0b0110, // pass_struct_by_val | sysv_varargs
    shadow_store_size: 0,
    int_param_regs_count: 6,
    fp_param_regs_count: 8,
    int_ret_reg: IR_REG_RAX,
    fp_ret_reg: IR_REG_XMM0,
    fp_varargs_reg: IR_REG_RAX,
    scratch_reg: IR_REG_SCRATH_X86_64_SYSV,
    int_param_regs: IR_CALL_CONV_X86_64_SYSV_INT_PARAMS.as_ptr(),
    fp_param_regs: IR_CALL_CONV_X86_64_SYSV_FP_PARAMS.as_ptr(),
    preserved_regs: (1 << IR_REG_RBX)
        | (1 << IR_REG_RBP)
        | regset_interval_c(IR_REG_R12 as i32, IR_REG_R15 as i32),
};

static IR_CALL_CONV_X86_64_PN_INT_PARAMS: [i8; 12] = [
    IR_REG_R12, IR_REG_R13, IR_REG_R14, IR_REG_R15,
    IR_REG_RDI, IR_REG_RSI, IR_REG_RDX, IR_REG_RCX, IR_REG_R8, IR_REG_R9,
    IR_REG_R11, IR_REG_RAX,
];
static IR_CALL_CONV_X86_64_PN_FP_PARAMS: [i8; 8] = [
    IR_REG_XMM0, IR_REG_XMM1, IR_REG_XMM2, IR_REG_XMM3,
    IR_REG_XMM4, IR_REG_XMM5, IR_REG_XMM6, IR_REG_XMM7,
];
pub static ir_call_conv_x86_64_preserve_none: ir_call_conv_dsc = ir_call_conv_dsc {
    flags: 0b0110, // pass_struct_by_val | sysv_varargs
    shadow_store_size: 0,
    int_param_regs_count: 12,
    fp_param_regs_count: 8,
    int_ret_reg: IR_REG_RAX,
    fp_ret_reg: IR_REG_XMM0,
    fp_varargs_reg: IR_REG_RAX,
    scratch_reg: IR_REG_SCRATH_X86_64_PN,
    int_param_regs: IR_CALL_CONV_X86_64_PN_INT_PARAMS.as_ptr(),
    fp_param_regs: IR_CALL_CONV_X86_64_PN_FP_PARAMS.as_ptr(),
    preserved_regs: 1 << IR_REG_RBP,
};

/// ir_get_call_conv_dsc (ir_emit.c:988-1015, x86_64).
pub fn ir_get_call_conv_dsc(flags: u32) -> *const ir_call_conv_dsc {
    match flags & IR_CALL_CONV_MASK {
        IR_CC_DEFAULT => return &ir_call_conv_x86_64_sysv,
        IR_CC_FASTCALL => return &ir_call_conv_x86_64_sysv,
        IR_CC_PRESERVE_NONE => return &ir_call_conv_x86_64_preserve_none,
        IR_CC_X86_64_SYSV => return &ir_call_conv_x86_64_sysv,
        IR_CC_X86_64_MS => return &ir_call_conv_x86_64_ms,
        _ => {}
    }
    debug_assert!(
        (flags & IR_CALL_CONV_MASK) == IR_CC_DEFAULT
            || (flags & IR_CALL_CONV_MASK) == IR_CC_BUILTIN
    );
    &ir_call_conv_x86_64_sysv
}

/// ir_call_proto (ir_emit.c:66-84).
pub fn ir_call_proto(
    ctx: *const ir_ctx,
    insn: *const ir_insn,
) -> *const ir_proto_t {
    unsafe {
    if ir_is_const_ref((*insn).op2) {
        let func = base(&*(ctx), (*insn).op2);
        if (*func).op == IR_FUNC || (*func).op == IR_FUNC_ADDR {
            if php_zend_type_core::value_is_nonzero((*func).proto()) {
                return ir_get_str(ctx, (*func).proto() as ir_ref) as *const ir_proto_t;
            }
        }
    } else if (*base(&*(ctx), (*insn).op2)).op == IR_PROTO {
        return ir_get_str(ctx, (*base(&*(ctx), (*insn).op2)).op2) as *const ir_proto_t;
    }
    core::ptr::null()
    }
}

/// ir_rule (ir_emit.c:86-90).
fn ir_rule(ctx: *const ir_ctx, ref_: ir_ref) -> u32 {
    debug_assert!(!ir_is_const_ref(ref_));
    rule_of(ctx, ref_)
    }

/// ir_get_param_reg (ir_emit.c:98-147).
pub fn ir_get_param_reg(ctx: *const ir_ctx, ref_: ir_ref) -> ir_reg {
    unsafe {
    let use_list = (*ctx).use_lists.add(1);
    let mut int_param: i32 = 0;
    let mut fp_param: i32 = 0;
    let cc = ir_get_call_conv_dsc((*ctx).flags);
    let mut i = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(i) {
        let use_ = *p;
        let insn = base(&*(ctx), use_);
        if (*insn).op == IR_PARAM {
            if ir_is_type_int((*insn).type_) {
                if use_ == ref_ {
                    if php_zend_type_core::ptr_is_present((*ctx).value_params.is_null())
                        && (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).align != 0
                        && (*cc).pass_struct_by_val()
                    {
                        return IR_REG_NONE;
                    } else if int_param < (*cc).int_param_regs_count as i32 {
                        return *(*cc).int_param_regs.offset(int_param as isize);
                    } else {
                        return IR_REG_NONE;
                    }
                } else if php_zend_type_core::ptr_is_present((*ctx).value_params.is_null())
                    && (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).align != 0
                    && (*cc).pass_struct_by_val()
                {
                    p = p.add(1);
                    i -= 1;
                    continue;
                }
                int_param += 1;
                if (*cc).shadow_param_regs() {
                    fp_param += 1;
                }
            } else {
                debug_assert!(ir_is_type_fp((*insn).type_));
                if use_ == ref_ {
                    if fp_param < (*cc).fp_param_regs_count as i32 {
                        return *(*cc).fp_param_regs.offset(fp_param as isize);
                    } else {
                        return IR_REG_NONE;
                    }
                }
                fp_param += 1;
                if (*cc).shadow_param_regs() {
                    int_param += 1;
                }
            }
        }
        p = p.add(1);
        i -= 1;
    }
    IR_REG_NONE
    }
}

/// ir_get_args_regs (ir_emit.c:149-187).
fn ir_get_args_regs(
    ctx: *const ir_ctx,
    insn: *const ir_insn,
    cc: *const ir_call_conv_dsc,
    regs: *mut i8,
) -> c_int {
    unsafe {
    let mut int_param: i32 = 0;
    let mut fp_param: i32 = 0;
    let mut count: c_int = 0;
    let mut n = (*insn).inputs_count as i32;
    n = core::cmp::min(n, IR_MAX_REG_ARGS as i32 + 2);
    let mut j = 3;
    while j <= n {
        let arg = base(&*(ctx), ops_of(insn, j));
        let type_ = (*arg).type_;
        if ir_is_type_int(type_) {
            if int_param < (*cc).int_param_regs_count as i32 && (*arg).op != IR_ARGVAL {
                *regs.offset(j as isize) = *(*cc).int_param_regs.offset(int_param as isize);
                count = j + 1;
                int_param += 1;
                if (*cc).shadow_param_regs() {
                    fp_param += 1;
                }
            } else {
                *regs.offset(j as isize) = IR_REG_NONE;
            }
        } else {
            debug_assert!(ir_is_type_fp(type_));
            if fp_param < (*cc).fp_param_regs_count as i32 {
                *regs.offset(j as isize) = *(*cc).fp_param_regs.offset(fp_param as isize);
                count = j + 1;
                fp_param += 1;
                if (*cc).shadow_param_regs() {
                    int_param += 1;
                }
            } else {
                *regs.offset(j as isize) = IR_REG_NONE;
            }
        }
        j += 1;
    }
    count
    }
}

/// ir_resolve_sym_name (ir_emit.c:204-216, non-WIN32).
pub fn ir_resolve_sym_name(name: *const c_char) -> *mut c_void {
    unsafe {
    dlsym(core::ptr::null_mut(), name)
    }
}

/// struct _ir_loader layout (ir.h:919-938) for the
/// resolve_sym_name slot; the rest stays opaque.
#[repr(C)]
struct ir_loader_layout {
    default_func_flags: u32,
    _pad: u32,
    _fns: [*mut c_void; 12],
    resolve_sym_name:
        php_zend_layout::OptRustFn3<*mut c_void, *const c_char, u32, *mut c_void>,
}
pub const IR_RESOLVE_SYM_SILENT: u32 = 1 << 1;

/// ir_sym_addr (ir_emit.c:255-261, x86/x64).
fn ir_sym_addr(ctx: *mut ir_ctx, addr_insn: *const ir_insn) -> *mut c_void {
    unsafe {
    let name = ir_get_str(ctx, (*addr_insn).val().name);
    if php_zend_type_core::ptr_is_present((*ctx).loader.is_null()) {
        let loader = (*ctx).loader as *mut ir_loader_layout;
        if let Some(resolve) = (*loader).resolve_sym_name {
            return resolve(loader as *mut c_void, name, IR_RESOLVE_SYM_SILENT);
        }
    }
    ir_resolve_sym_name(name)
    }
}

fn ir_is_signed_32bit(val: i64) -> bool {
    val <= 0x7fffffff && val >= -2147483648
}

/// ir_may_fuse_addr (ir_emit_x86.h:2688-2701).
pub fn ir_may_fuse_addr(ctx: *mut ir_ctx, addr_insn: *const ir_insn) -> bool {
    unsafe {
    if (*addr_insn).op == IR_LABEL {
        false
    } else if ir_is_sym_const((*addr_insn).op) {
        let addr = ir_sym_addr(ctx, addr_insn);
        if php_zend_type_core::ptr_is_absent(addr.is_null()) {
            return false;
        }
        ir_is_signed_32bit(addr as i64)
    } else {
        ir_is_signed_32bit((*addr_insn).val().i64_)
    }
    }
}

/// ir_may_fuse_imm (ir_emit_x86.h:2704-2712).
pub fn ir_may_fuse_imm(ctx: *mut ir_ctx, val_insn: *const ir_insn) -> bool {
    unsafe {
    if (*val_insn).type_ == IR_ADDR {
        ir_may_fuse_addr(ctx, val_insn)
    } else {
        ir_type_size[(*val_insn).type_ as usize] <= 4
            || ir_is_signed_32bit((*val_insn).val().i64_)
    }
    }
}

/// ir_add_const_tmp_reg (ir_emit_x86.h:2714-2724).
fn ir_add_const_tmp_reg(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    num: u32,
    mut n: c_int,
    constraints: *mut ir_target_constraints,
) -> c_int {
    unsafe {
    debug_assert!(ir_is_const_ref(ref_));
    let val_insn = base(&*(ctx), ref_);
    if !ir_may_fuse_imm(ctx, val_insn) {
        (*constraints).tmp_regs[n as usize] =
            ir_tmp_reg_new(num as u8, (*val_insn).type_, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
        n += 1;
    }
    n
    }
}

/// The op2_const tail of ir_get_target_constraints
/// (ir_emit_x86.h:2810-2822), shared by DIV_INT/MOD_INT
/// (goto) and MIN_MAX_INT (fallthrough). Note the C
/// quirk: the STATIC_ALLOCA arm sets n = 1, not n++.
fn target_constraints_op2_const(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    mut n: c_int,
    constraints: *mut ir_target_constraints,
) -> c_int {
    unsafe {
    let insn = base(&*(ctx), ref_);
    if ir_is_const_ref((*insn).op2) {
        if (*insn).op1 != (*insn).op2 {
            (*constraints).tmp_regs[n as usize] = ir_tmp_reg_new(
                2,
                (*insn).type_,
                IR_LOAD_SUB_REF as i8,
                IR_DEF_SUB_REF as i8,
            );
            n += 1;
        }
    } else if ir_rule(ctx, (*insn).op2) == IR_STATIC_ALLOCA {
        (*constraints).tmp_regs[n as usize] =
            ir_tmp_reg_new(2, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
        n = 1;
    }
    n
    }
}

/// ir_get_target_constraints (ir_emit_x86.h:2726-3234).
/// The switch is on rule & IR_RULE_MASK, mixing rule
/// values (>= IR_LAST_OP) with op values for simple insns
/// whose rule is the op itself.
pub fn ir_get_target_constraints(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    constraints: *mut ir_target_constraints,
) -> c_int {
    unsafe {
    let rule = ir_rule(ctx, ref_);
    let mut n: c_int = 0;
    let mut flags: u32 =
        IR_USE_MUST_BE_IN_REG | IR_OP1_MUST_BE_IN_REG | IR_OP2_MUST_BE_IN_REG | IR_OP3_MUST_BE_IN_REG;
    (*constraints).def_reg = IR_REG_NONE;
    (*constraints).hints_count = 0;
    match rule & IR_RULE_MASK {
        x if x == IR_BINOP_INT => {
            let insn = base(&*(ctx), ref_);
            if php_zend_type_core::flags_any_set(rule, IR_FUSED) {
                if (*base(&*(ctx), (*insn).op1)).op == IR_RLOAD {
                    flags = IR_OP1_MUST_BE_IN_REG | IR_OP2_SHOULD_BE_IN_REG;
                } else {
                    flags = IR_OP2_MUST_BE_IN_REG;
                }
            } else {
                flags = IR_DEF_REUSES_OP1_REG
                    | IR_USE_MUST_BE_IN_REG
                    | IR_OP1_SHOULD_BE_IN_REG
                    | IR_OP2_SHOULD_BE_IN_REG;
            }
            if ir_is_const_ref((*insn).op2) {
                if (*insn).op1 != (*insn).op2 {
                    n = ir_add_const_tmp_reg(ctx, (*insn).op2, 2, n, constraints);
                }
            } else if ir_rule(ctx, (*insn).op2) == IR_STATIC_ALLOCA {
                (*constraints).tmp_regs[n as usize] =
                    ir_tmp_reg_new(2, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
                n += 1;
            }
        }
        x if x == IR_IMUL3 => {
            flags = IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
        }
        x if x == IR_SHIFT => {
            if php_zend_type_core::flags_any_set(rule, IR_FUSED) {
                flags = IR_OP2_MUST_BE_IN_REG;
            } else {
                flags = IR_DEF_REUSES_OP1_REG
                    | IR_DEF_CONFLICTS_WITH_INPUT_REGS
                    | IR_USE_MUST_BE_IN_REG
                    | IR_OP1_SHOULD_BE_IN_REG
                    | IR_OP2_SHOULD_BE_IN_REG;
            }
            (*constraints).hints[1] = IR_REG_NONE;
            (*constraints).hints[2] = IR_REG_RCX;
            (*constraints).hints_count = 3;
            (*constraints).tmp_regs[0] =
                ir_scratch_reg_new(IR_REG_RCX, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
            n = 1;
        }
        x if x == IR_MUL_INT => {
            (*constraints).def_reg = IR_REG_RAX;
            (*constraints).hints[1] = IR_REG_RAX;
            (*constraints).hints_count = 2;
            flags = IR_USE_SHOULD_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG | IR_OP2_SHOULD_BE_IN_REG;
            (*constraints).tmp_regs[0] =
                ir_scratch_reg_new(IR_REG_RDX, IR_USE_SUB_REF as i8, IR_DEF_SUB_REF as i8);
            (*constraints).tmp_regs[1] =
                ir_scratch_reg_new(IR_REG_RAX, IR_LOAD_SUB_REF as i8, IR_SAVE_SUB_REF as i8);
            n = 2;
        }
        x if x == IR_DIV_INT => {
            (*constraints).def_reg = IR_REG_RAX;
            (*constraints).hints[1] = IR_REG_RAX;
            (*constraints).hints_count = 2;
            flags = IR_USE_SHOULD_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG | IR_OP2_SHOULD_BE_IN_REG;
            (*constraints).tmp_regs[0] =
                ir_scratch_reg_new(IR_REG_RDX, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
            (*constraints).tmp_regs[1] =
                ir_scratch_reg_new(IR_REG_RAX, IR_LOAD_SUB_REF as i8, IR_SAVE_SUB_REF as i8);
            n = 2;
            n = target_constraints_op2_const(ctx, ref_, n, constraints);
        }
        x if x == IR_MOD_INT => {
            (*constraints).def_reg = IR_REG_RDX;
            (*constraints).hints[1] = IR_REG_RAX;
            (*constraints).hints_count = 2;
            flags = IR_USE_SHOULD_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG | IR_OP2_SHOULD_BE_IN_REG;
            (*constraints).tmp_regs[0] =
                ir_scratch_reg_new(IR_REG_RAX, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
            (*constraints).tmp_regs[1] =
                ir_scratch_reg_new(IR_REG_RDX, IR_LOAD_SUB_REF as i8, IR_SAVE_SUB_REF as i8);
            n = 2;
            n = target_constraints_op2_const(ctx, ref_, n, constraints);
        }
        x if x == IR_MIN_MAX_INT => {
            flags = IR_DEF_REUSES_OP1_REG
                | IR_USE_MUST_BE_IN_REG
                | IR_OP1_SHOULD_BE_IN_REG
                | IR_OP2_SHOULD_BE_IN_REG;
            n = target_constraints_op2_const(ctx, ref_, n, constraints);
        }
        x if x == IR_CMP_INT || x == IR_TEST_INT => {
            let insn = base(&*(ctx), ref_);
            flags = IR_USE_MUST_BE_IN_REG | IR_OP1_MUST_BE_IN_REG | IR_OP2_SHOULD_BE_IN_REG;
            if ir_is_const_ref((*insn).op1) {
                let val_insn = base(&*(ctx), (*insn).op1);
                (*constraints).tmp_regs[0] = ir_tmp_reg_new(
                    1,
                    (*val_insn).type_,
                    IR_LOAD_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n = 1;
            } else if ir_rule(ctx, (*insn).op1) == IR_STATIC_ALLOCA {
                (*constraints).tmp_regs[0] =
                    ir_tmp_reg_new(1, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
                n = 1;
            } else if php_zend_type_core::flags_any_set(ir_rule(ctx, (*insn).op1), IR_FUSED) {
                flags = IR_USE_MUST_BE_IN_REG | IR_OP2_MUST_BE_IN_REG;
            }
            if ir_is_const_ref((*insn).op2) {
                if (*insn).op1 != (*insn).op2 {
                    flags = IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
                    n = ir_add_const_tmp_reg(ctx, (*insn).op2, 2, n, constraints);
                }
            } else if ir_rule(ctx, (*insn).op2) == IR_STATIC_ALLOCA {
                (*constraints).tmp_regs[n as usize] =
                    ir_tmp_reg_new(2, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
                n += 1;
            }
        }
        x if x == IR_CMP_FP => {
            let insn = base(&*(ctx), ref_);
            if php_zend_type_core::flags_are_clear(rule, IR_FUSED) {
                (*constraints).tmp_regs[0] =
                    ir_tmp_reg_new(3, IR_BOOL, IR_DEF_SUB_REF as i8, IR_SAVE_SUB_REF as i8);
                n = 1;
            }
            flags = IR_USE_MUST_BE_IN_REG | IR_OP1_MUST_BE_IN_REG | IR_OP2_SHOULD_BE_IN_REG;
            if ir_is_const_ref((*insn).op1) {
                let val_insn = base(&*(ctx), (*insn).op1);
                (*constraints).tmp_regs[n as usize] = ir_tmp_reg_new(
                    1,
                    (*val_insn).type_,
                    IR_LOAD_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n += 1;
            }
        }
        x if x == IR_BINOP_AVX => {
            flags = IR_USE_MUST_BE_IN_REG | IR_OP1_MUST_BE_IN_REG | IR_OP2_SHOULD_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op1) {
                (*constraints).tmp_regs[0] = ir_tmp_reg_new(
                    1,
                    (*insn).type_,
                    IR_LOAD_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n = 1;
            }
        }
        x if x == IR_COND as u32 || x == IR_COND_CMP_INT || x == IR_COND_TEST_INT => {
            let insn = base(&*(ctx), ref_);
            if x == IR_COND as u32 && !ir_is_type_int((*base(&*(ctx), (*insn).op1)).type_) {
                flags = IR_USE_MUST_BE_IN_REG
                    | IR_OP1_MUST_BE_IN_REG
                    | IR_OP2_SHOULD_BE_IN_REG
                    | IR_OP3_SHOULD_BE_IN_REG;
            } else if ir_is_type_int((*insn).type_) {
                if ir_is_const_ref((*insn).op3)
                    || ir_rule(ctx, (*insn).op3) == IR_STATIC_ALLOCA
                {
                    flags = IR_USE_MUST_BE_IN_REG
                        | IR_OP1_SHOULD_BE_IN_REG
                        | IR_OP2_MUST_BE_IN_REG
                        | IR_OP3_MUST_BE_IN_REG;
                    (*constraints).tmp_regs[0] = ir_tmp_reg_new(
                        3,
                        (*insn).type_,
                        IR_LOAD_SUB_REF as i8,
                        IR_SAVE_SUB_REF as i8,
                    );
                    n = 1;
                } else if ir_is_const_ref((*insn).op2)
                    || ir_rule(ctx, (*insn).op2) == IR_STATIC_ALLOCA
                {
                    flags = IR_USE_MUST_BE_IN_REG
                        | IR_OP1_SHOULD_BE_IN_REG
                        | IR_OP2_MUST_BE_IN_REG
                        | IR_OP3_MUST_BE_IN_REG;
                    (*constraints).tmp_regs[0] = ir_tmp_reg_new(
                        2,
                        (*insn).type_,
                        IR_LOAD_SUB_REF as i8,
                        IR_SAVE_SUB_REF as i8,
                    );
                    n = 1;
                } else {
                    flags = IR_USE_MUST_BE_IN_REG
                        | IR_OP1_SHOULD_BE_IN_REG
                        | IR_OP2_MUST_BE_IN_REG
                        | IR_OP3_MUST_BE_IN_REG;
                }
            } else {
                flags = IR_USE_MUST_BE_IN_REG
                    | IR_OP1_MUST_BE_IN_REG
                    | IR_OP2_SHOULD_BE_IN_REG
                    | IR_OP3_SHOULD_BE_IN_REG;
            }
        }
        x if x == IR_COND_CMP_FP => {
            flags = IR_USE_MUST_BE_IN_REG
                | IR_OP1_MUST_BE_IN_REG
                | IR_OP2_SHOULD_BE_IN_REG
                | IR_OP3_SHOULD_BE_IN_REG;
        }
        x if x == IR_VSTORE_INT => {
            flags = IR_OP3_MUST_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op3) {
                n = ir_add_const_tmp_reg(ctx, (*insn).op3, 3, n, constraints);
            } else if ir_rule(ctx, (*insn).op3) == IR_STATIC_ALLOCA {
                (*constraints).tmp_regs[n as usize] =
                    ir_tmp_reg_new(3, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
                n += 1;
            }
        }
        x if x == IR_STORE_INT => {
            flags = IR_OP2_MUST_BE_IN_REG | IR_OP3_MUST_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op2) {
                n = ir_add_const_tmp_reg(ctx, (*insn).op2, 2, n, constraints);
            }
            if ir_is_const_ref((*insn).op3) {
                n = ir_add_const_tmp_reg(ctx, (*insn).op3, 3, n, constraints);
            } else if ir_rule(ctx, (*insn).op3) == IR_STATIC_ALLOCA {
                (*constraints).tmp_regs[n as usize] =
                    ir_tmp_reg_new(3, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
                n += 1;
            }
        }
        x if x == IR_VSTORE_FP => {
            flags = IR_OP3_MUST_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op3) {
                let val_insn = base(&*(ctx), (*insn).op3);
                (*constraints).tmp_regs[0] = ir_tmp_reg_new(
                    3,
                    (*val_insn).type_,
                    IR_LOAD_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n = 1;
            }
        }
        x if x == IR_LOAD_FP
            || x == IR_LOAD_INT
            || x == IR_MEM_OP_INT
            || x == IR_MEM_INC
            || x == IR_MEM_DEC
            || x == IR_MEM_MUL_PWR2
            || x == IR_MEM_DIV_PWR2
            || x == IR_MEM_MOD_PWR2
            || x == IR_MEM_BINOP_INT
            || x == IR_MEM_SHIFT
            || x == IR_MEM_SHIFT_CONST
            || x == IR_CMP_AND_STORE_INT =>
        {
            flags = IR_USE_MUST_BE_IN_REG | IR_OP2_MUST_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op2) {
                n = ir_add_const_tmp_reg(ctx, (*insn).op2, 2, n, constraints);
            }
        }
        x if x == IR_STORE_FP => {
            flags = IR_OP2_MUST_BE_IN_REG | IR_OP3_MUST_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op2) {
                n = ir_add_const_tmp_reg(ctx, (*insn).op2, 2, n, constraints);
            }
            if ir_is_const_ref((*insn).op3) {
                let val_insn = base(&*(ctx), (*insn).op3);
                (*constraints).tmp_regs[n as usize] = ir_tmp_reg_new(
                    3,
                    (*val_insn).type_,
                    IR_LOAD_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n += 1;
            }
        }
        x if x == IR_SWITCH as u32 => {
            flags = IR_OP2_MUST_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op2) {
                let val_insn = base(&*(ctx), (*insn).op2);
                (*constraints).tmp_regs[0] = ir_tmp_reg_new(
                    2,
                    (*val_insn).type_,
                    IR_LOAD_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n = 1;
            }
            (*constraints).tmp_regs[n as usize] =
                ir_tmp_reg_new(3, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
            n += 1;
        }
        x if x == IR_ARGVAL as u32 => {
            (*constraints).tmp_regs[0] = ir_scratch_reg_new(
                IR_REG_RSI,
                (IR_DEF_SUB_REF - IR_SUB_REFS_COUNT) as i8,
                IR_USE_SUB_REF as i8,
            );
            (*constraints).tmp_regs[1] = ir_scratch_reg_new(
                IR_REG_RDI,
                (IR_DEF_SUB_REF - IR_SUB_REFS_COUNT) as i8,
                IR_USE_SUB_REF as i8,
            );
            (*constraints).tmp_regs[2] = ir_scratch_reg_new(
                IR_REG_RCX,
                (IR_DEF_SUB_REF - IR_SUB_REFS_COUNT) as i8,
                IR_USE_SUB_REF as i8,
            );
            n = 3;
        }
        x if x == IR_CALL as u32 || x == IR_TAILCALL as u32 => {
            let insn = base(&*(ctx), ref_);
            let proto = ir_call_proto(ctx, insn);
            let cc = ir_get_call_conv_dsc(if php_zend_type_core::ptr_is_present(proto.is_null()) {
                (*proto).flags as u32
            } else {
                IR_CC_DEFAULT
            });
            if x == IR_CALL as u32 {
                if (*insn).type_ != IR_VOID {
                    if ir_is_type_int((*insn).type_) {
                        (*constraints).def_reg = (*cc).int_ret_reg;
                    } else {
                        debug_assert!(ir_is_type_fp((*insn).type_));
                        (*constraints).def_reg = (*cc).fp_ret_reg;
                    }
                }
                (*constraints).tmp_regs[0] = ir_scratch_reg_new(
                    (*cc).scratch_reg,
                    IR_USE_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n = 1;
            }
            if !ir_is_const_ref((*insn).op2)
                && php_zend_type_core::ptr_is_present(proto.is_null())
                && ((*proto).flags as u32 & IR_VARARG_FUNC) != 0
                && (*cc).fp_varargs_reg != IR_REG_NONE
            {
                (*constraints).tmp_regs[n as usize] = ir_scratch_reg_new(
                    (*cc).fp_varargs_reg,
                    IR_LOAD_SUB_REF as i8,
                    IR_USE_SUB_REF as i8,
                );
                n += 1;
            }
            if (*insn).inputs_count > 2 {
                // get_arg_hints (ir_emit_x86.h:3009-3019)
                (*constraints).hints[2] = IR_REG_NONE;
                (*constraints).hints_count =
                    ir_get_args_regs(ctx, insn, cc, (*constraints).hints.as_mut_ptr()) as u8;
                if !ir_is_const_ref((*insn).op2) {
                    (*constraints).tmp_regs[n as usize] =
                        ir_tmp_reg_new(1, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_USE_SUB_REF as i8);
                    n += 1;
                }
            }
            flags = IR_USE_SHOULD_BE_IN_REG | IR_OP2_SHOULD_BE_IN_REG | IR_OP3_SHOULD_BE_IN_REG;
        }
        x if x == IR_BINOP_SSE2 => {
            flags = IR_DEF_REUSES_OP1_REG
                | IR_USE_MUST_BE_IN_REG
                | IR_OP1_SHOULD_BE_IN_REG
                | IR_OP2_SHOULD_BE_IN_REG;
        }
        x if x == IR_SHIFT_CONST
            || x == IR_INC
            || x == IR_DEC
            || x == IR_MUL_PWR2
            || x == IR_DIV_PWR2
            || x == IR_OP_INT
            || x == IR_OP_FP
            || x == IR_BIT_OP =>
        {
            flags = IR_DEF_REUSES_OP1_REG | IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
        }
        x if x == IR_MOD_PWR2 => {
            flags = IR_DEF_REUSES_OP1_REG | IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_type_size[(*insn).type_ as usize] == 8 {
                let offset = (*base(&*(ctx), (*insn).op2)).val().u64_.wrapping_sub(1) as i64;
                if !ir_is_signed_32bit(offset) {
                    (*constraints).tmp_regs[n as usize] = ir_tmp_reg_new(
                        2,
                        (*insn).type_,
                        IR_LOAD_SUB_REF as i8,
                        IR_DEF_SUB_REF as i8,
                    );
                    n += 1;
                }
            }
        }
        x if x == IR_SMOD_PWR2 => {
            flags = IR_DEF_REUSES_OP1_REG | IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_type_size[(*insn).type_ as usize] == 8 {
                let offset = (*base(&*(ctx), (*insn).op2)).val().u64_.wrapping_sub(1) as i64;
                if !ir_is_signed_32bit(offset) {
                    (*constraints).tmp_regs[n as usize] = ir_tmp_reg_new(
                        2,
                        (*insn).type_,
                        IR_LOAD_SUB_REF as i8,
                        IR_DEF_SUB_REF as i8,
                    );
                    n += 1;
                }
            }
            (*constraints).tmp_regs[n as usize] = ir_tmp_reg_new(
                3,
                (*insn).type_,
                IR_USE_SUB_REF as i8,
                IR_SAVE_SUB_REF as i8,
            );
            n += 1;
        }
        x if x == IR_SDIV_PWR2 => {
            flags = IR_DEF_CONFLICTS_WITH_INPUT_REGS
                | IR_USE_MUST_BE_IN_REG
                | IR_OP1_MUST_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_type_size[(*insn).type_ as usize] == 8 {
                let offset = (*base(&*(ctx), (*insn).op2)).val().u64_.wrapping_sub(1) as i64;
                if !ir_is_signed_32bit(offset) {
                    (*constraints).tmp_regs[n as usize] = ir_tmp_reg_new(
                        2,
                        (*insn).type_,
                        IR_LOAD_SUB_REF as i8,
                        IR_DEF_SUB_REF as i8,
                    );
                    n += 1;
                }
            }
        }
        x if x == IR_BIT_COUNT => {
            let insn = base(&*(ctx), ref_);
            if ir_type_size[(*insn).type_ as usize] == 1 {
                flags = IR_USE_MUST_BE_IN_REG | IR_OP1_MUST_BE_IN_REG;
            } else {
                flags = IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
            }
            if ir_is_const_ref((*insn).op1) {
                (*constraints).tmp_regs[0] = ir_tmp_reg_new(
                    1,
                    (*insn).type_,
                    IR_LOAD_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n = 1;
            }
        }
        x if x == IR_CTPOP as u32 => {
            flags = IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            (*constraints).tmp_regs[0] = ir_tmp_reg_new(
                2,
                (*insn).type_,
                IR_USE_SUB_REF as i8,
                IR_SAVE_SUB_REF as i8,
            );
            n = 1;
            if ir_type_size[(*insn).type_ as usize] == 8 {
                (*constraints).tmp_regs[1] = ir_tmp_reg_new(
                    3,
                    (*insn).type_,
                    IR_USE_SUB_REF as i8,
                    IR_SAVE_SUB_REF as i8,
                );
                n = 2;
            }
        }
        x if x == IR_COPY_INT
            || x == IR_COPY_FP
            || x == IR_SEXT as u32
            || x == IR_ZEXT as u32
            || x == IR_TRUNC as u32
            || x == IR_PROTO as u32
            || x == IR_FP2FP as u32 =>
        {
            flags = IR_DEF_REUSES_OP1_REG | IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
        }
        x if x == IR_BITCAST as u32 => {
            let insn = base(&*(ctx), ref_);
            if ir_is_type_int((*insn).type_)
                && ir_is_type_int((*base(&*(ctx), (*insn).op1)).type_)
            {
                flags = IR_DEF_REUSES_OP1_REG | IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
            } else {
                flags = IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
            }
        }
        x if x == IR_FP2INT as u32 => {
            flags = IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
        }
        x if x == IR_INT2FP as u32 => {
            flags = IR_USE_MUST_BE_IN_REG | IR_OP1_SHOULD_BE_IN_REG;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op1) {
                (*constraints).tmp_regs[0] = ir_tmp_reg_new(
                    1,
                    (*base(&*(ctx), (*insn).op1)).type_,
                    IR_LOAD_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n = 1;
            }
            if ir_is_type_unsigned((*base(&*(ctx), (*insn).op1)).type_)
                && ir_type_size[(*base(&*(ctx), (*insn).op1)).type_ as usize] as usize
                    >= core::mem::size_of::<*mut c_void>()
            {
                (*constraints).tmp_regs[n as usize] = ir_tmp_reg_new(
                    2,
                    (*base(&*(ctx), (*insn).op1)).type_,
                    IR_USE_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n += 1;
            }
        }
        x if x == IR_ABS_INT => {
            flags = IR_DEF_CONFLICTS_WITH_INPUT_REGS
                | IR_USE_MUST_BE_IN_REG
                | IR_OP1_MUST_BE_IN_REG;
        }
        x if x == IR_PARAM as u32 => {
            (*constraints).def_reg = ir_get_param_reg(ctx, ref_);
            flags = if (*constraints).def_reg != IR_REG_NONE {
                IR_USE_SHOULD_BE_IN_REG
            } else {
                0
            };
        }
        x if x == IR_PI as u32 || x == IR_PHI as u32 => {
            flags = IR_USE_SHOULD_BE_IN_REG;
        }
        x if x == IR_RLOAD as u32 => {
            (*constraints).def_reg = (*base(&*(ctx), ref_)).op2 as i8;
            flags = IR_USE_SHOULD_BE_IN_REG;
        }
        x if x == IR_EXITCALL as u32 => {
            flags = IR_USE_MUST_BE_IN_REG;
            let cc = ir_get_call_conv_dsc((*ctx).flags);
            (*constraints).def_reg = (*cc).int_ret_reg;
        }
        x if x == IR_IF_INT || x == IR_GUARD as u32 || x == IR_GUARD_NOT as u32 => {
            flags = IR_OP2_SHOULD_BE_IN_REG;
        }
        x if x == IR_IGOTO as u32 || x == IR_IJMP as u32 => {
            flags = IR_OP2_SHOULD_BE_IN_REG;
        }
        x if x == IR_RSTORE as u32 => {
            flags = IR_OP3_SHOULD_BE_IN_REG;
        }
        x if x == IR_RETURN_INT => {
            let cc = ir_get_call_conv_dsc((*ctx).flags);
            flags = IR_OP2_SHOULD_BE_IN_REG;
            (*constraints).hints[2] = (*cc).int_ret_reg;
            (*constraints).hints_count = 3;
        }
        x if x == IR_RETURN_FP => {
            let cc = ir_get_call_conv_dsc((*ctx).flags);
            flags = IR_OP2_SHOULD_BE_IN_REG;
            (*constraints).hints[2] = (*cc).fp_ret_reg;
            (*constraints).hints_count = 3;
        }
        x if x == IR_SNAPSHOT as u32 => {
            flags = 0;
            let next = ir_next_control(ctx, ref_);
            if (*base(&*(ctx), next)).op == IR_GUARD || (*base(&*(ctx), next)).op == IR_GUARD_NOT {
                flags = IR_EXTEND_INPUTS_TO_NEXT;
            }
        }
        x if x == IR_VA_START as u32 => {
            flags = IR_OP2_MUST_BE_IN_REG;
            (*constraints).tmp_regs[0] =
                ir_tmp_reg_new(3, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
            n = 1;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op2) {
                (*constraints).tmp_regs[1] =
                    ir_tmp_reg_new(2, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
                n = 2;
            }
        }
        x if x == IR_VA_ARG as u32 => {
            flags = IR_USE_MUST_BE_IN_REG
                | IR_OP2_MUST_BE_IN_REG
                | IR_DEF_CONFLICTS_WITH_INPUT_REGS;
            (*constraints).tmp_regs[0] =
                ir_tmp_reg_new(3, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_SAVE_SUB_REF as i8);
            n = 1;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op2) {
                (*constraints).tmp_regs[1] =
                    ir_tmp_reg_new(2, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
                n = 2;
            }
        }
        x if x == IR_VA_COPY as u32 => {
            flags = IR_OP2_MUST_BE_IN_REG | IR_OP3_MUST_BE_IN_REG;
            (*constraints).tmp_regs[0] =
                ir_tmp_reg_new(1, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
            n = 1;
            let insn = base(&*(ctx), ref_);
            if ir_is_const_ref((*insn).op2) {
                (*constraints).tmp_regs[n as usize] =
                    ir_tmp_reg_new(2, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
                n += 1;
            }
            if ir_is_const_ref((*insn).op3) {
                (*constraints).tmp_regs[n as usize] =
                    ir_tmp_reg_new(3, IR_ADDR, IR_LOAD_SUB_REF as i8, IR_DEF_SUB_REF as i8);
                n += 1;
            }
        }
        x if x == IR_SSE_SQRT
            || x == IR_SSE_RINT
            || x == IR_SSE_FLOOR
            || x == IR_SSE_CEIL
            || x == IR_SSE_TRUNC
            || x == IR_SSE_NEARBYINT =>
        {
            let insn = base(&*(ctx), ref_);
            flags = IR_USE_MUST_BE_IN_REG | IR_OP3_MUST_BE_IN_REG;
            if ir_is_const_ref((*insn).op3) {
                let val_insn = base(&*(ctx), (*insn).op3);
                (*constraints).tmp_regs[n as usize] = ir_tmp_reg_new(
                    3,
                    (*val_insn).type_,
                    IR_LOAD_SUB_REF as i8,
                    IR_DEF_SUB_REF as i8,
                );
                n = 1;
            }
        }
        _ => {}
    }
    (*constraints).tmps_count = n as u8;
    flags as c_int
    }
}

/// ir_call_used_stack (ir_emit_x86.h:27281-27340).
fn ir_call_used_stack(
    ctx: *mut ir_ctx,
    insn: *mut ir_insn,
    cc: *const ir_call_conv_dsc,
    copy_stack_ptr: *mut c_int,
) -> i32 {
    unsafe {
    let mut int_param: i32 = 0;
    let mut fp_param: i32 = 0;
    let mut used_stack: i32 = 0;
    let mut copy_stack: i32 = 0;
    let n = (*insn).inputs_count as i32;
    let mut j = 3;
    while j <= n {
        let arg = base(&*(ctx), ops_of(insn, j));
        let mut type_ = (*arg).type_;
        if ir_is_type_int(type_) {
            if (*arg).op == IR_ARGVAL {
                let size = (*arg).op2;
                let mut align = (*arg).op3;
                if !(*cc).pass_struct_by_val() {
                    copy_stack += size;
                    align = core::cmp::max(core::mem::size_of::<*mut c_void>() as i32, align);
                    copy_stack =
                        ir_aligned_size(copy_stack as usize, align as usize) as i32;
                    type_ = IR_ADDR;
                } else {
                    align = core::cmp::max(core::mem::size_of::<*mut c_void>() as i32, align);
                    used_stack =
                        ir_aligned_size(used_stack as usize, align as usize) as i32;
                    used_stack += size;
                    used_stack = ir_aligned_size(
                        used_stack as usize,
                        core::mem::size_of::<*mut c_void>(),
                    ) as i32;
                    j += 1;
                    continue;
                }
            }
            if int_param >= (*cc).int_param_regs_count as i32 {
                used_stack += core::cmp::max(
                    core::mem::size_of::<*mut c_void>() as i32,
                    ir_type_size[type_ as usize] as i32,
                );
            }
            int_param += 1;
            if (*cc).shadow_param_regs() {
                fp_param += 1;
            }
        } else {
            debug_assert!(ir_is_type_fp(type_));
            if fp_param >= (*cc).fp_param_regs_count as i32 {
                used_stack += core::cmp::max(
                    core::mem::size_of::<*mut c_void>() as i32,
                    ir_type_size[type_ as usize] as i32,
                );
            }
            fp_param += 1;
            if (*cc).shadow_param_regs() {
                int_param += 1;
            }
        }
        j += 1;
    }
    used_stack += (*cc).shadow_store_size as i32;
    copy_stack = ir_aligned_size(copy_stack as usize, 16) as i32;
    used_stack += copy_stack;
    *copy_stack_ptr = copy_stack;
    used_stack
    }
}

/// ir_preallocate_call_stack (ir_emit_x86.h:30202-30227).
fn ir_preallocate_call_stack(ctx: *mut ir_ctx) {
    unsafe {
    let mut peak_call_stack_size: i32 = 0;
    let mut i: ir_ref = 1;
    let mut insn = base(&*(ctx), 1);
    while i < (*ctx).insns_count {
        if (*insn).op == IR_CALL {
            let proto = ir_call_proto(ctx, insn);
            let cc = ir_get_call_conv_dsc(if php_zend_type_core::ptr_is_present(proto.is_null()) {
                (*proto).flags as u32
            } else {
                IR_CC_DEFAULT
            });
            let mut copy_stack: c_int = 0;
            let call_stack_size = ir_call_used_stack(ctx, insn, cc, &mut copy_stack);
            if call_stack_size > peak_call_stack_size && !(*cc).cleanup_stack_by_callee() {
                peak_call_stack_size = call_stack_size;
            }
        }
        let n = ir_insn_len(insn) as ir_ref;
        i += n;
        insn = insn.offset(n as isize);
    }
    if php_zend_type_core::value_is_nonzero(peak_call_stack_size) {
        (*ctx).call_stack_size = peak_call_stack_size;
        (*ctx).flags2 |= IR_PREALLOCATED_STACK;
    }
    }
}

/// ir_fix_param_spills (ir_emit_x86.h:29895-29972).
/// ctx->data is the ir_reg_alloc_data during RA (its cc
/// is also ir_backend_data.ra_data.cc in the emitter).
fn ir_fix_param_spills(ctx: *mut ir_ctx) {
    unsafe {
    let use_list = (*ctx).use_lists.add(1);
    let mut int_param_num: i32 = 0;
    let mut fp_param_num: i32 = 0;
    let data = (*ctx).data as *mut ir_reg_alloc_data;
    let cc = (*data).cc;
    let stack_start: i32;
    let mut stack_offset: i32 = 0;
    if php_zend_type_core::flags_any_set((*ctx).flags, IR_USE_FRAME_POINTER) {
        stack_start = (core::mem::size_of::<*mut c_void>() * 2) as i32 + (*ctx).stack_frame_size;
    } else {
        stack_start = core::mem::size_of::<*mut c_void>() as i32 + (*ctx).stack_frame_size;
    }
    let mut n = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(n) {
        let use_ = *p;
        let insn = base(&*(ctx), use_);
        if (*insn).op == IR_PARAM {
            let src_reg: ir_reg;
            if ir_is_type_int((*insn).type_) {
                if php_zend_type_core::ptr_is_present((*ctx).value_params.is_null())
                    && (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).align != 0
                    && (*cc).pass_struct_by_val()
                {
                    let mut align =
                        (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).align as usize;
                    align = core::cmp::max(core::mem::size_of::<*mut c_void>(), align);
                    stack_offset = ir_aligned_size(stack_offset as usize, align) as i32;
                    (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).offset =
                        stack_start + stack_offset;
                    stack_offset +=
                        (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).size;
                    stack_offset = ir_aligned_size(
                        stack_offset as usize,
                        core::mem::size_of::<*mut c_void>(),
                    ) as i32;
                    p = p.add(1);
                    n -= 1;
                    continue;
                }
                if int_param_num < (*cc).int_param_regs_count as i32 {
                    src_reg = *(*cc).int_param_regs.offset(int_param_num as isize);
                } else {
                    src_reg = IR_REG_NONE;
                }
                int_param_num += 1;
                if (*cc).shadow_param_regs() {
                    fp_param_num += 1;
                }
            } else {
                if fp_param_num < (*cc).fp_param_regs_count as i32 {
                    src_reg = *(*cc).fp_param_regs.offset(fp_param_num as isize);
                } else {
                    src_reg = IR_REG_NONE;
                }
                fp_param_num += 1;
                if (*cc).shadow_param_regs() {
                    int_param_num += 1;
                }
            }
            if src_reg == IR_REG_NONE {
                if vreg_of(ctx, use_) != 0 {
                    let ival = ival_at(ctx, vreg_of(ctx, use_));
                    if php_zend_type_core::flags_any_set((*ival).flags, IR_LIVE_INTERVAL_MEM_PARAM)
                        && (*ival).stack_spill_pos == -1
                        && (php_zend_type_core::ptr_is_present((*ival).next.is_null()) || (*ival).reg == IR_REG_NONE)
                    {
                        (*ival).stack_spill_pos = stack_start + stack_offset;
                    }
                }
                stack_offset += core::mem::size_of::<*mut c_void>() as i32;
            }
        }
        p = p.add(1);
        n -= 1;
    }
    if php_zend_type_core::value_is_nonzero((*cc).shadow_store_size) {
        stack_offset += core::cmp::min(int_param_num, (*cc).int_param_regs_count as i32)
            * core::mem::size_of::<*mut c_void>() as i32;
    }
    (*ctx).gp_reg_params =
        core::cmp::min(int_param_num, (*cc).int_param_regs_count as i32) as u32;
    (*ctx).fp_reg_params =
        core::cmp::min(fp_param_num, (*cc).fp_param_regs_count as i32) as u32;
    (*ctx).param_stack_size = stack_offset;
    }
}

/// ir_fix_stack_frame (ir_emit_x86.h:30229-30288).
pub fn ir_fix_stack_frame(ctx: *mut ir_ctx) {
    {
    let mut additional_size: u32 = 0;
    php_zend_helpers::ptr_mut_c(ctx).locals_area_size = php_zend_helpers::ptr_mut_c(ctx).stack_frame_size as u32;
    if php_zend_type_core::flags_any_set(php_zend_helpers::ptr_mut_c(ctx).flags, IR_VARARG_FUNC) && php_zend_type_core::flags_any_set(php_zend_helpers::ptr_mut_c(ctx).flags2, IR_HAS_VA_START) {
        let data = php_zend_helpers::ptr_mut_c(ctx).data as *mut ir_reg_alloc_data;
        let cc = php_zend_helpers::ptr_mut_c(data).cc;
        if php_zend_helpers::ptr_mut_c(cc).sysv_varargs() {
            php_zend_helpers::ptr_mut_c(ctx).flags2 |= IR_16B_FRAME_ALIGNMENT;
            php_zend_helpers::ptr_mut_c(ctx).stack_frame_size =
                ir_aligned_size(php_zend_helpers::ptr_mut_c(ctx).stack_frame_size as usize, 16) as i32;
            php_zend_helpers::ptr_mut_c(ctx).locals_area_size = php_zend_helpers::ptr_mut_c(ctx).stack_frame_size as u32;
            if php_zend_helpers::ptr_mut_c(ctx).flags2 & (IR_HAS_VA_ARG_GP | IR_HAS_VA_COPY) != 0
                && php_zend_helpers::ptr_mut_c(ctx).gp_reg_params < php_zend_helpers::ptr_mut_c(cc).int_param_regs_count as u32
            {
                additional_size +=
                    (core::mem::size_of::<*mut c_void>() * php_zend_helpers::ptr_mut_c(cc).int_param_regs_count as usize)
                        as u32;
            }
            if php_zend_helpers::ptr_mut_c(ctx).flags2 & (IR_HAS_VA_ARG_FP | IR_HAS_VA_COPY) != 0
                && php_zend_helpers::ptr_mut_c(ctx).fp_reg_params < php_zend_helpers::ptr_mut_c(cc).fp_param_regs_count as u32
            {
                additional_size += 16 * php_zend_helpers::ptr_mut_c(cc).fp_param_regs_count as u32;
            }
        }
    }
    if php_zend_type_core::value_is_nonzero(php_zend_helpers::ptr_mut_c(ctx).used_preserved_regs) {
        let mut used_preserved_regs = php_zend_helpers::ptr_mut_c(ctx).used_preserved_regs as ir_regset;
        while used_preserved_regs != IR_REGSET_EMPTY {
            let _reg = ir_regset_pop_first(&mut used_preserved_regs);
            additional_size += core::mem::size_of::<*mut c_void>() as u32;
        }
    }
    php_zend_helpers::ptr_mut_c(ctx).stack_frame_size = ir_aligned_size(
        php_zend_helpers::ptr_mut_c(ctx).stack_frame_size as usize,
        core::mem::size_of::<*mut c_void>(),
    ) as i32;
    php_zend_helpers::ptr_mut_c(ctx).stack_frame_size += additional_size as i32;
    php_zend_helpers::ptr_mut_c(ctx).call_stack_size = 0;
    if php_zend_type_core::flags_any_set(php_zend_helpers::ptr_mut_c(ctx).flags2, IR_16B_FRAME_ALIGNMENT) {
        if php_zend_type_core::flags_are_clear(php_zend_helpers::ptr_mut_c(ctx).flags, IR_FUNCTION) {
            while ir_aligned_size(php_zend_helpers::ptr_mut_c(ctx).stack_frame_size as usize, 16) as i32
                != php_zend_helpers::ptr_mut_c(ctx).stack_frame_size
            {
                php_zend_helpers::ptr_mut_c(ctx).stack_frame_size += core::mem::size_of::<*mut c_void>() as i32;
            }
        } else if php_zend_type_core::flags_any_set(php_zend_helpers::ptr_mut_c(ctx).flags, IR_USE_FRAME_POINTER) {
            while ir_aligned_size(
                (php_zend_helpers::ptr_mut_c(ctx).stack_frame_size
                    + (core::mem::size_of::<*mut c_void>() * 2) as i32) as usize,
                16,
            ) as i32
                != php_zend_helpers::ptr_mut_c(ctx).stack_frame_size
                    + (core::mem::size_of::<*mut c_void>() * 2) as i32
            {
                php_zend_helpers::ptr_mut_c(ctx).stack_frame_size += core::mem::size_of::<*mut c_void>() as i32;
            }
        } else {
            if php_zend_type_core::flags_are_clear(php_zend_helpers::ptr_mut_c(ctx).flags, IR_NO_STACK_COMBINE) {
                ir_preallocate_call_stack(ctx);
            }
            while ir_aligned_size(
                (php_zend_helpers::ptr_mut_c(ctx).stack_frame_size
                    + php_zend_helpers::ptr_mut_c(ctx).call_stack_size
                    + core::mem::size_of::<*mut c_void>() as i32) as usize,
                16,
            ) as i32
                != php_zend_helpers::ptr_mut_c(ctx).stack_frame_size
                    + php_zend_helpers::ptr_mut_c(ctx).call_stack_size
                    + core::mem::size_of::<*mut c_void>() as i32
            {
                php_zend_helpers::ptr_mut_c(ctx).stack_frame_size += core::mem::size_of::<*mut c_void>() as i32;
            }
        }
    }
    ir_fix_param_spills(ctx);
    }
}

// ---- ir_ra.c ----



/// ir_reg_is_int (ir_ra.c:35-39).
pub fn ir_reg_is_int(reg: i32) -> bool {
    debug_assert!(php_zend_type_core::value_is_nonnegative(reg) && reg < IR_REG_NUM as i32);
    reg >= IR_REG_GP_FIRST as i32 && reg <= IR_REG_GP_LAST as i32
}

/// ir_assign_virtual_registers_slow (ir_ra.c:41-80).
fn ir_assign_virtual_registers_slow(ctx: *mut ir_ctx) -> c_int {
    unsafe {
    let mut vregs_count: u32 = 0;
    let vregs = ir_mem_calloc(
        (*ctx).insns_count as usize,
        core::mem::size_of::<ir_ref>(),
    ) as *mut u32;
    let mut b: u32 = 1;
    while b <= (*ctx).cfg_blocks_count {
        let bb = bb_at(&*(ctx), b);
        debug_assert!(php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE));
        let mut i = (*bb).start;
        let mut insn = base(&*(ctx), i);
        let mut n = ir_insn_len(insn) as ir_ref;
        i += n;
        insn = insn.offset(n as isize);
        while i < (*bb).end {
            let flags = op_flags((*insn).op);
            if ((php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_DATA)
                && (*insn).op != IR_VAR
                && ((*insn).op != IR_PARAM
                    || (*(*ctx).use_lists.offset(i as isize)).count > 0))
                || (php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_MEM)
                    && (*(*ctx).use_lists.offset(i as isize)).count > 1))
            {
                if php_zend_type_core::ptr_is_absent((*ctx).rules.is_null()) || rule_of(ctx, i) & (IR_FUSED | IR_SKIPPED) == 0 {
                    vregs_count += 1;
                    *vregs.offset(i as isize) = vregs_count;
                }
            }
            n = ir_insn_len(insn) as ir_ref;
            i += n;
            insn = insn.offset(n as isize);
        }
        b += 1;
    }
    (*ctx).vregs_count = vregs_count as ir_ref;
    (*ctx).vregs = vregs;
    1
    }
}

/// ir_assign_virtual_registers (ir_ra.c:82-116).
pub fn ir_assign_virtual_registers(ctx: *mut ir_ctx) -> c_int {
    unsafe {
    if php_zend_type_core::ptr_is_absent((*ctx).rules.is_null()) {
        return ir_assign_virtual_registers_slow(ctx);
    }
    let mut vregs_count: u32 = 0;
    let vregs = ir_mem_malloc(
        (*ctx).insns_count as usize * core::mem::size_of::<ir_ref>(),
    ) as *mut u32;
    let mut i: ir_ref = 1;
    let mut insn = base(&*(ctx), 1);
    while i < (*ctx).insns_count {
        let mut v: u32 = 0;
        if rule_of(ctx, i) != 0 && rule_of(ctx, i) & (IR_FUSED | IR_SKIPPED) == 0 {
            let flags = op_flags((*insn).op);
            if php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_DATA)
                || (php_zend_type_core::flags_any_set(flags, IR_OP_FLAG_MEM)
                    && (*(*ctx).use_lists.offset(i as isize)).count > 1)
            {
                vregs_count += 1;
                v = vregs_count;
            }
        }
        *vregs.offset(i as isize) = v;
        i += 1;
        insn = insn.add(1);
    }
    (*ctx).vregs_count = vregs_count as ir_ref;
    (*ctx).vregs = vregs;
    1
    }
}

/// ir_new_live_range (ir_ra.c:118-135). Note: current_range
/// and list_next are left uninitialized by C (arena memory);
/// zeroed here only where C would leave garbage that is
/// never read before being set.
fn ir_new_live_range(
    ctx: *mut ir_ctx,
    v: i32,
    start: ir_live_pos,
    end: ir_live_pos,
) -> *mut ir_live_interval {
    let ival = ir_arena_alloc(
        &mut php_zend_helpers::ptr_mut(ctx).arena,
        core::mem::size_of::<ir_live_interval>(),
    ) as *mut ir_live_interval;
    php_zend_helpers::ptr_mut(ival).type_ = IR_VOID;
    php_zend_helpers::ptr_mut(ival).reg = IR_REG_NONE;
    php_zend_helpers::ptr_mut(ival).flags = 0;
    php_zend_helpers::ptr_mut(ival).vreg = v;
    php_zend_helpers::ptr_mut(ival).stack_spill_pos = -1;
    php_zend_helpers::ptr_mut(ival).range.start = start;
    php_zend_helpers::ptr_mut(ival).range.end = end;
    php_zend_helpers::ptr_mut(ival).end = end;
    php_zend_helpers::ptr_mut(ival).range.next = core::ptr::null_mut();
    php_zend_helpers::ptr_mut(ival).use_pos = core::ptr::null_mut();
    php_zend_helpers::ptr_mut(ival).next = core::ptr::null_mut();
    set_ival_at(ctx, v as u32, ival);
    ival
    }

fn alloc_live_range(ctx: *mut ir_ctx) -> *mut ir_live_range {
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(ctx).unused_ranges.is_null()) {
        let q = php_zend_helpers::ptr_mut(ctx).unused_ranges;
        php_zend_helpers::ptr_mut(ctx).unused_ranges = php_zend_helpers::ptr_mut(q).next;
        q
    } else {
        ir_arena_alloc(&mut php_zend_helpers::ptr_mut(ctx).arena, core::mem::size_of::<ir_live_range>())
            as *mut ir_live_range
    }
    }

/// ir_add_live_range (ir_ra.c:137-212).
fn ir_add_live_range(
    ctx: *mut ir_ctx,
    v: i32,
    start: ir_live_pos,
    end: ir_live_pos,
) -> *mut ir_live_interval {
    unsafe {
    let ival = ival_at(ctx, v as u32);
    if php_zend_type_core::ptr_is_absent(ival.is_null()) {
        return ir_new_live_range(ctx, v, start, end);
    }
    let mut p: *mut ir_live_range = &mut (*ival).range;
    if end >= (*p).start {
        let mut prev: *mut ir_live_range = core::ptr::null_mut();
        loop {
            if (*p).end >= start {
                if start < (*p).start {
                    (*p).start = start;
                }
                if end > (*p).end {
                    let mut next = (*p).next;
                    (*p).end = end;
                    while php_zend_type_core::ptr_is_present(next.is_null()) && (*p).end >= (*next).start {
                        if (*next).end > (*p).end {
                            (*p).end = (*next).end;
                        }
                        (*p).next = (*next).next;
                        (*next).next = (*ctx).unused_ranges;
                        (*ctx).unused_ranges = next;
                        next = (*p).next;
                    }
                    if php_zend_type_core::ptr_is_absent((*p).next.is_null()) {
                        (*ival).end = (*p).end;
                    }
                }
                return ival;
            }
            prev = p;
            p = (*prev).next;
            if php_zend_type_core::ptr_is_absent(p.is_null()) || end < (*p).start {
                break;
            }
        }
        if php_zend_type_core::ptr_is_absent(p.is_null()) {
            (*ival).end = end;
        }
        if php_zend_type_core::ptr_is_present(prev.is_null()) {
            let q = alloc_live_range(ctx);
            (*prev).next = q;
            (*q).start = start;
            (*q).end = end;
            (*q).next = p;
            return ival;
        }
    }
    let q = alloc_live_range(ctx);
    (*q).start = (*p).start;
    (*q).end = (*p).end;
    (*q).next = (*p).next;
    (*p).start = start;
    (*p).end = end;
    (*p).next = q;
    ival
    }
}

/// ir_add_prev_live_range (ir_ra.c:214-223).
fn ir_add_prev_live_range(
    ctx: *mut ir_ctx,
    v: i32,
    start: ir_live_pos,
    end: ir_live_pos,
) -> *mut ir_live_interval {
    let ival = ival_at(ctx, v as u32);
    if php_zend_type_core::ptr_is_present(ival.is_null()) && php_zend_helpers::ptr_mut(ival).range.start == end {
        php_zend_helpers::ptr_mut(ival).range.start = start;
        return ival;
    }
    ir_add_live_range(ctx, v, start, end)
    }

/// ir_add_fixed_live_range (ir_ra.c:225-265).
fn ir_add_fixed_live_range(
    ctx: *mut ir_ctx,
    reg: ir_reg,
    start: ir_live_pos,
    end: ir_live_pos,
) {
    unsafe {
    let v = (*ctx).vregs_count + 1 + reg as i32;
    let ival = ival_at(ctx, v as u32);
    if php_zend_type_core::ptr_is_absent(ival.is_null()) {
        let ival = ir_arena_alloc(
            &mut (*ctx).arena,
            core::mem::size_of::<ir_live_interval>(),
        ) as *mut ir_live_interval;
        (*ival).type_ = IR_VOID;
        (*ival).reg = reg;
        (*ival).flags = IR_LIVE_INTERVAL_FIXED;
        (*ival).vreg = v;
        (*ival).stack_spill_pos = -1;
        (*ival).range.start = start;
        (*ival).range.end = end;
        (*ival).end = end;
        (*ival).range.next = core::ptr::null_mut();
        (*ival).use_pos = core::ptr::null_mut();
        (*ival).next = core::ptr::null_mut();
        set_ival_at(ctx, v as u32, ival);
    } else if end < (*ival).range.start {
        let q = alloc_live_range(ctx);
        (*q).start = (*ival).range.start;
        (*q).end = (*ival).range.end;
        (*q).next = (*ival).range.next;
        (*ival).range.start = start;
        (*ival).range.end = end;
        (*ival).range.next = q;
    } else if end == (*ival).range.start {
        (*ival).range.start = start;
    } else {
        ir_add_live_range(ctx, v, start, end);
    }
    }
}

/// ir_add_tmp (ir_ra.c:267-299).
fn ir_add_tmp(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    tmp_ref: ir_ref,
    tmp_op_num: i32,
    tmp_reg: ir_tmp_reg,
) {
    unsafe {
    let ival = ir_arena_alloc(
        &mut (*ctx).arena,
        core::mem::size_of::<ir_live_interval>(),
    ) as *mut ir_live_interval;
    (*ival).type_ = tmp_reg.type_;
    (*ival).reg = IR_REG_NONE;
    (*ival).flags = IR_LIVE_INTERVAL_TEMP;
    (*ival).set_tmp_ref(tmp_ref);
    (*ival).set_tmp_op_num(tmp_op_num);
    (*ival).range.start = live_pos_from_ref(ref_) + tmp_reg.start as ir_ref;
    (*ival).range.end = live_pos_from_ref(ref_) + tmp_reg.end as ir_ref;
    (*ival).end = (*ival).range.end;
    (*ival).range.next = core::ptr::null_mut();
    (*ival).use_pos = core::ptr::null_mut();
    if ival_at(ctx, 0).is_null() {
        (*ival).next = core::ptr::null_mut();
        set_ival_at(ctx, 0, ival);
    } else if (*ival).range.start >= (*ival_at(ctx, 0)).range.start {
        let mut prev = ival_at(ctx, 0);
        while php_zend_type_core::ptr_is_present((*prev).next.is_null()) && (*ival).range.start >= (*(*prev).next).range.start {
            prev = (*prev).next;
        }
        (*ival).next = (*prev).next;
        (*prev).next = ival;
    } else {
        let next = ival_at(ctx, 0);
        (*ival).next = next;
        set_ival_at(ctx, 0, ival);
    }
    }
}

/// ir_has_tmp (ir_ra.c:301-314).
fn ir_has_tmp(ctx: *mut ir_ctx, ref_: ir_ref, op_num: i32) -> bool {
    let mut ival = ival_at(ctx, 0);
    if php_zend_type_core::ptr_is_present(ival.is_null()) {
        while php_zend_type_core::ptr_is_present(ival.is_null()) && ir_live_pos_to_ref(php_zend_helpers::ptr_mut(ival).range.start) <= ref_ {
            if php_zend_helpers::ptr_mut(ival).tmp_ref() == ref_ && php_zend_helpers::ptr_mut(ival).tmp_op_num() == op_num {
                return true;
            }
            ival = php_zend_helpers::ptr_mut(ival).next;
        }
    }
    false
    }

/// ir_fix_live_range (ir_ra.c:316-329; #if 0 walk maps
/// to nothing).
fn ir_fix_live_range(
    ctx: *mut ir_ctx,
    v: i32,
    old_start: ir_live_pos,
    new_start: ir_live_pos,
) -> *mut ir_live_interval {
    unsafe {
    let ival = ival_at(ctx, v as u32);
    let p: *mut ir_live_range = &mut (*ival).range;
    debug_assert!(php_zend_type_core::ptr_is_present(ival.is_null()) && (*p).start == old_start);
    (*p).start = new_start;
    ival
    }
}

/// ir_add_use_pos (ir_ra.c:331-350).
fn ir_add_use_pos(
    _ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    use_pos: *mut ir_use_pos,
) {
    unsafe {
    let mut p = (*ival).use_pos;
    if php_zend_type_core::ptr_is_absent(p.is_null()) || (*p).pos > (*use_pos).pos {
        (*use_pos).next = p;
        (*ival).use_pos = use_pos;
    } else {
        let mut prev: *mut ir_use_pos;
        loop {
            prev = p;
            p = (*p).next;
            if php_zend_type_core::ptr_is_absent(p.is_null()) || (*p).pos >= (*use_pos).pos {
                break;
            }
        }
        (*use_pos).next = (*prev).next;
        (*prev).next = use_pos;
    }
    }
}

/// ir_add_use (ir_ra.c:352-371).
fn ir_add_use(
    ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    op_num: i32,
    pos: ir_live_pos,
    hint: ir_reg,
    use_flags: u8,
    hint_ref: ir_ref,
) {
    let use_pos = ir_arena_alloc(
        &mut php_zend_helpers::ptr_mut(ctx).arena,
        core::mem::size_of::<ir_use_pos>(),
    ) as *mut ir_use_pos;
    php_zend_helpers::ptr_mut(use_pos).op_num = op_num as u16;
    php_zend_helpers::ptr_mut(use_pos).hint = hint;
    php_zend_helpers::ptr_mut(use_pos).flags = use_flags;
    php_zend_helpers::ptr_mut(use_pos).hint_ref = hint_ref;
    php_zend_helpers::ptr_mut(use_pos).pos = pos;
    if hint != IR_REG_NONE {
        php_zend_helpers::ptr_mut(ival).flags |= IR_LIVE_INTERVAL_HAS_HINT_REGS;
    }
    if php_zend_type_core::value_is_positive(hint_ref) {
        php_zend_helpers::ptr_mut(ival).flags |= IR_LIVE_INTERVAL_HAS_HINT_REFS;
    }
    ir_add_use_pos(ctx, ival, use_pos);
    }

/// ir_add_phi_use (ir_ra.c:373-386).
fn ir_add_phi_use(
    ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    op_num: i32,
    pos: ir_live_pos,
    phi_ref: ir_ref,
) {
    debug_assert!(php_zend_type_core::value_is_positive(phi_ref));
    let use_pos = ir_arena_alloc(
        &mut php_zend_helpers::ptr_mut(ctx).arena,
        core::mem::size_of::<ir_use_pos>(),
    ) as *mut ir_use_pos;
    php_zend_helpers::ptr_mut(use_pos).op_num = op_num as u16;
    php_zend_helpers::ptr_mut(use_pos).hint = IR_REG_NONE;
    php_zend_helpers::ptr_mut(use_pos).flags = (IR_PHI_USE | IR_USE_SHOULD_BE_IN_REG) as u8;
    php_zend_helpers::ptr_mut(use_pos).hint_ref = -phi_ref;
    php_zend_helpers::ptr_mut(use_pos).pos = pos;
    ir_add_use_pos(ctx, ival, use_pos);
    }

/// ir_add_hint (ir_ra.c:388-405).
fn ir_add_hint(ctx: *mut ir_ctx, ref_: ir_ref, pos: ir_live_pos, hint: ir_reg) {
    let ival = ival_at(ctx, vreg_of(ctx, ref_));
    if php_zend_type_core::flags_are_clear(php_zend_helpers::ptr_mut(ival).flags, IR_LIVE_INTERVAL_HAS_HINT_REGS) {
        let mut use_pos = php_zend_helpers::ptr_mut(ival).use_pos;
        while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
            if php_zend_helpers::ptr_mut(use_pos).pos == pos && php_zend_helpers::ptr_mut(use_pos).hint == IR_REG_NONE {
                php_zend_helpers::ptr_mut(use_pos).hint = hint;
                php_zend_helpers::ptr_mut(ival).flags |= IR_LIVE_INTERVAL_HAS_HINT_REGS;
            }
            use_pos = php_zend_helpers::ptr_mut(use_pos).next;
        }
    }
    }

/// ir_hint_propagation (ir_ra.c:407-435).
fn ir_hint_propagation(ctx: *mut ir_ctx) {
    let mut i = php_zend_helpers::ptr_mut(ctx).vregs_count;
    while php_zend_type_core::value_is_positive(i) {
        let ival = ival_at(ctx, i as u32);
        if php_zend_type_core::ptr_is_present(ival.is_null())
            && php_zend_helpers::ptr_mut(ival).flags
                & (IR_LIVE_INTERVAL_HAS_HINT_REGS | IR_LIVE_INTERVAL_HAS_HINT_REFS)
                == (IR_LIVE_INTERVAL_HAS_HINT_REGS | IR_LIVE_INTERVAL_HAS_HINT_REFS)
        {
            let mut use_pos = php_zend_helpers::ptr_mut(ival).use_pos;
            let mut hint_use_pos: *mut ir_use_pos = core::ptr::null_mut();
            while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
                if php_zend_type_core::value_is_zero(php_zend_helpers::ptr_mut(use_pos).op_num) {
                    if php_zend_type_core::value_is_positive(php_zend_helpers::ptr_mut(use_pos).hint_ref) {
                        hint_use_pos = use_pos;
                    }
                } else if php_zend_helpers::ptr_mut(use_pos).hint != IR_REG_NONE && php_zend_type_core::ptr_is_present(hint_use_pos.is_null()) {
                    ir_add_hint(
                        ctx,
                        php_zend_helpers::ptr_mut(hint_use_pos).hint_ref,
                        php_zend_helpers::ptr_mut(hint_use_pos).pos,
                        php_zend_helpers::ptr_mut(use_pos).hint,
                    );
                    hint_use_pos = core::ptr::null_mut();
                }
                use_pos = php_zend_helpers::ptr_mut(use_pos).next;
            }
        }
        i -= 1;
    }
    }

/// ir_live_out_top (ir_ra.c:972-983, #else branch).
fn ir_live_out_top(
    _ctx: *mut ir_ctx,
    live_outs: *mut u32,
    live_lists: *mut ir_list,
    b: u32,
) -> u32 {
    unsafe {
    if *live_outs.add(b as usize) == 0 {
        return u32::MAX; // C: return -1 as uint32_t
    }
    ir_list_at(live_lists, *live_outs.add(b as usize)) as u32
    }
}

/// ir_live_out_push (ir_ra.c:985-1009, #else branch).
fn ir_live_out_push(
    _ctx: *mut ir_ctx,
    live_outs: *mut u32,
    live_lists: *mut ir_list,
    b: u32,
    v: u32,
) {
    unsafe {
    if (*live_lists).len >= (*live_lists).a.size {
        ir_array_grow(&mut (*live_lists).a, (*live_lists).a.size + 1024);
    }
    ir_list_push_unchecked(live_lists, *live_outs.add(b as usize) as ir_ref);
    *live_outs.add(b as usize) = ir_list_len(&*(live_lists));
    ir_list_push_unchecked(live_lists, v as ir_ref);
    }
}

/// ir_compute_live_sets (ir_ra.c:1011-1121).
fn ir_compute_live_sets(
    ctx: *mut ir_ctx,
    live_outs: *mut u32,
    live_lists: *mut ir_list,
) {
    unsafe {
    let mut block_queue = ir_list { a: ir_array { refs: core::ptr::null_mut(), size: 0 }, len: 0 };
    let mut fuse_queue = ir_list { a: ir_array { refs: core::ptr::null_mut(), size: 0 }, len: 0 };
    ir_list_init(&mut fuse_queue, 16);
    ir_list_init(&mut block_queue, 256);
    let mut i = (*ctx).insns_count - 1;
    while php_zend_type_core::value_is_positive(i) {
        let v = vreg_of(ctx, i);
        if php_zend_type_core::value_is_nonzero(v) {
            let def_block = *(*ctx).cfg_map.offset(i as isize);
            let use_list = (*ctx).use_lists.offset(i as isize);
            let mut n = (*use_list).count;
            let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
            while php_zend_type_core::value_is_positive(n) {
                let use_ = *p;
                let insn = base(&*(ctx), use_);
                if (*insn).op == IR_PHI {
                    let mut nn = (*insn).inputs_count as i32 - 1;
                    let mut pp = (insn as *mut ir_ref).add(2);
                    let mut q = (base(&*(ctx), (*insn).op1) as *mut ir_ref).add(1);
                    while php_zend_type_core::value_is_positive(nn) {
                        if *pp == i {
                            let pred_block = *(*ctx).cfg_map.offset(*q as isize);
                            if ir_live_out_top(ctx, live_outs, live_lists, pred_block) != v {
                                ir_live_out_push(ctx, live_outs, live_lists, pred_block, v);
                                if pred_block != def_block {
                                    ir_list_push(&mut block_queue, pred_block as ir_ref);
                                }
                            }
                        }
                        pp = pp.add(1);
                        q = q.add(1);
                        nn -= 1;
                    }
                } else if php_zend_type_core::ptr_is_present((*ctx).rules.is_null()) && php_zend_type_core::flags_any_set(rule_of(ctx, use_), IR_FUSED) {
                    let mut use2 = use_;
                    loop {
                        let use_list2 = (*ctx).use_lists.offset(use2 as isize);
                        let mut n2 = (*use_list2).count;
                        let mut p2 = (*ctx).use_edges.offset((*use_list2).refs as isize);
                        while php_zend_type_core::value_is_positive(n2) {
                            let use3 = *p2;
                            if php_zend_type_core::flags_any_set(rule_of(ctx, use3), IR_FUSED) {
                                ir_list_push(&mut fuse_queue, use3);
                            } else {
                                let use_block = *(*ctx).cfg_map.offset(use3 as isize);
                                if def_block != use_block
                                    && ir_live_out_top(ctx, live_outs, live_lists, use_block) != v
                                {
                                    ir_list_push(&mut block_queue, use_block as ir_ref);
                                }
                            }
                            p2 = p2.add(1);
                            n2 -= 1;
                        }
                        if ir_list_len(&*(&fuse_queue)) == 0 {
                            break;
                        }
                        use2 = ir_list_pop(&mut fuse_queue);
                    }
                } else {
                    let use_block = *(*ctx).cfg_map.offset(use_ as isize);
                    if def_block != use_block
                        && ir_live_out_top(ctx, live_outs, live_lists, use_block) != v
                    {
                        ir_list_push(&mut block_queue, use_block as ir_ref);
                    }
                }
                p = p.add(1);
                n -= 1;
            }
            while ir_list_len(&*(&block_queue)) != 0 {
                let b = ir_list_pop(&mut block_queue) as u32;
                let bb = bb_at(&*(ctx), b);
                let mut n = (*bb).predecessors_count;
                if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_ENTRY) {
                    let insn = base(&*(ctx), (*bb).start);
                    debug_assert!((*insn).op == IR_ENTRY);
                    debug_assert!(
                        php_zend_type_core::value_is_nonnegative((*insn).op3) && (*insn).op3 < (*ctx).entries_count as ir_ref
                    );
                    if (*live_lists).len >= (*live_lists).a.size {
                        ir_array_grow(&mut (*live_lists).a, (*live_lists).a.size + 1024);
                    }
                    let slot = ((*ctx).cfg_blocks_count + 1 + (*insn).op3 as u32) as usize;
                    ir_list_push_unchecked(live_lists, *live_outs.add(slot) as ir_ref);
                    ir_list_push_unchecked(live_lists, v as ir_ref);
                    *live_outs.add(slot) = ir_list_len(&*(live_lists)) - 1;
                    continue;
                }
                let mut p = (*ctx).cfg_edges.add((*bb).predecessors as usize);
                while php_zend_type_core::value_is_positive(n) {
                    let pred_block = *p;
                    if ir_live_out_top(ctx, live_outs, live_lists, pred_block) != v {
                        ir_live_out_push(ctx, live_outs, live_lists, pred_block, v);
                        if pred_block != def_block {
                            ir_list_push(&mut block_queue, pred_block as ir_ref);
                        }
                    }
                    p = p.add(1);
                    n -= 1;
                }
            }
        }
        i -= 1;
    }
    ir_list_free(&mut block_queue);
    ir_list_free(&mut fuse_queue);
    }
}

/// ir_add_osr_entry_loads (ir_ra.c:1123-1183, #else
/// variant; the #if 0 ENTRY clobber maps to nothing).
fn ir_add_osr_entry_loads(
    ctx: *mut ir_ctx,
    bb: *mut ir_block,
    mut pos: u32,
    live_lists: *mut ir_list,
    b: u32,
) {
    unsafe {
    let mut ok = true;
    let mut count: i32 = 0;
    let mut list = (*ctx).osr_entry_loads as *mut ir_list;
    while php_zend_type_core::value_is_nonzero(pos) {
        let i = ir_list_at(live_lists, pos);
        pos = ir_list_at(live_lists, pos - 1) as u32;
        let use_pos = (*ival_at(ctx, i as u32)).use_pos;
        let mut ref_ = if php_zend_type_core::value_is_negative((*use_pos).hint_ref) {
            -(*use_pos).hint_ref
        } else {
            ir_live_pos_to_ref((*use_pos).pos)
        };
        if php_zend_type_core::value_is_nonzero((*use_pos).op_num) {
            ref_ = ops_of(base(&*(ctx), ref_), (*use_pos).op_num as i32);
        }
        if (*base(&*(ctx), ref_)).op == IR_PARAM {
            continue;
        }
        if php_zend_type_core::ptr_is_present((*ctx).binding.is_null()) {
            let var = ir_binding_find(ctx, ref_);
            if php_zend_type_core::value_is_negative(var) {
                if php_zend_type_core::value_is_zero(count) {
                    (*bb).flags &= !IR_BB_EMPTY;
                    (*bb).flags |= IR_BB_OSR_ENTRY_LOADS;
                    if php_zend_type_core::ptr_is_absent((*ctx).osr_entry_loads.is_null()) {
                        list = ir_mem_malloc(core::mem::size_of::<ir_list>()) as *mut ir_list;
                        (*ctx).osr_entry_loads = list as *mut c_void;
                        ir_list_init(list, 16);
                    }
                    ir_list_push(list, b as ir_ref);
                    ir_list_push(list, 0);
                }
                ir_list_push(list, ref_);
                count += 1;
                continue;
            }
        }
        fprintf(
            stderr,
            c"ENTRY %d (block %d start %d) - live var %d\n".as_ptr(),
            (*base(&*(ctx), (*bb).start)).op2,
            b,
            (*bb).start,
            ref_,
        );
        ok = false;
    }
    if !ok {
        debug_assert!(false);
    }
    if php_zend_type_core::value_is_nonzero(count) {
        ir_list_set(
            list,
            ir_list_len(&*((*ctx).osr_entry_loads as *mut ir_list)) - (count as u32 + 1),
            count,
        );
    }
    }
}

/// ir_add_fusion_ranges (ir_ra.c:1185-1268, #else
/// variant). C stack[4] with its assert comparing
/// against sizeof(stack)/sizeof(stack_pos) kept as-is.
fn ir_add_fusion_ranges(
    ctx: *mut ir_ctx,
    ref_: ir_ref,
    mut input: ir_ref,
    bb: *mut ir_block,
    live_in_block: *mut u32,
    b: u32,
) {
    unsafe {
    let mut stack: [ir_ref; 4] = [0; 4];
    let mut stack_pos: i32 = 0;
    let pos = live_pos_from_ref(ref_);
    loop {
        debug_assert!(php_zend_type_core::value_is_positive(input) && php_zend_type_core::flags_any_set(rule_of(ctx, input), IR_FUSED));
        let mut constraints = ir_target_constraints::zeroed();
        let def_flags: u32;
        if php_zend_type_core::flags_are_clear(rule_of(ctx, input), IR_SIMPLE) {
            def_flags = ir_get_target_constraints(ctx, input, &mut constraints) as u32;
            let mut n = constraints.tmps_count as i32;
            while php_zend_type_core::value_is_positive(n) {
                n -= 1;
                let tmp = constraints.tmp_regs[n as usize];
                if php_zend_type_core::value_is_nonzero(tmp.type_) {
                    ir_add_tmp(ctx, ref_, input, tmp.num as i32, tmp);
                } else {
                    ir_add_fixed_live_range(
                        ctx,
                        tmp.reg(),
                        pos + tmp.start as ir_ref,
                        pos + tmp.end as ir_ref,
                    );
                }
            }
        } else {
            def_flags = IR_OP1_MUST_BE_IN_REG | IR_OP2_MUST_BE_IN_REG | IR_OP3_MUST_BE_IN_REG;
            constraints.hints_count = 0;
        }
        let insn = base(&*(ctx), input);
        let flags = op_flags((*insn).op);
        debug_assert!(php_zend_type_core::flags_are_clear(flags, IR_OP_FLAG_VAR_INPUTS));
        let n = (flags & IR_OP_FLAG_EDGES_MASK) as i32;
        let mut j: i32 = 1;
        if flags & (IR_OP_FLAG_CONTROL | IR_OP_FLAG_PINNED) != 0 {
            j += 1;
        }
        while j <= n {
            debug_assert!(ir_opnd_kind(flags, j) == IR_OPND_DATA);
            let child = ops_of(insn, j);
            if php_zend_type_core::value_is_positive(child) {
                let v = vreg_of(ctx, child);
                if php_zend_type_core::value_is_nonzero(v) {
                    let reg = if j < constraints.hints_count as i32 {
                        constraints.hints[j as usize]
                    } else {
                        IR_REG_NONE
                    };
                    let mut use_pos = pos;
                    if reg == IR_REG_NONE {
                        use_pos += IR_USE_SUB_REF;
                    }
                    let ival: *mut ir_live_interval;
                    if *live_in_block.add(v as usize) != b {
                        *live_in_block.add(v as usize) = b;
                        ival = ir_add_live_range(
                            ctx,
                            v as i32,
                            live_pos_from_ref((*bb).start),
                            use_pos,
                        );
                    } else {
                        ival = ival_at(ctx, v);
                    }
                    let use_flags = (IR_FUSED_USE as u8) | ir_use_flags(def_flags, j);
                    ir_add_use(ctx, ival, j, use_pos, reg, use_flags, -input);
                } else if php_zend_type_core::flags_any_set(rule_of(ctx, child), IR_FUSED) {
                    debug_assert!(stack_pos < 4);
                    stack[stack_pos as usize] = child;
                    stack_pos += 1;
                } else if rule_of(ctx, child) == (IR_SKIPPED | IR_RLOAD as u32) {
                    ir_set_alocated_reg(ctx, input, j, (*base(&*(ctx), child)).op2 as i8);
                }
            }
            j += 1;
        }
        if php_zend_type_core::value_is_zero(stack_pos) {
            break;
        }
        stack_pos -= 1;
        input = stack[stack_pos as usize];
    }
    }
}

/// ir_compute_live_ranges (ir_ra.c:1270-1562, #else
/// variant).
pub fn ir_compute_live_ranges(ctx: *mut ir_ctx) -> c_int {
    unsafe {
    if (*ctx).flags2 & IR_LINEAR == 0 || php_zend_type_core::ptr_is_absent((*ctx).vregs.is_null()) {
        return 0;
    }
    if php_zend_type_core::ptr_is_present((*ctx).rules.is_null()) {
        (*ctx).regs = ir_mem_malloc(
            core::mem::size_of::<ir_regs>() * (*ctx).insns_count as usize,
        ) as *mut ir_regs;
        core::ptr::write_bytes(
            (*ctx).regs as *mut u8,
            IR_REG_NONE as u8,
            core::mem::size_of::<ir_regs>() * (*ctx).insns_count as usize,
        );
    }
    set_ctx_vars(ctx, IR_UNUSED);
    (*ctx).flags2 &= !IR_LR_HAVE_DESSA_MOVES;
    (*ctx).live_intervals = ir_mem_calloc(
        ((*ctx).vregs_count + 1 + IR_REG_SET_NUM) as usize,
        core::mem::size_of::<*mut ir_live_interval>(),
    ) as *mut *mut ir_live_interval;
    if php_zend_type_core::ptr_is_absent((*ctx).arena.is_null()) {
        (*ctx).arena = ir_arena_create(16 * 1024);
    }
    let live_outs = ir_mem_calloc(
        ((*ctx).cfg_blocks_count + 1 + (*ctx).entries_count) as usize,
        core::mem::size_of::<u32>(),
    ) as *mut u32;
    let mut live_lists = ir_list { a: ir_array { refs: core::ptr::null_mut(), size: 0 }, len: 0 };
    ir_list_init(&mut live_lists, 1024);
    ir_compute_live_sets(ctx, live_outs, &mut live_lists);
    let live_in_block = ir_mem_calloc(
        ((*ctx).vregs_count + 1) as usize,
        core::mem::size_of::<u32>(),
    ) as *mut u32;

    let mut b = (*ctx).cfg_blocks_count;
    while php_zend_type_core::value_is_positive(b) {
        let bb = bb_at(&*(ctx), b);
        debug_assert!(php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE));
        let mut n = *live_outs.add(b as usize);
        while php_zend_type_core::value_is_nonzero(n) {
            let i = ir_list_at(&live_lists, n) as u32;
            *live_in_block.add(i as usize) = b;
            ir_add_prev_live_range(
                ctx,
                i as i32,
                live_pos_from_ref((*bb).start),
                end_live_pos((*bb).end),
            );
            n = ir_list_at(&live_lists, n - 1) as u32;
        }
        if php_zend_type_core::value_is_one((*bb).successors_count) {
            let succ = *(*ctx).cfg_edges.add((*bb).successors as usize);
            let succ_bb = bb_at(&*(ctx), succ);
            if php_zend_type_core::flags_any_set((*succ_bb).flags, IR_BB_HAS_PHI) {
                let use_list = (*ctx).use_lists.offset((*succ_bb).start as isize);
                let k = ir_phi_input_number(ctx, succ_bb, b) as i32;
                debug_assert!(php_zend_type_core::value_is_nonzero(k));
                let mut nn = (*use_list).count;
                let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
                while php_zend_type_core::value_is_positive(nn) {
                    let use_ = *p;
                    let insn = base(&*(ctx), use_);
                    if (*insn).op == IR_PHI {
                        let input = ops_of(insn, k);
                        if php_zend_type_core::value_is_positive(input) {
                            let v = vreg_of(ctx, input);
                            if php_zend_type_core::value_is_nonzero(v) {
                                let ival = ival_at(ctx, v);
                                ir_add_phi_use(ctx, ival, k, def_live_pos((*bb).end), use_);
                            }
                        }
                    }
                    p = p.add(1);
                    nn -= 1;
                }
            }
        }
        let mut ref_ = (*bb).end;
        let mut insn = base(&*(ctx), ref_);
        if (*insn).op == IR_END || (*insn).op == IR_LOOP_END {
            ref_ = *(*ctx).prev_ref.offset(ref_ as isize);
        }
        while ref_ > (*bb).start {
            let mut constraints = ir_target_constraints::zeroed();
            let def_flags: u32;
            if php_zend_type_core::ptr_is_present((*ctx).rules.is_null()) {
                if rule_of(ctx, ref_) & (IR_FUSED | IR_SKIPPED) != 0 {
                    if ((rule_of(ctx, ref_) & IR_RULE_MASK) == IR_VAR as u32
                        || (rule_of(ctx, ref_) & IR_RULE_MASK) == IR_ALLOCA as u32)
                        && (*(*ctx).use_lists.offset(ref_ as isize)).count > 0
                    {
                        insn = base(&*(ctx), ref_);
                        if (*insn).op != IR_VADDR && (*insn).op != IR_PARAM {
                            (*insn).op3 = ctx_vars(ctx);
                            set_ctx_vars(ctx, ref_);
                        }
                    }
                    ref_ = *(*ctx).prev_ref.offset(ref_ as isize);
                    continue;
                }
                def_flags = ir_get_target_constraints(ctx, ref_, &mut constraints) as u32;
                let mut nn = constraints.tmps_count as i32;
                while php_zend_type_core::value_is_positive(nn) {
                    nn -= 1;
                    let tmp = constraints.tmp_regs[nn as usize];
                    if php_zend_type_core::value_is_nonzero(tmp.type_) {
                        ir_add_tmp(ctx, ref_, ref_, tmp.num as i32, tmp);
                    } else {
                        ir_add_fixed_live_range(
                            ctx,
                            tmp.reg(),
                            live_pos_from_ref(ref_) + tmp.start as ir_ref,
                            live_pos_from_ref(ref_) + tmp.end as ir_ref,
                        );
                    }
                }
            } else {
                def_flags = 0;
                constraints.def_reg = IR_REG_NONE;
                constraints.hints_count = 0;
            }
            insn = base(&*(ctx), ref_);
            let v = vreg_of(ctx, ref_);
            if php_zend_type_core::value_is_nonzero(v) {
                if (*insn).op != IR_PHI {
                    let def_pos: ir_live_pos;
                    let mut hint_ref: ir_ref = 0;
                    let reg = constraints.def_reg;
                    if reg != IR_REG_NONE {
                        def_pos = save_live_pos(ref_);
                        if (*insn).op == IR_PARAM || (*insn).op == IR_RLOAD {
                            ir_add_fixed_live_range(
                                ctx,
                                reg,
                                live_pos_from_ref((*bb).start),
                                def_pos,
                            );
                        }
                    } else if php_zend_type_core::flags_any_set(def_flags, IR_DEF_REUSES_OP1_REG) {
                        if !ir_is_const_ref((*insn).op1) && vreg_of(ctx, (*insn).op1) != 0 {
                            hint_ref = (*insn).op1;
                        }
                        if php_zend_type_core::flags_any_set(def_flags, IR_DEF_CONFLICTS_WITH_INPUT_REGS) {
                            def_pos = use_live_pos(ref_);
                        } else {
                            def_pos = load_live_pos(ref_);
                        }
                    } else if php_zend_type_core::flags_any_set(def_flags, IR_DEF_CONFLICTS_WITH_INPUT_REGS) {
                        def_pos = load_live_pos(ref_);
                    } else {
                        if (*insn).op == IR_PARAM {
                            (*ival_at(ctx, v)).flags |= IR_LIVE_INTERVAL_MEM_PARAM;
                        }
                        def_pos = def_live_pos(ref_);
                    }
                    let ival = ir_fix_live_range(
                        ctx,
                        v as i32,
                        live_pos_from_ref((*bb).start),
                        def_pos,
                    );
                    (*ival).type_ = (*insn).type_;
                    ir_add_use(ctx, ival, 0, def_pos, reg, def_flags as u8, hint_ref);
                } else {
                    let mut ival = ival_at(ctx, v);
                    if php_zend_type_core::ptr_is_absent(ival.is_null()) {
                        ival = ir_add_live_range(
                            ctx,
                            v as i32,
                            def_live_pos(ref_),
                            use_live_pos(ref_),
                        );
                    }
                    (*ival).type_ = (*insn).type_;
                    ir_add_use(
                        ctx,
                        ival,
                        0,
                        def_live_pos(ref_),
                        IR_REG_NONE,
                        IR_USE_SHOULD_BE_IN_REG as u8,
                        0,
                    );
                    ref_ = *(*ctx).prev_ref.offset(ref_ as isize);
                    continue;
                }
            } else if php_zend_type_core::flags_any_set(def_flags, IR_EXTEND_INPUTS_TO_NEXT) {
                let next = ir_next_control(ctx, ref_);
                debug_assert!((*insn).op == IR_SNAPSHOT);
                let mut j: i32 = 2;
                while j <= (*insn).inputs_count as i32 {
                    let input = ops_of(insn, j);
                    if php_zend_type_core::value_is_positive(input) {
                        let vv = vreg_of(ctx, input);
                        debug_assert!(php_zend_type_core::value_is_nonzero(vv));
                        let mut use_pos = use_live_pos(next);
                        let ival: *mut ir_live_interval;
                        if *live_in_block.add(vv as usize) != b {
                            *live_in_block.add(vv as usize) = b;
                            ival = ir_add_live_range(
                                ctx,
                                vv as i32,
                                live_pos_from_ref((*bb).start),
                                use_pos,
                            );
                        } else {
                            ival = ival_at(ctx, vv);
                        }
                        use_pos = use_live_pos(ref_);
                        ir_add_use(ctx, ival, j, use_pos, IR_REG_NONE, 0, IR_UNUSED);
                    }
                    j += 1;
                }
                ref_ = *(*ctx).prev_ref.offset(ref_ as isize);
                continue;
            }
            debug_assert!(
                (*insn).op != IR_PHI
                    && (php_zend_type_core::ptr_is_absent((*ctx).rules.is_null())
                        || rule_of(ctx, ref_) & (IR_FUSED | IR_SKIPPED) == 0)
            );
            let flags = op_flags((*insn).op);
            let mut j: i32 = 1;
            if flags & (IR_OP_FLAG_CONTROL | IR_OP_FLAG_MEM | IR_OP_FLAG_PINNED) != 0 {
                j += 1;
            }
            while j <= (*insn).inputs_count as i32 {
                let input = ops_of(insn, j);
                let reg = if j < constraints.hints_count as i32 {
                    constraints.hints[j as usize]
                } else {
                    IR_REG_NONE
                };
                let mut hint_ref: ir_ref = 0;
                if php_zend_type_core::value_is_positive(input) {
                    let vv = vreg_of(ctx, input);
                    if php_zend_type_core::value_is_nonzero(vv) {
                        let mut use_pos = use_live_pos(ref_);
                        if reg != IR_REG_NONE {
                            use_pos = load_live_pos(ref_);
                            ir_add_fixed_live_range(
                                ctx,
                                reg,
                                use_pos,
                                use_pos + IR_USE_SUB_REF,
                            );
                        } else if php_zend_type_core::flags_any_set(def_flags, IR_DEF_REUSES_OP1_REG) {
                            if php_zend_type_core::value_is_one(j) {
                                if php_zend_type_core::flags_any_set(def_flags, IR_DEF_CONFLICTS_WITH_INPUT_REGS) {
                                    use_pos = use_live_pos(ref_);
                                } else {
                                    use_pos = load_live_pos(ref_);
                                }
                                debug_assert!(vreg_of(ctx, ref_) != 0);
                                hint_ref = ref_;
                            } else if input == (*insn).op1 {
                                use_pos = load_live_pos(ref_);
                            }
                        }
                        let ival: *mut ir_live_interval;
                        if *live_in_block.add(vv as usize) != b {
                            *live_in_block.add(vv as usize) = b;
                            ival = ir_add_live_range(
                                ctx,
                                vv as i32,
                                live_pos_from_ref((*bb).start),
                                use_pos,
                            );
                        } else {
                            ival = ival_at(ctx, vv);
                        }
                        ir_add_use(
                            ctx,
                            ival,
                            j,
                            use_pos,
                            reg,
                            ir_use_flags(def_flags, j),
                            hint_ref,
                        );
                    } else {
                        if php_zend_type_core::ptr_is_present((*ctx).rules.is_null()) {
                            if rule_of(ctx, input) & (IR_FUSED | IR_SKIPPED) == IR_FUSED {
                                ir_add_fusion_ranges(ctx, ref_, input, bb, live_in_block, b);
                            } else if rule_of(ctx, input) == (IR_SKIPPED | IR_RLOAD as u32) {
                                ir_set_alocated_reg(
                                    ctx,
                                    ref_,
                                    j,
                                    (*base(&*(ctx), input)).op2 as i8,
                                );
                            }
                        }
                        if reg != IR_REG_NONE {
                            let use_pos = load_live_pos(ref_);
                            ir_add_fixed_live_range(
                                ctx,
                                reg,
                                use_pos,
                                use_pos + IR_USE_SUB_REF,
                            );
                        }
                    }
                } else if reg != IR_REG_NONE {
                    let use_pos = load_live_pos(ref_);
                    ir_add_fixed_live_range(ctx, reg, use_pos, use_pos + IR_USE_SUB_REF);
                }
                j += 1;
            }
            ref_ = *(*ctx).prev_ref.offset(ref_ as isize);
        }
        b -= 1;
    }
    if php_zend_type_core::ptr_is_present((*ctx).entries.is_null()) {
        let mut i: u32 = 0;
        while i < (*ctx).entries_count {
            let b = *(*ctx).entries.add(i as usize);
            let bb = bb_at(&*(ctx), b);
            debug_assert!(php_zend_type_core::value_is_one((*bb).predecessors_count));
            ir_add_osr_entry_loads(
                ctx,
                bb,
                *live_outs.add(((*ctx).cfg_blocks_count + 1 + i) as usize),
                &mut live_lists,
                b,
            );
            i += 1;
        }
        if php_zend_type_core::ptr_is_present((*ctx).osr_entry_loads.is_null()) {
            ir_list_push((*ctx).osr_entry_loads as *mut ir_list, 0);
        }
    }
    ir_list_free(&mut live_lists);
    ir_mem_free(live_outs as *mut c_void);
    ir_mem_free(live_in_block as *mut c_void);
    1
    }
}

/// ir_ivals_overlap (ir_ra.c:1568-1587).
fn ir_ivals_overlap(
    mut lrg1: *mut ir_live_range,
    mut lrg2: *mut ir_live_range,
) -> ir_live_pos {
    loop {
        if php_zend_helpers::ptr_mut(lrg2).start < php_zend_helpers::ptr_mut(lrg1).end {
            if php_zend_helpers::ptr_mut(lrg1).start < php_zend_helpers::ptr_mut(lrg2).end {
                return core::cmp::max(php_zend_helpers::ptr_mut(lrg1).start, php_zend_helpers::ptr_mut(lrg2).start);
            } else {
                lrg2 = php_zend_helpers::ptr_mut(lrg2).next;
                if php_zend_type_core::ptr_is_absent(lrg2.is_null()) {
                    return 0;
                }
            }
        } else {
            lrg1 = php_zend_helpers::ptr_mut(lrg1).next;
            if php_zend_type_core::ptr_is_absent(lrg1.is_null()) {
                return 0;
            }
        }
    }
    }

/// ir_vregs_overlap (ir_ra.c:1589-1601).
fn ir_vregs_overlap(ctx: *mut ir_ctx, r1: u32, r2: u32) -> ir_live_pos {
    let ival1 = ival_at(ctx, r1);
    let ival2 = ival_at(ctx, r2);
    ir_ivals_overlap(&mut php_zend_helpers::ptr_mut(ival1).range, &mut php_zend_helpers::ptr_mut(ival2).range)
    }

/// ir_ivals_inside (ir_ra.c:1603-1615).
fn ir_ivals_inside(
    mut parent: *mut ir_live_range,
    mut child: *mut ir_live_range,
) -> bool {
    unsafe {
    loop {
        while php_zend_type_core::ptr_is_present(parent.is_null()) && (*parent).end < (*child).start {
            parent = (*parent).next;
        }
        if php_zend_type_core::ptr_is_absent(parent.is_null())
            || (*parent).start > (*child).start
            || (*parent).end < (*child).end
        {
            return false;
        }
        child = (*child).next;
        if php_zend_type_core::ptr_is_absent(child.is_null()) {
            break;
        }
    }
    true
    }
}

/// ir_vregs_inside (ir_ra.c:1617-1632).
fn ir_vregs_inside(ctx: *mut ir_ctx, parent: u32, child: u32) -> bool {
    unsafe {
    let child_ival = ival_at(ctx, child);
    let parent_ival = ival_at(ctx, parent);
    if ((*child_ival).flags | (*parent_ival).flags) & IR_LIVE_INTERVAL_COALESCED != 0 {
        return false;
    }
    ir_ivals_inside(&mut (*parent_ival).range, &mut (*child_ival).range)
    }
}

/// ir_vregs_join (ir_ra.c:1634-1694).
fn ir_vregs_join(ctx: *mut ir_ctx, r1: u32, r2: u32) {
    unsafe {
    let ival = ival_at(ctx, r2);
    let mut live_range: *mut ir_live_range = &mut (*ival).range;
    ir_add_live_range(ctx, r1 as i32, (*live_range).start, (*live_range).end);
    live_range = (*live_range).next;
    while php_zend_type_core::ptr_is_present(live_range.is_null()) {
        let next = (*live_range).next;
        (*live_range).next = (*ctx).unused_ranges;
        (*ctx).unused_ranges = live_range;
        ir_add_live_range(ctx, r1 as i32, (*live_range).start, (*live_range).end);
        live_range = next;
    }
    // merge sorted use_pos lists
    let mut prev: *mut *mut ir_use_pos = &mut (*ival_at(ctx, r1)).use_pos;
    let mut use_pos = (*ival).use_pos;
    while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
        if php_zend_type_core::value_is_positive((*use_pos).hint_ref) && vreg_of(ctx, (*use_pos).hint_ref) == r1 {
            (*use_pos).hint_ref = 0;
        }
        while php_zend_type_core::ptr_is_present((*prev).is_null())
            && ((**prev).pos < (*use_pos).pos
                || ((**prev).pos == (*use_pos).pos
                    && (php_zend_type_core::value_is_zero((*use_pos).op_num)
                        || ((**prev).op_num != 0
                            && (**prev).op_num < (*use_pos).op_num))))
        {
            if (**prev).hint_ref > 0 && vreg_of(ctx, (**prev).hint_ref) == r2 {
                (**prev).hint_ref = 0;
            }
            prev = &mut (**prev).next;
        }
        let next_pos = (*use_pos).next;
        (*use_pos).next = *prev;
        *prev = use_pos;
        prev = &mut (*use_pos).next;
        use_pos = next_pos;
    }
    let mut use_pos = *prev;
    while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
        if php_zend_type_core::value_is_positive((*use_pos).hint_ref) && vreg_of(ctx, (*use_pos).hint_ref) == r2 {
            (*use_pos).hint_ref = 0;
        }
        use_pos = (*use_pos).next;
    }
    (*ival_at(ctx, r1)).flags |= IR_LIVE_INTERVAL_COALESCED
        | ((*ival).flags
            & (IR_LIVE_INTERVAL_HAS_HINT_REGS | IR_LIVE_INTERVAL_HAS_HINT_REFS));
    if php_zend_type_core::flags_any_set((*ival).flags, IR_LIVE_INTERVAL_MEM_PARAM) {
        debug_assert!((*ival_at(ctx, r1)).flags & IR_LIVE_INTERVAL_MEM_PARAM == 0);
        (*ival_at(ctx, r1)).flags |= IR_LIVE_INTERVAL_MEM_PARAM;
    }
    set_ival_at(ctx, r2, core::ptr::null_mut());
    }
}

/// ir_vregs_coalesce (ir_ra.c:1696-1738).
fn ir_vregs_coalesce(
    ctx: *mut ir_ctx,
    v1: u32,
    v2: u32,
    from: ir_ref,
    to: ir_ref,
) {
    let f1 = php_zend_helpers::ptr_mut(ival_at(ctx, v1)).flags;
    let f2 = php_zend_helpers::ptr_mut(ival_at(ctx, v2)).flags;
    if php_zend_type_core::flags_any_set(f1, IR_LIVE_INTERVAL_COALESCED) && php_zend_type_core::flags_are_clear(f2, IR_LIVE_INTERVAL_COALESCED) {
        ir_vregs_join(ctx, v1, v2);
        set_vreg_of(ctx, to, v1);
    } else if php_zend_type_core::flags_any_set(f2, IR_LIVE_INTERVAL_COALESCED) && php_zend_type_core::flags_are_clear(f1, IR_LIVE_INTERVAL_COALESCED) {
        ir_vregs_join(ctx, v2, v1);
        set_vreg_of(ctx, from, v2);
    } else if from < to {
        ir_vregs_join(ctx, v1, v2);
        if php_zend_type_core::flags_any_set(f2, IR_LIVE_INTERVAL_COALESCED) {
            let mut i: ir_ref = 1;
            while i < php_zend_helpers::ptr_mut(ctx).insns_count {
                if vreg_of(ctx, i) == v2 {
                    set_vreg_of(ctx, i, v1);
                }
                i += 1;
            }
        } else {
            set_vreg_of(ctx, to, v1);
        }
    } else {
        ir_vregs_join(ctx, v2, v1);
        if php_zend_type_core::flags_any_set(f1, IR_LIVE_INTERVAL_COALESCED) {
            let mut i: ir_ref = 1;
            while i < php_zend_helpers::ptr_mut(ctx).insns_count {
                if vreg_of(ctx, i) == v1 {
                    set_vreg_of(ctx, i, v2);
                }
                i += 1;
            }
        } else {
            set_vreg_of(ctx, from, v2);
        }
    }
    }

/// ir_add_phi_move (ir_ra.c:1740-1755).
fn ir_add_phi_move(ctx: *mut ir_ctx, b: u32, from: ir_ref, to: ir_ref) {
    unsafe {
    if ir_is_const_ref(from) || vreg_of(ctx, from) != vreg_of(ctx, to) {
        (*bb_at(&*(ctx), b)).flags &= !IR_BB_EMPTY;
        (*bb_at(&*(ctx), b)).flags |= IR_BB_DESSA_MOVES;
        (*ctx).flags2 |= IR_LR_HAVE_DESSA_MOVES;
    }
    }
}

#[repr(C)]
struct ir_coalesce_block {
    b: u32,
    loop_depth: u32,
}

/// ir_block_cmp (ir_ra.c:1757-1773). Note: equal blocks
/// compare as 1, as in C.
extern "C" fn ir_block_cmp(b1: *const c_void, b2: *const c_void) -> c_int {
    {
    let d1 = b1 as *const ir_coalesce_block;
    let d2 = b2 as *const ir_coalesce_block;
    if php_zend_helpers::ptr_mut_c(d1).loop_depth > php_zend_helpers::ptr_mut_c(d2).loop_depth {
        -1
    } else if php_zend_helpers::ptr_mut_c(d1).loop_depth == php_zend_helpers::ptr_mut_c(d2).loop_depth {
        if php_zend_helpers::ptr_mut_c(d1).b < php_zend_helpers::ptr_mut_c(d2).b {
            -1
        } else {
            1
        }
    } else {
        1
    }
    }
}

/// ir_swap_operands (ir_ra.c:1775-1839).
fn ir_swap_operands(ctx: *mut ir_ctx, i: ir_ref, insn: *mut ir_insn) {
    unsafe {
    let pos = use_live_pos(i);
    let load_pos = load_live_pos(i);
    let mut p1: *mut ir_use_pos = core::ptr::null_mut();
    let mut p2: *mut ir_use_pos = core::ptr::null_mut();
    let tmp = (*insn).op1;
    (*insn).op1 = (*insn).op2;
    (*insn).op2 = tmp;
    let ival = ival_at(ctx, vreg_of(ctx, (*insn).op1));
    let mut p = (*ival).use_pos;
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        if (*p).pos == pos {
            (*p).pos = load_pos;
            (*p).op_num = 1;
            p1 = p;
            break;
        }
        p = (*p).next;
    }
    let ival = ival_at(ctx, vreg_of(ctx, i));
    let mut p = (*ival).use_pos;
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        if (*p).pos == load_pos {
            (*p).hint_ref = (*insn).op1;
            break;
        }
        p = (*p).next;
    }
    if php_zend_type_core::value_is_positive((*insn).op2) && vreg_of(ctx, (*insn).op2) != 0 {
        let ival = ival_at(ctx, vreg_of(ctx, (*insn).op2));
        let mut r: *mut ir_live_range = &mut (*ival).range;
        while php_zend_type_core::ptr_is_present(r.is_null()) {
            if (*r).end == load_pos {
                (*r).end = pos;
                if php_zend_type_core::ptr_is_absent((*r).next.is_null()) {
                    (*ival).end = pos;
                }
                break;
            }
            r = (*r).next;
        }
        let mut p = (*ival).use_pos;
        while php_zend_type_core::ptr_is_present(p.is_null()) {
            if (*p).pos == load_pos {
                (*p).pos = pos;
                (*p).op_num = 2;
                p2 = p;
                break;
            }
            p = (*p).next;
        }
    }
    if php_zend_type_core::ptr_is_present(p1.is_null()) && php_zend_type_core::ptr_is_present(p2.is_null()) {
        let tmp = (*p1).flags;
        (*p1).flags = (*p2).flags;
        (*p2).flags = tmp;
    }
    }
}

/// ir_hint_conflict (ir_ra.c:1841-1869).
fn ir_hint_conflict(ctx: *mut ir_ctx, ref_: ir_ref, use_: i32, def: i32) -> c_int {
    unsafe {
    let mut r1: ir_reg = IR_REG_NONE;
    let mut r2: ir_reg = IR_REG_NONE;
    let mut p = (*ival_at(ctx, use_ as u32)).use_pos;
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        if ir_live_pos_to_ref((*p).pos) == ref_ {
            break;
        }
        if (*p).hint != IR_REG_NONE {
            r1 = (*p).hint;
        }
        p = (*p).next;
    }
    let mut p = (*ival_at(ctx, def as u32)).use_pos;
    while php_zend_type_core::ptr_is_present(p.is_null()) {
        if ir_live_pos_to_ref((*p).pos) > ref_ && (*p).hint != IR_REG_NONE {
            r2 = (*p).hint;
            break;
        }
        p = (*p).next;
    }
    (r1 != r2 && r1 != IR_REG_NONE && r2 != IR_REG_NONE) as c_int
    }
}

/// ir_try_swap_operands (ir_ra.c:1871-1911).
fn ir_try_swap_operands(ctx: *mut ir_ctx, i: ir_ref, insn: *mut ir_insn) -> c_int {
    unsafe {
    if vreg_of(ctx, (*insn).op1) != 0
        && vreg_of(ctx, (*insn).op1) != vreg_of(ctx, i)
        && ir_vregs_overlap(ctx, vreg_of(ctx, (*insn).op1), vreg_of(ctx, i)) == 0
        && ir_hint_conflict(
            ctx,
            i,
            vreg_of(ctx, (*insn).op1) as i32,
            vreg_of(ctx, i) as i32,
        ) == 0
    {
        // pass
    } else if vreg_of(ctx, (*insn).op2) != 0 && vreg_of(ctx, (*insn).op2) != vreg_of(ctx, i) {
        let pos = use_live_pos(i);
        let load_pos = load_live_pos(i);
        let ival = ival_at(ctx, vreg_of(ctx, (*insn).op2));
        let mut r: *mut ir_live_range = &mut (*ival).range;
        if php_zend_type_core::flags_any_set((*ival).flags, IR_LIVE_INTERVAL_MEM_PARAM)
            && (*(*ctx).use_lists.offset((*insn).op2 as isize)).count == 1
        {
            return 0;
        }
        while php_zend_type_core::ptr_is_present(r.is_null()) {
            if (*r).end == pos {
                (*r).end = load_pos;
                if php_zend_type_core::ptr_is_absent((*r).next.is_null()) {
                    (*ival).end = load_pos;
                }
                if ir_vregs_overlap(ctx, vreg_of(ctx, (*insn).op2), vreg_of(ctx, i)) == 0
                    && ir_hint_conflict(
                        ctx,
                        i,
                        vreg_of(ctx, (*insn).op2) as i32,
                        vreg_of(ctx, i) as i32,
                    ) == 0
                {
                    ir_swap_operands(ctx, i, insn);
                    return 1;
                } else {
                    (*r).end = pos;
                    if php_zend_type_core::ptr_is_absent((*r).next.is_null()) {
                        (*ival).end = pos;
                    }
                }
                break;
            }
            r = (*r).next;
        }
    }
    0
    }
}

/// ir_coalesce (ir_ra.c:1913-2116).
pub fn ir_coalesce(ctx: *mut ir_ctx) -> c_int {
    unsafe {
    let mut count: u32 = 0;
    let mut compact = false;
    let list = ir_mem_malloc(
        core::mem::size_of::<ir_coalesce_block>() * (*ctx).cfg_blocks_count as usize,
    ) as *mut ir_coalesce_block;
    let visited = ir_bitset_malloc((*ctx).cfg_blocks_count + 1);
    let mut b: u32 = 1;
    while b <= (*ctx).cfg_blocks_count {
        let bb = bb_at(&*(ctx), b);
        debug_assert!(php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE));
        if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_HAS_PHI) {
            let mut k = (*bb).predecessors_count;
            if k > 1 {
                let use_list = (*ctx).use_lists.offset((*bb).start as isize);
                let mut n = (*use_list).count;
                debug_assert!(
                    k as i32 == (*base(&*(ctx), (*bb).start)).inputs_count as i32
                );
                let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
                while php_zend_type_core::value_is_positive(n) {
                    let use_ = *p;
                    let insn = base(&*(ctx), use_);
                    if (*insn).op == IR_PHI {
                        loop {
                            k -= 1;
                            let pred_b =
                                *(*ctx).cfg_edges.add(((*bb).predecessors + k) as usize);
                            if !ir_bitset_in(visited, pred_b) {
                                ir_bitset_incl(visited, pred_b);
                                (*list.add(count as usize)).b = pred_b;
                                (*list.add(count as usize)).loop_depth =
                                    (*bb_at(&*(ctx), pred_b)).loop_depth;
                                count += 1;
                            }
                            if php_zend_type_core::value_is_zero(k) {
                                break;
                            }
                        }
                        break;
                    }
                    p = p.add(1);
                    n -= 1;
                }
            }
        }
        b += 1;
    }
    ir_mem_free(visited as *mut c_void);
    qsort(
        list as *mut c_void,
        count as usize,
        core::mem::size_of::<ir_coalesce_block>(),
        ir_block_cmp,
    );
    while php_zend_type_core::value_is_positive(count) {
        count -= 1;
        let b = (*list.add(count as usize)).b;
        let bb = bb_at(&*(ctx), b);
        debug_assert!(php_zend_type_core::value_is_one((*bb).successors_count));
        let succ = *(*ctx).cfg_edges.add((*bb).successors as usize);
        let succ_bb = bb_at(&*(ctx), succ);
        debug_assert!((*succ_bb).predecessors_count > 1);
        let k = ir_phi_input_number(ctx, succ_bb, b) as i32;
        let use_list = (*ctx).use_lists.offset((*succ_bb).start as isize);
        let mut n = (*use_list).count;
        let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
        while php_zend_type_core::value_is_positive(n) {
            let use_ = *p;
            let insn = base(&*(ctx), use_);
            if (*insn).op == IR_PHI {
                let input = ops_of(insn, k);
                if php_zend_type_core::value_is_positive(input) && vreg_of(ctx, input) != 0 {
                    let v1 = vreg_of(ctx, input);
                    let v2 = vreg_of(ctx, use_);
                    if v1 == v2 {
                        // already coalesced
                    } else if ir_vregs_overlap(ctx, v1, v2) == 0 {
                        ir_vregs_coalesce(ctx, v1, v2, input, use_);
                        compact = true;
                    } else {
                        let mut coalesced_via_swap = false;
                        if php_zend_type_core::ptr_is_present((*ctx).rules.is_null())
                            && php_zend_type_core::flags_any_set(rule_of(ctx, input), IR_MAY_SWAP)
                        {
                            let input_insn = base(&*(ctx), input);
                            debug_assert!(
                                php_zend_type_core::flags_any_set(op_flags((*input_insn).op), IR_OP_FLAG_COMMUTATIVE)
                            );
                            if (*input_insn).op2 == use_
                                && (*input_insn).op1 != use_
                                && (*(*ival_at(ctx, v1)).use_pos).flags
                                    & (IR_DEF_REUSES_OP1_REG as u8)
                                    != 0
                            {
                                let mut r: *mut ir_live_range =
                                    &mut (*ival_at(ctx, v2)).range;
                                loop {
                                    if (*r).end == use_live_pos(input) {
                                        break;
                                    }
                                    r = (*r).next;
                                    if php_zend_type_core::ptr_is_absent(r.is_null()) {
                                        break;
                                    }
                                }
                                if php_zend_type_core::ptr_is_present(r.is_null()) {
                                    (*r).end = load_live_pos(input);
                                    if php_zend_type_core::ptr_is_absent((*r).next.is_null()) {
                                        (*ival_at(ctx, v2)).end = load_live_pos(input);
                                    }
                                    if ir_vregs_overlap(ctx, v1, v2) != 0 {
                                        (*r).end = use_live_pos(input);
                                        if php_zend_type_core::ptr_is_absent((*r).next.is_null()) {
                                            (*ival_at(ctx, v2)).end = use_live_pos(input);
                                        }
                                    } else {
                                        ir_swap_operands(ctx, input, input_insn);
                                        debug_assert!(
                                            ir_vregs_overlap(ctx, v1, v2) == 0
                                        );
                                        ir_vregs_coalesce(ctx, v1, v2, input, use_);
                                        compact = true;
                                        coalesced_via_swap = true;
                                    }
                                }
                            }
                        }
                        if !coalesced_via_swap {
                            ir_add_phi_move(ctx, b, input, use_);
                        }
                    }
                } else {
                    ir_add_phi_move(ctx, b, input, use_);
                }
            }
            p = p.add(1);
            n -= 1;
        }
    }
    ir_mem_free(list as *mut c_void);
    ir_hint_propagation(ctx);
    if php_zend_type_core::ptr_is_present((*ctx).rules.is_null()) {
        let mut i: ir_ref = 1;
        while i < (*ctx).insns_count {
            let rule = rule_of(ctx, i);
            if rule & (IR_MAY_SWAP | IR_MAY_REUSE) != 0 {
                let insn = base(&*(ctx), i);
                debug_assert!(vreg_of(ctx, i) != 0);
                if php_zend_type_core::flags_any_set(rule, IR_MAY_SWAP) {
                    debug_assert!(php_zend_type_core::flags_any_set(op_flags((*insn).op), IR_OP_FLAG_COMMUTATIVE));
                    if !(*ival_at(ctx, vreg_of(ctx, i))).use_pos.is_null()
                        && (*(*ival_at(ctx, vreg_of(ctx, i))).use_pos).flags
                            & (IR_DEF_REUSES_OP1_REG as u8)
                            != 0
                        && php_zend_type_core::value_is_positive((*insn).op2)
                        && php_zend_type_core::value_is_positive((*insn).op1)
                        && (*insn).op1 != (*insn).op2
                    {
                        ir_try_swap_operands(ctx, i, insn);
                    }
                } else {
                    debug_assert!(php_zend_type_core::flags_any_set(rule, IR_MAY_REUSE));
                    if php_zend_type_core::value_is_positive((*insn).op1)
                        && vreg_of(ctx, (*insn).op1) != 0
                        && vreg_of(ctx, i) != vreg_of(ctx, (*insn).op1)
                        && ir_vregs_inside(ctx, vreg_of(ctx, (*insn).op1), vreg_of(ctx, i))
                    {
                        let mut skip = false;
                        if php_zend_type_core::ptr_is_present((*ctx).binding.is_null()) {
                            let b1 = ir_binding_find(ctx, i);
                            let b2 = ir_binding_find(ctx, (*insn).op1);
                            if php_zend_type_core::value_is_nonzero(b1) && b1 != b2 {
                                skip = true;
                            }
                        }
                        if !skip {
                            ir_vregs_coalesce(
                                ctx,
                                vreg_of(ctx, i),
                                vreg_of(ctx, (*insn).op1),
                                i,
                                (*insn).op1,
                            );
                            compact = true;
                        }
                    }
                }
            }
            i += 1;
        }
    }
    if compact {
        let xlat = ir_mem_malloc(
            ((*ctx).vregs_count + 1) as usize * core::mem::size_of::<u32>(),
        ) as *mut u32;
        let mut n: ir_ref = 1;
        let mut i: ir_ref = 1;
        while i <= (*ctx).vregs_count {
            if !ival_at(ctx, i as u32).is_null() {
                *xlat.offset(i as isize) = n as u32;
                if i != n {
                    set_ival_at(ctx, n as u32, ival_at(ctx, i as u32));
                    (*ival_at(ctx, n as u32)).vreg = n;
                }
                n += 1;
            }
            i += 1;
        }
        n -= 1;
        if n != (*ctx).vregs_count {
            let j = (*ctx).vregs_count - n;
            let mut i = n + 1;
            while i <= n + IR_REG_SET_NUM {
                set_ival_at(ctx, i as u32, ival_at(ctx, (i + j) as u32));
                if !ival_at(ctx, i as u32).is_null() {
                    (*ival_at(ctx, i as u32)).vreg = i;
                }
                i += 1;
            }
            let mut j2: ir_ref = 1;
            while j2 < (*ctx).insns_count {
                if vreg_of(ctx, j2) != 0 {
                    set_vreg_of(ctx, j2, *xlat.offset(vreg_of(ctx, j2) as isize));
                }
                j2 += 1;
            }
            (*ctx).vregs_count = n;
        }
        ir_mem_free(xlat as *mut c_void);
    }
    1
    }
}



/// ir_gen_dessa_moves (ir_ra.c:2164-2337).
pub fn ir_gen_dessa_moves(
    ctx: *mut ir_ctx,
    b: u32,
    emit_copy: emit_copy_t,
    data: *mut c_void,
) -> c_int {
    unsafe {
    let mut n: u32 = 0;
    let mut have_constants_or_addresses = false;
    let bb = bb_at(&*(ctx), b);
    if php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_DESSA_MOVES) {
        return 0;
    }
    debug_assert!(php_zend_type_core::value_is_one((*bb).successors_count));
    let succ = *(*ctx).cfg_edges.add((*bb).successors as usize);
    let succ_bb = bb_at(&*(ctx), succ);
    debug_assert!((*succ_bb).predecessors_count > 1);
    let use_list = (*ctx).use_lists.offset((*succ_bb).start as isize);
    let k = ir_phi_input_number(ctx, succ_bb, b) as i32;
    let loc = ir_mem_malloc(
        ((*ctx).vregs_count + 1) as usize * 4 * core::mem::size_of::<ir_ref>(),
    ) as *mut ir_ref;
    let pred = loc.offset((*ctx).vregs_count as isize + 1);
    let src = pred.offset((*ctx).vregs_count as isize + 1);
    let dst = src.offset((*ctx).vregs_count as isize + 1);
    let len = ir_bitset_len(((*ctx).vregs_count + 1) as u32);
    let todo = ir_bitset_malloc(((*ctx).vregs_count + 1) as u32);
    let mut i = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while php_zend_type_core::value_is_positive(i) {
        let ref_ = *p;
        let insn = base(&*(ctx), ref_);
        if (*insn).op == IR_PHI {
            let input = ops_of(insn, k);
            if ir_is_const_ref(input) || vreg_of(ctx, input) == 0 {
                have_constants_or_addresses = true;
            } else if vreg_of(ctx, input) != vreg_of(ctx, ref_) {
                let s = vreg_of(ctx, input) as isize;
                let d = vreg_of(ctx, ref_) as isize;
                *src.offset(s) = input;
                *dst.offset(d) = ref_;
                *loc.offset(d) = 0;
                *pred.offset(s) = 0;
                ir_bitset_incl(todo, d as u32);
                n += 1;
            }
        }
        p = p.add(1);
        i -= 1;
    }
    if php_zend_type_core::value_is_positive(n) {
        *src = 0;
        *dst = 0;
        let ready = ir_bitset_malloc(((*ctx).vregs_count + 1) as u32);
        // IR_BITSET_FOREACH(todo, len, d)
        let mut set_ptr = todo;
        let mut idx: u32 = 0;
        while idx < len {
            let mut x = *set_ptr;
            while php_zend_type_core::value_is_nonzero(x) {
                let d = (IR_BITSET_BITS * idx + x.trailing_zeros()) as isize;
                x &= x - 1;
                let ref_ = *dst.offset(d);
                let insn = base(&*(ctx), ref_);
                debug_assert!((*insn).op == IR_PHI);
                let input = ops_of(insn, k);
                let s = vreg_of(ctx, input) as isize;
                *loc.offset(s) = s as ir_ref;
                *pred.offset(d) = s as ir_ref;
            }
            set_ptr = set_ptr.add(1);
            idx += 1;
        }
        let mut set_ptr = todo;
        let mut idx: u32 = 0;
        while idx < len {
            let mut x = *set_ptr;
            while php_zend_type_core::value_is_nonzero(x) {
                let i = (IR_BITSET_BITS * idx + x.trailing_zeros()) as isize;
                x &= x - 1;
                if *loc.offset(i) == 0 {
                    ir_bitset_incl(ready, i as u32);
                }
            }
            set_ptr = set_ptr.add(1);
            idx += 1;
        }
        loop {
            let mut bb2 = ir_bitset_pop_first(ready, len);
            while php_zend_type_core::value_is_nonnegative(bb2) {
                let a = *pred.offset(bb2 as isize);
                let c = *loc.offset(a as isize);
                emit_copy.unwrap()(
                    ctx,
                    (*base(&*(ctx), *dst.offset(bb2 as isize))).type_,
                    *src.offset(c as isize),
                    *dst.offset(bb2 as isize),
                    data,
                );
                ir_bitset_excl(todo, bb2 as u32);
                *loc.offset(a as isize) = bb2;
                *src.offset(bb2 as isize) = *dst.offset(bb2 as isize);
                if a == c && *pred.offset(a as isize) != 0 {
                    ir_bitset_incl(ready, a as u32);
                }
                bb2 = ir_bitset_pop_first(ready, len);
            }
            let bb2 = ir_bitset_pop_first(todo, len);
            if php_zend_type_core::value_is_negative(bb2) {
                break;
            }
            debug_assert!(bb2 != *loc.offset(*pred.offset(bb2 as isize) as isize));
            emit_copy.unwrap()(
                ctx,
                (*base(&*(ctx), *src.offset(bb2 as isize))).type_,
                *src.offset(bb2 as isize),
                0,
                data,
            );
            *loc.offset(bb2 as isize) = 0;
            ir_bitset_incl(ready, bb2 as u32);
        }
        ir_mem_free(ready as *mut c_void);
    }
    ir_mem_free(todo as *mut c_void);
    ir_mem_free(loc as *mut c_void);
    if have_constants_or_addresses {
        let mut i = (*use_list).count;
        let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
        while php_zend_type_core::value_is_positive(i) {
            let ref_ = *p;
            let insn = base(&*(ctx), ref_);
            if (*insn).op == IR_PHI {
                let input = ops_of(insn, k);
                if ir_is_const_ref(input) || vreg_of(ctx, input) == 0 {
                    emit_copy.unwrap()(ctx, (*insn).type_, input, ref_, data);
                }
            }
            p = p.add(1);
            i -= 1;
        }
    }
    1
    }
}

/// ir_ival_covers (ir_ra.c:2339-2351).
fn ir_ival_covers(ival: *mut ir_live_interval, position: ir_live_pos) -> bool {
    let mut live_range: *mut ir_live_range = &mut php_zend_helpers::ptr_mut(ival).range;
    loop {
        if position < php_zend_helpers::ptr_mut(live_range).end {
            return position >= php_zend_helpers::ptr_mut(live_range).start;
        }
        live_range = php_zend_helpers::ptr_mut(live_range).next;
        if php_zend_type_core::ptr_is_absent(live_range.is_null()) {
            break;
        }
    }
    false
    }

/// ir_ival_has_hole_between (ir_ra.c:2353-2367).
fn ir_ival_has_hole_between(
    ival: *mut ir_live_interval,
    from: ir_live_pos,
    to: ir_live_pos,
) -> bool {
    let mut r: *mut ir_live_range = &mut php_zend_helpers::ptr_mut(ival).range;
    while php_zend_type_core::ptr_is_present(r.is_null()) {
        if from < php_zend_helpers::ptr_mut(r).start {
            return true;
        } else if to <= php_zend_helpers::ptr_mut(r).end {
            return false;
        }
        r = php_zend_helpers::ptr_mut(r).next;
    }
    false
    }

/// ir_last_use_pos_before (ir_ra.c:2369-2381).
fn ir_last_use_pos_before(
    ival: *mut ir_live_interval,
    pos: ir_live_pos,
    flags: u8,
) -> ir_live_pos {
    unsafe {
    let mut ret: ir_live_pos = 0;
    let mut p = (*ival).use_pos;
    while php_zend_type_core::ptr_is_present(p.is_null()) && (*p).pos <= pos {
        if (*p).flags & flags != 0 {
            ret = (*p).pos;
        }
        p = (*p).next;
    }
    ret
    }
}

/// ir_first_use_pos_after (ir_ra.c:2383-2397).
fn ir_first_use_pos_after(
    ival: *mut ir_live_interval,
    pos: ir_live_pos,
    flags: u8,
) -> ir_live_pos {
    unsafe {
    let mut p = (*ival).use_pos;
    while php_zend_type_core::ptr_is_present(p.is_null()) && (*p).pos < pos {
        p = (*p).next;
    }
    if php_zend_type_core::ptr_is_present(p.is_null()) && (*p).pos == pos && php_zend_type_core::value_is_nonzero((*p).op_num) {
        p = (*p).next;
    }
    while php_zend_type_core::ptr_is_present(p.is_null()) && (*p).flags & flags == 0 {
        p = (*p).next;
    }
    if php_zend_type_core::ptr_is_present(p.is_null()) {
        (*p).pos
    } else {
        0x7fffffff
    }
    }
}

/// ir_block_from_live_pos (ir_ra.c:2399-2411).
fn ir_block_from_live_pos(ctx: *mut ir_ctx, pos: ir_live_pos) -> *mut ir_block {
    unsafe {
    let mut ref_ = ir_live_pos_to_ref(pos);
    let mut b = *(*ctx).cfg_map.offset(ref_ as isize);
    while php_zend_type_core::value_is_zero(b) {
        ref_ -= 1;
        debug_assert!(php_zend_type_core::value_is_positive(ref_));
        b = *(*ctx).cfg_map.offset(ref_ as isize);
    }
    debug_assert!(b <= (*ctx).cfg_blocks_count);
    bb_at(&*(ctx), b)
    }
}

/// ir_find_optimal_split_position (ir_ra.c:2413-2462).
/// bb->idom is the dom_parent slot.
fn ir_find_optimal_split_position(
    ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    min_pos: ir_live_pos,
    max_pos: ir_live_pos,
    prefer_max: bool,
) -> ir_live_pos {
    unsafe {
    if min_pos == max_pos {
        return max_pos;
    }
    debug_assert!(min_pos < max_pos);
    debug_assert!(min_pos >= (*ival).range.start);
    debug_assert!(max_pos < (*ival).end);
    let min_bb = ir_block_from_live_pos(ctx, min_pos);
    let mut max_bb = ir_block_from_live_pos(ctx, max_pos);
    if min_bb == max_bb || ir_ival_has_hole_between(ival, min_pos, max_pos) {
        return if prefer_max { max_pos } else { min_pos };
    }
    if php_zend_type_core::value_is_positive((*max_bb).loop_depth) {
        loop {
            let mut bb: *mut ir_block;
            if php_zend_type_core::flags_any_set((*max_bb).flags, IR_BB_LOOP_HEADER) {
                bb = max_bb;
            } else {
                debug_assert!(php_zend_type_core::value_is_nonzero((*max_bb).loop_header));
                bb = bb_at(&*(ctx), (*max_bb).loop_header);
            }
            bb = bb_at(&*(ctx), (*bb).dom_parent);
            if def_live_pos((*bb).end) < min_pos {
                break;
            }
            max_bb = bb;
            if php_zend_type_core::value_is_zero((*max_bb).loop_depth) {
                break;
            }
        }
        if def_live_pos((*max_bb).end) < max_pos {
            return def_live_pos((*max_bb).end);
        }
    }
    if load_live_pos((*max_bb).start) > min_pos {
        load_live_pos((*max_bb).start)
    } else {
        max_pos
    }
    }
}

/// ir_split_interval_at (ir_ra.c:2464-2558).
fn ir_split_interval_at(
    ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    mut pos: ir_live_pos,
) -> *mut ir_live_interval {
    unsafe {
    debug_assert!(pos > (*ival).range.start);
    (*ctx).flags2 |= IR_RA_HAVE_SPLITS;
    let mut p: *mut ir_live_range = &mut (*ival).range;
    let mut prev: *mut ir_live_range = core::ptr::null_mut();
    while php_zend_type_core::ptr_is_present(p.is_null()) && pos >= (*p).end {
        prev = p;
        p = (*prev).next;
    }
    debug_assert!(php_zend_type_core::ptr_is_present(p.is_null()));
    if pos < (*p).start {
        pos = (*p).start;
    }
    let mut use_pos = (*ival).use_pos;
    let mut prev_use_pos: *mut ir_use_pos = core::ptr::null_mut();
    (*ival).flags &= !(IR_LIVE_INTERVAL_HAS_HINT_REGS | IR_LIVE_INTERVAL_HAS_HINT_REFS);
    if (*p).start == pos {
        while php_zend_type_core::ptr_is_present(use_pos.is_null()) && pos > (*use_pos).pos {
            if (*use_pos).hint != IR_REG_NONE {
                (*ival).flags |= IR_LIVE_INTERVAL_HAS_HINT_REGS;
            }
            if php_zend_type_core::value_is_positive((*use_pos).hint_ref) {
                (*ival).flags |= IR_LIVE_INTERVAL_HAS_HINT_REFS;
            }
            prev_use_pos = use_pos;
            use_pos = (*use_pos).next;
        }
    } else {
        while php_zend_type_core::ptr_is_present(use_pos.is_null()) && pos >= (*use_pos).pos {
            if (*use_pos).hint != IR_REG_NONE {
                (*ival).flags |= IR_LIVE_INTERVAL_HAS_HINT_REGS;
            }
            if php_zend_type_core::value_is_positive((*use_pos).hint_ref) {
                (*ival).flags |= IR_LIVE_INTERVAL_HAS_HINT_REFS;
            }
            prev_use_pos = use_pos;
            use_pos = (*use_pos).next;
        }
    }
    let child = ir_arena_alloc(
        &mut (*ctx).arena,
        core::mem::size_of::<ir_live_interval>(),
    ) as *mut ir_live_interval;
    (*child).type_ = (*ival).type_;
    (*child).reg = IR_REG_NONE;
    (*child).flags = IR_LIVE_INTERVAL_SPLIT_CHILD;
    (*child).vreg = (*ival).vreg;
    (*child).stack_spill_pos = -1;
    (*child).range.start = pos;
    (*child).range.end = (*p).end;
    (*child).range.next = (*p).next;
    (*child).end = (*ival).end;
    (*child).use_pos = if php_zend_type_core::ptr_is_present(prev_use_pos.is_null()) {
        (*prev_use_pos).next
    } else {
        use_pos
    };
    (*child).next = (*ival).next;
    (*ival).next = child;
    if pos == (*p).start {
        (*prev).next = core::ptr::null_mut();
        (*ival).end = (*prev).end;
        (*p).next = (*ctx).unused_ranges;
        (*ctx).unused_ranges = p;
    } else {
        (*p).end = pos;
        (*ival).end = pos;
        (*p).next = core::ptr::null_mut();
    }
    if php_zend_type_core::ptr_is_present(prev_use_pos.is_null()) {
        (*prev_use_pos).next = core::ptr::null_mut();
    } else {
        (*ival).use_pos = core::ptr::null_mut();
    }
    let mut use_pos = (*child).use_pos;
    while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
        if (*use_pos).hint != IR_REG_NONE {
            (*child).flags |= IR_LIVE_INTERVAL_HAS_HINT_REGS;
        }
        if php_zend_type_core::value_is_positive((*use_pos).hint_ref) {
            (*child).flags |= IR_LIVE_INTERVAL_HAS_HINT_REFS;
        }
        use_pos = (*use_pos).next;
    }
    child
    }
}

/// ir_allocate_small_spill_slot (ir_ra.c:2560-2659).
fn ir_allocate_small_spill_slot(ctx: *mut ir_ctx, size: usize) -> i32 {
    unsafe {
    let data = (*ctx).data as *mut ir_reg_alloc_data;
    debug_assert!(php_zend_type_core::value_is_zero(size) || php_zend_type_core::value_is_one(size) || size == 2 || size == 4 || size == 8);
    let handled = |data: *mut ir_reg_alloc_data, idx: usize| -> *mut ir_live_interval {
        if php_zend_type_core::ptr_is_absent((*data).handled.is_null()) {
            core::ptr::null_mut()
        } else {
            *(*data).handled.add(idx)
        }
    };
    if !handled(data, size).is_null() {
        let ret = (*handled(data, size)).stack_spill_pos;
        *(*data).handled.add(size) = (*handled(data, size)).list_next;
        ret
    } else if size == 8 {
        let ret = (*ctx).stack_frame_size;
        (*ctx).stack_frame_size += 8;
        ret
    } else if size == 4 {
        if php_zend_type_core::value_is_nonzero((*data).unused_slot_4) {
            let ret = (*data).unused_slot_4;
            (*data).unused_slot_4 = 0;
            ret
        } else if !handled(data, 8).is_null() {
            let ret = (*handled(data, 8)).stack_spill_pos;
            *(*data).handled.add(8) = (*handled(data, 8)).list_next;
            (*data).unused_slot_4 = ret + 4;
            ret
        } else {
            let ret = (*ctx).stack_frame_size;
            (*data).unused_slot_4 = (*ctx).stack_frame_size + 4;
            (*ctx).stack_frame_size += 8;
            ret
        }
    } else if size == 2 {
        if php_zend_type_core::value_is_nonzero((*data).unused_slot_2) {
            let ret = (*data).unused_slot_2;
            (*data).unused_slot_2 = 0;
            ret
        } else if php_zend_type_core::value_is_nonzero((*data).unused_slot_4) {
            let ret = (*data).unused_slot_4;
            (*data).unused_slot_2 = (*data).unused_slot_4 + 2;
            (*data).unused_slot_4 = 0;
            ret
        } else if !handled(data, 4).is_null() {
            let ret = (*handled(data, 4)).stack_spill_pos;
            *(*data).handled.add(4) = (*handled(data, 4)).list_next;
            (*data).unused_slot_2 = ret + 2;
            ret
        } else if !handled(data, 8).is_null() {
            let ret = (*handled(data, 8)).stack_spill_pos;
            *(*data).handled.add(8) = (*handled(data, 8)).list_next;
            (*data).unused_slot_2 = ret + 2;
            (*data).unused_slot_4 = ret + 4;
            ret
        } else {
            let ret = (*ctx).stack_frame_size;
            (*data).unused_slot_2 = (*ctx).stack_frame_size + 2;
            (*data).unused_slot_4 = (*ctx).stack_frame_size + 4;
            (*ctx).stack_frame_size += 8;
            ret
        }
    } else if php_zend_type_core::value_is_one(size) {
        if php_zend_type_core::value_is_nonzero((*data).unused_slot_1) {
            let ret = (*data).unused_slot_1;
            (*data).unused_slot_1 = 0;
            ret
        } else if php_zend_type_core::value_is_nonzero((*data).unused_slot_2) {
            let ret = (*data).unused_slot_2;
            (*data).unused_slot_1 = (*data).unused_slot_2 + 1;
            (*data).unused_slot_2 = 0;
            ret
        } else if php_zend_type_core::value_is_nonzero((*data).unused_slot_4) {
            let ret = (*data).unused_slot_4;
            (*data).unused_slot_1 = (*data).unused_slot_4 + 1;
            (*data).unused_slot_2 = (*data).unused_slot_4 + 2;
            (*data).unused_slot_4 = 0;
            ret
        } else if !handled(data, 2).is_null() {
            let ret = (*handled(data, 2)).stack_spill_pos;
            *(*data).handled.add(2) = (*handled(data, 2)).list_next;
            (*data).unused_slot_1 = ret + 1;
            ret
        } else if !handled(data, 4).is_null() {
            let ret = (*handled(data, 4)).stack_spill_pos;
            *(*data).handled.add(4) = (*handled(data, 4)).list_next;
            (*data).unused_slot_1 = ret + 1;
            (*data).unused_slot_2 = ret + 2;
            ret
        } else if !handled(data, 8).is_null() {
            let ret = (*handled(data, 8)).stack_spill_pos;
            *(*data).handled.add(8) = (*handled(data, 8)).list_next;
            (*data).unused_slot_1 = ret + 1;
            (*data).unused_slot_2 = ret + 2;
            (*data).unused_slot_4 = ret + 4;
            ret
        } else {
            let ret = (*ctx).stack_frame_size;
            (*data).unused_slot_1 = (*ctx).stack_frame_size + 1;
            (*data).unused_slot_2 = (*ctx).stack_frame_size + 2;
            (*data).unused_slot_4 = (*ctx).stack_frame_size + 4;
            (*ctx).stack_frame_size += 8;
            ret
        }
    } else {
        IR_NULL
    }
    }
}

/// ir_allocate_spill_slot (ir_ra.c:2661-2664).
pub fn ir_allocate_spill_slot(ctx: *mut ir_ctx, type_: ir_type) -> i32 {
    ir_allocate_small_spill_slot(ctx, ir_type_size[type_ as usize] as usize)
    }

/// ir_allocate_big_spill_slot (ir_ra.c:2666-2686).
fn ir_allocate_big_spill_slot(ctx: *mut ir_ctx, mut size: i32) -> i32 {
    if size <= 8 {
        if size == 3 {
            size = 4;
        } else if size > 4 && size < 8 {
            size = 8;
        }
        return ir_allocate_small_spill_slot(ctx, size as usize);
    }
    php_zend_helpers::ptr_mut(ctx).flags2 |= IR_16B_FRAME_ALIGNMENT;
    let ret = ir_aligned_size(php_zend_helpers::ptr_mut(ctx).stack_frame_size as usize, 16) as i32;
    size = ir_aligned_size(size as usize, 8) as i32;
    php_zend_helpers::ptr_mut(ctx).stack_frame_size = ret + size;
    ret
    }

/// ir_get_first_reg_hint (ir_ra.c:2688-2703).
fn ir_get_first_reg_hint(
    _ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    available: ir_regset,
) -> ir_reg {
    let mut use_pos = php_zend_helpers::ptr_mut(ival).use_pos;
    while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
        let reg = php_zend_helpers::ptr_mut(use_pos).hint;
        if php_zend_type_core::value_is_nonnegative(reg) && ir_regset_in(available, reg as i32) {
            return reg;
        }
        use_pos = php_zend_helpers::ptr_mut(use_pos).next;
    }
    IR_REG_NONE
    }

/// ir_try_allocate_preferred_reg (ir_ra.c:2705-2741).
fn ir_try_allocate_preferred_reg(
    ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    available: ir_regset,
    free_until_pos: *mut ir_live_pos,
) -> ir_reg {
    unsafe {
    if php_zend_type_core::flags_any_set((*ival).flags, IR_LIVE_INTERVAL_HAS_HINT_REGS) {
        let mut use_pos = (*ival).use_pos;
        while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
            let reg = (*use_pos).hint;
            if php_zend_type_core::value_is_nonnegative(reg)
                && ir_regset_in(available, reg as i32)
                && (*ival).end <= *free_until_pos.offset(reg as isize)
            {
                return reg;
            }
            use_pos = (*use_pos).next;
        }
    }
    if php_zend_type_core::flags_any_set((*ival).flags, IR_LIVE_INTERVAL_HAS_HINT_REFS) {
        let mut use_pos = (*ival).use_pos;
        while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
            if php_zend_type_core::value_is_positive((*use_pos).hint_ref) {
                let reg = (*ival_at(ctx, vreg_of(ctx, (*use_pos).hint_ref))).reg;
                if php_zend_type_core::value_is_nonnegative(reg)
                    && ir_regset_in(available, reg as i32)
                    && (*ival).end <= *free_until_pos.offset(reg as isize)
                {
                    return reg;
                }
            }
            use_pos = (*use_pos).next;
        }
    }
    IR_REG_NONE
    }
}

/// ir_get_preferred_reg (ir_ra.c:2743-2763).
fn ir_get_preferred_reg(
    ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    available: ir_regset,
) -> ir_reg {
    let mut use_pos = php_zend_helpers::ptr_mut(ival).use_pos;
    while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
        let mut reg = php_zend_helpers::ptr_mut(use_pos).hint;
        if php_zend_type_core::value_is_nonnegative(reg) && ir_regset_in(available, reg as i32) {
            return reg;
        } else if php_zend_type_core::value_is_positive(php_zend_helpers::ptr_mut(use_pos).hint_ref) {
            reg = php_zend_helpers::ptr_mut(ival_at(ctx, vreg_of(ctx, php_zend_helpers::ptr_mut(use_pos).hint_ref))).reg;
            if php_zend_type_core::value_is_nonnegative(reg) && ir_regset_in(available, reg as i32) {
                return reg;
            }
        }
        use_pos = php_zend_helpers::ptr_mut(use_pos).next;
    }
    IR_REG_NONE
    }

/// ir_add_to_unhandled (ir_ra.c:2765-2796).
fn ir_add_to_unhandled(
    unhandled: *mut *mut ir_live_interval,
    ival: *mut ir_live_interval,
) {
    let pos = php_zend_helpers::ptr_mut(ival).range.start;
    let before = |a: *mut ir_live_interval, b: *mut ir_live_interval| -> bool {
        pos < php_zend_helpers::ptr_mut(b).range.start
            || (pos == php_zend_helpers::ptr_mut(b).range.start
                && php_zend_helpers::ptr_mut(a).flags
                    & (IR_LIVE_INTERVAL_HAS_HINT_REGS | IR_LIVE_INTERVAL_HAS_HINT_REFS)
                    != 0
                && php_zend_helpers::ptr_mut(b).flags
                    & (IR_LIVE_INTERVAL_HAS_HINT_REGS | IR_LIVE_INTERVAL_HAS_HINT_REFS)
                    == 0)
            || (pos == php_zend_helpers::ptr_mut(b).range.start && php_zend_helpers::ptr_mut(a).vreg > php_zend_helpers::ptr_mut(b).vreg)
    };
    if php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut(unhandled).is_null()) || before(ival, php_zend_helpers::ptr_read(unhandled)) {
        php_zend_helpers::ptr_mut(ival).list_next = php_zend_helpers::ptr_read(unhandled);
        php_zend_helpers::ptr_write(unhandled, ival);
    } else {
        let mut prev = php_zend_helpers::ptr_read(unhandled);
        while php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(prev).list_next.is_null()) {
            if before(ival, php_zend_helpers::ptr_mut(prev).list_next) {
                break;
            }
            prev = php_zend_helpers::ptr_mut(prev).list_next;
        }
        php_zend_helpers::ptr_mut(ival).list_next = php_zend_helpers::ptr_mut(prev).list_next;
        php_zend_helpers::ptr_mut(prev).list_next = ival;
    }
    }

/// ir_merge_to_unhandled (ir_ra.c:2798-2831; IR_DEBUG
/// sortedness assert maps to nothing).
fn ir_merge_to_unhandled(
    unhandled: *mut *mut ir_live_interval,
    mut ival: *mut ir_live_interval,
) {
    unsafe {
    if php_zend_type_core::ptr_is_absent((*unhandled).is_null()) {
        *unhandled = ival;
        while php_zend_type_core::ptr_is_present(ival.is_null()) {
            (*ival).list_next = (*ival).next;
            ival = (*ival).list_next;
        }
    } else {
        let mut prev: *mut *mut ir_live_interval = unhandled;
        while php_zend_type_core::ptr_is_present(ival.is_null()) {
            let pos = (*ival).range.start;
            while php_zend_type_core::ptr_is_present((*prev).is_null()) && pos >= (**prev).range.start {
                prev = &mut (**prev).list_next;
            }
            (*ival).list_next = *prev;
            *prev = ival;
            prev = &mut (*ival).list_next;
            ival = (*ival).next;
        }
    }
    }
}

/// ir_add_to_unhandled_spill (ir_ra.c:2833-2853).
fn ir_add_to_unhandled_spill(
    unhandled: *mut *mut ir_live_interval,
    ival: *mut ir_live_interval,
) {
    unsafe {
    let pos = (*ival).range.start;
    if php_zend_type_core::ptr_is_absent((*unhandled).is_null()) || pos <= (**unhandled).range.start {
        (*ival).list_next = *unhandled;
        *unhandled = ival;
    } else {
        let mut prev = *unhandled;
        while php_zend_type_core::ptr_is_present((*prev).list_next.is_null()) {
            if pos <= (*(*prev).list_next).range.start {
                break;
            }
            prev = (*prev).list_next;
        }
        (*ival).list_next = (*prev).list_next;
        (*prev).list_next = ival;
    }
    }
}

fn scratch_regset_of(mut ctx: *mut ir_ctx) -> ir_regset {
    {
    let data = php_zend_helpers::ptr_mut_c(ctx).data as *mut ir_reg_alloc_data;
    ir_scratch_regset[(php_zend_helpers::ptr_mut_c(php_zend_helpers::ptr_mut_c(data).cc).scratch_reg - IR_REG_NUM) as usize]
    }
}

/// ir_try_allocate_free_reg (ir_ra.c:2855-3057).
fn ir_try_allocate_free_reg(
    ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    active: *mut *mut ir_live_interval,
    inactive: *mut ir_live_interval,
    unhandled: *mut *mut ir_live_interval,
) -> ir_reg {
    unsafe {
    let mut free_until_pos: [ir_live_pos; IR_REG_NUM as usize] = [0; IR_REG_NUM as usize];
    let mut available: ir_regset;
    if ir_is_type_fp((*ival).type_) {
        available = ir_regset_fp();
        let mut i = IR_REG_FP_FIRST as i32;
        while i <= IR_REG_FP_LAST as i32 {
            free_until_pos[i as usize] = 0x7fffffff;
            i += 1;
        }
    } else {
        available = ir_regset_gp();
        if php_zend_type_core::flags_any_set((*ctx).flags, IR_USE_FRAME_POINTER) {
            available &= !ir_regset_of(IR_REG_FRAME_POINTER as i32);
        }
        let mut i = IR_REG_GP_FIRST as i32;
        while i <= IR_REG_GP_LAST as i32 {
            free_until_pos[i as usize] = 0x7fffffff;
            i += 1;
        }
    }
    available &= !((*ctx).fixed_regset as ir_regset);
    let mut other = *active;
    while php_zend_type_core::ptr_is_present(other.is_null()) {
        let reg = (*other).reg as i32;
        debug_assert!(php_zend_type_core::value_is_nonnegative(reg));
        if reg >= IR_REG_NUM as i32 {
            available &= !ir_scratch_regset[(reg - IR_REG_NUM as i32) as usize];
        } else {
            available &= !ir_regset_of(reg);
        }
        other = (*other).list_next;
    }
    let mut overlapped: ir_regset = IR_REGSET_EMPTY;
    let mut other = inactive;
    let pos = (*ival).end;
    while php_zend_type_core::ptr_is_present(other.is_null()) {
        if (*(*other).current_range).start < pos {
            let next = ir_ivals_overlap(&mut (*ival).range, (*other).current_range);
            if php_zend_type_core::value_is_nonzero(next) {
                let reg = (*other).reg as i32;
                debug_assert!(php_zend_type_core::value_is_nonnegative(reg));
                if reg >= IR_REG_NUM as i32 {
                    let mut regset =
                        available & ir_scratch_regset[(reg - IR_REG_NUM as i32) as usize];
                    overlapped |= regset;
                    while regset != IR_REGSET_EMPTY {
                        let r = ir_regset_pop_first(&mut regset) as i32;
                        if next < free_until_pos[r as usize] {
                            free_until_pos[r as usize] = next;
                        }
                    }
                } else if ir_regset_in(available, reg) {
                    overlapped |= ir_regset_of(reg);
                    if next < free_until_pos[reg as usize] {
                        free_until_pos[reg as usize] = next;
                    }
                }
            }
        }
        other = (*other).list_next;
    }
    available &= !overlapped;
    if available != IR_REGSET_EMPTY {
        if (*ival).flags
            & (IR_LIVE_INTERVAL_HAS_HINT_REGS | IR_LIVE_INTERVAL_HAS_HINT_REFS)
            != 0
        {
            let reg = ir_try_allocate_preferred_reg(
                ctx,
                ival,
                available,
                free_until_pos.as_mut_ptr(),
            );
            if reg != IR_REG_NONE {
                (*ival).reg = reg;
                if php_zend_type_core::ptr_is_present((*unhandled).is_null()) && (*ival).end > (**unhandled).range.start {
                    (*ival).list_next = *active;
                    *active = ival;
                }
                return reg;
            }
        }
        if php_zend_type_core::flags_any_set((*ival).flags, IR_LIVE_INTERVAL_SPLIT_CHILD) {
            let reg = (*ival_at(ctx, (*ival).vreg as u32)).reg;
            if php_zend_type_core::value_is_nonnegative(reg) && ir_regset_in(available, reg as i32) {
                (*ival).reg = reg;
                if php_zend_type_core::ptr_is_present((*unhandled).is_null()) && (*ival).end > (**unhandled).range.start {
                    (*ival).list_next = *active;
                    *active = ival;
                }
                return reg;
            }
        }
        let scratch = available & scratch_regset_of(ctx);
        let reg: ir_reg;
        if scratch != IR_REGSET_EMPTY {
            let mut non_conflicting = scratch;
            let mut other = *unhandled;
            while php_zend_type_core::ptr_is_present(other.is_null()) && (*other).range.start < (*ival).range.end {
                if php_zend_type_core::flags_any_set((*other).flags, IR_LIVE_INTERVAL_HAS_HINT_REGS) {
                    let r = ir_get_first_reg_hint(ctx, other, non_conflicting);
                    if php_zend_type_core::value_is_nonnegative(r) {
                        non_conflicting &= !ir_regset_of(r as i32);
                        if non_conflicting == IR_REGSET_EMPTY {
                            break;
                        }
                    }
                }
                other = (*other).list_next;
            }
            if non_conflicting != IR_REGSET_EMPTY {
                reg = ir_regset_first(non_conflicting);
            } else {
                reg = ir_regset_first(scratch);
            }
        } else {
            reg = ir_regset_first(available);
        }
        (*ival).reg = reg;
        if php_zend_type_core::ptr_is_present((*unhandled).is_null()) && (*ival).end > (**unhandled).range.start {
            (*ival).list_next = *active;
            *active = ival;
        }
        return reg;
    }
    let mut reg: i32 = IR_REG_NONE as i32;
    let mut pos: ir_live_pos = 0;
    let mut overlapped_iter = overlapped;
    while overlapped_iter != IR_REGSET_EMPTY {
        let i = ir_regset_pop_first(&mut overlapped_iter) as i32;
        if free_until_pos[i as usize] > pos {
            pos = free_until_pos[i as usize];
            reg = i;
        } else if free_until_pos[i as usize] == pos
            && !ir_regset_in(scratch_regset_of(ctx), reg)
            && ir_regset_in(scratch_regset_of(ctx), i)
        {
            pos = free_until_pos[i as usize];
            reg = i;
        }
    }
    if pos > (*ival).range.start {
        let mut split_pos = ir_last_use_pos_before(
            ival,
            pos,
            (IR_USE_MUST_BE_IN_REG | IR_USE_SHOULD_BE_IN_REG) as u8,
        );
        if split_pos > (*ival).range.start {
            split_pos = ir_find_optimal_split_position(ctx, ival, split_pos, pos, false);
            let other = ir_split_interval_at(ctx, ival, split_pos);
            if (*ival).flags
                & (IR_LIVE_INTERVAL_HAS_HINT_REGS | IR_LIVE_INTERVAL_HAS_HINT_REFS)
                != 0
            {
                let pref_reg = ir_try_allocate_preferred_reg(
                    ctx,
                    ival,
                    available | overlapped,
                    free_until_pos.as_mut_ptr(),
                );
                if pref_reg != IR_REG_NONE {
                    (*ival).reg = pref_reg;
                } else {
                    (*ival).reg = reg as ir_reg;
                }
            } else {
                (*ival).reg = reg as ir_reg;
            }
            if php_zend_type_core::ptr_is_present((*unhandled).is_null()) && (*ival).end > (**unhandled).range.start {
                (*ival).list_next = *active;
                *active = ival;
            }
            ir_add_to_unhandled(unhandled, other);
            return reg as ir_reg;
        }
    }
    IR_REG_NONE
    }
}

/// ir_allocate_blocked_reg (ir_ra.c:3059-3377). The
/// select_register / try_next_available_register gotos
/// become a restart loop excluding the failed register.
fn ir_allocate_blocked_reg(
    ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    active: *mut *mut ir_live_interval,
    inactive: *mut *mut ir_live_interval,
    unhandled: *mut *mut ir_live_interval,
) -> ir_reg {
    unsafe {
    let mut next_use_pos_arr: [ir_live_pos; IR_REG_NUM as usize] =
        [0; IR_REG_NUM as usize];
    let mut block_pos: [ir_live_pos; IR_REG_NUM as usize] = [0; IR_REG_NUM as usize];
    let mut scores: [i32; IR_REG_NUM as usize] = [0; IR_REG_NUM as usize];
    let next_use_pos: ir_live_pos;
    if php_zend_type_core::flags_are_clear((*ival).flags, IR_LIVE_INTERVAL_TEMP) {
        let mut use_pos = (*ival).use_pos;
        while php_zend_type_core::ptr_is_present(use_pos.is_null()) && (*use_pos).flags & (IR_USE_MUST_BE_IN_REG as u8) == 0 {
            use_pos = (*use_pos).next;
        }
        if php_zend_type_core::ptr_is_absent(use_pos.is_null()) {
            (*ctx).flags2 |= IR_RA_HAVE_SPILLS;
            return IR_REG_NONE;
        }
        next_use_pos = (*use_pos).pos;
    } else {
        next_use_pos = (*ival).range.end;
    }
    let mut available: ir_regset;
    if ir_is_type_fp((*ival).type_) {
        available = ir_regset_fp();
        let mut i = IR_REG_FP_FIRST as i32;
        while i <= IR_REG_FP_LAST as i32 {
            next_use_pos_arr[i as usize] = 0x7fffffff;
            block_pos[i as usize] = 0x7fffffff;
            scores[i as usize] = 0;
            i += 1;
        }
    } else {
        available = ir_regset_gp();
        if php_zend_type_core::flags_any_set((*ctx).flags, IR_USE_FRAME_POINTER) {
            available &= !ir_regset_of(IR_REG_FRAME_POINTER as i32);
        }
        let mut i = IR_REG_GP_FIRST as i32;
        while i <= IR_REG_GP_LAST as i32 {
            next_use_pos_arr[i as usize] = 0x7fffffff;
            block_pos[i as usize] = 0x7fffffff;
            scores[i as usize] = 0;
            i += 1;
        }
    }
    available &= !((*ctx).fixed_regset as ir_regset);
    if available == IR_REGSET_EMPTY {
        fprintf(
            stderr,
            c"LSRA Internal Error: No registers available. Allocation is not possible\n"
                .as_ptr(),
        );
        debug_assert!(false);
        exit(-1);
    }
    let mut other = *active;
    while php_zend_type_core::ptr_is_present(other.is_null()) {
        let reg = (*other).reg as i32;
        debug_assert!(php_zend_type_core::value_is_nonnegative(reg));
        if reg >= IR_REG_NUM as i32 {
            let mut regset =
                available & ir_scratch_regset[(reg - IR_REG_NUM as i32) as usize];
            while regset != IR_REGSET_EMPTY {
                let r = ir_regset_pop_first(&mut regset) as usize;
                block_pos[r] = 0;
                next_use_pos_arr[r] = 0;
            }
        } else if ir_regset_in(available, reg) {
            if (*other).flags & (IR_LIVE_INTERVAL_FIXED | IR_LIVE_INTERVAL_TEMP) != 0 {
                block_pos[reg as usize] = 0;
                next_use_pos_arr[reg as usize] = 0;
            } else {
                let pos = ir_first_use_pos_after(
                    other,
                    (*ival).range.start,
                    (IR_USE_MUST_BE_IN_REG | IR_USE_SHOULD_BE_IN_REG) as u8,
                );
                if pos < next_use_pos_arr[reg as usize] {
                    next_use_pos_arr[reg as usize] = pos;
                    scores[reg as usize] =
                        if php_zend_type_core::flags_any_set((*other).flags, IR_LIVE_INTERVAL_SPLIT_CHILD) {
                            1
                        } else {
                            0
                        };
                }
            }
        }
        other = (*other).list_next;
    }
    let mut other = *inactive;
    while php_zend_type_core::ptr_is_present(other.is_null()) {
        let reg = (*other).reg as i32;
        debug_assert!(php_zend_type_core::value_is_nonnegative(reg));
        if reg >= IR_REG_NUM as i32 {
            let overlap = ir_ivals_overlap(&mut (*ival).range, (*other).current_range);
            if php_zend_type_core::value_is_nonzero(overlap) {
                let mut regset =
                    available & ir_scratch_regset[(reg - IR_REG_NUM as i32) as usize];
                while regset != IR_REGSET_EMPTY {
                    let r = ir_regset_pop_first(&mut regset) as usize;
                    if overlap < next_use_pos_arr[r] {
                        next_use_pos_arr[r] = overlap;
                        scores[r] = 0;
                    }
                    if overlap < block_pos[r] {
                        block_pos[r] = overlap;
                    }
                }
            }
        } else if ir_regset_in(available, reg) {
            let overlap = ir_ivals_overlap(&mut (*ival).range, (*other).current_range);
            if php_zend_type_core::value_is_nonzero(overlap) {
                if (*other).flags & (IR_LIVE_INTERVAL_FIXED | IR_LIVE_INTERVAL_TEMP) != 0 {
                    if overlap < next_use_pos_arr[reg as usize] {
                        next_use_pos_arr[reg as usize] = overlap;
                        scores[reg as usize] = 0;
                    }
                    if overlap < block_pos[reg as usize] {
                        block_pos[reg as usize] = overlap;
                    }
                } else {
                    let pos = ir_first_use_pos_after(
                        other,
                        (*ival).range.start,
                        (IR_USE_MUST_BE_IN_REG | IR_USE_SHOULD_BE_IN_REG) as u8,
                    );
                    if pos < next_use_pos_arr[reg as usize] {
                        next_use_pos_arr[reg as usize] = pos;
                        scores[reg as usize] =
                            if php_zend_type_core::flags_any_set((*other).flags, IR_LIVE_INTERVAL_SPLIT_CHILD) {
                                1
                            } else {
                                0
                            };
                    }
                }
            }
        }
        other = (*other).list_next;
    }
    let mut reg: i32 = IR_REG_NONE as i32;
    if (*ival).flags & (IR_LIVE_INTERVAL_HAS_HINT_REGS | IR_LIVE_INTERVAL_HAS_HINT_REFS)
        != 0
    {
        reg = ir_get_preferred_reg(ctx, ival, available) as i32;
    }
    'select_register: loop {
        if reg == IR_REG_NONE as i32 {
            reg = ir_regset_first(available) as i32;
        }
        let mut pos = next_use_pos_arr[reg as usize];
        let mut best_score = (scores[reg as usize] << 28) + next_use_pos_arr[reg as usize];
        let mut tmp_regset = available & !ir_regset_of(reg);
        while tmp_regset != IR_REGSET_EMPTY {
            let i = ir_regset_pop_first(&mut tmp_regset) as i32;
            if next_use_pos_arr[i as usize] > pos {
                pos = next_use_pos_arr[i as usize];
            }
            let score = (scores[i as usize] << 28) + next_use_pos_arr[i as usize];
            if score > best_score {
                reg = i;
                best_score = score;
            }
        }
        if next_use_pos > pos && php_zend_type_core::flags_are_clear((*ival).flags, IR_LIVE_INTERVAL_TEMP) {
            let split_pos: ir_live_pos;
            if next_use_pos == (*ival).range.start {
                debug_assert!(
                    php_zend_type_core::ptr_is_present((*ival).use_pos.is_null()) && (*(*ival).use_pos).op_num == 0
                );
                split_pos = next_use_pos + 1;
            } else {
                split_pos = ir_find_optimal_split_position(
                    ctx,
                    ival,
                    (*ival).range.start,
                    next_use_pos - 1,
                    true,
                );
            }
            if split_pos > (*ival).range.start {
                let other = ir_split_interval_at(ctx, ival, split_pos);
                ir_add_to_unhandled(unhandled, other);
                return IR_REG_NONE;
            }
        }
        if (*ival).end > block_pos[reg as usize] {
            let mut split_pos = ir_last_use_pos_before(
                ival,
                block_pos[reg as usize] + 1,
                (IR_USE_MUST_BE_IN_REG | IR_USE_SHOULD_BE_IN_REG) as u8,
            );
            if php_zend_type_core::value_is_zero(split_pos) {
                split_pos = ir_first_use_pos_after(
                    ival,
                    block_pos[reg as usize],
                    (IR_USE_MUST_BE_IN_REG | IR_USE_SHOULD_BE_IN_REG) as u8,
                ) - 1;
                let other = ir_split_interval_at(ctx, ival, split_pos);
                ir_add_to_unhandled(unhandled, other);
                return IR_REG_NONE;
            }
            if split_pos >= block_pos[reg as usize] {
                available &= !ir_regset_of(reg);
                if available == IR_REGSET_EMPTY {
                    fprintf(
                        stderr,
                        c"LSRA Internal Error: Unsolvable conflict. Allocation is not possible\n"
                            .as_ptr(),
                    );
                    debug_assert!(false);
                    exit(-1);
                }
                reg = IR_REG_NONE as i32;
                continue 'select_register;
            }
            split_pos = ir_find_optimal_split_position(
                ctx,
                ival,
                split_pos,
                block_pos[reg as usize],
                true,
            );
            let other = ir_split_interval_at(ctx, ival, split_pos);
            ir_add_to_unhandled(unhandled, other);
        }
        // spill intervals that currently block reg (active)
        let mut prev: *mut ir_live_interval = core::ptr::null_mut();
        let mut other = *active;
        let mut try_next = false;
        while php_zend_type_core::ptr_is_present(other.is_null()) {
            if reg == (*other).reg as i32 {
                let overlap =
                    ir_ivals_overlap(&mut (*ival).range, (*other).current_range);
                if php_zend_type_core::value_is_nonzero(overlap) {
                    debug_assert!((*other).type_ != IR_VOID);
                    let mut split_pos = ir_last_use_pos_before(
                        other,
                        (*ival).range.start,
                        (IR_USE_MUST_BE_IN_REG | IR_USE_SHOULD_BE_IN_REG) as u8,
                    );
                    let child: *mut ir_live_interval;
                    if php_zend_type_core::value_is_nonzero(split_pos) {
                        split_pos = ir_find_optimal_split_position(
                            ctx,
                            other,
                            split_pos,
                            (*ival).range.start,
                            true,
                        );
                        if split_pos > (*other).range.start {
                            child = ir_split_interval_at(ctx, other, split_pos);
                            if php_zend_type_core::ptr_is_present(prev.is_null()) {
                                (*prev).list_next = (*other).list_next;
                            } else {
                                *active = (*other).list_next;
                            }
                        } else {
                            try_next = true;
                            break;
                        }
                    } else {
                        child = other;
                    }
                    let mut split_pos2 = ir_first_use_pos_after(
                        child,
                        (*ival).range.start,
                        (IR_USE_MUST_BE_IN_REG | IR_USE_SHOULD_BE_IN_REG) as u8,
                    ) - 1;
                    if split_pos2 > (*child).range.start && split_pos2 < (*child).end {
                        if child == other {
                            (*other).reg = IR_REG_NONE;
                            if php_zend_type_core::ptr_is_present(prev.is_null()) {
                                (*prev).list_next = (*other).list_next;
                            } else {
                                *active = (*other).list_next;
                            }
                        }
                        let opt_split_pos = ir_find_optimal_split_position(
                            ctx,
                            child,
                            (*ival).range.start,
                            split_pos2,
                            true,
                        );
                        if opt_split_pos > (*child).range.start {
                            split_pos2 = opt_split_pos;
                        }
                        let child2 = ir_split_interval_at(ctx, child, split_pos2);
                        ir_add_to_unhandled(unhandled, child2);
                    } else if child != other {
                        ir_add_to_unhandled(unhandled, child);
                    } else {
                        try_next = true;
                        break;
                    }
                }
                break;
            }
            prev = other;
            other = (*other).list_next;
        }
        if try_next {
            available &= !ir_regset_of(reg);
            if available == IR_REGSET_EMPTY {
                fprintf(
                    stderr,
                    c"LSRA Internal Error: Unsolvable conflict. Allocation is not possible\n"
                        .as_ptr(),
                );
                debug_assert!(false);
                exit(-1);
            }
            reg = IR_REG_NONE as i32;
            continue 'select_register;
        }
        // split any inactive interval for reg
        let mut other = *inactive;
        while php_zend_type_core::ptr_is_present(other.is_null()) {
            if reg == (*other).reg as i32 {
                let overlap =
                    ir_ivals_overlap(&mut (*ival).range, (*other).current_range);
                if php_zend_type_core::value_is_nonzero(overlap) {
                    debug_assert!((*other).type_ != IR_VOID);
                    let child = ir_split_interval_at(ctx, other, overlap);
                    (*other).current_range = &mut (*other).range;
                    ir_add_to_unhandled(unhandled, child);
                }
            }
            other = (*other).list_next;
        }
        (*ival).reg = reg as ir_reg;
        if php_zend_type_core::ptr_is_present((*unhandled).is_null()) && (*ival).end > (**unhandled).range.start {
            (*ival).list_next = *active;
            *active = ival;
        }
        return reg as ir_reg;
    }
    }
}

/// ir_fix_dessa_tmps (ir_ra.c:3379-3417). The to==0 and
/// from!=0 arms are identical in C; kept verbatim.
fn ir_fix_dessa_tmps(
    ctx: *mut ir_ctx,
    type_: u8,
    from: ir_ref,
    to: ir_ref,
    data: *mut c_void,
) -> c_int {
    let bb = data as *mut ir_block;
    let mut tmp_reg = ir_tmp_reg { num: 0, type_: 0, start: 0, end: 0 };
    if php_zend_type_core::value_is_zero(to) {
        if ir_is_type_int(type_) {
            tmp_reg.num = 0;
            tmp_reg.type_ = type_;
            tmp_reg.start = IR_USE_SUB_REF as i8;
            tmp_reg.end = IR_SAVE_SUB_REF as i8;
        } else {
            debug_assert!(ir_is_type_fp(type_));
            tmp_reg.num = 1;
            tmp_reg.type_ = type_;
            tmp_reg.start = IR_USE_SUB_REF as i8;
            tmp_reg.end = IR_SAVE_SUB_REF as i8;
        }
    } else if php_zend_type_core::value_is_nonzero(from) {
        if ir_is_type_int(type_) {
            tmp_reg.num = 0;
            tmp_reg.type_ = type_;
            tmp_reg.start = IR_USE_SUB_REF as i8;
            tmp_reg.end = IR_SAVE_SUB_REF as i8;
        } else {
            debug_assert!(ir_is_type_fp(type_));
            tmp_reg.num = 1;
            tmp_reg.type_ = type_;
            tmp_reg.start = IR_USE_SUB_REF as i8;
            tmp_reg.end = IR_SAVE_SUB_REF as i8;
        }
    } else {
        return 1;
    }
    if !ir_has_tmp(ctx, php_zend_helpers::ptr_mut(bb).end, tmp_reg.num as i32) {
        ir_add_tmp(ctx, php_zend_helpers::ptr_mut(bb).end, php_zend_helpers::ptr_mut(bb).end, tmp_reg.num as i32, tmp_reg);
    }
    1
    }

/// ir_ival_spill_for_fuse_load (ir_ra.c:3419-3444;
/// #if IR_DEBUG assert maps to nothing).
fn ir_ival_spill_for_fuse_load(
    ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
) -> bool {
    let mut use_pos = php_zend_helpers::ptr_mut(ival).use_pos;
    if php_zend_type_core::flags_any_set(php_zend_helpers::ptr_mut(ival).flags, IR_LIVE_INTERVAL_MEM_PARAM) {
        debug_assert!(
            php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut(ival).next.is_null()) && php_zend_type_core::ptr_is_present(use_pos.is_null()) && php_zend_type_core::value_is_zero(php_zend_helpers::ptr_mut(use_pos).op_num)
        );
        use_pos = php_zend_helpers::ptr_mut(use_pos).next;
        if php_zend_type_core::ptr_is_present(use_pos.is_null())
            && (php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(use_pos).next.is_null())
                || php_zend_helpers::ptr_mut(use_pos).flags & (IR_USE_MUST_BE_IN_REG as u8) != 0)
        {
            return false;
        }
        if php_zend_type_core::ptr_is_present(use_pos.is_null()) {
            let bb = ir_block_from_live_pos(ctx, php_zend_helpers::ptr_mut(use_pos).pos);
            if php_zend_type_core::value_is_nonzero(php_zend_helpers::ptr_mut(bb).loop_depth) {
                return false;
            }
        }
        return true;
    }
    false
    }

/// ir_assign_bound_spill_slots (ir_ra.c:3446-3469).
fn ir_assign_bound_spill_slots(ctx: *mut ir_ctx) {
    let mut b = php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(ctx).binding).data as *mut ir_hashtab_bucket;
    let mut n = php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(ctx).binding).count;
    while php_zend_type_core::value_is_positive(n) {
        let v = vreg_of(ctx, php_zend_helpers::ptr_mut(b).key as ir_ref);
        if php_zend_type_core::value_is_nonzero(v) {
            let ival = ival_at(ctx, v);
            if php_zend_type_core::ptr_is_present(ival.is_null())
                && php_zend_helpers::ptr_mut(ival).stack_spill_pos == -1
                && (php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(ival).next.is_null()) || php_zend_helpers::ptr_mut(ival).reg == IR_REG_NONE)
            {
                debug_assert!(php_zend_type_core::value_is_negative(php_zend_helpers::ptr_mut(b).val));
                php_zend_helpers::ptr_mut(ival).stack_spill_pos = -php_zend_helpers::ptr_mut(b).val;
                php_zend_helpers::ptr_mut(ival).flags |=
                    IR_LIVE_INTERVAL_SPILLED | (IR_LIVE_INTERVAL_SPILL_SPECIAL as u16);
            }
        }
        b = b.wrapping_add(1);
        n -= 1;
    }
    }

/// ir_linear_scan (ir_ra.c:3471-3789; IR_DEBUG dumps and
/// the x86 ret_slot block map to nothing on x86_64).
fn ir_linear_scan(ctx: *mut ir_ctx, mut vars: ir_ref) -> c_int {
    unsafe {
    let mut unhandled: *mut ir_live_interval = core::ptr::null_mut();
    let mut active: *mut ir_live_interval = core::ptr::null_mut();
    let mut inactive: *mut ir_live_interval = core::ptr::null_mut();
    if php_zend_type_core::ptr_is_absent((*ctx).live_intervals.is_null()) {
        return 0;
    }
    if php_zend_type_core::flags_any_set((*ctx).flags2, IR_LR_HAVE_DESSA_MOVES) {
        let mut b: u32 = 1;
        while b <= (*ctx).cfg_blocks_count {
            let bb = bb_at(&*(ctx), b);
            debug_assert!(php_zend_type_core::flags_are_clear((*bb).flags, IR_BB_UNREACHABLE));
            if php_zend_type_core::flags_any_set((*bb).flags, IR_BB_DESSA_MOVES) {
                ir_gen_dessa_moves(ctx, b, Some(ir_fix_dessa_tmps), bb as *mut c_void);
            }
            b += 1;
        }
    }
    while php_zend_type_core::value_is_nonzero(vars) {
        let var = vars;
        let mut insn = base(&*(ctx), var);
        debug_assert!((*insn).op == IR_VAR || (*insn).op == IR_ALLOCA);
        vars = (*insn).op3;
        if (*insn).op == IR_VAR {
            let slot = ir_allocate_spill_slot(ctx, (*insn).type_ as ir_type);
            (*insn).op3 = slot;
            let use_list = (*ctx).use_lists.offset(var as isize);
            let mut n = (*use_list).count;
            let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
            while php_zend_type_core::value_is_positive(n) {
                insn = base(&*(ctx), *p);
                if (*insn).op == IR_VADDR {
                    (*insn).op3 = slot;
                }
                p = p.add(1);
                n -= 1;
            }
        } else {
            let val = base(&*(ctx), (*insn).op2);
            debug_assert!(ir_is_const_ref((*insn).op2));
            debug_assert!(ir_is_type_int((*val).type_));
            debug_assert!(!ir_is_sym_const((*val).op));
            debug_assert!(ir_is_type_unsigned((*val).type_) || (*val).val().i64_ >= 0);
            debug_assert!((*val).val().i64_ < 0x7fffffff);
            (*insn).op3 = ir_allocate_big_spill_slot(ctx, (*val).val().i32_);
        }
    }
    let mut j = (*ctx).vregs_count;
    while php_zend_type_core::value_is_nonzero(j) {
        let ival = ival_at(ctx, j as u32);
        if php_zend_type_core::ptr_is_present(ival.is_null())
            && (php_zend_type_core::flags_are_clear((*ival).flags, IR_LIVE_INTERVAL_MEM_PARAM)
                || !ir_ival_spill_for_fuse_load(ctx, ival))
        {
            ir_add_to_unhandled(&mut unhandled, ival);
        }
        j -= 1;
    }
    let ival0 = ival_at(ctx, 0);
    if php_zend_type_core::ptr_is_present(ival0.is_null()) {
        ir_merge_to_unhandled(&mut unhandled, ival0);
    }
    let mut j = (*ctx).vregs_count + 1;
    while j <= (*ctx).vregs_count + IR_REG_SET_NUM {
        let ival = ival_at(ctx, j as u32);
        if php_zend_type_core::ptr_is_present(ival.is_null()) {
            (*ival).current_range = &mut (*ival).range;
            (*ival).list_next = inactive;
            inactive = ival;
        }
        j += 1;
    }
    (*ctx).flags2 &= !(IR_RA_HAVE_SPLITS | IR_RA_HAVE_SPILLS);
    while php_zend_type_core::ptr_is_present(unhandled.is_null()) {
        let ival = unhandled;
        (*ival).current_range = &mut (*ival).range;
        unhandled = (*ival).list_next;
        let position = (*ival).range.start;
        // active -> handled / inactive
        let mut other = active;
        let mut prev: *mut ir_live_interval = core::ptr::null_mut();
        while php_zend_type_core::ptr_is_present(other.is_null()) {
            let mut r = (*other).current_range;
            debug_assert!(php_zend_type_core::ptr_is_present(r.is_null()));
            if (*r).end <= position {
                loop {
                    r = (*r).next;
                    if php_zend_type_core::ptr_is_absent(r.is_null()) || (*r).end > position {
                        break;
                    }
                }
                if php_zend_type_core::ptr_is_absent(r.is_null()) {
                    other = (*other).list_next;
                    if php_zend_type_core::ptr_is_present(prev.is_null()) {
                        (*prev).list_next = other;
                    } else {
                        active = other;
                    }
                    continue;
                }
                (*other).current_range = r;
            }
            if position < (*r).start {
                if php_zend_type_core::ptr_is_present(prev.is_null()) {
                    (*prev).list_next = (*other).list_next;
                } else {
                    active = (*other).list_next;
                }
                (*other).list_next = inactive;
                inactive = other;
            } else {
                prev = other;
            }
            other = if php_zend_type_core::ptr_is_present(prev.is_null()) { (*prev).list_next } else { active };
        }
        // inactive -> handled / active
        let mut other = inactive;
        let mut prev: *mut ir_live_interval = core::ptr::null_mut();
        while php_zend_type_core::ptr_is_present(other.is_null()) {
            let mut r = (*other).current_range;
            debug_assert!(php_zend_type_core::ptr_is_present(r.is_null()));
            if (*r).end <= position {
                loop {
                    r = (*r).next;
                    if php_zend_type_core::ptr_is_absent(r.is_null()) || (*r).end > position {
                        break;
                    }
                }
                if php_zend_type_core::ptr_is_absent(r.is_null()) {
                    other = (*other).list_next;
                    if php_zend_type_core::ptr_is_present(prev.is_null()) {
                        (*prev).list_next = other;
                    } else {
                        inactive = other;
                    }
                    continue;
                }
                (*other).current_range = r;
            }
            if position >= (*r).start {
                if php_zend_type_core::ptr_is_present(prev.is_null()) {
                    (*prev).list_next = (*other).list_next;
                } else {
                    inactive = (*other).list_next;
                }
                (*other).list_next = active;
                active = other;
            } else {
                prev = other;
            }
            other = if php_zend_type_core::ptr_is_present(prev.is_null()) { (*prev).list_next } else { inactive };
        }
        let mut reg = ir_try_allocate_free_reg(ctx, ival, &mut active, inactive, &mut unhandled);
        if reg == IR_REG_NONE {
            reg = ir_allocate_blocked_reg(
                ctx,
                ival,
                &mut active,
                &mut inactive,
                &mut unhandled,
            );
        }
        let _ = reg;
    }
    if (*ctx).flags2 & (IR_RA_HAVE_SPLITS | IR_RA_HAVE_SPILLS) != 0 {
        if php_zend_type_core::ptr_is_present((*ctx).binding.is_null()) {
            ir_assign_bound_spill_slots(ctx);
        }
        let mut unhandled_spill: *mut ir_live_interval = core::ptr::null_mut();
        let mut j = (*ctx).vregs_count;
        while php_zend_type_core::value_is_nonzero(j) {
            let ival = ival_at(ctx, j as u32);
            if php_zend_type_core::ptr_is_present(ival.is_null())
                && (php_zend_type_core::ptr_is_present((*ival).next.is_null()) || (*ival).reg == IR_REG_NONE)
                && (*ival).stack_spill_pos == -1
            {
                (*ival).flags |= IR_LIVE_INTERVAL_SPILLED;
                if php_zend_type_core::flags_are_clear((*ival).flags, IR_LIVE_INTERVAL_MEM_PARAM) {
                    let mut other = ival;
                    while php_zend_type_core::ptr_is_present((*other).next.is_null()) {
                        other = (*other).next;
                    }
                    let mut r: *mut ir_live_range = &mut (*other).range;
                    while php_zend_type_core::ptr_is_present((*r).next.is_null()) {
                        r = (*r).next;
                    }
                    (*ival).end = (*r).end;
                    ir_add_to_unhandled_spill(&mut unhandled_spill, ival);
                }
            }
            j -= 1;
        }
        if php_zend_type_core::ptr_is_present(unhandled_spill.is_null()) {
            let mut handled: [*mut ir_live_interval; 9] = [core::ptr::null_mut(); 9];
            (*((*ctx).data as *mut ir_reg_alloc_data)).handled = handled.as_mut_ptr();
            let mut active_spill: *mut ir_live_interval = core::ptr::null_mut();
            while php_zend_type_core::ptr_is_present(unhandled_spill.is_null()) {
                let ival = unhandled_spill;
                (*ival).current_range = &mut (*ival).range;
                unhandled_spill = (*ival).list_next;
                let position = (*ival).range.start;
                let mut other = active_spill;
                let mut prev: *mut ir_live_interval = core::ptr::null_mut();
                while php_zend_type_core::ptr_is_present(other.is_null()) {
                    if (*other).end <= position {
                        if php_zend_type_core::ptr_is_present(prev.is_null()) {
                            (*prev).list_next = (*other).list_next;
                        } else {
                            active_spill = (*other).list_next;
                        }
                        let size = ir_type_size[(*other).type_ as usize] as usize;
                        debug_assert!(php_zend_type_core::value_is_one(size) || size == 2 || size == 4 || size == 8);
                        let mut old = handled[size];
                        while php_zend_type_core::ptr_is_present(old.is_null()) {
                            if (*old).stack_spill_pos == (*other).stack_spill_pos {
                                break;
                            }
                            old = (*old).list_next;
                        }
                        if php_zend_type_core::ptr_is_absent(old.is_null()) {
                            (*other).list_next = handled[size];
                            handled[size] = other;
                        }
                    } else {
                        prev = other;
                    }
                    other = if php_zend_type_core::ptr_is_present(prev.is_null()) {
                        (*prev).list_next
                    } else {
                        active_spill
                    };
                }
                (*ival).stack_spill_pos =
                    ir_allocate_spill_slot(ctx, (*ival).type_ as ir_type);
                if php_zend_type_core::ptr_is_present(unhandled_spill.is_null())
                    && (*ival).end > (*unhandled_spill).range.start
                {
                    (*ival).list_next = active_spill;
                    active_spill = ival;
                } else {
                    let size = ir_type_size[(*ival).type_ as usize] as usize;
                    debug_assert!(php_zend_type_core::value_is_one(size) || size == 2 || size == 4 || size == 8);
                    let mut old = handled[size];
                    while php_zend_type_core::ptr_is_present(old.is_null()) {
                        if (*old).stack_spill_pos == (*ival).stack_spill_pos {
                            break;
                        }
                        old = (*old).list_next;
                    }
                    if php_zend_type_core::ptr_is_absent(old.is_null()) {
                        (*ival).list_next = handled[size];
                        handled[size] = ival;
                    }
                }
            }
            (*((*ctx).data as *mut ir_reg_alloc_data)).handled = core::ptr::null_mut();
        }
    }
    1
    }
}

/// needs_spill_reload (ir_ra.c:3791-3821).
fn needs_spill_reload(
    ctx: *mut ir_ctx,
    ival: *mut ir_live_interval,
    b0: u32,
    available: ir_bitset,
) -> bool {
    unsafe {
    let mut worklist = ir_worklist {
        l: ir_list { a: ir_array { refs: core::ptr::null_mut(), size: 0 }, len: 0 },
        visited: core::ptr::null_mut(),
    };
    ir_worklist_init(&mut worklist, (*ctx).cfg_blocks_count + 1);
    ir_worklist_push(&mut worklist, b0 as ir_ref);
    while ir_worklist_len(&worklist) != 0 {
        let b = ir_worklist_pop(&mut worklist) as u32;
        let bb = bb_at(&*(ctx), b);
        if (*bb).flags & (IR_BB_ENTRY | IR_BB_START) != 0 {
            ir_worklist_free(&mut worklist);
            return true;
        }
        let mut n = (*bb).predecessors_count;
        let mut p = (*ctx).cfg_edges.add((*bb).predecessors as usize);
        while php_zend_type_core::value_is_positive(n) {
            let b = *p;
            let bb = bb_at(&*(ctx), b);
            if !ir_ival_covers(ival, save_live_pos((*bb).end)) {
                ir_worklist_free(&mut worklist);
                return true;
            } else if !ir_bitset_in(available, b) {
                ir_worklist_push(&mut worklist, b as ir_ref);
            }
            p = p.add(1);
            n -= 1;
        }
    }
    ir_worklist_free(&mut worklist);
    false
    }
}

/// needs_spill_load (ir_ra.c:3823-3833).
fn needs_spill_load(
    _ctx: *mut ir_ctx,
    _ival: *mut ir_live_interval,
    mut use_pos: *mut ir_use_pos,
) -> bool {
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(use_pos).next.is_null())
        && php_zend_type_core::value_is_one(php_zend_helpers::ptr_mut(use_pos).op_num)
        && php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(use_pos).next).pos == php_zend_helpers::ptr_mut(use_pos).pos
        && php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(use_pos).next).flags & (IR_USE_MUST_BE_IN_REG as u8) == 0
    {
        use_pos = php_zend_helpers::ptr_mut(use_pos).next;
    }
    php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(use_pos).next.is_null()) && php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(use_pos).next).op_num != 0
    }

/// ir_set_fused_reg (ir_ra.c:3835-3846).
fn ir_set_fused_reg(ctx: *mut ir_ctx, root: ir_ref, ref_and_op: ir_ref, reg: i8) {
    unsafe {
    let mut key: [u8; 10] = [0; 10];
    if php_zend_type_core::ptr_is_absent((*ctx).fused_regs.is_null()) {
        (*ctx).fused_regs =
            ir_mem_malloc(core::mem::size_of::<crate::ext_opcache_jit_ir_strtab::ir_strtab>())
                as *mut crate::ext_opcache_jit_ir_strtab::ir_strtab;
        crate::ext_opcache_jit_ir_strtab::ir_strtab_init((*ctx).fused_regs, 8, 128);
    }
    php_zend_helpers::c_copy_nonoverlapping(
        &root as *const ir_ref as *const u8,
        key.as_mut_ptr(),
        core::mem::size_of::<ir_ref>(),
    );
    php_zend_helpers::c_copy_nonoverlapping(
        &ref_and_op as *const ir_ref as *const u8,
        key.as_mut_ptr().add(4),
        core::mem::size_of::<ir_ref>(),
    );
    crate::ext_opcache_jit_ir_strtab::ir_strtab_lookup(
        (*ctx).fused_regs,
        key.as_ptr() as *const c_char,
        8,
        0x10000000 | (reg as u8) as ir_ref,
    );
    }
}

/// assign_regs (ir_ra.c:3848-4087).
fn assign_regs(ctx: *mut ir_ctx) {
    unsafe {
    let mut used_regs: ir_regset = 0;
    if php_zend_type_core::ptr_is_absent((*ctx).regs.is_null()) {
        (*ctx).regs = ir_mem_malloc(
            core::mem::size_of::<ir_regs>() * (*ctx).insns_count as usize,
        ) as *mut ir_regs;
        core::ptr::write_bytes(
            (*ctx).regs as *mut u8,
            IR_REG_NONE as u8,
            core::mem::size_of::<ir_regs>() * (*ctx).insns_count as usize,
        );
    }
    if (*ctx).flags2 & (IR_RA_HAVE_SPLITS | IR_RA_HAVE_SPILLS) == 0 {
        let mut i: ir_ref = 1;
        while i <= (*ctx).vregs_count {
            let mut ival = ival_at(ctx, i as u32);
            if php_zend_type_core::ptr_is_present(ival.is_null()) {
                loop {
                    if (*ival).reg != IR_REG_NONE {
                        let reg = (*ival).reg;
                        used_regs |= ir_regset_of(reg as i32);
                        let mut use_pos = (*ival).use_pos;
                        while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
                            let ref_ = if php_zend_type_core::value_is_negative((*use_pos).hint_ref) {
                                -(*use_pos).hint_ref
                            } else {
                                ir_live_pos_to_ref((*use_pos).pos)
                            };
                            ir_set_alocated_reg(ctx, ref_, (*use_pos).op_num as i32, reg);
                            use_pos = (*use_pos).next;
                        }
                    }
                    ival = (*ival).next;
                    if php_zend_type_core::ptr_is_absent(ival.is_null()) {
                        break;
                    }
                }
            }
            i += 1;
        }
    } else {
        let available = ir_bitset_malloc((*ctx).cfg_blocks_count + 1);
        let mut i: ir_ref = 1;
        while i <= (*ctx).vregs_count {
            let top_ival = ival_at(ctx, i as u32);
            let mut ival = top_ival;
            if php_zend_type_core::ptr_is_present(ival.is_null()) {
                if php_zend_type_core::flags_are_clear((*ival).flags, IR_LIVE_INTERVAL_SPILLED) {
                    loop {
                        if (*ival).reg != IR_REG_NONE {
                            used_regs |= ir_regset_of((*ival).reg as i32);
                            let mut use_pos = (*ival).use_pos;
                            while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
                                let reg = (*ival).reg;
                                let mut ref_ = ir_live_pos_to_ref((*use_pos).pos);
                                if php_zend_type_core::value_is_negative((*use_pos).hint_ref) {
                                    ref_ = -(*use_pos).hint_ref;
                                }
                                ir_set_alocated_reg(
                                    ctx,
                                    ref_,
                                    (*use_pos).op_num as i32,
                                    reg,
                                );
                                use_pos = (*use_pos).next;
                            }
                        }
                        ival = (*ival).next;
                        if php_zend_type_core::ptr_is_absent(ival.is_null()) {
                            break;
                        }
                    }
                } else {
                    loop {
                        if (*ival).reg != IR_REG_NONE {
                            let mut prev_use_ref: ir_ref = IR_UNUSED;
                            ir_bitset_clear(
                                available,
                                ir_bitset_len((*ctx).cfg_blocks_count + 1),
                            );
                            used_regs |= ir_regset_of((*ival).reg as i32);
                            let mut use_pos = (*ival).use_pos;
                            while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
                                let mut reg = (*ival).reg;
                                let mut ref_ = ir_live_pos_to_ref((*use_pos).pos);
                                if php_zend_type_core::value_is_zero((*use_pos).op_num) {
                                    if ((*base(&*(ctx), ref_)).op == IR_COPY
                                        || (*base(&*(ctx), ref_)).op == IR_BITCAST
                                        || (*base(&*(ctx), ref_)).op == IR_TRUNC)
                                        && !ir_is_const_ref((*base(&*(ctx), ref_)).op1)
                                        && vreg_of(ctx, (*base(&*(ctx), ref_)).op1) == i as u32
                                    {
                                        ir_set_alocated_reg(ctx, ref_, 0, reg);
                                        prev_use_ref = ref_;
                                        use_pos = (*use_pos).next;
                                        continue;
                                    }
                                    ir_bitset_clear(
                                        available,
                                        ir_bitset_len((*ctx).cfg_blocks_count + 1),
                                    );
                                    if (*base(&*(ctx), ref_)).op == IR_PHI {
                                        reg = IR_REG_NONE;
                                        prev_use_ref = IR_UNUSED;
                                    } else if (*base(&*(ctx), ref_)).op == IR_PARAM
                                        && php_zend_type_core::flags_any_set((*ival).flags, IR_LIVE_INTERVAL_MEM_PARAM)
                                    {
                                        reg = IR_REG_NONE;
                                    } else {
                                        let use_b =
                                            *(*ctx).cfg_map.offset(ref_ as isize);
                                        if ir_ival_covers(
                                            ival,
                                            save_live_pos((*bb_at(&*(ctx), use_b)).end),
                                        ) {
                                            ir_bitset_incl(available, use_b);
                                        }
                                        if (*top_ival).flags
                                            & (IR_LIVE_INTERVAL_SPILL_SPECIAL as u16)
                                            != 0
                                        {
                                            reg |= IR_REG_SPILL_SPECIAL;
                                        } else {
                                            reg |= IR_REG_SPILL_STORE;
                                        }
                                        prev_use_ref = ref_;
                                    }
                                } else {
                                    if (php_zend_type_core::value_is_zero(prev_use_ref)
                                        || *(*ctx).cfg_map.offset(prev_use_ref as isize)
                                            != *(*ctx).cfg_map.offset(ref_ as isize))
                                        && needs_spill_reload(
                                            ctx,
                                            ival,
                                            *(*ctx).cfg_map.offset(ref_ as isize),
                                            available,
                                        )
                                    {
                                        if (*use_pos).flags
                                            & (IR_USE_MUST_BE_IN_REG as u8)
                                            == 0
                                            && (*use_pos).hint != reg
                                            && (*base(&*(ctx), ref_)).op != IR_SNAPSHOT
                                            && !needs_spill_load(ctx, ival, use_pos)
                                        {
                                            reg = IR_REG_NONE;
                                            if php_zend_type_core::ptr_is_present((*use_pos).next.is_null())
                                                && php_zend_type_core::value_is_one((*use_pos).op_num)
                                                && (*(*use_pos).next).pos
                                                    == (*use_pos).pos
                                                && (*(*use_pos).next).flags
                                                    & (IR_USE_MUST_BE_IN_REG as u8)
                                                    == 0
                                            {
                                                if php_zend_type_core::value_is_negative((*use_pos).hint_ref) {
                                                    ref_ = -(*use_pos).hint_ref;
                                                }
                                                ir_set_alocated_reg(
                                                    ctx,
                                                    ref_,
                                                    (*use_pos).op_num as i32,
                                                    reg,
                                                );
                                                use_pos = (*use_pos).next;
                                            }
                                        } else {
                                            if (*top_ival).flags
                                                & (IR_LIVE_INTERVAL_SPILL_SPECIAL as u16)
                                                != 0
                                            {
                                                reg |= IR_REG_SPILL_SPECIAL;
                                            } else {
                                                reg |= IR_REG_SPILL_LOAD;
                                            }
                                            if (*base(&*(ctx), ref_)).op != IR_SNAPSHOT
                                                && (*use_pos).flags & (IR_PHI_USE as u8) == 0
                                            {
                                                let use_b = *(*ctx)
                                                    .cfg_map
                                                    .offset(ref_ as isize);
                                                if ir_ival_covers(
                                                    ival,
                                                    save_live_pos(
                                                        (*bb_at(&*(ctx), use_b)).end,
                                                    ),
                                                ) {
                                                    ir_bitset_incl(available, use_b);
                                                }
                                                prev_use_ref = ref_;
                                            }
                                        }
                                    }
                                    if php_zend_type_core::value_is_negative((*use_pos).hint_ref) {
                                        if (*use_pos).flags & (IR_PHI_USE as u8) != 0 {
                                            debug_assert!(php_zend_type_core::value_is_negative((*use_pos).hint_ref));
                                            debug_assert!(
                                                vreg_of(ctx, -(*use_pos).hint_ref) != 0
                                            );
                                            debug_assert!(
                                                !ival_at(ctx, vreg_of(ctx, -(*use_pos).hint_ref))
                                                .is_null()
                                            );
                                            if (*ival_at(ctx, vreg_of(ctx, -(*use_pos).hint_ref))).flags & IR_LIVE_INTERVAL_SPILLED != 0
                                            {
                                                reg = IR_REG_NONE;
                                            }
                                        } else {
                                            debug_assert!(
                                                php_zend_type_core::flags_any_set(rule_of(ctx, -(*use_pos).hint_ref), IR_FUSED)
                                            );
                                            let old_reg = ir_get_alocated_reg(
                                                ctx,
                                                -(*use_pos).hint_ref,
                                                (*use_pos).op_num as i32,
                                            );
                                            if (old_reg != IR_REG_NONE && reg != old_reg)
                                                || reg == IR_REG_NONE
                                            {
                                                *(*ctx)
                                                    .rules
                                                    .offset(-(*use_pos).hint_ref as isize) |=
                                                    IR_FUSED_REG;
                                                ir_set_fused_reg(
                                                    ctx,
                                                    ref_,
                                                    -(*use_pos).hint_ref
                                                        * core::mem::size_of::<ir_ref>()
                                                            as ir_ref
                                                        + (*use_pos).op_num as ir_ref,
                                                    reg,
                                                );
                                                use_pos = (*use_pos).next;
                                                continue;
                                            }
                                        }
                                        ref_ = -(*use_pos).hint_ref;
                                    }
                                }
                                ir_set_alocated_reg(
                                    ctx,
                                    ref_,
                                    (*use_pos).op_num as i32,
                                    reg,
                                );
                                use_pos = (*use_pos).next;
                            }
                        } else {
                            let mut use_pos = (*ival).use_pos;
                            while php_zend_type_core::ptr_is_present(use_pos.is_null()) {
                                let ref_ = ir_live_pos_to_ref((*use_pos).pos);
                                if (*base(&*(ctx), ref_)).op == IR_SNAPSHOT
                                    && (*top_ival).flags
                                        & (IR_LIVE_INTERVAL_SPILL_SPECIAL as u16)
                                        == 0
                                {
                                    debug_assert!(php_zend_type_core::value_is_nonnegative((*use_pos).hint_ref));
                                    let reg = IR_REG_SPILL_STORE | IR_REG_STACK_POINTER;
                                    ir_set_alocated_reg(
                                        ctx,
                                        ref_,
                                        (*use_pos).op_num as i32,
                                        reg,
                                    );
                                } else if php_zend_type_core::value_is_negative((*use_pos).hint_ref)
                                    && (*use_pos).flags & (IR_PHI_USE as u8) == 0
                                {
                                    debug_assert!(
                                        php_zend_type_core::flags_any_set(rule_of(ctx, -(*use_pos).hint_ref), IR_FUSED)
                                    );
                                    *(*ctx).rules.offset(-(*use_pos).hint_ref as isize) |=
                                        IR_FUSED_REG;
                                    ir_set_fused_reg(
                                        ctx,
                                        ref_,
                                        -(*use_pos).hint_ref
                                            * core::mem::size_of::<ir_ref>() as ir_ref
                                            + (*use_pos).op_num as ir_ref,
                                        IR_REG_NONE,
                                    );
                                }
                                use_pos = (*use_pos).next;
                            }
                        }
                        ival = (*ival).next;
                        if php_zend_type_core::ptr_is_absent(ival.is_null()) {
                            break;
                        }
                    }
                }
            }
            i += 1;
        }
        ir_mem_free(available as *mut c_void);
    }
    // Temporary registers
    let mut ival = ival_at(ctx, 0);
    if php_zend_type_core::ptr_is_present(ival.is_null()) {
        loop {
            debug_assert!((*ival).reg != IR_REG_NONE);
            used_regs |= ir_regset_of((*ival).reg as i32);
            let mut reg = (*ival).reg;
            if php_zend_type_core::value_is_positive((*ival).tmp_op_num()) {
                let insn = base(&*(ctx), (*ival).tmp_ref());
                if (*ival).tmp_op_num() <= (*insn).inputs_count as i32 {
                    if ir_is_const_ref(ops_of(insn, (*ival).tmp_op_num())) {
                        reg |= IR_REG_SPILL_LOAD;
                    } else if (*base(&*(ctx), ops_of(insn, (*ival).tmp_op_num()))).op
                        == IR_ALLOCA
                        || (*base(&*(ctx), ops_of(insn, (*ival).tmp_op_num()))).op == IR_VADDR
                    {
                        reg |= IR_REG_SPILL_LOAD;
                    }
                }
            }
            ir_set_alocated_reg(ctx, (*ival).tmp_ref(), (*ival).tmp_op_num(), reg);
            ival = (*ival).next;
            if php_zend_type_core::ptr_is_absent(ival.is_null()) {
                break;
            }
        }
    }
    let cc = (*((*ctx).data as *mut ir_reg_alloc_data)).cc;
    if (*ctx).fixed_stack_frame_size != -1 {
        (*ctx).used_preserved_regs = (*ctx).fixed_save_regset;
        if ((used_regs & (*cc).preserved_regs)
            & !((*ctx).used_preserved_regs as ir_regset))
            != 0
        {
            // TODO: Preserved reg and fixed frame conflict ???
        }
    } else {
        (*ctx).used_preserved_regs = ((*ctx).fixed_save_regset as ir_regset
            | ((used_regs & (*cc).preserved_regs)
                & !(if php_zend_type_core::flags_any_set((*ctx).flags, IR_FUNCTION) {
                    (*ctx).fixed_regset as ir_regset
                } else {
                    (*cc).preserved_regs
                }))) as u64;
    }
    ir_fix_stack_frame(ctx);
    }
}

/// ir_reg_alloc (ir_ra.c:4089-4111).
pub fn ir_reg_alloc(ctx: *mut ir_ctx) -> c_int {
    let mut data = ir_reg_alloc_data {
        cc: ir_get_call_conv_dsc(php_zend_helpers::ptr_mut(ctx).flags),
        unused_slot_4: 0,
        unused_slot_2: 0,
        unused_slot_1: 0,
        handled: core::ptr::null_mut(),
    };
    let vars = ctx_vars(ctx);
    php_zend_helpers::ptr_mut(ctx).data = &mut data as *mut ir_reg_alloc_data as *mut c_void;
    php_zend_helpers::ptr_mut(ctx).stack_frame_size = 0;
    if ir_linear_scan(ctx, vars) != 0 {
        assign_regs(ctx);
        php_zend_helpers::ptr_mut(ctx).data = core::ptr::null_mut();
        return 1;
    }
    php_zend_helpers::ptr_mut(ctx).data = core::ptr::null_mut();
    0
    }
