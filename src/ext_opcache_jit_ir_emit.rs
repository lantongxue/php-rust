//! Round 566 (JIT stage 8a): faithful hand translation of
//! `ext/opcache/jit/ir/ir_emit.c` (1,015 lines: the
//! matcher driver `ir_match`, parallel-copy and
//! SSA-deconstruction (dessa) move sequentialization,
//! OSR entry loads, symbol resolution helpers and
//! `ir_get_spill_slot_offset`), plus the measured
//! inventory and the DynASM decision for stage 8b
//! (recorded in NOTES.md). The JIT stays
//! degraded-disabled; no fake enable, no new stubs.
//!
//! Already translated in round 565 (dependency closure
//! in ext_opcache_jit_ir_ra.rs, not duplicated here):
//! ir_call_proto, ir_get_param_reg, ir_get_args_regs,
//! ir_resolve_sym_name, ir_sym_addr,
//! ir_get_call_conv_dsc and the call-convention
//! descriptors / scratch regsets.
//!
//! Stage 8b chunk 2 (round 568) adds the matcher
//! section of the generated header
//! (ir_match_insn/ir_match_insn2 and the fusion
//! helpers, ir_emit_x86.h:3236-4763). Stage 8b
//! chunk 3 (round 569) adds the emit helpers at the
//! end of this file (ir_emit_x86.h:4764-6855: spill
//! slots, mov/load/store immediate and memory forms,
//! mov/swap/mov_ext/fp_mov, fuse addr/mem/load/imm,
//! ir_emit_load_ex and prologue/epilogue), including
//! real definitions of the twelve statics that were
//! externs until now (ir_emit_mov, ir_emit_fp_mov,
//! ir_emit_mov_ext, ir_emit_swap, ir_emit_load,
//! ir_emit_load_mem, ir_emit_load_mem_int,
//! ir_emit_load_mem_fp, ir_emit_store_mem,
//! ir_emit_store_mem_imm, ir_load_local_addr,
//! ir_vreg_spill_slot); the ASM_* macro expansions
//! keep their generated switch(ir_type_size[type])
//! shape as match arms, and dasm_put is called
//! through its variadic extern declaration with C
//! argument types (regs/offsets/labels as c_int, the
//! one ptrdiff_t address argument as isize).
//! Per-op emit chunk 1 (round 570) adds
//! ir_emit_binop_int, ir_emit_imul3,
//! ir_emit_min_max_int, ir_emit_overflow and
//! ir_emit_overflow_and_branch
//! (ir_emit_x86.h:6856-8701), and chunk 2
//! (round 571) adds ir_emit_mem_binop_int,
//! ir_emit_reg_binop_int,
//! ir_emit_mul_div_mod_pwr2, ir_emit_bit_op,
//! ir_emit_sdiv_pwr2 and ir_emit_smod_pwr2
//! (ir_emit_x86.h:8702-11445), and chunk 3
//! (round 572) adds
//! ir_emit_mem_mul_div_mod_pwr2, ir_emit_shift,
//! ir_emit_mem_shift, ir_emit_shift_const and
//! ir_emit_mem_shift_const
//! (ir_emit_x86.h:11446-14304), and chunk 4
//! (round 573) adds ir_emit_op_int,
//! ir_emit_bit_count, ir_emit_ctpop,
//! ir_emit_mem_op_int, ir_emit_abs_int,
//! ir_emit_bool_not, ir_emit_bool_not_int and
//! ir_emit_mul_div_mod
//! (ir_emit_x86.h:14305-17487), and chunk 5
//! (round 574) adds ir_rodata, ir_emit_op_fp,
//! ir_emit_binop_sse2, ir_emit_binop_avx and
//! ir_emit_cmp_int_common
//! (ir_emit_x86.h:17488-19738), and chunk 6
//! (round 575) adds ir_emit_cmp_int_common2,
//! _ir_emit_setcc_int, _ir_emit_setcc_int_mem,
//! ir_emit_cmp_int, ir_emit_test_int_common,
//! ir_emit_testcc_int, ir_emit_setcc_int,
//! ir_emit_cmp_fp_common, ir_emit_cmp_fp,
//! ir_emit_jmp_true, ir_emit_jmp_false,
//! ir_emit_jcc, ir_emit_cmp_and_branch_int,
//! ir_emit_test_and_branch_int,
//! ir_emit_cmp_and_branch_fp and ir_emit_if_int
//! (ir_emit_x86.h:19739-21993), at the end of
//! this file. Wiring is still deferred, plainly: the
//! remaining per-op emit functions and
//! ir_emit_code/thunk/exitgroup (the rest of the
//! generated header) are not translated yet, so
//! nothing calls into this module from the JIT
//! entry points and it is not yet added to lib.rs;
//! the JIT stays degraded-disabled, no fake
//! enable. The file is compile- and probe-verified
//! standalone (see NOTES rounds 566-575).
//! `zend_jit_snapshot_handler` remains an extern to
//! the not-yet-translated zend_jit TU
//! (IR_SNAPSHOT_HANDLER, ir_php.h), the only extern
//! left in this module besides dasm_put itself.
//!
//! x86_64 target facts used: IR_REG_NUM is 32,
//! IR_HAVE_SWAP_INT is defined (ir_emit_x86.h:6135,
//! inside the generated header included before the
//! parallel-copy code) and IR_HAVE_SWAP_FP is not, so
//! the FP swap arms map to nothing; IR_DEBUG is not
//! defined, so ir_mem is a plain u64 and IR_ASSERT maps
//! to debug_assert!, matching the non-debug C build.

#![allow(non_camel_case_types, non_snake_case, dead_code, unused_assignments)]

use ::core::ffi::{c_char, c_int, c_void};

use crate::ext_opcache_jit_ir::*;
use crate::ext_opcache_jit_ir_cfg::{
    ir_get_true_false_blocks, ir_skip_empty_target_blocks,
};
use crate::ext_opcache_jit_ir_gcm::ir_build_prev_refs;
use crate::ext_opcache_jit_ir_ra::{
    ir_get_call_conv_dsc, ir_get_param_reg, ir_may_fuse_addr, ir_may_fuse_imm,
    ir_reg, ir_reg_alloc_data, ir_regset, ir_regset_fp, ir_regset_gp,
    IR_REG_RBX, IR_REG_RCX, IR_REG_RDX,
    ir_regset_in, ir_regset_pop_first,
    IR_16B_FRAME_ALIGNMENT, IR_ABS_INT, IR_BINOP_AVX, IR_BINOP_INT,
    IR_BINOP_SSE2, IR_BIT_COUNT, IR_BIT_OP, IR_BOOL_NOT, IR_BOOL_NOT_INT,
    IR_CMP_AND_BRANCH_FP, IR_CMP_AND_BRANCH_INT, IR_CMP_AND_STORE_INT,
    IR_CMP_FP, IR_CMP_INT, IR_COND_CMP_FP, IR_COND_CMP_INT, IR_COND_TEST_INT,
    IR_COPY_FP, IR_COPY_INT, IR_DEC, IR_DIV_INT, IR_DIV_PWR2,
    IR_FUNCTION, IR_FUSED_REG, IR_GUARD_CMP_FP, IR_GUARD_CMP_INT,
    IR_GUARD_JCC_INT,
    IR_GUARD_OVERFLOW, IR_GUARD_TEST_INT, IR_HAS_VA_ARG_FP, IR_HAS_VA_ARG_GP,
    IR_HAS_VA_COPY, IR_HAS_VA_START, IR_IF_INT, IR_IGOTO_DUP, IR_IMUL3,
    IR_INC, IR_JCC_INT, IR_LEA_B_SI, IR_LEA_B_SI_O, IR_LEA_IB, IR_LEA_IB_O,
    IR_LEA_I_OB, IR_LEA_OB, IR_LEA_OB_I, IR_LEA_OB_SI, IR_LEA_O_SYM,
    IR_LEA_SI, IR_LEA_SIB, IR_LEA_SIB_O, IR_LEA_SI_B, IR_LEA_SI_B_O,
    IR_LEA_SI_O, IR_LEA_SI_OB, IR_LEA_SYM_O, IR_LIVE_INTERVAL_SPILLED,
    IR_LOAD_FP, IR_LOAD_INT, IR_MAY_REUSE, IR_MAY_SWAP, IR_MEM_BINOP_INT,
    IR_MEM_DEC, IR_MEM_DIV_PWR2, IR_MEM_INC, IR_MEM_MOD_PWR2, IR_MEM_MUL_PWR2,
    IR_MEM_OP_INT, IR_MEM_SHIFT, IR_MEM_SHIFT_CONST, IR_MIN_MAX_INT,
    IR_MOD_INT, IR_MOD_PWR2, IR_MUL_INT, IR_MUL_PWR2, IR_OP_FP, IR_OP_INT,
    IR_OVERFLOW_AND_BRANCH, IR_REG_BINOP_INT, IR_REG_FP_LAST,
    IR_REG_FRAME_POINTER, IR_REG_GP_FIRST, IR_REG_GP_LAST, IR_REG_RAX, IR_REG_RBP, IR_REG_RSP,
    IR_REG_STACK_POINTER, IR_REGSET_EMPTY, IR_REGSET_FIXED, IR_RETURN_FP,
    IR_RETURN_INT, IR_RETURN_VOID, IR_SDIV_PWR2, IR_SETCC_INT, IR_SHIFT,
    IR_SHIFT_CONST, IR_SMOD_PWR2, IR_SSE_CEIL, IR_SSE_FLOOR, IR_SSE_NEARBYINT,
    IR_SSE_RINT, IR_SSE_SQRT, IR_SSE_TRUNC, IR_STATIC_ALLOCA, IR_STORE_FP,
    IR_STORE_INT, IR_TESTCC_INT, IR_TEST_AND_BRANCH_INT, IR_TEST_INT,
    IR_USE_FRAME_POINTER, IR_VSTORE_FP, IR_VSTORE_INT,
};
use crate::ext_opcache_jit_ir_strtab::ir_strtab_find;

// ---- Externs ----
// dasm_put is the true C variadic definition in
// ext_opcache_jit_ir_dasm (round 567); declared here
// with the C signature (dasm_proto.h) so the emit
// helpers pass action arguments as the C engine
// expects. The twelve generated-header statics that
// were externs in rounds 566-568 are real definitions
// at the end of this file since round 569.
extern "C" {
    fn dasm_put(Dst: *mut *mut dasm_State, start: c_int, ...);
    // IR_SNAPSHOT_HANDLER_DCL (ir_php.h:14-18); defined
    // by the zend_jit TU, not yet translated.
    fn zend_jit_snapshot_handler(
        ctx: *mut ir_ctx,
        snapshot_ref: ir_ref,
        snapshot: *mut ir_insn,
        addr: *mut c_void,
    ) -> *mut c_void;
}

/// `typedef uint64_t ir_mem` (ir_emit_x86.h:1483,
/// non-IR_DEBUG form) and its accessors
/// (ir_emit_x86.h:1488-1518). The type lives in the
/// generated header; it is defined here because
/// ir_emit.c's own code passes ir_mem values around,
/// and 8b will share this definition.
pub type ir_mem = u64;

pub fn ir_mem_val(loc: ir_mem) -> u64 {
    loc
}
pub fn ir_mem_offset(loc: ir_mem) -> i32 {
    (loc & 0xffffffff) as i32
}
pub fn ir_mem_base(loc: ir_mem) -> ir_reg {
    ((loc >> 32) & 0xff) as ir_reg
}
pub fn ir_mem_index(loc: ir_mem) -> ir_reg {
    ((loc >> 40) & 0xff) as ir_reg
}
pub fn ir_mem_scale(loc: ir_mem) -> i32 {
    ((loc >> 48) & 0xff) as i32
}
/// IR_MEM (ir_emit_x86.h:1499-1518).
pub fn ir_mem_new(base: ir_reg, offset: i32, index: ir_reg, scale: i32) -> ir_mem {
    debug_assert!(base == IR_REG_NONE || (base >= IR_REG_GP_FIRST && base <= IR_REG_GP_LAST));
    debug_assert!(index == IR_REG_NONE || (index >= IR_REG_GP_FIRST && index <= IR_REG_GP_LAST));
    debug_assert!(scale == 1 || scale == 2 || scale == 4 || scale == 8);
    (offset as u32 as u64)
        | ((base as u8 as u64) << 32)
        | ((index as u8 as u64) << 40)
        | ((scale as u8 as u64) << 48)
}
/// IR_MEM_BO (ir_emit_x86.h:1495).
pub fn ir_mem_bo(base: ir_reg, offset: i32) -> ir_mem {
    ir_mem_new(base, offset, IR_REG_NONE, 1)
}
/// IR_MEM_O (ir_emit_x86.h:1493).
pub fn ir_mem_o(addr: i32) -> ir_mem {
    ir_mem_new(IR_REG_NONE, addr, IR_REG_NONE, 1)
}
/// IR_MEM_B (ir_emit_x86.h:1494).
pub fn ir_mem_b(base: ir_reg) -> ir_mem {
    ir_mem_new(base, 0, IR_REG_NONE, 1)
}
/// IR_SPILL_POS_TO_OFFSET (ir_emit_x86.h:1529-1532);
/// the C macro reads `ctx` from the enclosing scope.
pub unsafe fn ir_spill_pos_to_offset(ctx: *const ir_ctx, offset: i32) -> i32 {
    if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
        offset - (*ctx).stack_frame_size
    } else {
        offset + (*ctx).call_stack_size
    }
}

/// DynASM encoder state: full definition landed in
/// stage 8b chunk 1 (round 567,
/// ext_opcache_jit_ir_dasm); re-exported so this
/// module's ir_common_backend_data uses the real
/// type.
pub use crate::ext_opcache_jit_ir_dasm::dasm_State;

/// `typedef struct _ir_copy` (ir_emit.c:58-62).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ir_copy {
    pub type_: ir_type,
    pub from: ir_reg,
    pub to: ir_reg,
}

/// `typedef struct _ir_dessa_copy` (ir_emit.c:64-68).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ir_dessa_copy {
    pub type_: ir_type,
    // negative - constant ref, [0..IR_REG_NUM) - CPU
    // reg, [IR_REG_NUM...) - virtual reg
    pub from: i32,
    // [0..IR_REG_NUM) - CPU reg, [IR_REG_NUM...) -
    // virtual reg
    pub to: i32,
}

/// ir_rule (ir_emit.c:86-90).
pub unsafe fn ir_rule(ctx: *const ir_ctx, ref_: ir_ref) -> u32 {
    debug_assert!(!ir_is_const_ref(ref_));
    *(*ctx).rules.offset(ref_ as isize)
}

/// ir_in_same_block (ir_emit.c:92-95). ctx->bb_start
/// is the data/control/bb_start/vars union slot
/// (ir.h:688), read through ctx_control.
pub unsafe fn ir_in_same_block(ctx: *mut ir_ctx, ref_: ir_ref) -> bool {
    ref_ > ctx_control(ctx)
}

/// ir_is_same_mem_var (ir_emit.c:190-205).
pub unsafe fn ir_is_same_mem_var(ctx: *const ir_ctx, r1: ir_ref, offset: i32) -> bool {
    if ir_is_const_ref(r1) {
        return false;
    }
    debug_assert!(*(*ctx).vregs.offset(r1 as isize) != 0);
    let ival1 = *(*ctx)
        .live_intervals
        .add(*(*ctx).vregs.offset(r1 as isize) as usize);
    debug_assert!(!ival1.is_null());
    let o1 = (*ival1).stack_spill_pos;
    debug_assert!(o1 != -1);
    o1 == offset
}

/// struct _ir_loader layout (ir.h:919-938) for the
/// resolve_sym_name slot; the rest stays opaque.
/// (Same layout shim as ext_opcache_jit_ir_ra.)
#[repr(C)]
struct ir_loader_layout {
    default_func_flags: u32,
    _pad: u32,
    _fns: [*mut c_void; 12],
    resolve_sym_name:
        Option<unsafe extern "C" fn(*mut c_void, *const c_char, u32) -> *mut c_void>,
}
pub const IR_RESOLVE_SYM_ADD_THUNK: u32 = 1 << 0; // ir.h:916

/// ir_sym_val (ir_emit.c:253-262).
pub unsafe fn ir_sym_val(ctx: *mut ir_ctx, addr_insn: *const ir_insn) -> *mut c_void {
    let name = ir_get_str(ctx, (*addr_insn).val().name);
    let addr = if !(*ctx).loader.is_null()
        && (*( (*ctx).loader as *mut ir_loader_layout)).resolve_sym_name.is_some()
    {
        let loader = (*ctx).loader as *mut ir_loader_layout;
        let resolve = (*loader).resolve_sym_name.unwrap();
        resolve(
            loader as *mut c_void,
            name,
            if (*addr_insn).op == IR_FUNC {
                IR_RESOLVE_SYM_ADD_THUNK
            } else {
                0
            },
        )
    } else {
        crate::ext_opcache_jit_ir_ra::ir_resolve_sym_name(name)
    };
    debug_assert!(!addr.is_null());
    addr
}

/// ir_call_addr (ir_emit.c:264-276).
pub unsafe fn ir_call_addr(
    ctx: *mut ir_ctx,
    _insn: *mut ir_insn,
    addr_insn: *mut ir_insn,
) -> *mut c_void {
    debug_assert!((*addr_insn).type_ == IR_ADDR);
    if (*addr_insn).op == IR_FUNC {
        ir_sym_val(ctx, addr_insn)
    } else {
        debug_assert!((*addr_insn).op == IR_ADDR || (*addr_insn).op == IR_FUNC_ADDR);
        (*addr_insn).val().addr as *mut c_void
    }
}

/// ir_jmp_addr (ir_emit.c:278-288), with
/// IR_SNAPSHOT_HANDLER defined (ir_php.h).
pub unsafe fn ir_jmp_addr(
    ctx: *mut ir_ctx,
    insn: *mut ir_insn,
    addr_insn: *mut ir_insn,
) -> *mut c_void {
    let mut addr = ir_call_addr(ctx, insn, addr_insn);
    if (*(*ctx).ir_base.offset((*insn).op1 as isize)).op == IR_SNAPSHOT {
        addr = zend_jit_snapshot_handler(
            ctx,
            (*insn).op1,
            (*ctx).ir_base.offset((*insn).op1 as isize),
            addr,
        );
    }
    addr
}

/// ir_get_fused_reg (ir_emit.c:290-305).
pub unsafe fn ir_get_fused_reg(ctx: *mut ir_ctx, root: ir_ref, ref_and_op: ir_ref) -> i8 {
    if !(*ctx).fused_regs.is_null() {
        let mut key = [0u8; 10];
        core::ptr::copy_nonoverlapping(
            &root as *const ir_ref as *const u8,
            key.as_mut_ptr(),
            core::mem::size_of::<ir_ref>(),
        );
        core::ptr::copy_nonoverlapping(
            &ref_and_op as *const ir_ref as *const u8,
            key.as_mut_ptr().add(4),
            core::mem::size_of::<ir_ref>(),
        );
        let val = ir_strtab_find(
            (*ctx).fused_regs,
            key.as_ptr() as *const c_char,
            8,
        );
        if val != 0 {
            return val as i8;
        }
    }
    *((*ctx).regs as *const i8).offset(ref_and_op as isize)
}

/// `typedef struct _ir_common_backend_data`
/// (ir_emit.c:334-338). The generated header's
/// ir_backend_data extends this layout
/// (ir_emit_x86.h:2342-2355); 8b shares the prefix.
#[repr(C)]
pub struct ir_common_backend_data {
    pub ra_data: ir_reg_alloc_data,
    pub dasm_state: *mut dasm_State,
    pub emit_constants: ir_bitset,
}

/// `typedef struct _ir_backend_data`
/// (ir_emit_x86.h:2342-2355): the x86 backend data,
/// extending the common prefix above with the rodata
/// / jmp-table labels and the constant-pool flags.
#[repr(C)]
pub struct ir_backend_data {
    pub ra_data: ir_reg_alloc_data,
    pub dasm_state: *mut dasm_State,
    pub emit_constants: ir_bitset,
    pub rodata_label: c_int,
    pub jmp_table_label: c_int,
    pub double_neg_const: bool,
    pub float_neg_const: bool,
    pub double_abs_const: bool,
    pub float_abs_const: bool,
    pub double_zero_const: bool,
    pub u2d_const: bool,
    pub u2f_const: bool,
    pub resolved_label_syms: bool,
}

/// ir_get_const_label (ir_emit.c:340-348).
pub unsafe fn ir_get_const_label(ctx: *mut ir_ctx, ref_: ir_ref) -> c_int {
    let data = (*ctx).data as *mut ir_common_backend_data;
    let label = (*ctx).cfg_blocks_count as i32 - ref_;
    debug_assert!(ir_is_const_ref(ref_));
    ir_bitset_incl((*data).emit_constants, (-ref_) as u32);
    label
}

/// ir_emit_osr_entry_loads (ir_emit.c:358-395).
pub unsafe fn ir_emit_osr_entry_loads(ctx: *mut ir_ctx, b: c_int, _bb: *mut ir_block) {
    let list = (*ctx).osr_entry_loads as *mut ir_list;
    let mut pos: u32 = 0;
    debug_assert!(!(*ctx).binding.is_null());
    debug_assert!(!list.is_null());
    let count;
    loop {
        let i = ir_list_at(list, pos);
        if b == i {
            break;
        }
        debug_assert!(i != 0); // end marker
        pos += 1;
        let c = ir_list_at(list, pos);
        pos = (pos as i32 + c + 1) as u32;
    }
    pos += 1;
    count = ir_list_at(list, pos);
    pos += 1;
    let mut i = 0;
    while i < count {
        let ref_ = ir_list_at(list, pos);
        debug_assert!(
            ref_ >= 0
                && *(*ctx).vregs.offset(ref_ as isize) != 0
                && !(*(*ctx)
                    .live_intervals
                    .add(*(*ctx).vregs.offset(ref_ as isize) as usize))
                .is_null()
        );
        let ival = *(*ctx)
            .live_intervals
            .add(*(*ctx).vregs.offset(ref_ as isize) as usize);
        if (*ival).flags as u32 & IR_LIVE_INTERVAL_SPILLED as u32 == 0 {
            // not spilled
            let reg = (*ival).reg;
            let type_ = (*(*ctx).ir_base.offset(ref_ as isize)).type_ as ir_type;
            let offset = -ir_binding_find(ctx, ref_);
            debug_assert!(offset > 0);
            ir_emit_load_mem(
                ctx,
                type_,
                reg,
                ir_mem_bo((*ctx).spill_base as ir_reg, offset),
            );
        } else {
            debug_assert!(
                (*ival).flags as u32 & IR_LIVE_INTERVAL_SPILL_SPECIAL != 0
            );
        }
        i += 1;
        pos += 1;
    }
}

/// ir_parallel_copy (ir_emit.c:406-553). Parallel copy
/// sequentialization, algorithm 1 of Boissinot et al.,
/// "Revisiting Out-of-SSA Translation..." (CGO 2009),
/// as cited in the C source. IR_HAVE_SWAP_INT is
/// defined; IR_HAVE_SWAP_FP is not.
pub unsafe fn ir_parallel_copy(
    ctx: *mut ir_ctx,
    copies: *mut ir_copy,
    count: c_int,
    tmp_reg: ir_reg,
    tmp_fp_reg: ir_reg,
) -> c_int {
    if count == 1 {
        let to = (*copies).to;
        let from = (*copies).from;
        debug_assert!(from != to);
        let type_ = (*copies).type_;
        if ir_is_type_int(type_ as u8) {
            ir_emit_mov(ctx, type_, to, from);
        } else {
            ir_emit_fp_mov(ctx, type_, to, from);
        }
        return 1;
    }
    // alloca(IR_REG_NUM * 3) in C; fixed stack arrays.
    let mut loc = [0i8; IR_REG_NUM as usize];
    let mut pred = [0i8; IR_REG_NUM as usize];
    let mut types = [0i8; IR_REG_NUM as usize];
    let mut todo: ir_regset = IR_REGSET_EMPTY;
    let mut srcs: ir_regset = IR_REGSET_EMPTY;
    let mut i = 0;
    while i < count {
        let from = (*copies.offset(i as isize)).from;
        let to = (*copies.offset(i as isize)).to;
        debug_assert!(from != to);
        srcs |= 1u32 << from;
        loc[from as usize] = from;
        pred[to as usize] = from;
        types[from as usize] = (*copies.offset(i as isize)).type_ as i8;
        debug_assert!(!ir_regset_in(todo, to as i32));
        todo |= 1u32 << to;
        i += 1;
    }
    let mut ready: ir_regset = todo & !srcs;
    if ready == todo {
        let mut i = 0;
        while i < count {
            let from = (*copies.offset(i as isize)).from;
            let to = (*copies.offset(i as isize)).to;
            debug_assert!(from != to);
            let type_ = (*copies.offset(i as isize)).type_;
            if ir_is_type_int(type_ as u8) {
                ir_emit_mov(ctx, type_, to, from);
            } else {
                ir_emit_fp_mov(ctx, type_, to, from);
            }
            i += 1;
        }
        return 1;
    }
    // temporary registers can't be the same as some of
    // the destinations
    debug_assert!(tmp_reg == IR_REG_NONE || !ir_regset_in(todo, tmp_reg as i32));
    debug_assert!(tmp_fp_reg == IR_REG_NONE || !ir_regset_in(todo, tmp_fp_reg as i32));
    // first we resolve all "windmill blades" - trees
    while ready != IR_REGSET_EMPTY {
        let to = ir_regset_pop_first(&mut ready);
        let from = pred[to as usize];
        let r = loc[from as usize];
        let type_ = types[from as usize] as ir_type;
        if ir_is_type_int(type_ as u8) {
            ir_emit_mov_ext(ctx, type_, to, r);
        } else {
            ir_emit_fp_mov(ctx, type_, to, r);
        }
        todo &= !(1u32 << to);
        loc[from as usize] = to;
        if from == r && ir_regset_in(todo, from as i32) {
            ready |= 1u32 << from;
        }
    }
    if todo == IR_REGSET_EMPTY {
        return 1;
    }
    debug_assert!(
        tmp_reg == IR_REG_NONE
            || !ir_regset_in(srcs, tmp_reg as i32)
            || pred[loc[tmp_reg as usize] as usize] == tmp_reg
    );
    debug_assert!(
        tmp_fp_reg == IR_REG_NONE
            || !ir_regset_in(srcs, tmp_fp_reg as i32)
            || pred[loc[tmp_fp_reg as usize] as usize] == tmp_fp_reg
    );
    // now we resolve all "windmill axles" - cycles
    while todo != IR_REGSET_EMPTY {
        let mut to = ir_regset_pop_first(&mut todo);
        let mut from = pred[to as usize];
        debug_assert!(to != loc[from as usize]);
        let mut type_ = types[from as usize] as ir_type;
        if ir_is_type_int(type_ as u8) {
            // IR_HAVE_SWAP_INT
            if pred[from as usize] == to {
                if ir_type_size[types[to as usize] as usize]
                    > ir_type_size[type_ as usize]
                {
                    type_ = types[to as usize] as ir_type;
                }
                ir_emit_swap(ctx, type_, to, from);
                todo &= !(1u32 << from);
                loc[to as usize] = from;
                loc[from as usize] = to;
                continue;
            }
            debug_assert!(tmp_reg != IR_REG_NONE);
            debug_assert!(tmp_reg >= IR_REG_GP_FIRST && tmp_reg <= IR_REG_GP_LAST);
            ir_emit_mov(ctx, type_, tmp_reg, to);
            loc[to as usize] = tmp_reg;
        } else {
            // IR_HAVE_SWAP_FP not defined: no FP swap arm
            debug_assert!(tmp_fp_reg != IR_REG_NONE);
            debug_assert!(tmp_fp_reg >= IR_REG_FP_FIRST && tmp_fp_reg <= 31);
            ir_emit_fp_mov(ctx, type_, tmp_fp_reg, to);
            loc[to as usize] = tmp_fp_reg;
        }
        loop {
            from = pred[to as usize];
            let r = loc[from as usize];
            type_ = types[from as usize] as ir_type;
            if ir_is_type_int(type_ as u8) {
                ir_emit_mov_ext(ctx, type_, to, r);
            } else {
                ir_emit_fp_mov(ctx, type_, to, r);
            }
            todo &= !(1u32 << to);
            loc[from as usize] = to;
            if from == r && ir_regset_in(todo, from as i32) {
                to = from;
            } else {
                break;
            }
        }
    }
    1
}

/// ir_emit_dessa_move (ir_emit.c:555-614).
pub unsafe fn ir_emit_dessa_move(
    ctx: *mut ir_ctx,
    type_: ir_type,
    to: ir_ref,
    from: ir_ref,
    tmp_reg: ir_reg,
    tmp_fp_reg: ir_reg,
) {
    debug_assert!(from != to);
    if to < IR_REG_NUM as ir_ref {
        if ir_is_const_ref(from) {
            if -from < (*ctx).consts_count {
                // constant reference
                ir_emit_load(ctx, type_, to as ir_reg, from);
            } else {
                // local variable address
                ir_load_local_addr(ctx, to as ir_reg, -from - (*ctx).consts_count);
            }
        } else if from < IR_REG_NUM as ir_ref {
            if ir_is_type_int(type_ as u8) {
                ir_emit_mov(ctx, type_, to as ir_reg, from as ir_reg);
            } else {
                ir_emit_fp_mov(ctx, type_, to as ir_reg, from as ir_reg);
            }
        } else {
            let mem_from = ir_vreg_spill_slot(ctx, from - IR_REG_NUM as ir_ref);
            ir_emit_load_mem(ctx, type_, to as ir_reg, mem_from);
        }
    } else {
        let mem_to = ir_vreg_spill_slot(ctx, to - IR_REG_NUM as ir_ref);
        if ir_is_const_ref(from) {
            if -from < (*ctx).consts_count {
                // constant reference (x86/x64 arm)
                if ir_is_type_int(type_ as u8)
                    && !ir_is_sym_const((*(*ctx).ir_base.offset(from as isize)).op)
                    && (ir_type_size[type_ as usize] != 8
                        || {
                            let v = (*(*ctx).ir_base.offset(from as isize)).val().i64_;
                            v <= 0x7fffffff && v >= -2147483648
                        })
                {
                    ir_emit_store_mem_imm(
                        ctx,
                        type_,
                        mem_to,
                        (*(*ctx).ir_base.offset(from as isize)).val().i32_,
                    );
                    return;
                }
                let tmp = if ir_is_type_int(type_ as u8) {
                    tmp_reg
                } else {
                    tmp_fp_reg
                };
                debug_assert!(tmp != IR_REG_NONE);
                ir_emit_load(ctx, type_, tmp, from);
                ir_emit_store_mem(ctx, type_, mem_to, tmp);
            } else {
                // local variable address
                debug_assert!(ir_is_type_int(type_ as u8));
                debug_assert!(tmp_reg != IR_REG_NONE);
                ir_load_local_addr(ctx, tmp_reg, -from - (*ctx).consts_count);
                ir_emit_store_mem(ctx, type_, mem_to, tmp_reg);
            }
        } else if from < IR_REG_NUM as ir_ref {
            ir_emit_store_mem(ctx, type_, mem_to, from as ir_reg);
        } else {
            let mem_from = ir_vreg_spill_slot(ctx, from - IR_REG_NUM as ir_ref);
            debug_assert!(ir_mem_val(mem_to) != ir_mem_val(mem_from));
            let tmp = if ir_is_type_int(type_ as u8) {
                tmp_reg
            } else {
                tmp_fp_reg
            };
            debug_assert!(tmp != IR_REG_NONE);
            ir_emit_load_mem(ctx, type_, tmp, mem_from);
            ir_emit_store_mem(ctx, type_, mem_to, tmp);
        }
    }
}

// Bitset helpers from ir_private.h not yet translated
// elsewhere (copy/difference/intersection/first/empty,
// ir_private.h:356-431); pop_first lives in
// ext_opcache_jit_ir_ra as a private helper, so the
// dessa code below uses this local copy of the same
// always-inline definition.
pub unsafe fn ir_bitset_copy(set1: ir_bitset, set2: *const ir_bitset_base_t, len: u32) {
    core::ptr::copy_nonoverlapping(set2, set1, len as usize);
}
pub unsafe fn ir_bitset_intersection(
    set1: ir_bitset,
    set2: *const ir_bitset_base_t,
    len: u32,
) {
    let mut i = 0;
    while i < len {
        *set1.add(i as usize) &= *set2.add(i as usize);
        i += 1;
    }
}
pub unsafe fn ir_bitset_difference(
    set1: ir_bitset,
    set2: *const ir_bitset_base_t,
    len: u32,
) {
    let mut i = 0;
    while i < len {
        *set1.add(i as usize) &= !*set2.add(i as usize);
        i += 1;
    }
}
pub unsafe fn ir_bitset_empty(set: *const ir_bitset_base_t, len: u32) -> bool {
    let mut i = 0;
    while i < len {
        if *set.add(i as usize) != 0 {
            return false;
        }
        i += 1;
    }
    true
}
pub unsafe fn ir_bitset_first(set: *const ir_bitset_base_t, len: u32) -> c_int {
    let mut i = 0;
    while i < len {
        let x = *set.add(i as usize);
        if x != 0 {
            return (IR_BITSET_BITS * i + x.trailing_zeros()) as c_int;
        }
        i += 1;
    }
    -1 // empty set
}
pub unsafe fn ir_bitset_pop_first_emit(set: ir_bitset, len: u32) -> c_int {
    let mut i = 0;
    while i < len {
        let x = *set.add(i as usize);
        if x != 0 {
            let bit = (IR_BITSET_BITS * i + x.trailing_zeros()) as c_int;
            *set.add(i as usize) = x & (x - 1);
            return bit;
        }
        i += 1;
    }
    -1 // empty set
}

/// ir_dessa_resolve_cycle (ir_emit.c:616-711).
/// IR_HAVE_SWAP_INT defined; IR_HAVE_SWAP_FP not.
pub unsafe fn ir_dessa_resolve_cycle(
    ctx: *mut ir_ctx,
    pred: *mut i32,
    loc: *mut i32,
    types: *mut i8,
    todo: ir_bitset,
    mut to: i32,
    tmp_reg: ir_reg,
    tmp_fp_reg: ir_reg,
) {
    let mut tmp_spill_slot: ir_mem = 0;
    debug_assert!(!ir_is_const_ref(to));
    let mut from = *pred.offset(to as isize);
    let mut type_ = *types.offset(from as isize) as ir_type;
    debug_assert!(!ir_is_const_ref(from));
    debug_assert!(from != to);
    debug_assert!(*loc.offset(from as isize) == from);
    if ir_is_type_int(type_ as u8) {
        // IR_HAVE_SWAP_INT
        if *pred.offset(from as isize) == to
            && to < IR_REG_NUM as i32
            && from < IR_REG_NUM as i32
        {
            // a simple cycle from 2 elements
            if ir_type_size[*types.offset(to as isize) as usize]
                > ir_type_size[type_ as usize]
            {
                type_ = *types.offset(to as isize) as ir_type;
            }
            ir_emit_swap(ctx, type_, to as ir_reg, from as ir_reg);
            ir_bitset_excl(todo, from as u32);
            ir_bitset_excl(todo, to as u32);
            *loc.offset(to as isize) = from;
            *loc.offset(from as isize) = to;
            return;
        }
        debug_assert!(tmp_reg != IR_REG_NONE);
        debug_assert!(tmp_reg >= IR_REG_GP_FIRST && tmp_reg <= IR_REG_GP_LAST);
        *loc.offset(to as isize) = tmp_reg as i32;
        if to < IR_REG_NUM as i32 {
            ir_emit_mov(ctx, type_, tmp_reg, to as ir_reg);
        } else {
            ir_emit_load_mem_int(
                ctx,
                type_,
                tmp_reg,
                ir_vreg_spill_slot(ctx, to - IR_REG_NUM as i32),
            );
        }
    } else {
        // IR_HAVE_SWAP_FP not defined: no FP swap arm
        debug_assert!(tmp_fp_reg != IR_REG_NONE);
        debug_assert!(tmp_fp_reg >= IR_REG_FP_FIRST && tmp_fp_reg <= 31);
        *loc.offset(to as isize) = tmp_fp_reg as i32;
        if to < IR_REG_NUM as i32 {
            ir_emit_fp_mov(ctx, type_, tmp_fp_reg, to as ir_reg);
        } else {
            ir_emit_load_mem_fp(
                ctx,
                type_,
                tmp_fp_reg,
                ir_vreg_spill_slot(ctx, to - IR_REG_NUM as i32),
            );
        }
    }
    loop {
        from = *pred.offset(to as isize);
        let r = *loc.offset(from as isize);
        type_ = *types.offset(to as isize) as ir_type;
        if from == r && ir_bitset_in(todo, from as u32) {
            // Memory to memory move inside an isolated or
            // "blocked" cycle requires an additional
            // temporary register
            if to >= IR_REG_NUM as i32 && r >= IR_REG_NUM as i32 {
                let tmp = if ir_is_type_int(type_ as u8) {
                    tmp_reg
                } else {
                    tmp_fp_reg
                };
                if ir_mem_val(tmp_spill_slot) == 0 {
                    // Free a register, saving it in a
                    // temporary spill slot
                    tmp_spill_slot = ir_mem_bo(IR_REG_STACK_POINTER, -16);
                    ir_emit_store_mem(ctx, type_, tmp_spill_slot, tmp);
                }
                ir_emit_dessa_move(ctx, type_, to, r, tmp_reg, tmp_fp_reg);
            } else {
                ir_emit_dessa_move(ctx, type_, to, r, IR_REG_NONE, IR_REG_NONE);
            }
            ir_bitset_excl(todo, to as u32);
            *loc.offset(from as isize) = to;
            to = from;
        } else {
            break;
        }
    }
    type_ = *types.offset(to as isize) as ir_type;
    if ir_mem_val(tmp_spill_slot) != 0 {
        ir_emit_load_mem(
            ctx,
            type_,
            if ir_is_type_int(type_ as u8) {
                tmp_reg
            } else {
                tmp_fp_reg
            },
            tmp_spill_slot,
        );
    }
    ir_emit_dessa_move(
        ctx,
        type_,
        to,
        *loc.offset(from as isize),
        IR_REG_NONE,
        IR_REG_NONE,
    );
    ir_bitset_excl(todo, to as u32);
    *loc.offset(from as isize) = to;
}

/// ir_dessa_parallel_copy (ir_emit.c:713-832).
pub unsafe fn ir_dessa_parallel_copy(
    ctx: *mut ir_ctx,
    copies: *mut ir_dessa_copy,
    count: c_int,
    tmp_reg: ir_reg,
    tmp_fp_reg: ir_reg,
) -> c_int {
    if count == 1 {
        let to = (*copies).to;
        let from = (*copies).from;
        debug_assert!(from != to);
        let type_ = (*copies).type_;
        ir_emit_dessa_move(ctx, type_, to, from, tmp_reg, tmp_fp_reg);
        return 1;
    }
    let len: u32 = (IR_REG_NUM as i32 + (*ctx).vregs_count + 1) as u32;
    let todo = ir_bitset_malloc(len);
    let srcs = ir_bitset_malloc(len);
    let loc = ir_mem_malloc(
        len as usize * 2 * core::mem::size_of::<i32>()
            + len as usize * core::mem::size_of::<i8>(),
    ) as *mut i32;
    let pred = loc.add(len as usize);
    let types = pred.add(len as usize) as *mut i8;
    let mut i = 0;
    while i < count {
        let from = (*copies.offset(i as isize)).from;
        let to = (*copies.offset(i as isize)).to;
        debug_assert!(from != to);
        if !ir_is_const_ref(from) {
            ir_bitset_incl(srcs, from as u32);
            *loc.offset(from as isize) = from;
        }
        *pred.offset(to as isize) = from;
        *types.offset(to as isize) = (*copies.offset(i as isize)).type_ as i8;
        debug_assert!(!ir_bitset_in(todo, to as u32));
        ir_bitset_incl(todo, to as u32);
        i += 1;
    }
    // temporary registers can't be the same as some of
    // the sources
    debug_assert!(tmp_reg == IR_REG_NONE || !ir_bitset_in(srcs, tmp_reg as u32));
    debug_assert!(
        tmp_fp_reg == IR_REG_NONE || !ir_bitset_in(srcs, tmp_fp_reg as u32)
    );
    // first we resolve all "windmill blades" - trees,
    // that don't set temporary registers
    let ready = ir_bitset_malloc(len);
    ir_bitset_copy(ready, todo, ir_bitset_len(len));
    ir_bitset_difference(ready, srcs, ir_bitset_len(len));
    if tmp_reg != IR_REG_NONE {
        ir_bitset_excl(ready, tmp_reg as u32);
    }
    if tmp_fp_reg != IR_REG_NONE {
        ir_bitset_excl(ready, tmp_fp_reg as u32);
    }
    loop {
        let to = ir_bitset_pop_first_emit(ready, ir_bitset_len(len));
        if to < 0 {
            break;
        }
        ir_bitset_excl(todo, to as u32);
        let type_ = *types.offset(to as isize) as ir_type;
        let from = *pred.offset(to as isize);
        if ir_is_const_ref(from) {
            ir_emit_dessa_move(ctx, type_, to, from, tmp_reg, tmp_fp_reg);
        } else {
            let r = *loc.offset(from as isize);
            ir_emit_dessa_move(ctx, type_, to, r, tmp_reg, tmp_fp_reg);
            *loc.offset(from as isize) = to;
            if from == r
                && ir_bitset_in(todo, from as u32)
                && from != tmp_reg as i32
                && from != tmp_fp_reg as i32
            {
                ir_bitset_incl(ready, from as u32);
            }
        }
    }
    // then we resolve all "windmill axles" - cycles
    let visited = ir_bitset_malloc(len);
    ir_bitset_copy(ready, todo, ir_bitset_len(len));
    ir_bitset_intersection(ready, srcs, ir_bitset_len(len));
    loop {
        let mut to = ir_bitset_first(ready, ir_bitset_len(len));
        if to < 0 {
            break;
        }
        ir_bitset_clear(visited, ir_bitset_len(len));
        ir_bitset_incl(visited, to as u32);
        to = *pred.offset(to as isize);
        while !ir_is_const_ref(to) && ir_bitset_in(ready, to as u32) {
            to = *pred.offset(to as isize);
            if ir_is_const_ref(to) {
                break;
            } else if ir_bitset_in(visited, to as u32) {
                // We found a cycle. Resolve it.
                ir_bitset_incl(visited, to as u32);
                ir_dessa_resolve_cycle(
                    ctx, pred, loc, types, todo, to, tmp_reg, tmp_fp_reg,
                );
                break;
            }
            ir_bitset_incl(visited, to as u32);
        }
        ir_bitset_difference(ready, visited, ir_bitset_len(len));
    }
    // finally we resolve remaining "windmill blades" -
    // trees that set temporary registers
    ir_bitset_copy(ready, todo, ir_bitset_len(len));
    ir_bitset_difference(ready, srcs, ir_bitset_len(len));
    loop {
        let to = ir_bitset_pop_first_emit(ready, ir_bitset_len(len));
        if to < 0 {
            break;
        }
        ir_bitset_excl(todo, to as u32);
        let type_ = *types.offset(to as isize) as ir_type;
        let from = *pred.offset(to as isize);
        if ir_is_const_ref(from) {
            ir_emit_dessa_move(ctx, type_, to, from, tmp_reg, tmp_fp_reg);
        } else {
            let r = *loc.offset(from as isize);
            ir_emit_dessa_move(ctx, type_, to, r, tmp_reg, tmp_fp_reg);
            *loc.offset(from as isize) = to;
            if from == r && ir_bitset_in(todo, from as u32) {
                ir_bitset_incl(ready, from as u32);
            }
        }
    }
    debug_assert!(ir_bitset_empty(todo, ir_bitset_len(len)));
    ir_mem_free(visited as *mut c_void);
    ir_mem_free(ready as *mut c_void);
    ir_mem_free(loc as *mut c_void);
    ir_mem_free(srcs as *mut c_void);
    ir_mem_free(todo as *mut c_void);
    1
}

/// ir_get_alocated_reg (ir_private.h:1426-1434;
/// spelling as in C). Local copy of the always-inline
/// helper, as in ext_opcache_jit_ir_ra.
pub unsafe fn ir_get_alocated_reg(ctx: *const ir_ctx, ref_: ir_ref, op_num: i32) -> i8 {
    debug_assert!(
        op_num
            <= core::cmp::max(
                3,
                (*(*ctx).ir_base.offset(ref_ as isize)).inputs_count as i32
            )
    );
    *((*ctx).regs.offset(ref_ as isize) as *const i8).offset(op_num as isize)
}

/// IR_REG_SPILLED (ir.h:861-862).
pub fn ir_reg_spilled(r: i8) -> bool {
    (r as i32 & (IR_REG_SPILL_LOAD as i32 | IR_REG_SPILL_STORE as i32 | -128)) != 0
}

/// ir_emit_dessa_moves (ir_emit.c:834-895).
pub unsafe fn ir_emit_dessa_moves(ctx: *mut ir_ctx, b: c_int, bb: *mut ir_block) {
    let mut n: u32 = 0;
    let tmp_reg: ir_reg = (*(*ctx).regs.offset((*bb).end as isize))[0];
    let tmp_fp_reg: ir_reg = (*(*ctx).regs.offset((*bb).end as isize))[1];
    debug_assert!((*bb).successors_count == 1);
    let succ = *(*ctx).cfg_edges.add((*bb).successors as usize);
    let succ_bb = (*ctx).cfg_blocks.add(succ as usize);
    debug_assert!((*succ_bb).predecessors_count > 1);
    let use_list = (*ctx).use_lists.offset((*succ_bb).start as isize);
    let k = ir_phi_input_number(ctx, succ_bb, b as u32);
    // alloca(use_list->count * sizeof(ir_dessa_copy))
    let copies = ir_mem_malloc(
        (*use_list).count as usize * core::mem::size_of::<ir_dessa_copy>(),
    ) as *mut ir_dessa_copy;
    let mut i = (*use_list).count;
    let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
    while i > 0 {
        let ref_ = *p;
        let insn = (*ctx).ir_base.offset(ref_ as isize);
        if (*insn).op == IR_PHI {
            let input = ir_insn_op(insn, k as i32);
            let src = ir_get_alocated_reg(ctx, ref_, k as i32);
            let dst = (*(*ctx).regs.offset(ref_ as isize))[0];
            debug_assert!(dst == IR_REG_NONE || !ir_reg_spilled(dst));
            let from: ir_ref = if ir_is_const_ref(input) {
                input
            } else if ir_rule(ctx, input) == IR_STATIC_ALLOCA {
                // encode local variable address
                -((*ctx).consts_count + input)
            } else if src != IR_REG_NONE && !ir_reg_spilled(src) {
                src as ir_ref
            } else {
                IR_REG_NUM as ir_ref + *(*ctx).vregs.offset(input as isize) as ir_ref
            };
            let to: ir_ref = if dst != IR_REG_NONE {
                dst as ir_ref
            } else {
                IR_REG_NUM as ir_ref + *(*ctx).vregs.offset(ref_ as isize) as ir_ref
            };
            if to != from {
                if to >= IR_REG_NUM as ir_ref
                    && from >= IR_REG_NUM as ir_ref
                    && ir_mem_val(ir_vreg_spill_slot(ctx, from - IR_REG_NUM as ir_ref))
                        == ir_mem_val(ir_vreg_spill_slot(ctx, to - IR_REG_NUM as ir_ref))
                {
                    // It's possible that different virtual
                    // registers share the same special
                    // spill slot
                    p = p.add(1);
                    i -= 1;
                    continue;
                }
                (*copies.add(n as usize)).type_ =
                    (*insn).type_ as ir_type;
                (*copies.add(n as usize)).from = from;
                (*copies.add(n as usize)).to = to;
                n += 1;
            }
        }
        p = p.add(1);
        i -= 1;
    }
    if n > 0 {
        ir_dessa_parallel_copy(ctx, copies, n as c_int, tmp_reg, tmp_fp_reg);
    }
    ir_mem_free(copies as *mut c_void);
}

pub const IR_HAS_BLOCK_ADDR: u32 = 1 << 12; // ir_private.h:1021

/// ir_match (ir_emit.c:897-976). The per-insn matcher
/// itself (ir_match_insn/ir_match_insn2) is at the end
/// of this file (stage 8b chunk 2, round 568).
#[no_mangle]
pub unsafe extern "C" fn ir_match(ctx: *mut ir_ctx) -> c_int {
    let mut entries_count: u32 = 0;
    (*ctx).rules = ir_mem_calloc(
        (*ctx).insns_count as usize,
        core::mem::size_of::<u32>(),
    ) as *mut u32;
    let mut prev_ref = (*ctx).prev_ref;
    if prev_ref.is_null() {
        ir_build_prev_refs(ctx);
        prev_ref = (*ctx).prev_ref;
    }
    if (*ctx).entries_count != 0 {
        (*ctx).entries = ir_mem_malloc(
            (*ctx).entries_count as usize * core::mem::size_of::<ir_ref>(),
        ) as *mut u32;
    }
    let mut b = (*ctx).cfg_blocks_count;
    let mut bb = (*ctx).cfg_blocks.add(b as usize);
    while b > 0 {
        debug_assert!((*bb).flags & IR_BB_UNREACHABLE == 0);
        let start = (*bb).start;
        if (*bb).flags & IR_BB_ENTRY != 0 {
            debug_assert!(entries_count < (*ctx).entries_count);
            let insn = (*ctx).ir_base.offset(start as isize);
            debug_assert!((*insn).op == IR_ENTRY);
            (*insn).op3 = entries_count as ir_ref;
            *(*ctx).entries.add(entries_count as usize) = b;
            entries_count += 1;
        }
        *(*ctx).rules.offset(start as isize) = IR_SKIPPED | IR_NOP as u32;
        if (*(*ctx).ir_base.offset(start as isize)).op == IR_BEGIN
            && (*(*ctx).ir_base.offset(start as isize)).op2 != 0
        {
            (*ctx).flags2 |= IR_HAS_BLOCK_ADDR;
        }
        let mut ref_ = (*bb).end;
        let mut skip_block = false;
        if (*bb).successors_count == 1 {
            let insn = (*ctx).ir_base.offset(ref_ as isize);
            if (*insn).op == IR_END || (*insn).op == IR_LOOP_END {
                if *(*ctx).rules.offset(ref_ as isize) == 0 {
                    *(*ctx).rules.offset(ref_ as isize) = (*insn).op as u32;
                }
                ref_ = *prev_ref.offset(ref_ as isize);
                if ref_ == start
                    && *(*ctx).cfg_edges.add((*bb).successors as usize) != b
                {
                    if (*bb).flags & IR_BB_ENTRY == 0 {
                        (*bb).flags |= IR_BB_EMPTY;
                    } else if (*ctx).flags & IR_MERGE_EMPTY_ENTRIES != 0 {
                        (*bb).flags |= IR_BB_EMPTY;
                        if *(*ctx).cfg_edges.add((*bb).successors as usize) == b + 1 {
                            (*bb.add(1)).flags |= IR_BB_PREV_EMPTY_ENTRY;
                        }
                    }
                    skip_block = true;
                }
            }
        }
        if !skip_block {
            // bb_start is used by matcher to avoid fusion
            // of insns from different blocks (union slot)
            set_ctx_control(ctx, start);
            while ref_ != start {
                let mut rule = *(*ctx).rules.offset(ref_ as isize);
                if rule == 0 {
                    rule = ir_match_insn(ctx, ref_);
                    *(*ctx).rules.offset(ref_ as isize) = rule;
                }
                ir_match_insn2(ctx, ref_, rule);
                ref_ = *prev_ref.offset(ref_ as isize);
            }
        }
        b -= 1;
        bb = bb.sub(1);
    }
    if (*ctx).entries_count != 0 {
        (*ctx).entries_count = entries_count;
        if entries_count == 0 {
            ir_mem_free((*ctx).entries as *mut c_void);
            (*ctx).entries = core::ptr::null_mut();
        }
    }
    1
}

/// ir_get_spill_slot_offset (ir_emit.c:978-986).
#[no_mangle]
pub unsafe extern "C" fn ir_get_spill_slot_offset(
    ctx: *const ir_ctx,
    ref_: ir_ref,
) -> i32 {
    debug_assert!(
        ref_ >= 0
            && *(*ctx).vregs.offset(ref_ as isize) != 0
            && !(*(*ctx)
                .live_intervals
                .add(*(*ctx).vregs.offset(ref_ as isize) as usize))
            .is_null()
    );
    let offset = (**(*ctx)
        .live_intervals
        .add(*(*ctx).vregs.offset(ref_ as isize) as usize))
        .stack_spill_pos;
    debug_assert!(offset != -1);
    ir_spill_pos_to_offset(ctx, offset)
}

// ---- Matcher (stage 8b chunk 2, round 568) ----
// Faithful hand translation of the matcher section of
// the DynASM-generated ir_emit_x86.h:3236-4763
// (ir_swap_ops, the load/address fusion helpers,
// ir_match_builtin_call, all_usages_are_fusable,
// ir_match_insn and ir_match_insn2). The rule enum,
// ir_may_fuse_addr/imm, ir_get_param_reg and
// ir_get_call_conv_dsc were already translated in
// round 565 (ext_opcache_jit_ir_ra) and are reused,
// not duplicated. IR_DEBUG is not defined, so
// IR_ASSERT maps to debug_assert!. The goto labels
// binop_int/binop_fp/store_int map to helper
// functions with the same bodies; the lea label maps
// to a flag guarding the same block (it always
// returns). Emit helpers and per-op emit remain for
// the next chunks; the module stays unwired and the
// JIT degraded-disabled, no fake enable.

pub const IR_OPT_CODEGEN: u32 = 1 << 23; // ir.h:580
pub const IR_HAS_ALLOCA: u32 = 1 << 2; // ir_private.h:1011
pub const IR_HAS_CALLS: u32 = 1 << 3; // ir_private.h:1012
pub const IR_X86_AVX: u32 = 1 << 5; // ir.h:995
pub const IR_X86_BMI1: u32 = 1 << 7; // ir.h:997
pub const IR_LEA_FIRST: u32 = IR_LEA_OB; // ir_emit_x86.h:2668
pub const IR_LEA_LAST: u32 = IR_LEA_O_SYM; // ir_emit_x86.h:2669

/// IR_IS_SIGNED_32BIT (ir_emit_x86.h:1515).
fn ir_is_signed_32bit_m(val: i64) -> bool {
    val <= 0x7fffffff && val >= -2147483648
}
/// IR_IS_SIGNED_NEG_32BIT (ir_emit_x86.h:1516).
fn ir_is_signed_neg_32bit(val: i64) -> bool {
    val <= 0x7fffffff && val >= -2147483647
}
/// IR_IS_POWER_OF_TWO (ir_private.h:66).
fn ir_is_power_of_two(x: u64) -> bool {
    x != 0 && (x & x.wrapping_sub(1)) == 0
}
/// IR_IS_FP_ZERO (ir_emit_x86.h:1519); takes the insn
/// by value like the C macro.
unsafe fn ir_is_fp_zero(insn: *const ir_insn) -> bool {
    if (*insn).type_ == IR_DOUBLE {
        (*insn).val().u64_ == 0
    } else {
        (*insn).val().u32_ == 0
    }
}

unsafe fn base_m(ctx: *mut ir_ctx, ref_: ir_ref) -> *mut ir_insn {
    (*ctx).ir_base.offset(ref_ as isize)
}
unsafe fn rule_at(ctx: *mut ir_ctx, ref_: ir_ref) -> u32 {
    *(*ctx).rules.offset(ref_ as isize)
}
unsafe fn set_rule(ctx: *mut ir_ctx, ref_: ir_ref, rule: u32) {
    *(*ctx).rules.offset(ref_ as isize) = rule;
}
unsafe fn use_count(ctx: *mut ir_ctx, ref_: ir_ref) -> ir_ref {
    (*(*ctx).use_lists.offset(ref_ as isize)).count
}

/// ir_swap_ops (ir_emit_x86.h:3239-3242).
unsafe fn ir_swap_ops(insn: *mut ir_insn) {
    core::mem::swap(&mut (*insn).op1, &mut (*insn).op2);
}

/// ir_match_try_revert_lea_to_add
/// (ir_emit_x86.h:3244-3261).
unsafe fn ir_match_try_revert_lea_to_add(ctx: *mut ir_ctx, ref_: ir_ref) -> bool {
    let insn = base_m(ctx, ref_);
    // TODO: This optimization makes sense only if the
    // other operand is killed
    if (*insn).op1 == (*insn).op2 {
        // pass
    } else if ir_match_try_fuse_load(ctx, (*insn).op2, ref_) {
        set_rule(ctx, ref_, IR_BINOP_INT | IR_MAY_SWAP);
        return true;
    } else if ir_match_try_fuse_load(ctx, (*insn).op1, ref_) {
        // swap for better load fusion
        ir_swap_ops(insn);
        set_rule(ctx, ref_, IR_BINOP_INT | IR_MAY_SWAP);
        return true;
    }
    false
}

/// ir_match_fuse_addr (ir_emit_x86.h:3263-3298).
unsafe fn ir_match_fuse_addr(ctx: *mut ir_ctx, addr_ref: ir_ref) {
    if !ir_is_const_ref(addr_ref) {
        let mut rule = rule_at(ctx, addr_ref);
        if rule == 0 {
            rule = ir_match_insn(ctx, addr_ref);
            set_rule(ctx, addr_ref, rule);
        }
        if rule >= IR_LEA_FIRST && rule <= IR_LEA_LAST {
            if rule == IR_LEA_IB && ir_match_try_revert_lea_to_add(ctx, addr_ref) {
                return;
            }
            let use_list = (*ctx).use_lists.offset(addr_ref as isize);
            let mut j = (*use_list).count;
            if j > 1 {
                // check if address is used only in LOAD
                // and STORE
                let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
                loop {
                    let insn = base_m(ctx, *p);
                    if (*insn).op != IR_LOAD
                        && (*insn).op != IR_LOAD_v
                        && (((*insn).op != IR_STORE && (*insn).op != IR_STORE_v)
                            || (*insn).op3 == addr_ref)
                    {
                        return;
                    }
                    p = p.add(1);
                    j -= 1;
                    if j == 0 {
                        break;
                    }
                }
            }
            set_rule(ctx, addr_ref, IR_FUSED | IR_SIMPLE | rule);
        }
    }
}

/// ir_match_may_fuse_SI (ir_emit_x86.h:3300-3323).
unsafe fn ir_match_may_fuse_si(ctx: *mut ir_ctx, ref_: ir_ref, use_: ir_ref) -> bool {
    let insn = base_m(ctx, use_);
    if (*insn).op == IR_ADD {
        if (*insn).op1 == ref_ {
            if ir_is_const_ref((*insn).op2) {
                let op2_insn = base_m(ctx, (*insn).op2);
                if ir_is_sym_const((*op2_insn).op) {
                    if ir_may_fuse_addr(ctx, op2_insn) {
                        return true; // LEA_SI_O
                    }
                } else if ir_is_signed_32bit_m((*op2_insn).val().i64_) {
                    return true; // LEA_SI_O
                }
            } else if (*insn).op2 != ref_ {
                return true; // LEA_SI_B or LEA_SI_OB
            }
        } else if (*insn).op2 == ref_ && (*insn).op1 != (*insn).op2 {
            return true; // LEA_B_SI or LEA_OB_SI
        }
    }
    false
}

/// ir_match_fuse_addr_all_useges
/// (ir_emit_x86.h:3325-3362; upstream spelling kept).
unsafe fn ir_match_fuse_addr_all_useges(ctx: *mut ir_ctx, ref_: ir_ref) -> bool {
    let rule = rule_at(ctx, ref_);
    if rule == (IR_FUSED | IR_SIMPLE | IR_LEA_SI) {
        return true;
    } else if rule == 0 {
        let mut insn = base_m(ctx, ref_);
        debug_assert!(
            ir_is_type_int((*insn).type_)
                && ir_type_size[(*insn).type_ as usize] >= 4
        );
        if (*insn).op == IR_MUL && ir_is_const_ref((*insn).op2) {
            insn = base_m(ctx, (*insn).op2);
            if !ir_is_sym_const((*insn).op)
                && ((*insn).val().u64_ == 2
                    || (*insn).val().u64_ == 4
                    || (*insn).val().u64_ == 8)
            {
                set_rule(ctx, ref_, IR_LEA_SI);
                let use_list = (*ctx).use_lists.offset(ref_ as isize);
                let mut n = (*use_list).count;
                debug_assert!(n > 1);
                let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
                while n > 0 {
                    let use_ = *p;
                    if !ir_match_may_fuse_si(ctx, ref_, use_) {
                        return false;
                    }
                    p = p.add(1);
                    n -= 1;
                }
                return true;
            }
        }
    }
    false
}

/// ir_match_has_mem_deps (ir_emit_x86.h:3364-3384).
/// A naive check if there is a STORE or CALL between
/// this LOAD and the fusion root.
unsafe fn ir_match_has_mem_deps(ctx: *mut ir_ctx, ref_: ir_ref, root: ir_ref) -> bool {
    if ref_ + 1 != root {
        let mut pos = *(*ctx).prev_ref.offset(root as isize);
        loop {
            let insn = base_m(ctx, pos);
            if (*insn).op == IR_STORE
                || (*insn).op == IR_STORE_v
                || (*insn).op == IR_VSTORE
                || (*insn).op == IR_VSTORE_v
            {
                // TODO: check if LOAD and STORE
                // addresses may alias
                return true;
            } else if (*insn).op == IR_CALL {
                return true;
            }
            pos = *(*ctx).prev_ref.offset(pos as isize);
            if ref_ == pos {
                break;
            }
        }
    }
    false
}

/// ir_match_has_flags_deps (ir_emit_x86.h:3386-3397).
/// A naive check if anything that emits code, and so
/// clobbers the flags, is scheduled between the flags
/// setting instruction and the fusion root.
unsafe fn ir_match_has_flags_deps(ctx: *mut ir_ctx, ref_: ir_ref, root: ir_ref) -> bool {
    let mut pos = *(*ctx).prev_ref.offset(root as isize);
    while pos > ref_ {
        if (*base_m(ctx, pos)).op != IR_SNAPSHOT {
            return true;
        }
        pos = *(*ctx).prev_ref.offset(pos as isize);
    }
    pos != ref_
}

/// ir_match_fuse_load (ir_emit_x86.h:3399-3421).
unsafe fn ir_match_fuse_load(ctx: *mut ir_ctx, ref_: ir_ref, root: ir_ref) {
    if ir_in_same_block(ctx, ref_)
        && ((*base_m(ctx, ref_)).op == IR_LOAD
            || (*base_m(ctx, ref_)).op == IR_LOAD_v
            || (*base_m(ctx, ref_)).op == IR_VLOAD
            || (*base_m(ctx, ref_)).op == IR_VLOAD_v)
    {
        if use_count(ctx, ref_) == 2 && !ir_match_has_mem_deps(ctx, ref_, root) {
            let addr_ref = (*base_m(ctx, ref_)).op2;
            let addr_insn = base_m(ctx, addr_ref);
            if ir_is_const_ref(addr_ref) {
                if ir_may_fuse_addr(ctx, addr_insn) {
                    set_rule(ctx, ref_, IR_FUSED | IR_SIMPLE | IR_LOAD as u32);
                    return;
                }
            } else {
                set_rule(ctx, ref_, IR_FUSED | IR_SIMPLE | IR_LOAD as u32);
                ir_match_fuse_addr(ctx, addr_ref);
                return;
            }
        }
    }
}

/// ir_match_try_fuse_load (ir_emit_x86.h:3423-3452).
unsafe fn ir_match_try_fuse_load(ctx: *mut ir_ctx, ref_: ir_ref, root: ir_ref) -> bool {
    let insn = base_m(ctx, ref_);
    if ir_in_same_block(ctx, ref_)
        && ((*insn).op == IR_LOAD
            || (*insn).op == IR_LOAD_v
            || (*insn).op == IR_VLOAD
            || (*insn).op == IR_VLOAD_v)
    {
        if use_count(ctx, ref_) == 2 && !ir_match_has_mem_deps(ctx, ref_, root) {
            let addr_ref = (*base_m(ctx, ref_)).op2;
            let addr_insn = base_m(ctx, addr_ref);
            if ir_is_const_ref(addr_ref) {
                if ir_may_fuse_addr(ctx, addr_insn) {
                    set_rule(ctx, ref_, IR_FUSED | IR_SIMPLE | IR_LOAD as u32);
                    return true;
                }
            } else {
                set_rule(ctx, ref_, IR_FUSED | IR_SIMPLE | IR_LOAD as u32);
                ir_match_fuse_addr(ctx, addr_ref);
                return true;
            }
        }
    } else if (*insn).op == IR_PARAM {
        if use_count(ctx, ref_) == 1 && ir_get_param_reg(ctx, ref_) == IR_REG_NONE {
            return true;
        }
    }
    false
}

/// ir_match_fuse_load_commutative_int
/// (ir_emit_x86.h:3454-3464).
unsafe fn ir_match_fuse_load_commutative_int(
    ctx: *mut ir_ctx,
    insn: *mut ir_insn,
    root: ir_ref,
) {
    if ir_is_const_ref((*insn).op2)
        && ir_may_fuse_imm(ctx, base_m(ctx, (*insn).op2))
    {
        return;
    } else if ir_match_try_fuse_load(ctx, (*insn).op2, root) {
        return;
    } else if ir_match_try_fuse_load(ctx, (*insn).op1, root) {
        ir_swap_ops(insn);
    }
}

/// ir_match_fuse_load_commutative_fp
/// (ir_emit_x86.h:3466-3473).
unsafe fn ir_match_fuse_load_commutative_fp(
    ctx: *mut ir_ctx,
    insn: *mut ir_insn,
    root: ir_ref,
) {
    if !ir_is_const_ref((*insn).op2)
        && !ir_match_try_fuse_load(ctx, (*insn).op2, root)
        && (ir_is_const_ref((*insn).op1)
            || ir_match_try_fuse_load(ctx, (*insn).op1, root))
    {
        ir_swap_ops(insn);
    }
}

/// ir_match_fuse_load_cmp_int (ir_emit_x86.h:3475-3487).
unsafe fn ir_match_fuse_load_cmp_int(ctx: *mut ir_ctx, insn: *mut ir_insn, root: ir_ref) {
    if ir_is_const_ref((*insn).op2)
        && ir_may_fuse_imm(ctx, base_m(ctx, (*insn).op2))
    {
        ir_match_fuse_load(ctx, (*insn).op1, root);
    } else if !ir_match_try_fuse_load(ctx, (*insn).op2, root)
        && ir_match_try_fuse_load(ctx, (*insn).op1, root)
    {
        ir_swap_ops(insn);
        if (*insn).op != IR_EQ && (*insn).op != IR_NE {
            (*insn).op ^= 3;
        }
    }
}

/// ir_match_fuse_load_test_int
/// (ir_emit_x86.h:3489-3498).
unsafe fn ir_match_fuse_load_test_int(ctx: *mut ir_ctx, insn: *mut ir_insn, root: ir_ref) {
    if ir_is_const_ref((*insn).op2)
        && ir_may_fuse_imm(ctx, base_m(ctx, (*insn).op2))
    {
        ir_match_fuse_load(ctx, (*insn).op1, root);
    } else if !ir_match_try_fuse_load(ctx, (*insn).op2, root)
        && ir_match_try_fuse_load(ctx, (*insn).op1, root)
    {
        ir_swap_ops(insn);
    }
}

/// ir_match_fuse_load_cmp_fp (ir_emit_x86.h:3500-3520).
unsafe fn ir_match_fuse_load_cmp_fp(ctx: *mut ir_ctx, insn: *mut ir_insn, root: ir_ref) {
    if (*insn).op != IR_EQ && (*insn).op != IR_NE {
        if (*insn).op == IR_LT || (*insn).op == IR_LE {
            // swap operands to avoid P flag check
            ir_swap_ops(insn);
            (*insn).op ^= 3;
        }
        ir_match_fuse_load(ctx, (*insn).op2, root);
    } else if ir_is_const_ref((*insn).op2)
        && !ir_is_fp_zero(base_m(ctx, (*insn).op2))
    {
        // pass
    } else if ir_match_try_fuse_load(ctx, (*insn).op2, root) {
        // pass
    } else if (ir_is_const_ref((*insn).op1)
        && !ir_is_fp_zero(base_m(ctx, (*insn).op1)))
        || ir_match_try_fuse_load(ctx, (*insn).op1, root)
    {
        ir_swap_ops(insn);
        if (*insn).op != IR_EQ
            && (*insn).op != IR_NE
            && (*insn).op != IR_ORDERED
            && (*insn).op != IR_UNORDERED
        {
            (*insn).op ^= 3;
        }
    }
}

/// ir_match_fuse_load_cmp_fp_br
/// (ir_emit_x86.h:3522-3542).
unsafe fn ir_match_fuse_load_cmp_fp_br(
    ctx: *mut ir_ctx,
    insn: *mut ir_insn,
    root: ir_ref,
) {
    if (*insn).op == IR_LT
        || (*insn).op == IR_LE
        || (*insn).op == IR_UGT
        || (*insn).op == IR_UGE
    {
        // swap operands to avoid P flag check
        ir_swap_ops(insn);
        (*insn).op ^= 3;
    }
    if ir_is_const_ref((*insn).op2) && !ir_is_fp_zero(base_m(ctx, (*insn).op2)) {
        // pass
    } else if ir_match_try_fuse_load(ctx, (*insn).op2, root) {
        // pass
    } else if (ir_is_const_ref((*insn).op1)
        && !ir_is_fp_zero(base_m(ctx, (*insn).op1)))
        || ir_match_try_fuse_load(ctx, (*insn).op1, root)
    {
        ir_swap_ops(insn);
        if (*insn).op != IR_EQ
            && (*insn).op != IR_NE
            && (*insn).op != IR_ORDERED
            && (*insn).op != IR_UNORDERED
        {
            (*insn).op ^= 3;
        }
    }
}

/// ir_match_builtin_call (ir_emit_x86.h:3548-3608).
/// STR_EQUAL/IR_IS_FP_FUNC_1 macros inlined.
unsafe fn ir_match_builtin_call(ctx: *mut ir_ctx, func: *const ir_insn) -> u32 {
    let proto = ir_get_str(ctx, (*func).proto() as ir_ref) as *const ir_proto_t;
    if ((*proto).flags as u32 & IR_CALL_CONV_MASK) == IR_CC_BUILTIN {
        let mut name_len: usize = 0;
        let name = ir_get_strl(ctx, (*func).val().name, &mut name_len);
        let name_eq = |s: &str| -> bool {
            name_len == s.len()
                && core::slice::from_raw_parts(name as *const u8, name_len)
                    == s.as_bytes()
        };
        let fp_func_1 = |t: u8| -> bool {
            (*proto).params_count == 1
                && (*proto).param_types[0] == t
                && (*proto).ret_type == t
        };
        if name_eq("sqrt") {
            if fp_func_1(IR_DOUBLE) {
                return IR_SSE_SQRT;
            }
        } else if name_eq("sqrtf") {
            if fp_func_1(IR_FLOAT) {
                return IR_SSE_SQRT;
            }
        } else if name_eq("rint") {
            if fp_func_1(IR_DOUBLE) {
                return IR_SSE_RINT;
            }
        } else if name_eq("rintf") {
            if fp_func_1(IR_FLOAT) {
                return IR_SSE_RINT;
            }
        } else if name_eq("floor") {
            if fp_func_1(IR_DOUBLE) {
                return IR_SSE_FLOOR;
            }
        } else if name_eq("floorf") {
            if fp_func_1(IR_FLOAT) {
                return IR_SSE_FLOOR;
            }
        } else if name_eq("ceil") {
            if fp_func_1(IR_DOUBLE) {
                return IR_SSE_CEIL;
            }
        } else if name_eq("ceilf") {
            if fp_func_1(IR_FLOAT) {
                return IR_SSE_CEIL;
            }
        } else if name_eq("trunc") {
            if fp_func_1(IR_DOUBLE) {
                return IR_SSE_TRUNC;
            }
        } else if name_eq("truncf") {
            if fp_func_1(IR_FLOAT) {
                return IR_SSE_TRUNC;
            }
        } else if name_eq("nearbyint") {
            if fp_func_1(IR_DOUBLE) {
                return IR_SSE_NEARBYINT;
            }
        } else if name_eq("nearbyintf") {
            if fp_func_1(IR_FLOAT) {
                return IR_SSE_NEARBYINT;
            }
        }
    }
    0
}

/// all_usages_are_fusable (ir_emit_x86.h:3610-3636).
unsafe fn all_usages_are_fusable(ctx: *mut ir_ctx, ref_: ir_ref) -> bool {
    let mut insn = base_m(ctx, ref_);
    if (*insn).op >= IR_EQ && (*insn).op <= IR_UNORDERED {
        let use_list = (*ctx).use_lists.offset(ref_ as isize);
        let mut n = (*use_list).count;
        if n > 0 {
            let mut p = (*ctx).use_edges.offset((*use_list).refs as isize);
            loop {
                insn = base_m(ctx, *p);
                if (*insn).op != IR_IF
                    && (*insn).op != IR_GUARD
                    && (*insn).op != IR_GUARD_NOT
                    && ((*insn).op != IR_COND
                        || (*insn).op2 == ref_
                        || (*insn).op3 == ref_)
                {
                    return false;
                }
                p = p.add(1);
                n -= 1;
                if n == 0 {
                    break;
                }
            }
            return true;
        }
    }
    false
}

/// The binop_int label of ir_match_insn
/// (ir_emit_x86.h:3871-3879).
unsafe fn match_binop_int(ctx: *mut ir_ctx, insn: *mut ir_insn, ref_: ir_ref) -> u32 {
    if ir_op_flags[(*insn).op as usize] & IR_OP_FLAG_COMMUTATIVE != 0 {
        ir_match_fuse_load_commutative_int(ctx, insn, ref_);
        IR_BINOP_INT | IR_MAY_SWAP
    } else {
        ir_match_fuse_load(ctx, (*insn).op2, ref_);
        IR_BINOP_INT
    }
}

/// The binop_fp label of ir_match_insn
/// (ir_emit_x86.h:3881-3897).
unsafe fn match_binop_fp(ctx: *mut ir_ctx, insn: *mut ir_insn, ref_: ir_ref) -> u32 {
    if ir_op_flags[(*insn).op as usize] & IR_OP_FLAG_COMMUTATIVE != 0 {
        ir_match_fuse_load_commutative_fp(ctx, insn, ref_);
        if (*ctx).mflags & IR_X86_AVX != 0 {
            IR_BINOP_AVX
        } else {
            IR_BINOP_SSE2 | IR_MAY_SWAP
        }
    } else {
        ir_match_fuse_load(ctx, (*insn).op2, ref_);
        if (*ctx).mflags & IR_X86_AVX != 0 {
            IR_BINOP_AVX
        } else {
            IR_BINOP_SSE2
        }
    }
}

/// The store_int label of ir_match_insn
/// (ir_emit_x86.h:4072-4172), entered from IR_VSTORE
/// and IR_STORE with store_rule/load_op preset.
unsafe fn match_store_int(
    ctx: *mut ir_ctx,
    insn: *mut ir_insn,
    ref_: ir_ref,
    store_rule: u32,
    load_op: u8,
) -> u32 {
    let _ = ref_;
    if ((*ctx).flags & IR_OPT_CODEGEN != 0)
        && ir_in_same_block(ctx, (*insn).op3)
        && (use_count(ctx, (*insn).op3) == 1
            || (use_count(ctx, (*insn).op3) == 2
                && ((*base_m(ctx, (*insn).op3)).op == IR_ADD_OV
                    || (*base_m(ctx, (*insn).op3)).op == IR_SUB_OV)))
    {
        let op_insn = base_m(ctx, (*insn).op3);
        let mut rule = rule_at(ctx, (*insn).op3);
        if rule == 0 {
            rule = ir_match_insn(ctx, (*insn).op3);
            set_rule(ctx, (*insn).op3, rule);
        }
        if ((rule & IR_RULE_MASK) == IR_BINOP_INT && (*op_insn).op != IR_MUL)
            || rule == IR_LEA_OB
            || rule == IR_LEA_IB
        {
            if (*insn).op1 == (*op_insn).op1
                && (*base_m(ctx, (*op_insn).op1)).op == load_op
                && (*base_m(ctx, (*op_insn).op1)).op2 == (*insn).op2
                && use_count(ctx, (*op_insn).op1) == 2
            {
                // l = LOAD(_, a) ... v = BINOP(l, _) ...
                // STORE(l, a, v) => SKIP ...
                // SKIP_MEM_BINOP ... MEM_BINOP
                set_rule(ctx, (*insn).op3, IR_FUSED | IR_BINOP_INT);
                set_rule(ctx, (*op_insn).op1, IR_SKIPPED | load_op as u32);
                if !ir_is_const_ref((*op_insn).op2)
                    && rule_at(ctx, (*op_insn).op2)
                        == (IR_FUSED | IR_SIMPLE | IR_LOAD as u32)
                {
                    set_rule(ctx, (*op_insn).op2, IR_LOAD_INT);
                }
                return IR_MEM_BINOP_INT;
            } else if (ir_op_flags[(*op_insn).op as usize]
                & IR_OP_FLAG_COMMUTATIVE
                != 0)
                && (*insn).op1 == (*op_insn).op2
                && (*base_m(ctx, (*op_insn).op2)).op == load_op
                && (*base_m(ctx, (*op_insn).op2)).op2 == (*insn).op2
                && use_count(ctx, (*op_insn).op2) == 2
            {
                // l = LOAD(_, a) ... v = BINOP(_, l) ...
                // STORE(l, a, v) => SKIP ...
                // SKIP_MEM_BINOP ... MEM_BINOP
                ir_swap_ops(op_insn);
                set_rule(ctx, (*insn).op3, IR_FUSED | IR_BINOP_INT);
                set_rule(ctx, (*op_insn).op1, IR_SKIPPED | load_op as u32);
                return IR_MEM_BINOP_INT;
            }
        } else if rule == IR_INC {
            if (*insn).op1 == (*op_insn).op1
                && (*base_m(ctx, (*op_insn).op1)).op == load_op
                && (*base_m(ctx, (*op_insn).op1)).op2 == (*insn).op2
                && use_count(ctx, (*op_insn).op1) == 2
            {
                // l = LOAD(_, a) ... v = INC(l) ...
                // STORE(l, a, v) => SKIP ... SKIP ...
                // MEM_INC
                set_rule(ctx, (*insn).op3, IR_SKIPPED | IR_INC);
                set_rule(ctx, (*op_insn).op1, IR_SKIPPED | load_op as u32);
                return IR_MEM_INC;
            }
        } else if rule == IR_DEC {
            if (*insn).op1 == (*op_insn).op1
                && (*base_m(ctx, (*op_insn).op1)).op == load_op
                && (*base_m(ctx, (*op_insn).op1)).op2 == (*insn).op2
                && use_count(ctx, (*op_insn).op1) == 2
            {
                set_rule(ctx, (*insn).op3, IR_SKIPPED | IR_DEC);
                set_rule(ctx, (*op_insn).op1, IR_SKIPPED | load_op as u32);
                return IR_MEM_DEC;
            }
        } else if rule == IR_MUL_PWR2 {
            if (*insn).op1 == (*op_insn).op1
                && (*base_m(ctx, (*op_insn).op1)).op == load_op
                && (*base_m(ctx, (*op_insn).op1)).op2 == (*insn).op2
                && use_count(ctx, (*op_insn).op1) == 2
            {
                set_rule(ctx, (*insn).op3, IR_SKIPPED | IR_MUL_PWR2);
                set_rule(ctx, (*op_insn).op1, IR_SKIPPED | load_op as u32);
                return IR_MEM_MUL_PWR2;
            }
        } else if rule == IR_DIV_PWR2 {
            if (*insn).op1 == (*op_insn).op1
                && (*base_m(ctx, (*op_insn).op1)).op == load_op
                && (*base_m(ctx, (*op_insn).op1)).op2 == (*insn).op2
                && use_count(ctx, (*op_insn).op1) == 2
            {
                set_rule(ctx, (*insn).op3, IR_SKIPPED | IR_DIV_PWR2);
                set_rule(ctx, (*op_insn).op1, IR_SKIPPED | load_op as u32);
                return IR_MEM_DIV_PWR2;
            }
        } else if rule == IR_MOD_PWR2 {
            if (*insn).op1 == (*op_insn).op1
                && (*base_m(ctx, (*op_insn).op1)).op == load_op
                && (*base_m(ctx, (*op_insn).op1)).op2 == (*insn).op2
                && use_count(ctx, (*op_insn).op1) == 2
            {
                set_rule(ctx, (*insn).op3, IR_SKIPPED | IR_MOD_PWR2);
                set_rule(ctx, (*op_insn).op1, IR_SKIPPED | load_op as u32);
                return IR_MEM_MOD_PWR2;
            }
        } else if rule == IR_SHIFT {
            if (*insn).op1 == (*op_insn).op1
                && (*base_m(ctx, (*op_insn).op1)).op == load_op
                && (*base_m(ctx, (*op_insn).op1)).op2 == (*insn).op2
                && use_count(ctx, (*op_insn).op1) == 2
            {
                // l = LOAD(_, a) ... v = SHIFT(l, _) ...
                // STORE(l, a, v) => SKIP ...
                // SKIP_SHIFT ... MEM_SHIFT
                set_rule(ctx, (*insn).op3, IR_FUSED | IR_SHIFT);
                set_rule(ctx, (*op_insn).op1, IR_SKIPPED | load_op as u32);
                return IR_MEM_SHIFT;
            }
        } else if rule == IR_SHIFT_CONST {
            if (*insn).op1 == (*op_insn).op1
                && (*base_m(ctx, (*op_insn).op1)).op == load_op
                && (*base_m(ctx, (*op_insn).op1)).op2 == (*insn).op2
                && use_count(ctx, (*op_insn).op1) == 2
            {
                set_rule(ctx, (*insn).op3, IR_SKIPPED | IR_SHIFT_CONST);
                set_rule(ctx, (*op_insn).op1, IR_SKIPPED | load_op as u32);
                return IR_MEM_SHIFT_CONST;
            }
        } else if rule == IR_OP_INT && (*op_insn).op != IR_BSWAP {
            if (*insn).op1 == (*op_insn).op1
                && (*base_m(ctx, (*op_insn).op1)).op == load_op
                && (*base_m(ctx, (*op_insn).op1)).op2 == (*insn).op2
                && use_count(ctx, (*op_insn).op1) == 2
            {
                // l = LOAD(_, a) ... v = OP(l) ...
                // STORE(l, a, v) => SKIP ... SKIP ...
                // MEM_OP
                set_rule(ctx, (*insn).op3, IR_SKIPPED | IR_OP_INT);
                set_rule(ctx, (*op_insn).op1, IR_SKIPPED | load_op as u32);
                return IR_MEM_OP_INT;
            }
        } else if rule == IR_CMP_INT && load_op == IR_LOAD {
            // c = CMP(_, _) ... STORE(c) => SKIP_CMP
            // ... CMP_AND_STORE_INT
            set_rule(ctx, (*insn).op3, IR_FUSED | IR_CMP_INT);
            return IR_CMP_AND_STORE_INT;
        }
    }
    store_rule
}

/// ir_match_insn (ir_emit_x86.h:3638-4754).
pub unsafe fn ir_match_insn(ctx: *mut ir_ctx, ref_: ir_ref) -> u32 {
    let insn = base_m(ctx, ref_);
    match (*insn).op {
        IR_EQ | IR_NE | IR_LT | IR_GE | IR_LE | IR_GT | IR_ULT | IR_UGE
        | IR_ULE | IR_UGT => {
            if ir_is_type_int((*base_m(ctx, (*insn).op1)).type_) {
                if ir_is_const_ref((*insn).op2)
                    && !ir_is_sym_const((*base_m(ctx, (*insn).op2)).op)
                    && (*base_m(ctx, (*insn).op2)).val().i64_ == 0
                    && (*insn).op1 == ref_ - 1
                {
                    // previous instruction
                    let op1_insn = base_m(ctx, (*insn).op1);
                    if (*op1_insn).op == IR_AND
                        && use_count(ctx, (*insn).op1) == 1
                    {
                        // v = AND(_, _); CMP(v, 0) =>
                        // SKIP_TEST; TEST
                        ir_match_fuse_load_test_int(ctx, op1_insn, ref_);
                        set_rule(ctx, (*insn).op1, IR_FUSED | IR_TEST_INT);
                        return IR_TESTCC_INT;
                    } else if ((*op1_insn).op == IR_OR
                        || (*op1_insn).op == IR_AND
                        || (*op1_insn).op == IR_XOR)
                        // GT(ADD(_, _), 0) can't be
                        // optimized because ADD may
                        // overflow
                        || (((*op1_insn).op == IR_ADD
                            || (*op1_insn).op == IR_SUB)
                            && ((*insn).op == IR_EQ
                                || (*insn).op == IR_NE
                                || (*insn).op == IR_LT
                                || (*insn).op == IR_GE))
                    {
                        // v = BINOP(_, _); CMP(v, 0) =>
                        // BINOP; SETCC
                        if ir_op_flags[(*op1_insn).op as usize]
                            & IR_OP_FLAG_COMMUTATIVE
                            != 0
                        {
                            ir_match_fuse_load_commutative_int(
                                ctx, op1_insn, ref_,
                            );
                            set_rule(
                                ctx,
                                (*insn).op1,
                                IR_BINOP_INT | IR_MAY_SWAP,
                            );
                        } else {
                            ir_match_fuse_load(ctx, (*op1_insn).op2, ref_);
                            set_rule(ctx, (*insn).op1, IR_BINOP_INT);
                        }
                        return IR_SETCC_INT;
                    }
                }
                ir_match_fuse_load_cmp_int(ctx, insn, ref_);
                IR_CMP_INT
            } else {
                ir_match_fuse_load_cmp_fp(ctx, insn, ref_);
                IR_CMP_FP
            }
        }
        IR_ORDERED | IR_UNORDERED => {
            ir_match_fuse_load_cmp_fp(ctx, insn, ref_);
            IR_CMP_FP
        }
        IR_ADD | IR_SUB => {
            if ir_is_type_int((*insn).type_) {
                if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                    && ir_is_const_ref((*insn).op2)
                {
                    let op2_insn = base_m(ctx, (*insn).op2);
                    let mut do_lea = false;
                    if ir_is_const_ref((*insn).op1) {
                        let op1_insn = base_m(ctx, (*insn).op1);
                        if (*insn).op == IR_ADD
                            && ir_is_sym_const((*op1_insn).op)
                            && !ir_is_sym_const((*op2_insn).op)
                            && ir_is_signed_32bit_m(
                                (ir_sym_val(ctx, op1_insn) as isize)
                                    .wrapping_add(
                                        (*op2_insn).val().i64_ as isize,
                                    ) as i64,
                            )
                        {
                            return IR_LEA_SYM_O;
                        } else if (*insn).op == IR_ADD
                            && ir_is_sym_const((*op2_insn).op)
                            && !ir_is_sym_const((*op1_insn).op)
                            && ir_is_signed_32bit_m(
                                (ir_sym_val(ctx, op2_insn) as isize)
                                    .wrapping_add(
                                        (*op1_insn).val().i64_ as isize,
                                    ) as i64,
                            )
                        {
                            return IR_LEA_O_SYM;
                        }
                        // const
                        // TODO: add support for sym+offset ???
                    } else if ir_is_sym_const((*op2_insn).op) {
                        if (*insn).op == IR_ADD
                            && ir_may_fuse_addr(ctx, op2_insn)
                        {
                            do_lea = true; // goto lea
                        }
                        // pass
                    } else if (*op2_insn).val().i64_ == 0 {
                        // return IR_COPY_INT;
                    } else if (ir_type_size[(*insn).type_ as usize] >= 4
                        && (*insn).op == IR_ADD
                        && ir_is_signed_32bit_m((*op2_insn).val().i64_))
                        || (ir_type_size[(*insn).type_ as usize] >= 4
                            && (*insn).op == IR_SUB
                            && ir_is_signed_neg_32bit((*op2_insn).val().i64_))
                    {
                        do_lea = true; // goto lea
                    } else if (*op2_insn).val().i64_ == 1
                        || (*op2_insn).val().i64_ == -1
                    {
                        if (*insn).op == IR_ADD {
                            if (*op2_insn).val().i64_ == 1 {
                                // ADD(_, 1) => INC
                                return IR_INC;
                            } else {
                                // ADD(_, -1) => DEC
                                return IR_DEC;
                            }
                        } else if (*op2_insn).val().i64_ == 1 {
                            // SUB(_, 1) => DEC
                            return IR_DEC;
                        } else {
                            // SUB(_, -1) => INC
                            return IR_INC;
                        }
                    }
                    if do_lea {
                        // lea:
                        if use_count(ctx, (*insn).op1) == 1
                            || ir_match_fuse_addr_all_useges(ctx, (*insn).op1)
                        {
                            let mut rule = rule_at(ctx, (*insn).op1);
                            if rule == 0 {
                                rule = ir_match_insn(ctx, (*insn).op1);
                                set_rule(ctx, (*insn).op1, rule);
                            }
                            if rule == IR_LEA_SI
                                || rule == (IR_FUSED | IR_SIMPLE | IR_LEA_SI)
                            {
                                // z = MUL(Y, 2|4|8) ...
                                // ADD(z, imm32) => SKIP ...
                                // LEA [Y*2|4|8+im32]
                                set_rule(
                                    ctx,
                                    (*insn).op1,
                                    IR_FUSED | IR_SIMPLE | IR_LEA_SI,
                                );
                                return IR_LEA_SI_O;
                            } else if rule == IR_LEA_SIB
                                || rule == (IR_FUSED | IR_SIMPLE | IR_LEA_SIB)
                            {
                                set_rule(
                                    ctx,
                                    (*insn).op1,
                                    IR_FUSED | IR_SIMPLE | IR_LEA_SIB,
                                );
                                return IR_LEA_SIB_O;
                            } else if rule == IR_LEA_IB
                                || rule == (IR_FUSED | IR_SIMPLE | IR_LEA_IB)
                            {
                                set_rule(
                                    ctx,
                                    (*insn).op1,
                                    IR_FUSED | IR_SIMPLE | IR_LEA_IB,
                                );
                                return IR_LEA_IB_O;
                            } else if rule == IR_LEA_B_SI
                                || rule
                                    == (IR_FUSED | IR_SIMPLE | IR_LEA_B_SI)
                            {
                                set_rule(
                                    ctx,
                                    (*insn).op1,
                                    IR_FUSED | IR_SIMPLE | IR_LEA_B_SI,
                                );
                                return IR_LEA_B_SI_O;
                            } else if rule == IR_LEA_SI_B
                                || rule
                                    == (IR_FUSED | IR_SIMPLE | IR_LEA_SI_B)
                            {
                                set_rule(
                                    ctx,
                                    (*insn).op1,
                                    IR_FUSED | IR_SIMPLE | IR_LEA_SI_B,
                                );
                                return IR_LEA_SI_B_O;
                            }
                        }
                        // ADD(X, imm32) => LEA [X+imm32]
                        return IR_LEA_OB;
                    }
                } else if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                    && (*insn).op == IR_ADD
                    && ir_type_size[(*insn).type_ as usize] >= 4
                {
                    if (*insn).op1 != (*insn).op2 {
                        if use_count(ctx, (*insn).op1) == 1
                            || ir_match_fuse_addr_all_useges(ctx, (*insn).op1)
                        {
                            let mut rule = rule_at(ctx, (*insn).op1);
                            if rule == 0 {
                                rule = ir_match_insn(ctx, (*insn).op1);
                                set_rule(ctx, (*insn).op1, rule);
                            }
                            if rule == IR_LEA_OB {
                                set_rule(
                                    ctx,
                                    (*insn).op1,
                                    IR_FUSED | IR_SIMPLE | IR_LEA_OB,
                                );
                                if use_count(ctx, (*insn).op2) == 1
                                    || ir_match_fuse_addr_all_useges(
                                        ctx,
                                        (*insn).op2,
                                    )
                                {
                                    rule = rule_at(ctx, (*insn).op2);
                                    if rule == 0 {
                                        rule =
                                            ir_match_insn(ctx, (*insn).op2);
                                        set_rule(ctx, (*insn).op2, rule);
                                    }
                                    if rule == IR_LEA_SI
                                        || rule
                                            == (IR_FUSED
                                                | IR_SIMPLE
                                                | IR_LEA_SI)
                                    {
                                        // x = ADD(X, imm32) ...
                                        // y = MUL(Y, 2|4|8) ...
                                        // ADD(x, y) => SKIP ...
                                        // SKIP ... LEA
                                        set_rule(
                                            ctx,
                                            (*insn).op2,
                                            IR_FUSED | IR_SIMPLE | IR_LEA_SI,
                                        );
                                        return IR_LEA_OB_SI;
                                    }
                                }
                                // x = ADD(X, imm32) ...
                                // ADD(x, Y) => SKIP ... LEA
                                return IR_LEA_OB_I;
                            } else if rule == IR_LEA_SI
                                || rule == (IR_FUSED | IR_SIMPLE | IR_LEA_SI)
                            {
                                set_rule(
                                    ctx,
                                    (*insn).op1,
                                    IR_FUSED | IR_SIMPLE | IR_LEA_SI,
                                );
                                if use_count(ctx, (*insn).op2) == 1 {
                                    rule = rule_at(ctx, (*insn).op2);
                                    if rule == 0 {
                                        rule =
                                            ir_match_insn(ctx, (*insn).op2);
                                        set_rule(ctx, (*insn).op2, rule);
                                    }
                                    if rule == IR_LEA_OB
                                        || rule
                                            == (IR_FUSED
                                                | IR_SIMPLE
                                                | IR_LEA_OB)
                                    {
                                        set_rule(
                                            ctx,
                                            (*insn).op2,
                                            IR_FUSED | IR_SIMPLE | IR_LEA_OB,
                                        );
                                        return IR_LEA_SI_OB;
                                    }
                                }
                                // x = MUL(X, 2|4|8) ...
                                // ADD(x, Y) => SKIP ... LEA
                                return IR_LEA_SI_B;
                            }
                        }
                        if use_count(ctx, (*insn).op2) == 1
                            || ir_match_fuse_addr_all_useges(ctx, (*insn).op2)
                        {
                            let mut rule = rule_at(ctx, (*insn).op2);
                            if rule == 0 {
                                rule = ir_match_insn(ctx, (*insn).op2);
                                set_rule(ctx, (*insn).op2, rule);
                            }
                            if rule == IR_LEA_OB
                                || rule == (IR_FUSED | IR_SIMPLE | IR_LEA_OB)
                            {
                                set_rule(
                                    ctx,
                                    (*insn).op2,
                                    IR_FUSED | IR_SIMPLE | IR_LEA_OB,
                                );
                                // x = ADD(X, imm32) ...
                                // ADD(Y, x) => SKIP ... LEA
                                return IR_LEA_I_OB;
                            } else if rule == IR_LEA_SI
                                || rule == (IR_FUSED | IR_SIMPLE | IR_LEA_SI)
                            {
                                set_rule(
                                    ctx,
                                    (*insn).op2,
                                    IR_FUSED | IR_SIMPLE | IR_LEA_SI,
                                );
                                // x = MUL(X, 2|4|8) ...
                                // ADD(Y, x) => SKIP ... LEA
                                return IR_LEA_B_SI;
                            }
                        }
                    }
                    // ADD(X, Y) => LEA [X + Y]
                    return IR_LEA_IB;
                }
                match_binop_int(ctx, insn, ref_)
            } else {
                match_binop_fp(ctx, insn, ref_)
            }
        }
        IR_MUL => {
            if ir_is_type_int((*insn).type_) {
                if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                    && ir_is_const_ref((*insn).op2)
                {
                    let op2_insn = base_m(ctx, (*insn).op2);
                    if ir_is_sym_const((*op2_insn).op) {
                        // pass
                    } else if ir_is_const_ref((*insn).op1) {
                        // const
                    } else if (*op2_insn).val().u64_ == 0 {
                        // 0
                    } else if (*op2_insn).val().u64_ == 1 {
                        // return IR_COPY_INT;
                    } else if ir_type_size[(*insn).type_ as usize] >= 4
                        && ((*op2_insn).val().u64_ == 2
                            || (*op2_insn).val().u64_ == 4
                            || (*op2_insn).val().u64_ == 8)
                    {
                        // MUL(X, 2|4|8) => LEA [X*2|4|8]
                        return IR_LEA_SI;
                    } else if ir_type_size[(*insn).type_ as usize] >= 4
                        && ((*op2_insn).val().u64_ == 3
                            || (*op2_insn).val().u64_ == 5
                            || (*op2_insn).val().u64_ == 9)
                    {
                        // MUL(X, 3|5|9) => LEA [X+X*2|4|8]
                        return IR_LEA_SIB;
                    } else if ir_is_power_of_two((*op2_insn).val().u64_) {
                        // MUL(X, PWR2) => SHL
                        return IR_MUL_PWR2;
                    } else if ir_is_type_signed((*insn).type_)
                        && ir_type_size[(*insn).type_ as usize] != 1
                        && ir_is_signed_32bit_m((*op2_insn).val().i64_)
                        && !ir_is_const_ref((*insn).op1)
                    {
                        // MUL(_, imm32) => IMUL
                        ir_match_fuse_load(ctx, (*insn).op1, ref_);
                        return IR_IMUL3;
                    }
                }
                // Prefer IMUL over MUL because it's more
                // flexible and uses less registers ???
                if ir_type_size[(*insn).type_ as usize] != 1 {
                    return match_binop_int(ctx, insn, ref_);
                }
                ir_match_fuse_load(ctx, (*insn).op2, ref_);
                IR_MUL_INT
            } else {
                match_binop_fp(ctx, insn, ref_)
            }
        }
        IR_ADD_OV | IR_SUB_OV => {
            debug_assert!(ir_is_type_int((*insn).type_));
            match_binop_int(ctx, insn, ref_)
        }
        IR_MUL_OV => {
            debug_assert!(ir_is_type_int((*insn).type_));
            if ir_is_type_signed((*insn).type_)
                && ir_type_size[(*insn).type_ as usize] != 1
            {
                if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                    && ir_is_const_ref((*insn).op2)
                {
                    let op2_insn = base_m(ctx, (*insn).op2);
                    if !ir_is_sym_const((*op2_insn).op)
                        && ir_is_signed_32bit_m((*op2_insn).val().i64_)
                        && !ir_is_const_ref((*insn).op1)
                    {
                        // MUL(_, imm32) => IMUL
                        ir_match_fuse_load(ctx, (*insn).op1, ref_);
                        return IR_IMUL3;
                    }
                }
                return match_binop_int(ctx, insn, ref_);
            }
            ir_match_fuse_load(ctx, (*insn).op2, ref_);
            IR_MUL_INT
        }
        IR_DIV => {
            if ir_is_type_int((*insn).type_) {
                if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                    && ir_is_const_ref((*insn).op2)
                {
                    let op2_insn = base_m(ctx, (*insn).op2);
                    if ir_is_sym_const((*op2_insn).op) {
                        // pass
                    } else if ir_is_const_ref((*insn).op1) {
                        // const
                    } else if (*op2_insn).val().u64_ == 1 {
                        // return IR_COPY_INT;
                    } else if ir_is_power_of_two((*op2_insn).val().u64_) {
                        // DIV(X, PWR2) => SHR
                        if ir_is_type_unsigned((*insn).type_) {
                            return IR_DIV_PWR2;
                        } else {
                            return IR_SDIV_PWR2;
                        }
                    }
                }
                ir_match_fuse_load(ctx, (*insn).op2, ref_);
                IR_DIV_INT
            } else {
                match_binop_fp(ctx, insn, ref_)
            }
        }
        IR_MOD => {
            if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                && ir_is_const_ref((*insn).op2)
            {
                let op2_insn = base_m(ctx, (*insn).op2);
                if ir_is_sym_const((*op2_insn).op) {
                    // pass
                } else if ir_is_const_ref((*insn).op1) {
                    // const
                } else if ir_is_power_of_two((*op2_insn).val().u64_) {
                    // MOD(X, PWR2) => AND
                    if ir_is_type_unsigned((*insn).type_) {
                        return IR_MOD_PWR2;
                    } else {
                        return IR_SMOD_PWR2;
                    }
                }
            }
            ir_match_fuse_load(ctx, (*insn).op2, ref_);
            IR_MOD_INT
        }
        IR_BSWAP => {
            debug_assert!(ir_is_type_int((*insn).type_));
            IR_OP_INT
        }
        IR_NOT => {
            if (*insn).type_ == IR_BOOL {
                if (*base_m(ctx, (*insn).op1)).type_ == IR_BOOL {
                    IR_BOOL_NOT
                } else {
                    debug_assert!(ir_is_type_int(
                        (*base_m(ctx, (*insn).op1)).type_
                    )); // TODO: IR_BOOL_NOT_FP
                    IR_BOOL_NOT_INT
                }
            } else {
                debug_assert!(ir_is_type_int((*insn).type_));
                IR_OP_INT
            }
        }
        IR_NEG => {
            if ir_is_type_int((*insn).type_) {
                IR_OP_INT
            } else {
                IR_OP_FP
            }
        }
        IR_ABS => {
            if ir_is_type_int((*insn).type_) {
                IR_ABS_INT // movl %edi, %eax; negl %eax; cmovs %edi, %eax
            } else {
                IR_OP_FP
            }
        }
        IR_OR => {
            if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                && ir_is_const_ref((*insn).op2)
            {
                let op2_insn = base_m(ctx, (*insn).op2);
                if ir_is_sym_const((*op2_insn).op) {
                    // pass
                } else if ir_is_const_ref((*insn).op1) {
                    // const
                } else if (*op2_insn).val().i64_ == 0 {
                    // return IR_COPY_INT;
                } else if (*op2_insn).val().i64_ == -1 {
                    // -1
                } else if ir_is_power_of_two((*op2_insn).val().u64_)
                    && !ir_is_signed_32bit_m((*op2_insn).val().i64_)
                {
                    // OR(X, PWR2) => BTS
                    return IR_BIT_OP;
                }
            }
            match_binop_int(ctx, insn, ref_)
        }
        IR_AND => {
            if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                && ir_is_const_ref((*insn).op2)
            {
                let op2_insn = base_m(ctx, (*insn).op2);
                if ir_is_sym_const((*op2_insn).op) {
                    // pass
                } else if ir_is_const_ref((*insn).op1) {
                    // const
                } else if (*op2_insn).val().i64_ == 0 {
                    // 0
                } else if (*op2_insn).val().i64_ == -1 {
                    // return IR_COPY_INT;
                } else if ir_is_power_of_two(!(*op2_insn).val().u64_)
                    && !ir_is_signed_32bit_m((*op2_insn).val().i64_)
                {
                    // AND(X, ~PWR2) => BTR
                    return IR_BIT_OP;
                }
            }
            match_binop_int(ctx, insn, ref_)
        }
        IR_XOR => {
            if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                && ir_is_const_ref((*insn).op2)
            {
                let op2_insn = base_m(ctx, (*insn).op2);
                if ir_is_sym_const((*op2_insn).op) {
                    // pass
                } else if ir_is_const_ref((*insn).op1) {
                    // const
                }
            }
            match_binop_int(ctx, insn, ref_)
        }
        IR_SHL => {
            if ir_is_const_ref((*insn).op2) {
                if (*ctx).flags & IR_OPT_CODEGEN != 0 {
                    let op2_insn = base_m(ctx, (*insn).op2);
                    if ir_is_sym_const((*op2_insn).op) {
                        // pass
                    } else if ir_is_const_ref((*insn).op1) {
                        // const
                    } else if (*op2_insn).val().u64_ == 0 {
                        // return IR_COPY_INT;
                    } else if ir_type_size[(*insn).type_ as usize] >= 4 {
                        if (*op2_insn).val().u64_ == 1 {
                            // lea [op1*2]
                        } else if (*op2_insn).val().u64_ == 2 {
                            // lea [op1*4]
                        } else if (*op2_insn).val().u64_ == 3 {
                            // lea [op1*8]
                        }
                    }
                }
                return IR_SHIFT_CONST;
            }
            IR_SHIFT
        }
        IR_SHR | IR_SAR | IR_ROL | IR_ROR => {
            if ir_is_const_ref((*insn).op2) {
                if (*ctx).flags & IR_OPT_CODEGEN != 0 {
                    let op2_insn = base_m(ctx, (*insn).op2);
                    if ir_is_sym_const((*op2_insn).op) {
                        // pass
                    } else if ir_is_const_ref((*insn).op1) {
                        // const
                    } else if (*op2_insn).val().u64_ == 0 {
                        // return IR_COPY_INT;
                    }
                }
                return IR_SHIFT_CONST;
            }
            IR_SHIFT
        }
        IR_MIN | IR_MAX => {
            if ir_is_type_int((*insn).type_) {
                IR_MIN_MAX_INT | IR_MAY_SWAP
            } else {
                match_binop_fp(ctx, insn, ref_)
            }
        }
        IR_COPY => {
            if ir_is_type_int((*insn).type_) {
                IR_COPY_INT | IR_MAY_REUSE
            } else {
                IR_COPY_FP | IR_MAY_REUSE
            }
        }
        IR_CALL | IR_TAILCALL | IR_IJMP => {
            if (*insn).op == IR_CALL {
                if ir_is_const_ref((*insn).op2) {
                    let func = base_m(ctx, (*insn).op2);
                    if (*func).op == IR_FUNC && (*func).proto() != 0 {
                        let rule = ir_match_builtin_call(ctx, func);
                        if rule != 0 {
                            return rule;
                        }
                    }
                }
                (*ctx).flags2 |= IR_HAS_CALLS | IR_16B_FRAME_ALIGNMENT;
                // IR_FALLTHROUGH
            }
            if !ir_is_const_ref((*insn).op2) {
                if (*base_m(ctx, (*insn).op2)).op == IR_PROTO {
                    if ir_is_const_ref((*base_m(ctx, (*insn).op2)).op1) {
                        set_rule(
                            ctx,
                            (*insn).op2,
                            IR_FUSED | IR_SIMPLE | IR_PROTO as u32,
                        );
                    } else {
                        ir_match_fuse_load(
                            ctx,
                            (*base_m(ctx, (*insn).op2)).op1,
                            ref_,
                        );
                        if rule_at(ctx, (*base_m(ctx, (*insn).op2)).op1)
                            & IR_FUSED
                            != 0
                        {
                            set_rule(
                                ctx,
                                (*insn).op2,
                                IR_FUSED | IR_SIMPLE | IR_PROTO as u32,
                            );
                        }
                    }
                } else {
                    ir_match_fuse_load(ctx, (*insn).op2, ref_);
                }
            }
            (*insn).op as u32
        }
        IR_IGOTO => {
            if (*base_m(ctx, (*insn).op1)).op == IR_MERGE
                || (*base_m(ctx, (*insn).op1)).op == IR_LOOP_BEGIN
            {
                let merge = base_m(ctx, (*insn).op1);
                let mut n = (*merge).inputs_count as i32;
                let mut p = (merge as *mut ir_ref).add(1);
                while n > 0 {
                    let input = *p;
                    debug_assert!(
                        (*base_m(ctx, input)).op == IR_END
                            || (*base_m(ctx, input)).op == IR_LOOP_END
                    );
                    set_rule(ctx, input, IR_IGOTO_DUP);
                    p = p.add(1);
                    n -= 1;
                }
            }
            ir_match_fuse_load(ctx, (*insn).op2, ref_);
            (*insn).op as u32
        }
        IR_VAR => IR_STATIC_ALLOCA,
        IR_PARAM => {
            if !(*ctx).value_params.is_null()
                && (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize))
                    .align
                    != 0
            {
                let cc = ir_get_call_conv_dsc((*ctx).flags);
                if (*cc).pass_struct_by_val() {
                    return IR_STATIC_ALLOCA;
                }
            }
            if use_count(ctx, ref_) > 0 {
                IR_PARAM as u32
            } else {
                IR_SKIPPED | IR_PARAM as u32
            }
        }
        IR_ALLOCA => {
            // alloca() may be used only in functions
            if (*ctx).flags & IR_FUNCTION != 0 {
                if ir_is_const_ref((*insn).op2)
                    && *(*ctx).cfg_map.offset(ref_ as isize) == 1
                {
                    let val = base_m(ctx, (*insn).op2);
                    if !ir_is_sym_const((*val).op) {
                        return IR_STATIC_ALLOCA;
                    }
                }
                (*ctx).flags |= IR_USE_FRAME_POINTER;
                (*ctx).flags2 |= IR_HAS_ALLOCA | IR_16B_FRAME_ALIGNMENT;
            }
            IR_ALLOCA as u32
        }
        IR_VSTORE => {
            if ir_is_type_int((*base_m(ctx, (*insn).op3)).type_) {
                match_store_int(ctx, insn, ref_, IR_VSTORE_INT, IR_VLOAD)
            } else {
                IR_VSTORE_FP
            }
        }
        IR_VSTORE_v => {
            if ir_is_type_int((*base_m(ctx, (*insn).op3)).type_) {
                IR_VSTORE_INT
            } else {
                IR_VSTORE_FP
            }
        }
        IR_LOAD | IR_LOAD_v => {
            ir_match_fuse_addr(ctx, (*insn).op2);
            if ir_is_type_int((*insn).type_) {
                IR_LOAD_INT
            } else {
                IR_LOAD_FP
            }
        }
        IR_STORE => {
            ir_match_fuse_addr(ctx, (*insn).op2);
            if ir_is_type_int((*base_m(ctx, (*insn).op3)).type_) {
                match_store_int(ctx, insn, ref_, IR_STORE_INT, IR_LOAD)
            } else {
                IR_STORE_FP
            }
        }
        IR_STORE_v => {
            ir_match_fuse_addr(ctx, (*insn).op2);
            if ir_is_type_int((*base_m(ctx, (*insn).op3)).type_) {
                IR_STORE_INT
            } else {
                IR_STORE_FP
            }
        }
        IR_RLOAD => {
            if ir_regset_in(
                ((*ctx).fixed_regset as ir_regset) | IR_REGSET_FIXED,
                (*insn).op2,
            ) {
                return IR_SKIPPED | IR_RLOAD as u32;
            }
            IR_RLOAD as u32
        }
        IR_RSTORE => {
            if ir_is_type_int((*base_m(ctx, (*insn).op2)).type_) {
                if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                    && ir_in_same_block(ctx, (*insn).op2)
                    && use_count(ctx, (*insn).op2) == 1
                    && ir_is_type_int((*base_m(ctx, (*insn).op2)).type_)
                {
                    let op_insn = base_m(ctx, (*insn).op2);
                    if (*op_insn).op == IR_ADD
                        || (*op_insn).op == IR_SUB
                        || (*op_insn).op == IR_OR
                        || (*op_insn).op == IR_AND
                        || (*op_insn).op == IR_XOR
                    {
                        if (*insn).op1 == (*op_insn).op1
                            && (*base_m(ctx, (*op_insn).op1)).op == IR_RLOAD
                            && (*base_m(ctx, (*op_insn).op1)).op2
                                == (*insn).op3
                            && use_count(ctx, (*op_insn).op1) == 2
                        {
                            // l = RLOAD(r) ... v =
                            // BINOP(l, _) ... RSTORE(l, r,
                            // v) => SKIP ...
                            // SKIP_REG_BINOP ... REG_BINOP
                            set_rule(
                                ctx,
                                (*insn).op2,
                                IR_FUSED | IR_BINOP_INT,
                            );
                            set_rule(
                                ctx,
                                (*op_insn).op1,
                                IR_SKIPPED | IR_RLOAD as u32,
                            );
                            return IR_REG_BINOP_INT;
                        } else if (ir_op_flags[(*op_insn).op as usize]
                            & IR_OP_FLAG_COMMUTATIVE
                            != 0)
                            && (*insn).op1 == (*op_insn).op2
                            && (*base_m(ctx, (*op_insn).op2)).op == IR_RLOAD
                            && (*base_m(ctx, (*op_insn).op2)).op2
                                == (*insn).op3
                            && use_count(ctx, (*op_insn).op2) == 2
                        {
                            ir_swap_ops(op_insn);
                            set_rule(
                                ctx,
                                (*insn).op2,
                                IR_FUSED | IR_BINOP_INT,
                            );
                            set_rule(
                                ctx,
                                (*op_insn).op1,
                                IR_SKIPPED | IR_RLOAD as u32,
                            );
                            return IR_REG_BINOP_INT;
                        }
                    }
                }
            }
            ir_match_fuse_load(ctx, (*insn).op2, ref_);
            IR_RSTORE as u32
        }
        IR_START | IR_BEGIN | IR_IF_TRUE | IR_IF_FALSE | IR_CASE_VAL
        | IR_CASE_RANGE | IR_CASE_DEFAULT | IR_MERGE | IR_LOOP_BEGIN
        | IR_UNREACHABLE => IR_SKIPPED | (*insn).op as u32,
        IR_RETURN => {
            if (*insn).op2 == 0 {
                IR_RETURN_VOID
            } else if ir_is_type_int((*base_m(ctx, (*insn).op2)).type_) {
                IR_RETURN_INT
            } else {
                IR_RETURN_FP
            }
        }
        IR_IF => {
            if !ir_is_const_ref((*insn).op2)
                && (use_count(ctx, (*insn).op2) == 1
                    || all_usages_are_fusable(ctx, (*insn).op2))
            {
                let op2_insn = base_m(ctx, (*insn).op2);
                if (*op2_insn).op >= IR_EQ && (*op2_insn).op <= IR_UNORDERED {
                    if ir_is_type_int((*base_m(ctx, (*op2_insn).op1)).type_) {
                        if ir_is_const_ref((*op2_insn).op2)
                            && !ir_is_sym_const(
                                (*base_m(ctx, (*op2_insn).op2)).op,
                            )
                            && (*base_m(ctx, (*op2_insn).op2)).val().i64_
                                == 0
                            && (*op2_insn).op1 == (*insn).op2 - 1
                        {
                            // previous instruction
                            let op1_insn = base_m(ctx, (*op2_insn).op1);
                            if (*op1_insn).op == IR_AND
                                && use_count(ctx, (*op2_insn).op1) == 1
                            {
                                // v = AND(_, _); c = CMP(v,
                                // 0) ... IF(c) => SKIP_TEST;
                                // SKIP ... TEST_AND_BRANCH
                                if use_count(ctx, (*insn).op2) == 1 {
                                    ir_match_fuse_load_test_int(
                                        ctx, op1_insn, ref_,
                                    );
                                }
                                set_rule(
                                    ctx,
                                    (*op2_insn).op1,
                                    IR_FUSED | IR_TEST_INT,
                                );
                                set_rule(
                                    ctx,
                                    (*insn).op2,
                                    IR_FUSED | IR_SIMPLE | IR_NOP as u32,
                                );
                                return IR_TEST_AND_BRANCH_INT;
                            } else if (*insn).op2 == ref_ - 1
                                // previous instruction
                                && (((*op1_insn).op == IR_OR
                                    || (*op1_insn).op == IR_AND
                                    || (*op1_insn).op == IR_XOR)
                                    // GT(ADD(_, _), 0) can't
                                    // be optimized because ADD
                                    // may overflow
                                    || (((*op1_insn).op == IR_ADD
                                        || (*op1_insn).op == IR_SUB)
                                        && ((*op2_insn).op == IR_EQ
                                            || (*op2_insn).op == IR_NE
                                            || (*op2_insn).op == IR_LT
                                            || (*op2_insn).op == IR_GE)))
                            {
                                // v = BINOP(_, _); c =
                                // CMP(v, 0) ... IF(c) =>
                                // BINOP; SKIP_CMP ... JCC
                                if ir_op_flags[(*op1_insn).op as usize]
                                    & IR_OP_FLAG_COMMUTATIVE
                                    != 0
                                {
                                    if use_count(ctx, (*insn).op2) == 1 {
                                        ir_match_fuse_load_commutative_int(
                                            ctx, op1_insn, ref_,
                                        );
                                    }
                                    set_rule(
                                        ctx,
                                        (*op2_insn).op1,
                                        IR_BINOP_INT | IR_MAY_SWAP,
                                    );
                                } else {
                                    if use_count(ctx, (*insn).op2) == 1 {
                                        ir_match_fuse_load(
                                            ctx,
                                            (*op1_insn).op2,
                                            ref_,
                                        );
                                    }
                                    set_rule(
                                        ctx,
                                        (*op2_insn).op1,
                                        IR_BINOP_INT,
                                    );
                                }
                                set_rule(
                                    ctx,
                                    (*insn).op2,
                                    IR_FUSED | IR_CMP_INT,
                                );
                                return IR_JCC_INT;
                            }
                        }
                        // c = CMP(_, _) ... IF(c) =>
                        // SKIP_CMP ... CMP_AND_BRANCH
                        if use_count(ctx, (*insn).op2) == 1 {
                            ir_match_fuse_load_cmp_int(ctx, op2_insn, ref_);
                        }
                        set_rule(ctx, (*insn).op2, IR_FUSED | IR_CMP_INT);
                        return IR_CMP_AND_BRANCH_INT;
                    } else {
                        // c = CMP(_, _) ... IF(c) =>
                        // SKIP_CMP ... CMP_AND_BRANCH
                        if use_count(ctx, (*insn).op2) == 1 {
                            ir_match_fuse_load_cmp_fp_br(
                                ctx, op2_insn, ref_,
                            );
                        }
                        set_rule(ctx, (*insn).op2, IR_FUSED | IR_CMP_FP);
                        return IR_CMP_AND_BRANCH_FP;
                    }
                } else if (*op2_insn).op == IR_AND {
                    // c = AND(_, _) ... IF(c) => SKIP_TEST
                    // ... TEST_AND_BRANCH
                    ir_match_fuse_load_test_int(ctx, op2_insn, ref_);
                    set_rule(ctx, (*insn).op2, IR_FUSED | IR_TEST_INT);
                    return IR_TEST_AND_BRANCH_INT;
                } else if (*op2_insn).op == IR_OVERFLOW
                    && ir_in_same_block(ctx, (*insn).op2)
                {
                    // c = OVERFLOW(_) ... IF(c) =>
                    // SKIP_OVERFLOW ...
                    // OVERFLOW_AND_BRANCH
                    set_rule(
                        ctx,
                        (*insn).op2,
                        IR_FUSED | IR_SIMPLE | IR_OVERFLOW as u32,
                    );
                    return IR_OVERFLOW_AND_BRANCH;
                }
            }
            if ir_is_type_int((*base_m(ctx, (*insn).op2)).type_) {
                if (*insn).op2 == ref_ - 1 {
                    // previous instruction
                    let op2_insn = base_m(ctx, (*insn).op2);
                    if (*op2_insn).op == IR_ADD
                        || (*op2_insn).op == IR_SUB
                        || (*op2_insn).op == IR_OR
                        || (*op2_insn).op == IR_AND
                        || (*op2_insn).op == IR_XOR
                    {
                        // v = BINOP(_, _); IF(v) =>
                        // BINOP; JCC
                        if ir_op_flags[(*op2_insn).op as usize]
                            & IR_OP_FLAG_COMMUTATIVE
                            != 0
                        {
                            ir_match_fuse_load_commutative_int(
                                ctx, op2_insn, ref_,
                            );
                            set_rule(
                                ctx,
                                (*insn).op2,
                                IR_BINOP_INT | IR_MAY_SWAP,
                            );
                        } else {
                            ir_match_fuse_load(ctx, (*op2_insn).op2, ref_);
                            set_rule(ctx, (*insn).op2, IR_BINOP_INT);
                        }
                        return IR_JCC_INT;
                    }
                } else if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                    && (*insn).op1 == ref_ - 1 // previous instruction
                    && (*insn).op2 == ref_ - 2 // previous instruction
                    && use_count(ctx, (*insn).op2) == 2
                    && ir_is_type_int((*base_m(ctx, (*insn).op2)).type_)
                {
                    let store_insn = base_m(ctx, (*insn).op1);
                    if (*store_insn).op == IR_STORE
                        && (*store_insn).op3 == (*insn).op2
                    {
                        let op_insn = base_m(ctx, (*insn).op2);
                        if (*op_insn).op == IR_ADD
                            || (*op_insn).op == IR_SUB
                            || (*op_insn).op == IR_OR
                            || (*op_insn).op == IR_AND
                            || (*op_insn).op == IR_XOR
                        {
                            if (*base_m(ctx, (*op_insn).op1)).op == IR_LOAD
                                && (*base_m(ctx, (*op_insn).op1)).op2
                                    == (*store_insn).op2
                            {
                                if ir_in_same_block(ctx, (*op_insn).op1)
                                    && use_count(ctx, (*op_insn).op1) == 2
                                    && (*store_insn).op1 == (*op_insn).op1
                                {
                                    // v = MEM_BINOP(_, _);
                                    // IF(v) => MEM_BINOP;
                                    // JCC
                                    set_rule(
                                        ctx,
                                        (*insn).op2,
                                        IR_FUSED | IR_BINOP_INT,
                                    );
                                    set_rule(
                                        ctx,
                                        (*op_insn).op1,
                                        IR_SKIPPED | IR_LOAD as u32,
                                    );
                                    ir_match_fuse_addr(
                                        ctx,
                                        (*store_insn).op2,
                                    );
                                    set_rule(
                                        ctx,
                                        (*insn).op1,
                                        IR_MEM_BINOP_INT,
                                    );
                                    return IR_JCC_INT;
                                }
                            } else if (ir_op_flags[(*op_insn).op as usize]
                                & IR_OP_FLAG_COMMUTATIVE
                                != 0)
                                && (*base_m(ctx, (*op_insn).op2)).op
                                    == IR_LOAD
                                && (*base_m(ctx, (*op_insn).op2)).op2
                                    == (*store_insn).op2
                            {
                                if ir_in_same_block(ctx, (*op_insn).op2)
                                    && use_count(ctx, (*op_insn).op2) == 2
                                    && (*store_insn).op1 == (*op_insn).op2
                                {
                                    ir_swap_ops(op_insn);
                                    set_rule(
                                        ctx,
                                        (*insn).op2,
                                        IR_FUSED | IR_BINOP_INT,
                                    );
                                    set_rule(
                                        ctx,
                                        (*op_insn).op1,
                                        IR_SKIPPED | IR_LOAD as u32,
                                    );
                                    ir_match_fuse_addr(
                                        ctx,
                                        (*store_insn).op2,
                                    );
                                    set_rule(
                                        ctx,
                                        (*insn).op1,
                                        IR_MEM_BINOP_INT,
                                    );
                                    return IR_JCC_INT;
                                }
                            }
                        }
                    }
                }
                ir_match_fuse_load(ctx, (*insn).op2, ref_);
                IR_IF_INT
            } else {
                debug_assert!(false, "NIY IR_IF_FP");
                (*insn).op as u32
            }
        }
        IR_COND => {
            if !ir_is_const_ref((*insn).op1)
                && (use_count(ctx, (*insn).op1) == 1
                    || all_usages_are_fusable(ctx, (*insn).op1))
            {
                let op1_insn = base_m(ctx, (*insn).op1);
                if (*op1_insn).op >= IR_EQ && (*op1_insn).op <= IR_UNORDERED {
                    if ir_is_type_int((*base_m(ctx, (*op1_insn).op1)).type_) {
                        if use_count(ctx, (*insn).op1) == 1 {
                            ir_match_fuse_load_cmp_int(ctx, op1_insn, ref_);
                        }
                        set_rule(ctx, (*insn).op1, IR_FUSED | IR_CMP_INT);
                        return IR_COND_CMP_INT;
                    } else {
                        if use_count(ctx, (*insn).op1) == 1 {
                            ir_match_fuse_load_cmp_fp_br(
                                ctx, op1_insn, ref_,
                            );
                        }
                        set_rule(ctx, (*insn).op1, IR_FUSED | IR_CMP_FP);
                        return IR_COND_CMP_FP;
                    }
                } else if (*op1_insn).op == IR_AND {
                    // c = AND(_, _) ... IF(c) => SKIP_TEST
                    // ... TEST_AND_BRANCH
                    ir_match_fuse_load_test_int(ctx, op1_insn, ref_);
                    set_rule(ctx, (*insn).op1, IR_FUSED | IR_TEST_INT);
                    return IR_COND_TEST_INT;
                }
            }
            if ir_is_type_int((*base_m(ctx, (*insn).op1)).type_) {
                ir_match_fuse_load(ctx, (*insn).op1, ref_);
            }
            IR_COND as u32
        }
        IR_GUARD | IR_GUARD_NOT => {
            if !ir_is_const_ref((*insn).op2)
                && (use_count(ctx, (*insn).op2) == 1
                    || all_usages_are_fusable(ctx, (*insn).op2))
            {
                let op2_insn = base_m(ctx, (*insn).op2);
                if (*op2_insn).op >= IR_EQ && (*op2_insn).op <= IR_UNORDERED {
                    if ir_is_type_int((*base_m(ctx, (*op2_insn).op1)).type_) {
                        if ir_is_const_ref((*op2_insn).op2)
                            && !ir_is_sym_const(
                                (*base_m(ctx, (*op2_insn).op2)).op,
                            )
                            && (*base_m(ctx, (*op2_insn).op2)).val().i64_
                                == 0
                        {
                            if (*op2_insn).op1 == (*insn).op2 - 1
                                // previous instruction
                                && ir_in_same_block(ctx, (*op2_insn).op1)
                                && !ir_match_has_flags_deps(
                                    ctx,
                                    (*insn).op2,
                                    ref_,
                                )
                            {
                                let op1_insn = base_m(ctx, (*op2_insn).op1);
                                if ((*op1_insn).op == IR_OR
                                    || (*op1_insn).op == IR_AND
                                    || (*op1_insn).op == IR_XOR)
                                    // GT(ADD(_, _), 0) can't
                                    // be optimized because ADD
                                    // may overflow
                                    || (((*op1_insn).op == IR_ADD
                                        || (*op1_insn).op == IR_SUB)
                                        && ((*op2_insn).op == IR_EQ
                                            || (*op2_insn).op == IR_NE
                                            || (*op2_insn).op == IR_LT
                                            || (*op2_insn).op == IR_GE))
                                {
                                    if ir_op_flags[(*op1_insn).op as usize]
                                        & IR_OP_FLAG_COMMUTATIVE
                                        != 0
                                    {
                                        if use_count(ctx, (*insn).op2)
                                            == 1
                                        {
                                            ir_match_fuse_load_commutative_int(
                                                ctx, op1_insn, ref_,
                                            );
                                        }
                                        set_rule(
                                            ctx,
                                            (*op2_insn).op1,
                                            IR_BINOP_INT | IR_MAY_SWAP,
                                        );
                                    } else {
                                        if use_count(ctx, (*insn).op2)
                                            == 1
                                        {
                                            ir_match_fuse_load(
                                                ctx,
                                                (*op1_insn).op2,
                                                ref_,
                                            );
                                        }
                                        set_rule(
                                            ctx,
                                            (*op2_insn).op1,
                                            IR_BINOP_INT,
                                        );
                                    }
                                    // v = BINOP(_, _); c =
                                    // CMP(v, 0) ... IF(c) =>
                                    // BINOP; SKIP_CMP ...
                                    // GUARD_JCC
                                    set_rule(
                                        ctx,
                                        (*insn).op2,
                                        IR_FUSED | IR_CMP_INT,
                                    );
                                    return IR_GUARD_JCC_INT;
                                }
                            } else if ((*ctx).flags & IR_OPT_CODEGEN != 0)
                                && use_count(ctx, (*insn).op2) == 1
                                && (*op2_insn).op1 == (*insn).op2 - 2
                                // before previous instruction
                                && ir_in_same_block(ctx, (*op2_insn).op1)
                                && use_count(ctx, (*op2_insn).op1) == 2
                            {
                                let store_insn =
                                    base_m(ctx, (*insn).op2 - 1);
                                if (*store_insn).op == IR_STORE
                                    && (*store_insn).op3 == (*op2_insn).op1
                                {
                                    let op_insn =
                                        base_m(ctx, (*op2_insn).op1);
                                    if ((*op_insn).op == IR_OR
                                        || (*op_insn).op == IR_AND
                                        || (*op_insn).op == IR_XOR)
                                        || (((*op_insn).op == IR_ADD
                                            || (*op_insn).op == IR_SUB)
                                            && ((*op2_insn).op == IR_EQ
                                                || (*op2_insn).op == IR_NE
                                                || (*op2_insn).op == IR_LT
                                                || (*op2_insn).op
                                                    == IR_GE))
                                    {
                                        if (*base_m(ctx, (*op_insn).op1))
                                            .op
                                            == IR_LOAD
                                            && (*base_m(
                                                ctx,
                                                (*op_insn).op1,
                                            ))
                                            .op2
                                                == (*store_insn).op2
                                        {
                                            if ir_in_same_block(
                                                ctx,
                                                (*op_insn).op1,
                                            ) && use_count(
                                                ctx,
                                                (*op_insn).op1,
                                            ) == 2
                                                && (*store_insn).op1
                                                    == (*op_insn).op1
                                            {
                                                // v =
                                                // MEM_BINOP(_, _);
                                                // IF(v) =>
                                                // MEM_BINOP;
                                                // GUARD_JCC
                                                set_rule(
                                                    ctx,
                                                    (*op2_insn).op1,
                                                    IR_FUSED | IR_BINOP_INT,
                                                );
                                                set_rule(
                                                    ctx,
                                                    (*op_insn).op1,
                                                    IR_SKIPPED
                                                        | IR_LOAD as u32,
                                                );
                                                ir_match_fuse_addr(
                                                    ctx,
                                                    (*store_insn).op2,
                                                );
                                                set_rule(
                                                    ctx,
                                                    (*insn).op2 - 1,
                                                    IR_MEM_BINOP_INT,
                                                );
                                                set_rule(
                                                    ctx,
                                                    (*insn).op2,
                                                    IR_SKIPPED
                                                        | IR_NOP as u32,
                                                );
                                                return IR_GUARD_JCC_INT;
                                            }
                                        } else if (ir_op_flags
                                            [(*op_insn).op as usize]
                                            & IR_OP_FLAG_COMMUTATIVE
                                            != 0)
                                            && (*base_m(
                                                ctx,
                                                (*op_insn).op2,
                                            ))
                                            .op
                                                == IR_LOAD
                                            && (*base_m(
                                                ctx,
                                                (*op_insn).op2,
                                            ))
                                            .op2
                                                == (*store_insn).op2
                                        {
                                            if ir_in_same_block(
                                                ctx,
                                                (*op_insn).op2,
                                            ) && use_count(
                                                ctx,
                                                (*op_insn).op2,
                                            ) == 2
                                                && (*store_insn).op1
                                                    == (*op_insn).op2
                                            {
                                                ir_swap_ops(op_insn);
                                                set_rule(
                                                    ctx,
                                                    (*op2_insn).op1,
                                                    IR_FUSED | IR_BINOP_INT,
                                                );
                                                set_rule(
                                                    ctx,
                                                    (*op_insn).op1,
                                                    IR_SKIPPED
                                                        | IR_LOAD as u32,
                                                );
                                                ir_match_fuse_addr(
                                                    ctx,
                                                    (*store_insn).op2,
                                                );
                                                set_rule(
                                                    ctx,
                                                    (*insn).op2 - 1,
                                                    IR_MEM_BINOP_INT,
                                                );
                                                set_rule(
                                                    ctx,
                                                    (*insn).op2,
                                                    IR_SKIPPED
                                                        | IR_NOP as u32,
                                                );
                                                return IR_GUARD_JCC_INT;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        // c = CMP(_, _) ... GUARD(c) =>
                        // SKIP_CMP ... GUARD_CMP
                        if use_count(ctx, (*insn).op2) == 1 {
                            ir_match_fuse_load_cmp_int(ctx, op2_insn, ref_);
                        }
                        set_rule(ctx, (*insn).op2, IR_FUSED | IR_CMP_INT);
                        return IR_GUARD_CMP_INT;
                    } else {
                        // c = CMP(_, _) ... GUARD(c) =>
                        // SKIP_CMP ... GUARD_CMP
                        if use_count(ctx, (*insn).op2) == 1 {
                            ir_match_fuse_load_cmp_fp_br(
                                ctx, op2_insn, ref_,
                            );
                        }
                        set_rule(ctx, (*insn).op2, IR_FUSED | IR_CMP_FP);
                        return IR_GUARD_CMP_FP;
                    }
                } else if (*op2_insn).op == IR_AND {
                    // TODO: OR, XOR. etc
                    // c = AND(_, _) ... GUARD(c) =>
                    // SKIP_TEST ... GUARD_TEST
                    ir_match_fuse_load_test_int(ctx, op2_insn, ref_);
                    set_rule(ctx, (*insn).op2, IR_FUSED | IR_TEST_INT);
                    return IR_GUARD_TEST_INT;
                } else if (*op2_insn).op == IR_OVERFLOW
                    && ir_in_same_block(ctx, (*insn).op2)
                {
                    // c = OVERFLOW(_) ... GUARD(c) =>
                    // SKIP_OVERFLOW ... GUARD_OVERFLOW
                    set_rule(
                        ctx,
                        (*insn).op2,
                        IR_FUSED | IR_SIMPLE | IR_OVERFLOW as u32,
                    );
                    return IR_GUARD_OVERFLOW;
                }
            }
            ir_match_fuse_load(ctx, (*insn).op2, ref_);
            (*insn).op as u32
        }
        IR_INT2FP => {
            if ir_type_size[(*base_m(ctx, (*insn).op1)).type_ as usize]
                > (if ir_is_type_signed((*base_m(ctx, (*insn).op1)).type_) {
                    2
                } else {
                    4
                })
            {
                ir_match_fuse_load(ctx, (*insn).op1, ref_);
            }
            (*insn).op as u32
        }
        IR_SEXT | IR_ZEXT | IR_FP2INT | IR_FP2FP => {
            ir_match_fuse_load(ctx, (*insn).op1, ref_);
            (*insn).op as u32
        }
        IR_TRUNC | IR_PROTO => {
            ir_match_fuse_load(ctx, (*insn).op1, ref_);
            (*insn).op as u32 | IR_MAY_REUSE
        }
        IR_BITCAST => {
            ir_match_fuse_load(ctx, (*insn).op1, ref_);
            if ir_is_type_int((*insn).type_)
                && ir_is_type_int((*base_m(ctx, (*insn).op1)).type_)
            {
                (*insn).op as u32 | IR_MAY_REUSE
            } else {
                (*insn).op as u32
            }
        }
        IR_CTLZ | IR_CTTZ => {
            ir_match_fuse_load(ctx, (*insn).op1, ref_);
            IR_BIT_COUNT
        }
        IR_CTPOP => {
            ir_match_fuse_load(ctx, (*insn).op1, ref_);
            if (*ctx).mflags & IR_X86_BMI1 != 0 {
                IR_BIT_COUNT
            } else {
                IR_CTPOP as u32
            }
        }
        IR_VA_START => {
            (*ctx).flags2 |= IR_HAS_VA_START;
            if (*base_m(ctx, (*insn).op2)).op == IR_ALLOCA
                || (*base_m(ctx, (*insn).op2)).op == IR_VADDR
            {
                let use_list = (*ctx).use_lists.offset((*insn).op2 as isize);
                let mut n = (*use_list).count;
                let mut p =
                    (*ctx).use_edges.offset((*use_list).refs as isize);
                while n > 0 {
                    let use_insn = base_m(ctx, *p);
                    if (*use_insn).op == IR_VA_START
                        || (*use_insn).op == IR_VA_END
                    {
                    } else if (*use_insn).op == IR_VA_COPY {
                        if (*use_insn).op3 == (*insn).op2 {
                            (*ctx).flags2 |= IR_HAS_VA_COPY;
                        }
                    } else if (*use_insn).op == IR_VA_ARG {
                        if (*use_insn).op2 == (*insn).op2 {
                            if ir_is_type_int((*use_insn).type_) {
                                (*ctx).flags2 |= IR_HAS_VA_ARG_GP;
                            } else {
                                debug_assert!(ir_is_type_fp(
                                    (*use_insn).type_
                                ));
                                (*ctx).flags2 |= IR_HAS_VA_ARG_FP;
                            }
                        }
                    } else if *p > ref_ {
                        // diriect va_list access
                        (*ctx).flags2 |= IR_HAS_VA_ARG_GP | IR_HAS_VA_ARG_FP;
                    }
                    p = p.add(1);
                    n -= 1;
                }
            } else {
                // va_list may escape
                (*ctx).flags2 |= IR_HAS_VA_ARG_GP | IR_HAS_VA_ARG_FP;
            }
            IR_VA_START as u32
        }
        IR_VA_END => IR_SKIPPED | IR_NOP as u32,
        IR_VADDR => {
            if use_count(ctx, ref_) > 0 {
                let use_list = (*ctx).use_lists.offset(ref_ as isize);
                let mut n = (*use_list).count;
                let mut p =
                    (*ctx).use_edges.offset((*use_list).refs as isize);
                while n > 0 {
                    if (*base_m(ctx, *p)).op != IR_VA_END {
                        return IR_STATIC_ALLOCA;
                    }
                    p = p.add(1);
                    n -= 1;
                }
            }
            IR_SKIPPED | IR_NOP as u32
        }
        IR_ARGVAL => IR_FUSED | IR_ARGVAL as u32,
        IR_NOP => IR_SKIPPED | IR_NOP as u32,
        IR_ASM | IR_ASM_OUT | IR_ASM_GOTO => {
            // fprintf(stderr, "ERROR: IR_ASM is not
            // implemented yet\n"); exit(1);
            unsafe extern "C" {
                fn fprintf(
                    f: *mut c_void,
                    fmt: *const c_char,
                    ...
                ) -> c_int;
                fn exit(status: c_int) -> !;
                static mut stderr: *mut c_void;
            }
            fprintf(
                stderr,
                b"ERROR: IR_ASM is not implemented yet\n\0".as_ptr()
                    as *const c_char,
            );
            exit(1);
        }
        _ => (*insn).op as u32,
    }
}

/// ir_match_insn2 (ir_emit_x86.h:4756-4761).
pub unsafe fn ir_match_insn2(ctx: *mut ir_ctx, ref_: ir_ref, rule: u32) {
    if rule == IR_LEA_IB {
        ir_match_try_revert_lea_to_add(ctx, ref_);
    }
}

// ---- Emit helpers (stage 8b chunk 3, round 569) ----
// Faithful mechanical translation of the emit-helper
// section of the DynASM-generated ir_emit_x86.h:
// 4764-6855 (spill slots, mov/load/store immediate
// and memory forms, mov/swap/mov_ext/fp_mov, fuse
// addr/mem/load/imm, ir_emit_load_ex, prologue and
// epilogue). The ASM_* macro expansions keep their
// generated shape: the mem-form dispatch on
// base/index/scale and the switch(ir_type_size[type])
// as a match whose default arm asserts and falls
// into the size-1 case, exactly as the C switch
// falls through. IR_HAVE_SWAP_INT is defined
// (ir_emit_x86.h:6135, at ir_emit_swap); the X64
// arms are the ones kept. dasm_put arguments keep
// C types: regs, offsets, labels and immediates as
// c_int, the lea address argument as isize
// (ptrdiff_t). Per-op emit and ir_emit_code remain
// for the next chunks; the module stays unwired and
// the JIT degraded-disabled, no fake enable.

/// ir_ref_spill_slot_offset (ir_emit_x86.h:4764-4778).
pub unsafe fn ir_ref_spill_slot_offset(ctx: *mut ir_ctx, ref_: ir_ref, reg: *mut ir_reg) -> i32 {
    let offset: i32;

    debug_assert!(ref_ >= 0 && *(*ctx).vregs.offset(ref_ as isize) != 0 && !(*(*ctx).live_intervals.add(*(*ctx).vregs.offset(ref_ as isize) as usize)).is_null());
    offset = (**(*ctx).live_intervals.add(*(*ctx).vregs.offset(ref_ as isize) as usize)).stack_spill_pos;
    debug_assert!(offset != -1);
    if (**(*ctx).live_intervals.add(*(*ctx).vregs.offset(ref_ as isize) as usize)).flags as u32 & IR_LIVE_INTERVAL_SPILL_SPECIAL != 0 {
        debug_assert!((*ctx).spill_base != IR_REG_NONE as i32);
        *reg = (*ctx).spill_base as ir_reg;
        return offset;
    }
    *reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
    return ir_spill_pos_to_offset(ctx, offset);
}

/// ir_vreg_spill_slot (ir_emit_x86.h:4780-4795).
pub unsafe fn ir_vreg_spill_slot(ctx: *mut ir_ctx, v: ir_ref) -> ir_mem {
    let mut offset: i32;
    let base: ir_reg;

    debug_assert!(v > 0 && v <= (*ctx).vregs_count && !(*(*ctx).live_intervals.add(v as usize)).is_null());
    offset = (**(*ctx).live_intervals.add(v as usize)).stack_spill_pos;
    debug_assert!(offset != -1);
    if (**(*ctx).live_intervals.add(v as usize)).flags as u32 & IR_LIVE_INTERVAL_SPILL_SPECIAL != 0 {
        debug_assert!((*ctx).spill_base != IR_REG_NONE as i32);
        return ir_mem_bo((*ctx).spill_base as ir_reg, offset);
    }
    base = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
    offset = ir_spill_pos_to_offset(ctx, offset);
    return ir_mem_bo(base, offset);
}

/// ir_ref_spill_slot (ir_emit_x86.h:4797-4801).
pub unsafe fn ir_ref_spill_slot(ctx: *mut ir_ctx, ref_: ir_ref) -> ir_mem {
    debug_assert!(!ir_is_const_ref(ref_));
    return ir_vreg_spill_slot(ctx, *(*ctx).vregs.offset(ref_ as isize) as ir_ref);
}

/// ir_is_same_spill_slot (ir_emit_x86.h:4803-4807).
pub unsafe fn ir_is_same_spill_slot(ctx: *mut ir_ctx, ref_: ir_ref, mem: ir_mem) -> bool {
    let m: ir_mem = ir_ref_spill_slot(ctx, ref_);
    return ir_mem_val(m) == ir_mem_val(mem);
}

/// ir_var_spill_slot (ir_emit_x86.h:4809-4817).
pub unsafe fn ir_var_spill_slot(ctx: *mut ir_ctx, ref_: ir_ref) -> ir_mem {
    let var_insn: *mut ir_insn = (*ctx).ir_base.offset((ref_) as isize);
    let reg: ir_reg;

    debug_assert!((*var_insn).op == IR_VAR);
    reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
    return ir_mem_bo(reg, ir_spill_pos_to_offset(ctx, (*var_insn).op3));
}

/// ir_may_avoid_spill_load (ir_emit_x86.h:4819-4836).
pub unsafe fn ir_may_avoid_spill_load(ctx: *mut ir_ctx, ref_: ir_ref, use_: ir_ref) -> bool {
    let mut ival: *mut ir_live_interval;

    debug_assert!(*(*ctx).vregs.offset(ref_ as isize) != 0 && !(*(*ctx).live_intervals.add(*(*ctx).vregs.offset(ref_ as isize) as usize)).is_null());
    ival = *(*ctx).live_intervals.add(*(*ctx).vregs.offset(ref_ as isize) as usize);
    while !ival.is_null() {
        let mut use_pos: *mut ir_use_pos = (*ival).use_pos;
        while !use_pos.is_null() {
            if ir_live_pos_to_ref((*use_pos).pos) == use_ {
                return (*use_pos).next.is_null() || (*(*use_pos).next).op_num == 0;
            }
            use_pos = (*use_pos).next;
        }
        ival = (*ival).next;
    }
    return false;
}

/// ir_emit_mov_imm_int (ir_emit_x86.h:4838-4884).
pub unsafe fn ir_emit_mov_imm_int(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, val: i64) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    if ir_type_size[type_ as usize] == 8 {
        debug_assert!(core::mem::size_of::<*mut c_void>() == 8);
        if (val as u64) <= 0xffffffff {
            // mov Rd(reg), val as u32 as c_int // zero extended load
            dasm_put(Dst, 0, reg as c_int, val as u32 as c_int);
        } else if ir_is_signed_32bit_m(val) {
            // mov Rq(reg), val as i32 // sign extended load
            dasm_put(Dst, 6, reg as c_int, val as i32);
        } else if type_ == IR_ADDR as ir_type && (!(*ctx).code_buffer.is_null() && ir_is_signed_32bit_m(val.wrapping_sub((*(*ctx).code_buffer).start as isize as i64)) && ir_is_signed_32bit_m(val.wrapping_sub((*(*ctx).code_buffer).end as isize as i64))) {
            // lea Ra(reg), [&val]
            dasm_put(Dst, 13, reg as c_int, val as isize);
        } else {
            // mov64 Ra(reg), val
            dasm_put(Dst, 20, reg as c_int, val as u32 as c_int, (val >> 32) as u32 as c_int);
        }
    } else {
        // ASM_REG_IMM_OP mov, type, reg, val as i32 // sign extended load
            match ir_type_size[(type_ as usize) as usize] {
                1 => { dasm_put(Dst, 27, reg as c_int, val as i32 & 0xff); }
                2 => { dasm_put(Dst, 33, reg as c_int, val as i32 & 0xffff); }
                4 => { dasm_put(Dst, 0, reg as c_int, val as i32); }
                8 => { dasm_put(Dst, 6, reg as c_int, val as i32); }
                _ => { debug_assert!(false); dasm_put(Dst, 27, reg as c_int, val as i32 & 0xff); }
            }
    }
}

/// ir_emit_load_imm_int (ir_emit_x86.h:4886-4914).
pub unsafe fn ir_emit_load_imm_int(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, val: i64) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    debug_assert!(ir_is_type_int(type_ as u8));
    if val == 0 {
        // ASM_REG_REG_OP xor, type, reg, reg
            match ir_type_size[(type_ as usize) as usize] {
                1 => { dasm_put(Dst, 40, reg as c_int, reg as c_int); }
                2 => { dasm_put(Dst, 48, reg as c_int, reg as c_int); }
                4 => { dasm_put(Dst, 49, reg as c_int, reg as c_int); }
                8 => { dasm_put(Dst, 57, reg as c_int, reg as c_int); }
                _ => { debug_assert!(false); dasm_put(Dst, 40, reg as c_int, reg as c_int); }
            }
    } else {
        ir_emit_mov_imm_int(ctx, type_, reg, val);
    }
}

/// ir_emit_load_mem_int (ir_emit_x86.h:4916-5111).
pub unsafe fn ir_emit_load_mem_int(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, mem: ir_mem) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    // ASM_REG_MEM_OP mov, type, reg, mem
        {
            let offset: i32 = ir_mem_offset(mem);
            let base: i32 = ir_mem_base(mem) as i32;
            let index: i32 = ir_mem_index(mem) as i32;
            let scale: i32 = ir_mem_scale(mem);
        if index == IR_REG_NONE as i32 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 65, reg as c_int, offset); }
            2 => { dasm_put(Dst, 73, reg as c_int, offset); }
            4 => { dasm_put(Dst, 74, reg as c_int, offset); }
            8 => { dasm_put(Dst, 82, reg as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 65, reg as c_int, offset); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 90, reg as c_int, base as c_int, offset); }
            2 => { dasm_put(Dst, 100, reg as c_int, base as c_int, offset); }
            4 => { dasm_put(Dst, 101, reg as c_int, base as c_int, offset); }
            8 => { dasm_put(Dst, 111, reg as c_int, base as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 90, reg as c_int, base as c_int, offset); }
        }
                }
            } else if scale == 8 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 121, reg as c_int, index as c_int, offset); }
            2 => { dasm_put(Dst, 131, reg as c_int, index as c_int, offset); }
            4 => { dasm_put(Dst, 132, reg as c_int, index as c_int, offset); }
            8 => { dasm_put(Dst, 142, reg as c_int, index as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 121, reg as c_int, index as c_int, offset); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 152, reg as c_int, index as c_int, base as c_int, offset); }
            2 => { dasm_put(Dst, 165, reg as c_int, index as c_int, base as c_int, offset); }
            4 => { dasm_put(Dst, 166, reg as c_int, index as c_int, base as c_int, offset); }
            8 => { dasm_put(Dst, 179, reg as c_int, index as c_int, base as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 152, reg as c_int, index as c_int, base as c_int, offset); }
        }
                }
            } else if scale == 4 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 192, reg as c_int, index as c_int, offset); }
            2 => { dasm_put(Dst, 202, reg as c_int, index as c_int, offset); }
            4 => { dasm_put(Dst, 203, reg as c_int, index as c_int, offset); }
            8 => { dasm_put(Dst, 213, reg as c_int, index as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 192, reg as c_int, index as c_int, offset); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 223, reg as c_int, index as c_int, base as c_int, offset); }
            2 => { dasm_put(Dst, 236, reg as c_int, index as c_int, base as c_int, offset); }
            4 => { dasm_put(Dst, 237, reg as c_int, index as c_int, base as c_int, offset); }
            8 => { dasm_put(Dst, 250, reg as c_int, index as c_int, base as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 223, reg as c_int, index as c_int, base as c_int, offset); }
        }
                }
            } else if scale == 2 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 263, reg as c_int, index as c_int, offset); }
            2 => { dasm_put(Dst, 273, reg as c_int, index as c_int, offset); }
            4 => { dasm_put(Dst, 274, reg as c_int, index as c_int, offset); }
            8 => { dasm_put(Dst, 284, reg as c_int, index as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 263, reg as c_int, index as c_int, offset); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 294, reg as c_int, index as c_int, base as c_int, offset); }
            2 => { dasm_put(Dst, 307, reg as c_int, index as c_int, base as c_int, offset); }
            4 => { dasm_put(Dst, 308, reg as c_int, index as c_int, base as c_int, offset); }
            8 => { dasm_put(Dst, 321, reg as c_int, index as c_int, base as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 294, reg as c_int, index as c_int, base as c_int, offset); }
        }
                }
            } else {
                debug_assert!(scale == 1);
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 90, reg as c_int, index as c_int, offset); }
            2 => { dasm_put(Dst, 100, reg as c_int, index as c_int, offset); }
            4 => { dasm_put(Dst, 101, reg as c_int, index as c_int, offset); }
            8 => { dasm_put(Dst, 111, reg as c_int, index as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 90, reg as c_int, index as c_int, offset); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 334, reg as c_int, index as c_int, base as c_int, offset); }
            2 => { dasm_put(Dst, 347, reg as c_int, index as c_int, base as c_int, offset); }
            4 => { dasm_put(Dst, 348, reg as c_int, index as c_int, base as c_int, offset); }
            8 => { dasm_put(Dst, 361, reg as c_int, index as c_int, base as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 334, reg as c_int, index as c_int, base as c_int, offset); }
        }
                }
            }
        }
}

/// ir_emit_load_imm_fp (ir_emit_x86.h:5113-5160).
pub unsafe fn ir_emit_load_imm_fp(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, src: ir_ref) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let insn: *mut ir_insn = (*ctx).ir_base.offset((src) as isize);
    

    if type_ == IR_FLOAT as ir_type && (*insn).val().u32_ == 0 {
        if (*ctx).mflags & IR_X86_AVX != 0 {
            // vxorps xmm(reg-IR_REG_FP_FIRST), xmm(reg-IR_REG_FP_FIRST), xmm(reg-IR_REG_FP_FIRST)
            dasm_put(Dst, 374, (reg - IR_REG_FP_FIRST) as c_int, (reg - IR_REG_FP_FIRST) as c_int, (reg - IR_REG_FP_FIRST) as c_int);
        } else {
            // xorps xmm(reg-IR_REG_FP_FIRST), xmm(reg-IR_REG_FP_FIRST)
            dasm_put(Dst, 386, (reg - IR_REG_FP_FIRST) as c_int, (reg - IR_REG_FP_FIRST) as c_int);
        }
    } else if type_ == IR_DOUBLE as ir_type && (*insn).val().u64_ == 0 {
        if (*ctx).mflags & IR_X86_AVX != 0 {
            // vxorpd xmm(reg-IR_REG_FP_FIRST), xmm(reg-IR_REG_FP_FIRST), xmm(reg-IR_REG_FP_FIRST)
            dasm_put(Dst, 395, (reg - IR_REG_FP_FIRST) as c_int, (reg - IR_REG_FP_FIRST) as c_int, (reg - IR_REG_FP_FIRST) as c_int);
        } else {
            // xorpd xmm(reg-IR_REG_FP_FIRST), xmm(reg-IR_REG_FP_FIRST)
            dasm_put(Dst, 407, (reg - IR_REG_FP_FIRST) as c_int, (reg - IR_REG_FP_FIRST) as c_int);
        }
    } else {
        let label: i32 = ir_get_const_label(ctx, src);
        // ASM_FP_REG_TXT_OP movs, type, reg, [=>label]
            if (*ctx).mflags & IR_X86_AVX != 0 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 417, (reg - IR_REG_FP_FIRST) as c_int, label);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 426, (reg - IR_REG_FP_FIRST) as c_int, label);
            }
            } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 435, (reg - IR_REG_FP_FIRST) as c_int, label);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 445, (reg - IR_REG_FP_FIRST) as c_int, label);
            }
            }
    }
}

/// ir_emit_load_mem_fp (ir_emit_x86.h:5162-5348).
pub unsafe fn ir_emit_load_mem_fp(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, mem: ir_mem) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    // ASM_FP_REG_MEM_OP movs, type, reg, mem
        if (*ctx).mflags & IR_X86_AVX != 0 {
        {
            let offset: i32 = ir_mem_offset(mem);
            let base: i32 = ir_mem_base(mem) as i32;
            let index: i32 = ir_mem_index(mem) as i32;
            let scale: i32 = ir_mem_scale(mem);
        if index == IR_REG_NONE as i32 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 455, (reg - IR_REG_FP_FIRST) as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 465, (reg - IR_REG_FP_FIRST) as c_int, offset);
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 475, (reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 487, (reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
        }
                }
            } else if scale == 8 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 499, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 511, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 523, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 538, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        }
                }
            } else if scale == 4 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 553, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 565, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 577, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 592, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        }
                }
            } else if scale == 2 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 607, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 619, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 631, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 646, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        }
                }
            } else {
                debug_assert!(scale == 1);
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 475, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 487, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 661, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 676, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        }
                }
            }
        }
        } else {
        {
            let offset: i32 = ir_mem_offset(mem);
            let base: i32 = ir_mem_base(mem) as i32;
            let index: i32 = ir_mem_index(mem) as i32;
            let scale: i32 = ir_mem_scale(mem);
        if index == IR_REG_NONE as i32 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 691, (reg - IR_REG_FP_FIRST) as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 702, (reg - IR_REG_FP_FIRST) as c_int, offset);
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 713, (reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 726, (reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
        }
                }
            } else if scale == 8 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 739, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 752, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 765, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 781, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        }
                }
            } else if scale == 4 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 797, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 810, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 823, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 839, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        }
                }
            } else if scale == 2 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 855, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 868, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 881, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 897, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        }
                }
            } else {
                debug_assert!(scale == 1);
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 713, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 726, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 913, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 929, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
        }
                }
            }
        }
        }
}

/// ir_emit_load_mem (ir_emit_x86.h:5350-5357).
pub unsafe fn ir_emit_load_mem(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, mem: ir_mem) {
    if ir_is_type_int(type_ as u8) {
        ir_emit_load_mem_int(ctx, type_, reg, mem);
    } else {
        ir_emit_load_mem_fp(ctx, type_, reg, mem);
    }
}

/// ir_local_offset (ir_emit_x86.h:5359-5368).
pub unsafe fn ir_local_offset(ctx: *mut ir_ctx, insn: *mut ir_insn) -> i32 {
    if (*insn).op != IR_PARAM {
        debug_assert!((*insn).op == IR_VAR || (*insn).op == IR_ALLOCA || (*insn).op == IR_VADDR);
        return ir_spill_pos_to_offset(ctx, (*insn).op3);
    } else {
        debug_assert!(!(*ctx).value_params.is_null() && (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).align != 0);
        return ir_spill_pos_to_offset(ctx, (*(*ctx).value_params.offset(((*insn).op3 - 1) as isize)).offset);
    }
}

/// ir_load_local_addr (ir_emit_x86.h:5370-5393).
pub unsafe fn ir_load_local_addr(ctx: *mut ir_ctx, reg: ir_reg, src: ir_ref) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let base: ir_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
    let mut var_insn: *mut ir_insn;
    let offset: i32;

    debug_assert!(ir_rule(ctx, src) == IR_STATIC_ALLOCA);
    var_insn = (*ctx).ir_base.offset((src) as isize);
    if (*var_insn).op == IR_VADDR {
        var_insn = (*ctx).ir_base.offset(((*var_insn).op1) as isize);
    }
    offset = ir_local_offset(ctx, var_insn);
    if offset == 0 {
        // mov Ra(reg), Ra(base)
        dasm_put(Dst, 945, base as c_int, reg as c_int);
    } else {
        // lea Ra(reg), [Ra(base)+offset]
        dasm_put(Dst, 953, reg as c_int, base as c_int, offset);
    }
}

/// ir_resolve_label_syms (ir_emit_x86.h:5395-5408).
pub unsafe fn ir_resolve_label_syms(ctx: *mut ir_ctx) {
    let mut b: u32 = 1;

    while b <= (*ctx).cfg_blocks_count {
        let bb = (*ctx).cfg_blocks.add(b as usize);
        let insn: *mut ir_insn = (*ctx).ir_base.offset(((*bb).start) as isize);

        if (*insn).op == IR_BEGIN && (*insn).op2 != 0 {
            debug_assert!((*(*ctx).ir_base.offset(((*insn).op2) as isize)).op == IR_LABEL);
            (*(*ctx).ir_base.offset((*insn).op2 as isize)).op3 = b as ir_ref; // val.u32_hi
        }
        b += 1;
    }
}

/// ir_emit_load_label_addr (ir_emit_x86.h:5410-5427).
pub unsafe fn ir_emit_load_label_addr(ctx: *mut ir_ctx, reg: ir_reg, label: *mut ir_insn) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    if !(*data).resolved_label_syms {
        (*data).resolved_label_syms = true;
        ir_resolve_label_syms(ctx);
    }

    debug_assert!((*label).op == IR_LABEL);
    let mut b: i32 = (*label).op3; // val.u32_hi overlays op3

    b = ir_skip_empty_target_blocks(ctx, b as u32) as i32;
    // lea Ra(reg), aword [=>b]
    dasm_put(Dst, 963, reg as c_int, b);
}

/// ir_emit_load (ir_emit_x86.h:5429-5459).
pub unsafe fn ir_emit_load(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, src: ir_ref) {
    if ir_is_const_ref(src) {
        if ir_is_type_int(type_ as u8) {
            let insn: *mut ir_insn = (*ctx).ir_base.offset((src) as isize);

            if (*insn).op == IR_SYM || (*insn).op == IR_FUNC {
                let addr = ir_sym_val(ctx, insn);
                ir_emit_load_imm_int(ctx, type_, reg, addr as i64);
            } else if (*insn).op == IR_STR {
                let data = (*ctx).data as *mut ir_backend_data;
                let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
                let label: i32 = ir_get_const_label(ctx, src);

                // lea Ra(reg), aword [=>label]
                dasm_put(Dst, 963, reg as c_int, label);
            } else if (*insn).op == IR_LABEL {
                ir_emit_load_label_addr(ctx, reg, insn);
            } else {
                ir_emit_load_imm_int(ctx, type_, reg, (*insn).val().i64_);
            }
        } else {
            ir_emit_load_imm_fp(ctx, type_, reg, src);
        }
    } else if *(*ctx).vregs.offset(src as isize) != 0 {
        ir_emit_load_mem(ctx, type_, reg, ir_ref_spill_slot(ctx, src));
    } else {
        ir_load_local_addr(ctx, reg, src);
    }
}

/// ir_emit_store_mem_int (ir_emit_x86.h:5461-5656).
pub unsafe fn ir_emit_store_mem_int(ctx: *mut ir_ctx, type_: ir_type, mem: ir_mem, reg: ir_reg) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    // ASM_MEM_REG_OP mov, type, mem, reg
        {
            let offset: i32 = ir_mem_offset(mem);
            let base: i32 = ir_mem_base(mem) as i32;
            let index: i32 = ir_mem_index(mem) as i32;
            let scale: i32 = ir_mem_scale(mem);
        if index == IR_REG_NONE as i32 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 970, reg as c_int, offset); }
            2 => { dasm_put(Dst, 978, reg as c_int, offset); }
            4 => { dasm_put(Dst, 979, reg as c_int, offset); }
            8 => { dasm_put(Dst, 987, reg as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 970, reg as c_int, offset); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 995, reg as c_int, base as c_int, offset); }
            2 => { dasm_put(Dst, 1005, reg as c_int, base as c_int, offset); }
            4 => { dasm_put(Dst, 1006, reg as c_int, base as c_int, offset); }
            8 => { dasm_put(Dst, 1016, reg as c_int, base as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 995, reg as c_int, base as c_int, offset); }
        }
                }
            } else if scale == 8 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1026, reg as c_int, index as c_int, offset); }
            2 => { dasm_put(Dst, 1036, reg as c_int, index as c_int, offset); }
            4 => { dasm_put(Dst, 1037, reg as c_int, index as c_int, offset); }
            8 => { dasm_put(Dst, 1047, reg as c_int, index as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 1026, reg as c_int, index as c_int, offset); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1057, reg as c_int, index as c_int, base as c_int, offset); }
            2 => { dasm_put(Dst, 1070, reg as c_int, index as c_int, base as c_int, offset); }
            4 => { dasm_put(Dst, 1071, reg as c_int, index as c_int, base as c_int, offset); }
            8 => { dasm_put(Dst, 1084, reg as c_int, index as c_int, base as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 1057, reg as c_int, index as c_int, base as c_int, offset); }
        }
                }
            } else if scale == 4 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1097, reg as c_int, index as c_int, offset); }
            2 => { dasm_put(Dst, 1107, reg as c_int, index as c_int, offset); }
            4 => { dasm_put(Dst, 1108, reg as c_int, index as c_int, offset); }
            8 => { dasm_put(Dst, 1118, reg as c_int, index as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 1097, reg as c_int, index as c_int, offset); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1128, reg as c_int, index as c_int, base as c_int, offset); }
            2 => { dasm_put(Dst, 1141, reg as c_int, index as c_int, base as c_int, offset); }
            4 => { dasm_put(Dst, 1142, reg as c_int, index as c_int, base as c_int, offset); }
            8 => { dasm_put(Dst, 1155, reg as c_int, index as c_int, base as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 1128, reg as c_int, index as c_int, base as c_int, offset); }
        }
                }
            } else if scale == 2 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1168, reg as c_int, index as c_int, offset); }
            2 => { dasm_put(Dst, 1178, reg as c_int, index as c_int, offset); }
            4 => { dasm_put(Dst, 1179, reg as c_int, index as c_int, offset); }
            8 => { dasm_put(Dst, 1189, reg as c_int, index as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 1168, reg as c_int, index as c_int, offset); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1199, reg as c_int, index as c_int, base as c_int, offset); }
            2 => { dasm_put(Dst, 1212, reg as c_int, index as c_int, base as c_int, offset); }
            4 => { dasm_put(Dst, 1213, reg as c_int, index as c_int, base as c_int, offset); }
            8 => { dasm_put(Dst, 1226, reg as c_int, index as c_int, base as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 1199, reg as c_int, index as c_int, base as c_int, offset); }
        }
                }
            } else {
                debug_assert!(scale == 1);
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 995, reg as c_int, index as c_int, offset); }
            2 => { dasm_put(Dst, 1005, reg as c_int, index as c_int, offset); }
            4 => { dasm_put(Dst, 1006, reg as c_int, index as c_int, offset); }
            8 => { dasm_put(Dst, 1016, reg as c_int, index as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 995, reg as c_int, index as c_int, offset); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1239, reg as c_int, index as c_int, base as c_int, offset); }
            2 => { dasm_put(Dst, 1252, reg as c_int, index as c_int, base as c_int, offset); }
            4 => { dasm_put(Dst, 1253, reg as c_int, index as c_int, base as c_int, offset); }
            8 => { dasm_put(Dst, 1266, reg as c_int, index as c_int, base as c_int, offset); }
            _ => { debug_assert!(false); dasm_put(Dst, 1239, reg as c_int, index as c_int, base as c_int, offset); }
        }
                }
            }
        }
}

/// ir_emit_store_mem_fp (ir_emit_x86.h:5658-5833).
pub unsafe fn ir_emit_store_mem_fp(ctx: *mut ir_ctx, type_: ir_type, mem: ir_mem, reg: ir_reg) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    // ASM_FP_MEM_REG_OP movs, type, mem, reg
        {
            let offset: i32 = ir_mem_offset(mem);
            let base: i32 = ir_mem_base(mem) as i32;
            let index: i32 = ir_mem_index(mem) as i32;
            let scale: i32 = ir_mem_scale(mem);
        if index == IR_REG_NONE as i32 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1279, (reg - IR_REG_FP_FIRST) as c_int, offset);
            } else {
    dasm_put(Dst, 1290, (reg - IR_REG_FP_FIRST) as c_int, offset);
            }
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1301, (reg - IR_REG_FP_FIRST) as c_int, offset);
            } else {
    dasm_put(Dst, 1311, (reg - IR_REG_FP_FIRST) as c_int, offset);
            }
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1322, (reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
            } else {
    dasm_put(Dst, 1335, (reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
            }
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1348, (reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
            } else {
    dasm_put(Dst, 1360, (reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
            }
        }
                }
            } else if scale == 8 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1373, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
    dasm_put(Dst, 1386, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1399, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
    dasm_put(Dst, 1411, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1424, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
    dasm_put(Dst, 1440, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1456, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
    dasm_put(Dst, 1471, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
        }
                }
            } else if scale == 4 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1487, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
    dasm_put(Dst, 1500, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1513, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
    dasm_put(Dst, 1525, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1538, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
    dasm_put(Dst, 1554, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1570, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
    dasm_put(Dst, 1585, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
        }
                }
            } else if scale == 2 {
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1601, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
    dasm_put(Dst, 1614, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1627, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
    dasm_put(Dst, 1639, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1652, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
    dasm_put(Dst, 1668, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1684, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
    dasm_put(Dst, 1699, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
        }
                }
            } else {
                debug_assert!(scale == 1);
                if base == IR_REG_NONE as i32 {
        if type_ == IR_DOUBLE as ir_type {
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1322, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
    dasm_put(Dst, 1335, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1348, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
    dasm_put(Dst, 1360, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
        }
                } else {
        if type_ == IR_DOUBLE as ir_type {
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1715, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
    dasm_put(Dst, 1731, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
            if (*ctx).mflags & IR_X86_AVX != 0 {
    dasm_put(Dst, 1747, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
    dasm_put(Dst, 1762, (reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
        }
                }
            }
        }
}

/// ir_emit_store_mem_imm (ir_emit_x86.h:5835-6030).
pub unsafe fn ir_emit_store_mem_imm(ctx: *mut ir_ctx, type_: ir_type, mem: ir_mem, imm: i32) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    // ASM_MEM_IMM_OP mov, type, mem, imm
        {
            let offset: i32 = ir_mem_offset(mem);
            let base: i32 = ir_mem_base(mem) as i32;
            let index: i32 = ir_mem_index(mem) as i32;
            let scale: i32 = ir_mem_scale(mem);
        if index == IR_REG_NONE as i32 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1778, offset, imm & 0xff); }
            2 => { dasm_put(Dst, 1784, offset, imm & 0xffff); }
            4 => { dasm_put(Dst, 1791, offset, imm); }
            8 => { dasm_put(Dst, 1797, offset, imm); }
            _ => { debug_assert!(false); dasm_put(Dst, 1778, offset, imm & 0xff); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1804, base as c_int, offset, imm & 0xff); }
            2 => { dasm_put(Dst, 1813, base as c_int, offset, imm & 0xffff); }
            4 => { dasm_put(Dst, 1823, base as c_int, offset, imm); }
            8 => { dasm_put(Dst, 1832, base as c_int, offset, imm); }
            _ => { debug_assert!(false); dasm_put(Dst, 1804, base as c_int, offset, imm & 0xff); }
        }
                }
            } else if scale == 8 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1841, index as c_int, offset, imm & 0xff); }
            2 => { dasm_put(Dst, 1850, index as c_int, offset, imm & 0xffff); }
            4 => { dasm_put(Dst, 1860, index as c_int, offset, imm); }
            8 => { dasm_put(Dst, 1869, index as c_int, offset, imm); }
            _ => { debug_assert!(false); dasm_put(Dst, 1841, index as c_int, offset, imm & 0xff); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1878, index as c_int, base as c_int, offset, imm & 0xff); }
            2 => { dasm_put(Dst, 1890, index as c_int, base as c_int, offset, imm & 0xffff); }
            4 => { dasm_put(Dst, 1903, index as c_int, base as c_int, offset, imm); }
            8 => { dasm_put(Dst, 1915, index as c_int, base as c_int, offset, imm); }
            _ => { debug_assert!(false); dasm_put(Dst, 1878, index as c_int, base as c_int, offset, imm & 0xff); }
        }
                }
            } else if scale == 4 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1927, index as c_int, offset, imm & 0xff); }
            2 => { dasm_put(Dst, 1936, index as c_int, offset, imm & 0xffff); }
            4 => { dasm_put(Dst, 1946, index as c_int, offset, imm); }
            8 => { dasm_put(Dst, 1955, index as c_int, offset, imm); }
            _ => { debug_assert!(false); dasm_put(Dst, 1927, index as c_int, offset, imm & 0xff); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1964, index as c_int, base as c_int, offset, imm & 0xff); }
            2 => { dasm_put(Dst, 1976, index as c_int, base as c_int, offset, imm & 0xffff); }
            4 => { dasm_put(Dst, 1989, index as c_int, base as c_int, offset, imm); }
            8 => { dasm_put(Dst, 2001, index as c_int, base as c_int, offset, imm); }
            _ => { debug_assert!(false); dasm_put(Dst, 1964, index as c_int, base as c_int, offset, imm & 0xff); }
        }
                }
            } else if scale == 2 {
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 2013, index as c_int, offset, imm & 0xff); }
            2 => { dasm_put(Dst, 2022, index as c_int, offset, imm & 0xffff); }
            4 => { dasm_put(Dst, 2032, index as c_int, offset, imm); }
            8 => { dasm_put(Dst, 2041, index as c_int, offset, imm); }
            _ => { debug_assert!(false); dasm_put(Dst, 2013, index as c_int, offset, imm & 0xff); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 2050, index as c_int, base as c_int, offset, imm & 0xff); }
            2 => { dasm_put(Dst, 2062, index as c_int, base as c_int, offset, imm & 0xffff); }
            4 => { dasm_put(Dst, 2075, index as c_int, base as c_int, offset, imm); }
            8 => { dasm_put(Dst, 2087, index as c_int, base as c_int, offset, imm); }
            _ => { debug_assert!(false); dasm_put(Dst, 2050, index as c_int, base as c_int, offset, imm & 0xff); }
        }
                }
            } else {
                debug_assert!(scale == 1);
                if base == IR_REG_NONE as i32 {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 1804, index as c_int, offset, imm & 0xff); }
            2 => { dasm_put(Dst, 1813, index as c_int, offset, imm & 0xffff); }
            4 => { dasm_put(Dst, 1823, index as c_int, offset, imm); }
            8 => { dasm_put(Dst, 1832, index as c_int, offset, imm); }
            _ => { debug_assert!(false); dasm_put(Dst, 1804, index as c_int, offset, imm & 0xff); }
        }
                } else {
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 2099, index as c_int, base as c_int, offset, imm & 0xff); }
            2 => { dasm_put(Dst, 2111, index as c_int, base as c_int, offset, imm & 0xffff); }
            4 => { dasm_put(Dst, 2124, index as c_int, base as c_int, offset, imm); }
            8 => { dasm_put(Dst, 2136, index as c_int, base as c_int, offset, imm); }
            _ => { debug_assert!(false); dasm_put(Dst, 2099, index as c_int, base as c_int, offset, imm & 0xff); }
        }
                }
            }
        }
}

/// ir_emit_store_mem_int_const (ir_emit_x86.h:6032-6075).
pub unsafe fn ir_emit_store_mem_int_const(ctx: *mut ir_ctx, mut type_: ir_type, mem: ir_mem, src: ir_ref, mut tmp_reg: ir_reg, is_arg: bool) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let val_insn: *mut ir_insn = (*ctx).ir_base.offset((src) as isize);

    debug_assert!(ir_is_const_ref(src));
    if (*val_insn).op == IR_STR {
        let label: i32 = ir_get_const_label(ctx, src);

        debug_assert!(tmp_reg != IR_REG_NONE);
        // lea Ra(tmp_reg), aword [=>label]
dasm_put(Dst, 963, tmp_reg as c_int, label);
        ir_emit_store_mem_int(ctx, type_, mem, tmp_reg);
        // ASM_TMEM_TXT_OP mov, aword, mem, =>label
    } else if (*val_insn).op == IR_LABEL {
        debug_assert!(tmp_reg != IR_REG_NONE);
        tmp_reg = ir_reg_num(tmp_reg);
        ir_emit_load_label_addr(ctx, tmp_reg, val_insn);
        ir_emit_store_mem_int(ctx, type_, mem, tmp_reg);
    } else {
        let mut val: i64 = (*val_insn).val().i64_;

        if (*val_insn).op == IR_FUNC || (*val_insn).op == IR_SYM {
            val = ir_sym_val(ctx, val_insn) as i64;
        }

        if ir_type_size[((*val_insn).type_) as usize] <= 4 || ir_is_signed_32bit_m(val) {
            if is_arg && ir_type_size[type_ as usize] < 4 {
                type_ = IR_U32 as ir_type;
            }
            ir_emit_store_mem_imm(ctx, type_, mem, val as i32);
        } else {
            debug_assert!(tmp_reg != IR_REG_NONE);
            tmp_reg = ir_reg_num(tmp_reg);
            ir_emit_load_imm_int(ctx, type_, tmp_reg, val);
            ir_emit_store_mem_int(ctx, type_, mem, tmp_reg);
        }
    }
}

/// ir_emit_store_mem_fp_const (ir_emit_x86.h:6077-6093).
pub unsafe fn ir_emit_store_mem_fp_const(ctx: *mut ir_ctx, type_: ir_type, mem: ir_mem, src: ir_ref, tmp_reg: ir_reg, mut tmp_fp_reg: ir_reg) {
    let val = (*(*ctx).ir_base.offset(src as isize)).val();

    if type_ == IR_FLOAT as ir_type {
        ir_emit_store_mem_imm(ctx, IR_U32 as ir_type, mem, val.i32_);
    } else if core::mem::size_of::<*mut c_void>() == 8 && val.i64_ == 0 {
        ir_emit_store_mem_imm(ctx, IR_U64 as ir_type, mem, 0);
    } else if core::mem::size_of::<*mut c_void>() == 8 && tmp_reg != IR_REG_NONE {
        ir_emit_load_imm_int(ctx, IR_U64 as ir_type, tmp_reg, val.i64_);
        ir_emit_store_mem_int(ctx, IR_U64 as ir_type, mem, tmp_reg);
    } else {
        tmp_fp_reg = ir_reg_num(tmp_fp_reg);
        ir_emit_load(ctx, type_, tmp_fp_reg, src);
        ir_emit_store_mem_fp(ctx, IR_DOUBLE as ir_type, mem, tmp_fp_reg);
    }
}

/// ir_emit_store_mem (ir_emit_x86.h:6095-6102).
pub unsafe fn ir_emit_store_mem(ctx: *mut ir_ctx, type_: ir_type, mem: ir_mem, reg: ir_reg) {
    if ir_is_type_int(type_ as u8) {
        ir_emit_store_mem_int(ctx, type_, mem, reg);
    } else {
        ir_emit_store_mem_fp(ctx, type_, mem, reg);
    }
}

/// ir_emit_store (ir_emit_x86.h:6104-6108).
pub unsafe fn ir_emit_store(ctx: *mut ir_ctx, type_: ir_type, dst: ir_ref, reg: ir_reg) {
    debug_assert!(dst >= 0);
    ir_emit_store_mem(ctx, type_, ir_ref_spill_slot(ctx, dst), reg);
}

/// ir_emit_mov (ir_emit_x86.h:6110-6135).
pub unsafe fn ir_emit_mov(ctx: *mut ir_ctx, type_: ir_type, dst: ir_reg, src: ir_reg) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    // ASM_REG_REG_OP mov, type, dst, src
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 2148, src as c_int, dst as c_int); }
            2 => { dasm_put(Dst, 2156, src as c_int, dst as c_int); }
            4 => { dasm_put(Dst, 2157, src as c_int, dst as c_int); }
            8 => { dasm_put(Dst, 945, src as c_int, dst as c_int); }
            _ => { debug_assert!(false); dasm_put(Dst, 2148, src as c_int, dst as c_int); }
        }
}


/// ir_emit_swap (ir_emit_x86.h:6137-6160).
pub unsafe fn ir_emit_swap(ctx: *mut ir_ctx, type_: ir_type, dst: ir_reg, src: ir_reg) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    // ASM_REG_REG_OP xchg, type, dst, src
        match ir_type_size[(type_ as usize) as usize] {
            1 => { dasm_put(Dst, 2165, dst as c_int, src as c_int); }
            2 => { dasm_put(Dst, 2173, dst as c_int, src as c_int); }
            4 => { dasm_put(Dst, 2174, dst as c_int, src as c_int); }
            8 => { dasm_put(Dst, 2182, dst as c_int, src as c_int); }
            _ => { debug_assert!(false); dasm_put(Dst, 2165, dst as c_int, src as c_int); }
        }
}

/// ir_emit_mov_ext (ir_emit_x86.h:6162-6213).
pub unsafe fn ir_emit_mov_ext(ctx: *mut ir_ctx, type_: ir_type, dst: ir_reg, src: ir_reg) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    if ir_type_size[type_ as usize] > 2 {
        // ASM_REG_REG_OP mov, type, dst, src
            match ir_type_size[(type_ as usize) as usize] {
                1 => { dasm_put(Dst, 2148, src as c_int, dst as c_int); }
                2 => { dasm_put(Dst, 2156, src as c_int, dst as c_int); }
                4 => { dasm_put(Dst, 2157, src as c_int, dst as c_int); }
                8 => { dasm_put(Dst, 945, src as c_int, dst as c_int); }
                _ => { debug_assert!(false); dasm_put(Dst, 2148, src as c_int, dst as c_int); }
            }
    } else if ir_type_size[type_ as usize] == 2 {
        if ir_is_type_signed(type_ as u8) {
            if dst == IR_REG_RAX && src == IR_REG_RAX {
                // cwde
                dasm_put(Dst, 2190);
            } else {
                // movsx Rd(dst), Rw(src)
                dasm_put(Dst, 2192, dst as c_int, src as c_int);
            }
        } else {
            // movzx Rd(dst), Rw(src)
            dasm_put(Dst, 2201, dst as c_int, src as c_int);
        }
    } else /* if (ir_type_size[type_ as usize] == 1) */ {
        if ir_is_type_signed(type_ as u8) {
            // movsx Rd(dst), Rb(src)
            dasm_put(Dst, 2210, dst as c_int, src as c_int);
        } else {
            // movzx Rd(dst), Rb(src)
            dasm_put(Dst, 2219, dst as c_int, src as c_int);
        }
    }
}

/// ir_emit_fp_mov (ir_emit_x86.h:6215-6237).
pub unsafe fn ir_emit_fp_mov(ctx: *mut ir_ctx, type_: ir_type, dst: ir_reg, src: ir_reg) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    // ASM_FP_REG_REG_OP movap, type, dst, src
        if (*ctx).mflags & IR_X86_AVX != 0 {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 2228, (dst - IR_REG_FP_FIRST) as c_int, (src - IR_REG_FP_FIRST) as c_int);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 2238, (dst - IR_REG_FP_FIRST) as c_int, (src - IR_REG_FP_FIRST) as c_int);
        }
        } else {
        if type_ == IR_DOUBLE as ir_type {
    dasm_put(Dst, 2248, (dst - IR_REG_FP_FIRST) as c_int, (src - IR_REG_FP_FIRST) as c_int);
        } else {
            debug_assert!(type_ == IR_FLOAT as ir_type);
    dasm_put(Dst, 2249, (dst - IR_REG_FP_FIRST) as c_int, (src - IR_REG_FP_FIRST) as c_int);
        }
        }
}

/// ir_fuse_addr_const (ir_emit_x86.h:6239-6254).
pub unsafe fn ir_fuse_addr_const(ctx: *mut ir_ctx, ref_: ir_ref) -> ir_mem {
    let mem: ir_mem;
    let addr_insn: *mut ir_insn = (*ctx).ir_base.offset((ref_) as isize);

    debug_assert!(ir_is_const_ref(ref_));
    if ir_is_sym_const((*addr_insn).op) {
        let addr = ir_sym_val(ctx, addr_insn);
        debug_assert!(core::mem::size_of::<*mut c_void>() == 4 || ir_is_signed_32bit_m(addr as isize as i64));
        mem = ir_mem_o(addr as i32);
    } else {
        debug_assert!(core::mem::size_of::<*mut c_void>() == 4 || ir_is_signed_32bit_m((*addr_insn).val().i64_));
        mem = ir_mem_o((*addr_insn).val().i32_);
    }
    return mem;
}

/// ir_fuse_addr (ir_emit_x86.h:6256-6539).
pub unsafe fn ir_fuse_addr(ctx: *mut ir_ctx, root: ir_ref, ref_: ir_ref) -> ir_mem {
    let rule: u32 = *(*ctx).rules.offset(ref_ as isize);
    let insn: *mut ir_insn = (*ctx).ir_base.offset((ref_) as isize);
    let mut op1_insn: *mut ir_insn = core::ptr::null_mut();
    let mut op2_insn: *mut ir_insn = core::ptr::null_mut();
    let mut offset_insn: *mut ir_insn = core::ptr::null_mut();
        let base_reg_ref: ir_ref;
    let index_reg_ref: ir_ref;
    let mut base_reg: ir_reg = IR_REG_NONE;
    let mut index_reg: ir_reg;
    let mut offset: i32 = 0;
    let scale: i32;

    debug_assert!(((rule & IR_RULE_MASK) >= IR_LEA_FIRST && (rule & IR_RULE_MASK) <= IR_LEA_LAST) || rule == IR_STATIC_ALLOCA);
    match rule & IR_RULE_MASK {
        IR_LEA_OB => {
            offset_insn = insn;
            if ir_rule(ctx, (*insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
            } else {
                base_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            }
            index_reg_ref = IR_UNUSED;
            scale = 1;
            }
        IR_LEA_SI => {
            scale = (*(*ctx).ir_base.offset(((*insn).op2) as isize)).val().i32_;
            index_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            base_reg_ref = IR_UNUSED;
            offset_insn = core::ptr::null_mut();
            }
        IR_LEA_SIB => {
            index_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            base_reg_ref = index_reg_ref;
            scale = (*(*ctx).ir_base.offset(((*insn).op2) as isize)).val().i32_ - 1;
            offset_insn = core::ptr::null_mut();
            }
        IR_LEA_IB => {
            if ir_rule(ctx, (*insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
                index_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 2;
            } else if ir_rule(ctx, (*insn).op2) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*insn).op2) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
                index_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            } else {
                base_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1;
                index_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 2;
            }
            offset_insn = core::ptr::null_mut();
            scale = 1;
            }
        IR_LEA_OB_I => {
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            offset_insn = op1_insn;
            scale = 1;
            if ir_rule(ctx, (*insn).op2) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*insn).op2) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
                index_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            } else if ir_rule(ctx, (*op1_insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*op1_insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
                index_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 2;
            } else {
                base_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
                index_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 2;
            }
            }
        IR_LEA_I_OB => {
            op2_insn = (*ctx).ir_base.offset(((*insn).op2) as isize);
            offset_insn = op2_insn;
            scale = 1;
            if ir_rule(ctx, (*insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
                index_reg_ref = (*insn).op2 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            } else if ir_rule(ctx, (*op2_insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*op2_insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
                index_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            } else {
                base_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1;
                index_reg_ref = (*insn).op2 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            }
            }
        IR_LEA_SI_O => {
            index_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            scale = (*(*ctx).ir_base.offset(((*op1_insn).op2) as isize)).val().i32_;
            offset_insn = insn;
            base_reg_ref = IR_UNUSED;
            }
        IR_LEA_SIB_O => {
            index_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            base_reg_ref = index_reg_ref;
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            scale = (*(*ctx).ir_base.offset(((*op1_insn).op2) as isize)).val().i32_ - 1;
            offset_insn = insn;
            }
        IR_LEA_IB_O => {
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            offset_insn = insn;
            scale = 1;
            if ir_rule(ctx, (*op1_insn).op2) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*op1_insn).op2) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
                index_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            } else if ir_rule(ctx, (*op1_insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*op1_insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
                index_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 2;
            } else {
                base_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
                index_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 2;
            }
            }
        IR_LEA_OB_SI => {
            index_reg_ref = (*insn).op2 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            offset_insn = op1_insn;
            op2_insn = (*ctx).ir_base.offset(((*insn).op2) as isize);
            scale = (*(*ctx).ir_base.offset(((*op2_insn).op2) as isize)).val().i32_;
            if ir_rule(ctx, (*op1_insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*op1_insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
            } else {
                base_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            }
            }
        IR_LEA_SI_OB => {
            index_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            scale = (*(*ctx).ir_base.offset(((*op1_insn).op2) as isize)).val().i32_;
            op2_insn = (*ctx).ir_base.offset(((*insn).op2) as isize);
            offset_insn = op2_insn;
            if ir_rule(ctx, (*op2_insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*op2_insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
            } else {
                base_reg_ref = (*insn).op2 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            }
            }
        IR_LEA_B_SI => {
            if ir_rule(ctx, (*insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
            } else {
                base_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            }
            index_reg_ref = (*insn).op2 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            op2_insn = (*ctx).ir_base.offset(((*insn).op2) as isize);
            scale = (*(*ctx).ir_base.offset(((*op2_insn).op2) as isize)).val().i32_;
            offset_insn = core::ptr::null_mut();
            }
        IR_LEA_SI_B => {
            index_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            if ir_rule(ctx, (*insn).op2) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*insn).op2) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
            } else {
                base_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 2;
            }
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            scale = (*(*ctx).ir_base.offset(((*op1_insn).op2) as isize)).val().i32_;
            offset_insn = core::ptr::null_mut();
            }
        IR_LEA_B_SI_O => {
            offset_insn = insn;
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            if ir_rule(ctx, (*op1_insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*op1_insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
            } else {
                base_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            }
            index_reg_ref = (*op1_insn).op2 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            op2_insn = (*ctx).ir_base.offset(((*op1_insn).op2) as isize);
            scale = (*(*ctx).ir_base.offset(((*op2_insn).op2) as isize)).val().i32_;
            }
        IR_LEA_SI_B_O => {
            offset_insn = insn;
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            index_reg_ref = (*op1_insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            if ir_rule(ctx, (*op1_insn).op2) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*op1_insn).op2) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
            } else {
                base_reg_ref = (*insn).op1 * core::mem::size_of::<ir_ref>() as ir_ref + 2;
            }
            op1_insn = (*ctx).ir_base.offset(((*op1_insn).op1) as isize);
            scale = (*(*ctx).ir_base.offset(((*op1_insn).op2) as isize)).val().i32_;
            }
        IR_LEA_SYM_O => {
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            op2_insn = (*ctx).ir_base.offset(((*insn).op2) as isize);
            offset = (ir_sym_val(ctx, op1_insn) as isize).wrapping_add((*op2_insn).val().i64_ as isize) as i32;
            index_reg_ref = IR_UNUSED;
            base_reg_ref = index_reg_ref;
            scale = 1;
            offset_insn = core::ptr::null_mut();
            }
        IR_LEA_O_SYM => {
            op1_insn = (*ctx).ir_base.offset(((*insn).op1) as isize);
            op2_insn = (*ctx).ir_base.offset(((*insn).op2) as isize);
            offset = (ir_sym_val(ctx, op2_insn) as isize).wrapping_add((*op1_insn).val().i64_ as isize) as i32;
            index_reg_ref = IR_UNUSED;
            base_reg_ref = index_reg_ref;
            scale = 1;
            offset_insn = core::ptr::null_mut();
            }
        x if x == IR_ALLOCA as u32 => {
            offset = ir_local_offset(ctx, insn);
            base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
            index_reg_ref = IR_UNUSED;
            base_reg_ref = index_reg_ref;
            scale = 1;
            offset_insn = core::ptr::null_mut();
            }
        _ => {
            debug_assert!(false); // C default: IR_ASSERT(0), falls through to IR_LEA_OB
            offset_insn = insn;
            if ir_rule(ctx, (*insn).op1) == IR_STATIC_ALLOCA {
                offset = ir_local_offset(ctx, (*ctx).ir_base.offset(((*insn).op1) as isize));
                base_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
                base_reg_ref = IR_UNUSED;
            } else {
                base_reg_ref = ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1;
            }
            index_reg_ref = IR_UNUSED;
            scale = 1;
            }
    }

    if !offset_insn.is_null() {
        let addr_insn: *mut ir_insn = (*ctx).ir_base.offset(((*offset_insn).op2) as isize);

        if ir_is_sym_const((*addr_insn).op) {
            let addr = ir_sym_val(ctx, addr_insn);
            debug_assert!(core::mem::size_of::<*mut c_void>() != 8 || ir_is_signed_32bit_m(addr as isize as i64));
            offset = offset.wrapping_add(addr as isize as i32);
        } else {
            if (*offset_insn).op == IR_SUB {
                offset -= (*addr_insn).val().i32_;
            } else {
                offset += (*addr_insn).val().i32_;
            }
        }
    }

    if base_reg_ref != 0 {
        if *(*ctx).rules.offset((base_reg_ref / core::mem::size_of::<ir_ref>() as ir_ref) as isize) & IR_FUSED_REG != 0 {
            base_reg = ir_get_fused_reg(ctx, root, base_reg_ref);
        } else {
            base_reg = *((*ctx).regs as *const i8).offset((base_reg_ref) as isize);
        }
        debug_assert!(base_reg != IR_REG_NONE);
        if ir_reg_spilled(base_reg) {
            base_reg = ir_reg_num(base_reg);
            ir_emit_load(ctx, (*insn).type_ as ir_type, base_reg, *((*ctx).ir_base as *const ir_ref).offset((base_reg_ref) as isize));
        }
    }

    index_reg = IR_REG_NONE;
    if index_reg_ref != 0 {
        if base_reg_ref != 0
            && *((*ctx).ir_base as *const ir_ref).offset((index_reg_ref) as isize)
                == *((*ctx).ir_base as *const ir_ref).offset(base_reg_ref as isize) {
            index_reg = base_reg;
        } else {
            if *(*ctx).rules.offset((index_reg_ref / core::mem::size_of::<ir_ref>() as ir_ref) as isize) & IR_FUSED_REG != 0 {
                index_reg = ir_get_fused_reg(ctx, root, index_reg_ref);
            } else {
                index_reg = *((*ctx).regs as *const i8).offset((index_reg_ref) as isize);
            }
            debug_assert!(index_reg != IR_REG_NONE);
            if ir_reg_spilled(index_reg) {
                index_reg = ir_reg_num(index_reg);
                ir_emit_load(ctx, (*insn).type_ as ir_type, index_reg, *((*ctx).ir_base as *const ir_ref).offset((index_reg_ref) as isize));
            }
        }
    }

    return ir_mem_new(base_reg, offset, index_reg, scale);
}

/// ir_fuse_mem (ir_emit_x86.h:6541-6554).
pub unsafe fn ir_fuse_mem(ctx: *mut ir_ctx, root: ir_ref, _ref: ir_ref, mem_insn: *mut ir_insn, mut reg: ir_reg) -> ir_mem {
    if reg != IR_REG_NONE {
        if ir_reg_spilled(reg) {
            reg = ir_reg_num(reg);
            ir_emit_load(ctx, IR_ADDR as ir_type, reg, (*mem_insn).op2);
        }
        return ir_mem_b(reg);
    } else if ir_is_const_ref((*mem_insn).op2) {
        return ir_fuse_addr_const(ctx, (*mem_insn).op2);
    } else {
        return ir_fuse_addr(ctx, root, (*mem_insn).op2);
    }
}

/// ir_fuse_load (ir_emit_x86.h:6556-6569).
pub unsafe fn ir_fuse_load(ctx: *mut ir_ctx, root: ir_ref, ref_: ir_ref) -> ir_mem {
    let load_insn: *mut ir_insn = (*ctx).ir_base.offset((ref_) as isize);
    let reg: ir_reg;

    debug_assert!((*load_insn).op == IR_LOAD || (*load_insn).op == IR_LOAD_v || (*load_insn).op == IR_VLOAD || (*load_insn).op == IR_VLOAD_v);
    if *(*ctx).rules.offset((ref_) as isize) & IR_FUSED_REG != 0 {
        reg = ir_get_fused_reg(ctx, root, ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 2);
    } else {
        reg = (*(*ctx).regs.offset(ref_ as isize))[2];
    }
    return ir_fuse_mem(ctx, root, ref_, load_insn, reg);
}

/// ir_fuse_imm (ir_emit_x86.h:6571-6584).
pub unsafe fn ir_fuse_imm(ctx: *mut ir_ctx, ref_: ir_ref) -> i32 {
    let val_insn: *mut ir_insn = (*ctx).ir_base.offset((ref_) as isize);

    debug_assert!(ir_is_const_ref(ref_));
    if ir_is_sym_const((*val_insn).op) {
        let addr = ir_sym_val(ctx, val_insn);
        debug_assert!(ir_is_signed_32bit_m(addr as isize as i64));
        return addr as i32;
    } else {
        debug_assert!(ir_type_size[((*val_insn).type_) as usize] == 4 || ir_is_signed_32bit_m((*val_insn).val().i64_));
        return (*val_insn).val().i32_;
    }
}

/// ir_emit_load_ex (ir_emit_x86.h:6586-6623).
pub unsafe fn ir_emit_load_ex(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, src: ir_ref, root: ir_ref) {
    if ir_is_const_ref(src) {
        if ir_is_type_int(type_ as u8) {
            let insn: *mut ir_insn = (*ctx).ir_base.offset((src) as isize);

            if (*insn).op == IR_SYM || (*insn).op == IR_FUNC {
                let addr = ir_sym_val(ctx, insn);
                ir_emit_load_imm_int(ctx, type_, reg, addr as i64);
            } else if (*insn).op == IR_STR {
                let data = (*ctx).data as *mut ir_backend_data;
                let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
                let label: i32 = ir_get_const_label(ctx, src);

                // lea Ra(reg), aword [=>label]
                dasm_put(Dst, 963, reg as c_int, label);
            } else if (*insn).op == IR_LABEL {
                ir_emit_load_label_addr(ctx, reg, insn);
            } else {
                ir_emit_load_imm_int(ctx, type_, reg, (*insn).val().i64_);
            }
        } else {
            ir_emit_load_imm_fp(ctx, type_, reg, src);
        }
    } else if ir_rule(ctx, src) == IR_STATIC_ALLOCA {
        ir_load_local_addr(ctx, reg, src);
    } else {
        let mem: ir_mem;

        if ir_rule(ctx, src) & IR_FUSED != 0 {
            mem = ir_fuse_load(ctx, root, src);
        } else {
            mem = ir_ref_spill_slot(ctx, src);
        }
        ir_emit_load_mem(ctx, type_, reg, mem);
    }
}

/// ir_emit_prologue (ir_emit_x86.h:6625-6759).
pub unsafe fn ir_emit_prologue(ctx: *mut ir_ctx) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let mut offset: i32 = (*ctx).stack_frame_size + (*ctx).call_stack_size;

    if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
        // push Ra(IR_REG_RBP)
        // mov Ra(IR_REG_RBP), Ra(IR_REG_RSP)
        dasm_put(Dst, 2258, IR_REG_RBP as c_int, IR_REG_RSP as c_int, IR_REG_RBP as c_int);
    }
    if ((*ctx).used_preserved_regs as ir_regset & ir_regset_gp()) != 0 {
        
        let used_preserved_regs: ir_regset = (*ctx).used_preserved_regs as ir_regset & ir_regset_gp();

        for i in IR_REG_GP_FIRST..=IR_REG_GP_LAST {
            if ir_regset_in(used_preserved_regs, i as i32) {
                offset -= 8; // sizeof(void*)
                // push Ra(i)
                dasm_put(Dst, 2270, i as c_int);
            }
        }
    }
    if (*ctx).stack_frame_size + (*ctx).call_stack_size != 0 {
        if (*ctx).fixed_stack_red_zone != 0 {
            debug_assert!((*ctx).stack_frame_size + (*ctx).call_stack_size <= (*ctx).fixed_stack_red_zone);
        } else if offset != 0 {
            // sub Ra(IR_REG_RSP), offset
            dasm_put(Dst, 2275, IR_REG_RSP as c_int, offset);
        }
    }
    if ((*ctx).used_preserved_regs as ir_regset & ir_regset_fp()) != 0 {
        let fp: ir_reg;
        
        let used_preserved_regs: ir_regset = (*ctx).used_preserved_regs as ir_regset & ir_regset_fp();

        if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
            fp = IR_REG_FRAME_POINTER;
            offset -= (*ctx).stack_frame_size + (*ctx).call_stack_size;
        } else {
            fp = IR_REG_STACK_POINTER;
        }
        for i in IR_REG_FP_FIRST..=IR_REG_FP_LAST {
            if ir_regset_in(used_preserved_regs, i as i32) {
                offset -= 8; // sizeof(void*)
                if (*ctx).mflags & IR_X86_AVX != 0 {
                    // vmovsd qword [Ra(fp)+offset], xmm(i-IR_REG_FP_FIRST)
                    dasm_put(Dst, 1322, (i - IR_REG_FP_FIRST) as c_int, fp as c_int, offset);
                } else {
                    // movsd qword [Ra(fp)+offset], xmm(i-IR_REG_FP_FIRST)
                    dasm_put(Dst, 1335, (i - IR_REG_FP_FIRST) as c_int, fp as c_int, offset);
                }
            }
        }
    }
    if (*ctx).flags & IR_VARARG_FUNC != 0 && (*ctx).flags2 & IR_HAS_VA_START != 0 {
        let cc = (*((*ctx).data as *mut ir_backend_data)).ra_data.cc;

        if (*cc).shadow_store_size != 0 {
            let fp: ir_reg;
            let shadow_store: i32;
            let mut offset: i32 = 0;
            let mut n: i32 = 0;

            if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
                fp = IR_REG_FRAME_POINTER;
                shadow_store = 16; // sizeof(void*) * 2
            } else {
                fp = IR_REG_STACK_POINTER;
                shadow_store = (*ctx).stack_frame_size + (*ctx).call_stack_size + 8; // sizeof(void*)
            }

            while offset < (*cc).shadow_store_size as i32 && n < (*cc).int_param_regs_count as i32 {
                // mov [Ra(fp)+shadow_store+offset], Ra(*(*cc).int_param_regs.offset(n as isize))
                dasm_put(Dst, 1016, *(*cc).int_param_regs.offset(n as isize) as c_int, fp as c_int, shadow_store+offset);
                n += 1;
                offset += 8;
            }
        }

        if (*cc).sysv_varargs() {
            debug_assert!(core::mem::size_of::<*mut c_void>() == 8);
            
            let fp: ir_reg;
            let mut offset: i32;

            if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
                fp = IR_REG_FRAME_POINTER;

                offset = -((*ctx).stack_frame_size - (*ctx).locals_area_size as i32);
            } else {
                fp = IR_REG_STACK_POINTER;
                offset = (*ctx).locals_area_size as i32 + (*ctx).call_stack_size;
            }

            if (*ctx).flags2 & (IR_HAS_VA_ARG_GP | IR_HAS_VA_COPY) != 0 && (*ctx).gp_reg_params < (*cc).int_param_regs_count as u32 {
                /* skip named args */
                offset += 8 * (*ctx).gp_reg_params as i32; // sizeof(void*) * gp_reg_params
                for i in (*ctx).gp_reg_params as i32..(*cc).int_param_regs_count as i32 {
                    // mov qword [Ra(fp)+offset], Rq(*(*cc).int_param_regs.offset(i as isize))
                    dasm_put(Dst, 1016, *(*cc).int_param_regs.offset(i as isize) as c_int, fp as c_int, offset);
                    offset += 8;
                }
            }
            if (*ctx).flags2 & (IR_HAS_VA_ARG_FP | IR_HAS_VA_COPY) != 0 && (*ctx).fp_reg_params < (*cc).fp_param_regs_count as u32 {
                // test al, al
                // je  >1
                dasm_put(Dst, 2282);
                /* skip named args */
                offset += 16 * (*ctx).fp_reg_params as i32;
                for i in (*ctx).fp_reg_params as i32..(*cc).fp_param_regs_count as i32 {
                    // movaps [Ra(fp)+offset], xmm(*(*cc).fp_param_regs.offset(i as isize) - IR_REG_FP_FIRST) as c_int
                    dasm_put(Dst, 2289, (*(*cc).fp_param_regs.offset(i as isize) - IR_REG_FP_FIRST) as c_int, fp as c_int, offset);
                    offset += 16;
                }
                //1:
                dasm_put(Dst, 2300);
            }
        }
    }
}

/// ir_emit_epilogue (ir_emit_x86.h:6761-6855).
pub unsafe fn ir_emit_epilogue(ctx: *mut ir_ctx) {
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    if ((*ctx).used_preserved_regs as ir_regset & ir_regset_fp()) != 0 {
        
        let mut offset: i32;
        let mut fp: ir_reg = if (*ctx).flags & IR_USE_FRAME_POINTER != 0 { IR_REG_FRAME_POINTER } else { IR_REG_STACK_POINTER };
        let used_preserved_regs: ir_regset = (*ctx).used_preserved_regs as ir_regset;

        if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
            fp = IR_REG_FRAME_POINTER;
            offset = 0;
        } else {
            fp = IR_REG_STACK_POINTER;
            offset = (*ctx).stack_frame_size + (*ctx).call_stack_size;
        }
        for i in 0..IR_REG_NUM {
            if ir_regset_in(used_preserved_regs, i as i32) {
                if i < IR_REG_FP_FIRST {
                    offset -= 8; // sizeof(void*)
                } else {
                    offset -= 8; // sizeof(void*)
                    if (*ctx).mflags & IR_X86_AVX != 0 {
                        // vmovsd xmm(i-IR_REG_FP_FIRST), qword [Ra(fp)+offset]
                        dasm_put(Dst, 475, (i - IR_REG_FP_FIRST) as c_int, fp as c_int, offset);
                    } else {
                        // movsd xmm(i-IR_REG_FP_FIRST), qword [Ra(fp)+offset]
                        dasm_put(Dst, 713, (i - IR_REG_FP_FIRST) as c_int, fp as c_int, offset);
                    }
                }
            }
        }
    }

    if ((*ctx).used_preserved_regs as ir_regset & ir_regset_gp()) != 0 {
        
        let used_preserved_regs: ir_regset = (*ctx).used_preserved_regs as ir_regset & ir_regset_gp();
        let mut offset: i32;

        if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
            offset = 0;
        } else {
            offset = (*ctx).stack_frame_size + (*ctx).call_stack_size;
        }
        if ((*ctx).used_preserved_regs as ir_regset & ir_regset_gp()) != 0 {
            
            let used_preserved_regs: ir_regset = (*ctx).used_preserved_regs as ir_regset & ir_regset_gp();

            for i in (IR_REG_GP_FIRST..=IR_REG_GP_LAST).rev() {
                if ir_regset_in(used_preserved_regs, i as i32) {
                    offset -= 8; // sizeof(void*)
                }
            }
        }
        if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
            // lea Ra(IR_REG_RSP), [Ra(IR_REG_RBP)+offset]
            dasm_put(Dst, 953, IR_REG_RSP as c_int, IR_REG_RBP as c_int, offset);
        } else if offset != 0 {
            // add Ra(IR_REG_RSP), offset
            dasm_put(Dst, 2303, IR_REG_RSP as c_int, offset);
        }
        for i in (IR_REG_GP_FIRST..=IR_REG_GP_LAST).rev() {
            if ir_regset_in(used_preserved_regs, i as i32) {
                // pop Ra(i)
                dasm_put(Dst, 2310, i as c_int);
            }
        }
        if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
            // pop Ra(IR_REG_RBP)
            dasm_put(Dst, 2310, IR_REG_RBP as c_int);
        }
    } else if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
        // mov Ra(IR_REG_RSP), Ra(IR_REG_RBP)
        // pop Ra(IR_REG_RBP)
        dasm_put(Dst, 2315, IR_REG_RBP as c_int, IR_REG_RSP as c_int, IR_REG_RBP as c_int);
    } else if (*ctx).stack_frame_size + (*ctx).call_stack_size != 0 {
        if (*ctx).fixed_stack_red_zone != 0 {
            debug_assert!((*ctx).stack_frame_size + (*ctx).call_stack_size <= (*ctx).fixed_stack_red_zone);
        } else {
            // add Ra(IR_REG_RSP), (*ctx).stack_frame_size + (*ctx).call_stack_size
            dasm_put(Dst, 2303, IR_REG_RSP as c_int, (*ctx).stack_frame_size + (*ctx).call_stack_size);
        }
    }
}

// ---- Stage 8b per-op emit, chunk 1 (round 570):
// ir_emit_x86.h:6856-8701. The generated
// switch(insn->op) / switch(ir_type_size[type])
// shapes keep their form as match arms; a C
// default that only asserts and falls through
// into the first case maps to a `_` arm with
// debug_assert!(false) plus that first case body.
/// ir_emit_binop_int (ir_emit_x86.h:6856-8283).
pub unsafe fn ir_emit_binop_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let op2: ir_ref = (*insn).op2;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];

    debug_assert!(def_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if def_reg != op1_reg {
        if op1_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, def_reg, op1_reg);
        } else {
            ir_emit_load(ctx, type_, def_reg, op1);
        }
        if op1 == op2 {
            op2_reg = def_reg;
        }
    }

    if op2_reg != IR_REG_NONE {
        if ir_reg_spilled(op2_reg) {
            op2_reg = ir_reg_num(op2_reg);
            if op1 != op2 {
                ir_emit_load(ctx, type_, op2_reg, op2);
            }
        }
        match (*insn).op {
            IR_ADD | IR_ADD_OV => {
                // ASM_REG_REG_OP add, type, def_reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2327, op2_reg as c_int, def_reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 2335, op2_reg as c_int, def_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2336, op2_reg as c_int, def_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2344, op2_reg as c_int, def_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2327, op2_reg as c_int, def_reg as c_int);
                        }
                    }
            }
            IR_SUB | IR_SUB_OV => {
                // ASM_REG_REG_OP sub, type, def_reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2352, op2_reg as c_int, def_reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 2360, op2_reg as c_int, def_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2361, op2_reg as c_int, def_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2369, op2_reg as c_int, def_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2352, op2_reg as c_int, def_reg as c_int);
                        }
                    }
            }
            IR_MUL | IR_MUL_OV => {
                // ASM_REG_REG_MUL imul, type, def_reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 2377, def_reg as c_int, op2_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2378, def_reg as c_int, op2_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2387, def_reg as c_int, op2_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2377, def_reg as c_int, op2_reg as c_int);
                        }
                    }
            }
            IR_OR => {
                // ASM_REG_REG_OP or, type, def_reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2396, op2_reg as c_int, def_reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 2404, op2_reg as c_int, def_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2405, op2_reg as c_int, def_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2413, op2_reg as c_int, def_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2396, op2_reg as c_int, def_reg as c_int);
                        }
                    }
            }
            IR_AND => {
                // ASM_REG_REG_OP and, type, def_reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2421, op2_reg as c_int, def_reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 2429, op2_reg as c_int, def_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2430, op2_reg as c_int, def_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2438, op2_reg as c_int, def_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2421, op2_reg as c_int, def_reg as c_int);
                        }
                    }
            }
            IR_XOR => {
                // ASM_REG_REG_OP xor, type, def_reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 40, op2_reg as c_int, def_reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 48, op2_reg as c_int, def_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 49, op2_reg as c_int, def_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 57, op2_reg as c_int, def_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 40, op2_reg as c_int, def_reg as c_int);
                        }
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_REG_REG_OP add, type, def_reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2327, op2_reg as c_int, def_reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 2335, op2_reg as c_int, def_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2336, op2_reg as c_int, def_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2344, op2_reg as c_int, def_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2327, op2_reg as c_int, def_reg as c_int);
                        }
                    }
            }
        }
    } else if ir_is_const_ref(op2) {
        let val: i32 = ir_fuse_imm(ctx, op2);

        match (*insn).op {
            IR_ADD | IR_ADD_OV => {
                // ASM_REG_IMM_OP add, type, def_reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2446, def_reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2453, def_reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2461, def_reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2303, def_reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2446, def_reg as c_int, val & 0xff);
                        }
                    }
            }
            IR_SUB | IR_SUB_OV => {
                // ASM_REG_IMM_OP sub, type, def_reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2468, def_reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2475, def_reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2483, def_reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2275, def_reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2468, def_reg as c_int, val & 0xff);
                        }
                    }
            }
            IR_MUL | IR_MUL_OV => {
                // ASM_REG_IMM_MUL imul, type, def_reg, val
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 2490, def_reg as c_int, def_reg as c_int, val);
                        }
                        4 => {
                dasm_put(Dst, 2500, def_reg as c_int, def_reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2509, def_reg as c_int, def_reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2490, def_reg as c_int, def_reg as c_int, val);
                        }
                    }
            }
            IR_OR => {
                // ASM_REG_IMM_OP or, type, def_reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2518, def_reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2525, def_reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2533, def_reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2540, def_reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2518, def_reg as c_int, val & 0xff);
                        }
                    }
            }
            IR_AND => {
                // ASM_REG_IMM_OP and, type, def_reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2547, def_reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2554, def_reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2562, def_reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2569, def_reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2547, def_reg as c_int, val & 0xff);
                        }
                    }
            }
            IR_XOR => {
                // ASM_REG_IMM_OP xor, type, def_reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2576, def_reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2584, def_reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2593, def_reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2601, def_reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2576, def_reg as c_int, val & 0xff);
                        }
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_REG_IMM_OP add, type, def_reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2446, def_reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2453, def_reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2461, def_reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2303, def_reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2446, def_reg as c_int, val & 0xff);
                        }
                    }
            }
        }
    } else {
        let mem: ir_mem;

        if ir_rule(ctx, op2) & IR_FUSED != 0 {
            mem = ir_fuse_load(ctx, def, op2);
        } else {
            mem = ir_ref_spill_slot(ctx, op2);
        }
        match (*insn).op {
            IR_ADD | IR_ADD_OV => {
                // ASM_REG_MEM_OP add, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2609, def_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2617, def_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2618, def_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2626, def_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2609, def_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2634, def_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2644, def_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2645, def_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2655, def_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2634, def_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2665, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2675, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2676, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2686, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2665, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2696, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2709, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2710, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2723, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2696, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2736, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2746, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2747, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2757, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2736, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2767, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2780, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2781, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2794, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2767, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2807, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2817, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2818, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2828, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2807, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2838, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2851, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2852, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2865, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2838, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2634, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2644, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2645, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2655, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2634, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2878, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2891, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2892, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2905, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2878, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            IR_SUB | IR_SUB_OV => {
                // ASM_REG_MEM_OP sub, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2918, def_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2926, def_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2927, def_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2935, def_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2918, def_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2943, def_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2953, def_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2954, def_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2964, def_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2943, def_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2974, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2984, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2985, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2995, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2974, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3005, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3018, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3019, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3032, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3005, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3045, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3055, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3056, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3066, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3045, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3076, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3089, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3090, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3103, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3076, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3116, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3126, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3127, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3137, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3116, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3147, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3160, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3161, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3174, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3147, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2943, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2953, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2954, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2964, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2943, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3187, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3200, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3201, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3214, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3187, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            IR_MUL | IR_MUL_OV => {
                // ASM_REG_MEM_MUL imul, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 3227, def_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3228, def_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3237, def_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3227, def_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 3246, def_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3247, def_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3258, def_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3246, def_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 3269, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3270, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3281, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3269, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 3292, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3293, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3307, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3292, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 3321, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3322, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3333, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3321, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 3344, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3345, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3359, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3344, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 3373, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3374, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3385, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3373, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 3396, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3397, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3411, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3396, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 3246, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3247, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3258, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3246, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        2 => {
                dasm_put(Dst, 3425, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3426, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3440, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3425, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            IR_OR => {
                // ASM_REG_MEM_OP or, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3454, def_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3462, def_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3463, def_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3471, def_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3454, def_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3479, def_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3489, def_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3490, def_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3500, def_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3479, def_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3510, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3520, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3521, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3531, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3510, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3541, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3554, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3555, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3568, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3541, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3581, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3591, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3592, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3602, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3581, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3612, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3625, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3626, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3639, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3612, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3652, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3662, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3663, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3673, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3652, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3683, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3696, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3697, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3710, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3683, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3479, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3489, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3490, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3500, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3479, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3723, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3736, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3737, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3750, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3723, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            IR_AND => {
                // ASM_REG_MEM_OP and, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3763, def_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3771, def_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3772, def_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3780, def_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3763, def_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3788, def_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3798, def_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3799, def_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3809, def_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3788, def_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3819, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3829, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3830, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3840, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3819, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3850, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3863, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3864, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3877, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3850, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3890, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3900, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3901, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3911, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3890, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3921, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3934, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3935, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3948, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3921, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3961, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3971, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3972, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3982, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3961, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3992, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4005, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4006, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4019, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3992, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 3788, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 3798, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 3799, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 3809, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 3788, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4032, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4045, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4046, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4059, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4032, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            IR_XOR => {
                // ASM_REG_MEM_OP xor, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4072, def_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4080, def_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4081, def_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4089, def_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4072, def_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4097, def_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4107, def_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4108, def_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4118, def_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4097, def_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4128, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4138, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4139, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4149, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4128, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4159, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4172, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4173, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4186, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4159, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4199, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4209, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4210, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4220, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4199, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4230, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4243, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4244, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4257, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4230, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4270, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4280, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4281, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4291, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4270, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4301, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4314, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4315, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4328, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4301, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4097, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4107, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4108, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4118, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4097, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4341, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 4354, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 4355, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 4368, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4341, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_REG_MEM_OP add, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2609, def_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2617, def_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2618, def_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2626, def_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2609, def_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2634, def_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2644, def_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2645, def_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2655, def_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2634, def_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2665, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2675, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2676, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2686, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2665, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2696, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2709, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2710, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2723, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2696, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2736, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2746, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2747, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2757, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2736, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2767, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2780, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2781, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2794, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2767, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2807, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2817, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2818, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2828, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2807, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2838, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2851, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2852, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2865, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2838, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2634, def_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2644, def_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2645, def_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2655, def_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2634, def_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2878, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 2891, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 2892, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 2905, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2878, def_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
        }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_imul3 (ir_emit_x86.h:8285-8497).
pub unsafe fn ir_emit_imul3(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let op2: ir_ref = (*insn).op2;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let val: i32 = ir_fuse_imm(ctx, op2);

    debug_assert!(def_reg != IR_REG_NONE);
    debug_assert!(!ir_is_const_ref(op1));

    if op1_reg != IR_REG_NONE {
        if ir_reg_spilled(op1_reg) {
            op1_reg = ir_reg_num(op1_reg);
            ir_emit_load(ctx, type_, op1_reg, op1);
        }
        match ir_type_size[type_ as usize] {
            2 => {
                // imul Rw(def_reg), Rw(op1_reg), val
                dasm_put(Dst, 2490, def_reg as c_int, op1_reg as c_int, val);
            }
            4 => {
                // imul Rd(def_reg), Rd(op1_reg), val
                dasm_put(Dst, 2500, def_reg as c_int, op1_reg as c_int, val);
            }
            8 => {
//             imul Rq(def_reg), Rq(op1_reg), val
dasm_put(Dst, 2509, def_reg as c_int, op1_reg as c_int, val);
            }
            _ => {
                debug_assert!(false);
                // imul Rw(def_reg), Rw(op1_reg), val
                dasm_put(Dst, 2490, def_reg as c_int, op1_reg as c_int, val);
            }
        }
    } else {
        let mem: ir_mem;

        if ir_rule(ctx, op1) & IR_FUSED != 0 {
            mem = ir_fuse_load(ctx, def, op1);
        } else {
            mem = ir_ref_spill_slot(ctx, op1);
        }
        // ASM_REG_MEM_TXT_MUL imul, type, def_reg, mem, val
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                2 => {
        dasm_put(Dst, 4381, def_reg as c_int, offset, val);
                }
                4 => {
        dasm_put(Dst, 4392, def_reg as c_int, offset, val);
                }
                8 => {
        dasm_put(Dst, 4402, def_reg as c_int, offset, val);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 4381, def_reg as c_int, offset, val);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                2 => {
        dasm_put(Dst, 4412, def_reg as c_int, base as c_int, offset, val);
                }
                4 => {
        dasm_put(Dst, 4424, def_reg as c_int, base as c_int, offset, val);
                }
                8 => {
        dasm_put(Dst, 4435, def_reg as c_int, base as c_int, offset, val);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 4412, def_reg as c_int, base as c_int, offset, val);
                }
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                2 => {
        dasm_put(Dst, 4446, def_reg as c_int, index as c_int, offset, val);
                }
                4 => {
        dasm_put(Dst, 4459, def_reg as c_int, index as c_int, offset, val);
                }
                8 => {
        dasm_put(Dst, 4471, def_reg as c_int, index as c_int, offset, val);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 4446, def_reg as c_int, index as c_int, offset, val);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                2 => {
        dasm_put(Dst, 4483, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                4 => {
        dasm_put(Dst, 4498, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                8 => {
        dasm_put(Dst, 4512, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 4483, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                2 => {
        dasm_put(Dst, 4526, def_reg as c_int, index as c_int, offset, val);
                }
                4 => {
        dasm_put(Dst, 4539, def_reg as c_int, index as c_int, offset, val);
                }
                8 => {
        dasm_put(Dst, 4551, def_reg as c_int, index as c_int, offset, val);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 4526, def_reg as c_int, index as c_int, offset, val);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                2 => {
        dasm_put(Dst, 4563, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                4 => {
        dasm_put(Dst, 4578, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                8 => {
        dasm_put(Dst, 4592, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 4563, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                2 => {
        dasm_put(Dst, 4606, def_reg as c_int, index as c_int, offset, val);
                }
                4 => {
        dasm_put(Dst, 4619, def_reg as c_int, index as c_int, offset, val);
                }
                8 => {
        dasm_put(Dst, 4631, def_reg as c_int, index as c_int, offset, val);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 4606, def_reg as c_int, index as c_int, offset, val);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                2 => {
        dasm_put(Dst, 4643, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                4 => {
        dasm_put(Dst, 4658, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                8 => {
        dasm_put(Dst, 4672, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 4643, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                2 => {
        dasm_put(Dst, 4412, def_reg as c_int, index as c_int, offset, val);
                }
                4 => {
        dasm_put(Dst, 4424, def_reg as c_int, index as c_int, offset, val);
                }
                8 => {
        dasm_put(Dst, 4435, def_reg as c_int, index as c_int, offset, val);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 4412, def_reg as c_int, index as c_int, offset, val);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                2 => {
        dasm_put(Dst, 4686, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                4 => {
        dasm_put(Dst, 4701, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                8 => {
        dasm_put(Dst, 4715, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 4686, def_reg as c_int, index as c_int, base as c_int, offset, val);
                }
            }
                    }
                }
            }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_min_max_int (ir_emit_x86.h:8499-8631).
pub unsafe fn ir_emit_min_max_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let op2: ir_ref = (*insn).op2;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];

    debug_assert!(def_reg != IR_REG_NONE && op2_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if def_reg != op1_reg {
        if op1_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, def_reg, op1_reg);
        } else {
            ir_emit_load(ctx, type_, def_reg, op1);
        }
    }

    if ir_reg_spilled(op2_reg) {
        op2_reg = ir_reg_num(op2_reg);
        if op1 != op2 {
            ir_emit_load(ctx, type_, op2_reg, op2);
        }
    }

    if op1 == op2 {
        return;
    }

    // ASM_REG_REG_OP cmp, type, def_reg, op2_reg
        match ir_type_size[type_ as usize] {
            1 => {
    dasm_put(Dst, 4729, op2_reg as c_int, def_reg as c_int);
            }
            2 => {
    dasm_put(Dst, 4737, op2_reg as c_int, def_reg as c_int);
            }
            4 => {
    dasm_put(Dst, 4738, op2_reg as c_int, def_reg as c_int);
            }
            8 => {
    dasm_put(Dst, 4746, op2_reg as c_int, def_reg as c_int);
            }
            _ => {
                debug_assert!(false);
    dasm_put(Dst, 4729, op2_reg as c_int, def_reg as c_int);
            }
        }
    if (*insn).op == IR_MIN {
        if ir_is_type_signed(type_ as u8) {
            // ASM_REG_REG_OP2 cmovg, type, def_reg, op2_reg
                match ir_type_size[type_ as usize] {
                    1 | 2 => {
            dasm_put(Dst, 4754, def_reg as c_int, op2_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 4755, def_reg as c_int, op2_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 4764, def_reg as c_int, op2_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 4754, def_reg as c_int, op2_reg as c_int);
                    }
                }
        } else {
            // ASM_REG_REG_OP2 cmova, type, def_reg, op2_reg
                match ir_type_size[type_ as usize] {
                    1 | 2 => {
            dasm_put(Dst, 4773, def_reg as c_int, op2_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 4774, def_reg as c_int, op2_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 4783, def_reg as c_int, op2_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 4773, def_reg as c_int, op2_reg as c_int);
                    }
                }
        }
    } else {
        debug_assert!((*insn).op == IR_MAX);
        if ir_is_type_signed(type_ as u8) {
            // ASM_REG_REG_OP2 cmovl, type, def_reg, op2_reg
                match ir_type_size[type_ as usize] {
                    1 | 2 => {
            dasm_put(Dst, 4792, def_reg as c_int, op2_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 4793, def_reg as c_int, op2_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 4802, def_reg as c_int, op2_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 4792, def_reg as c_int, op2_reg as c_int);
                    }
                }
        } else {
            // ASM_REG_REG_OP2 cmovb, type, def_reg, op2_reg
                match ir_type_size[type_ as usize] {
                    1 | 2 => {
            dasm_put(Dst, 4811, def_reg as c_int, op2_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 4812, def_reg as c_int, op2_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 4821, def_reg as c_int, op2_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 4811, def_reg as c_int, op2_reg as c_int);
                    }
                }
        }
    }

    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_overflow (ir_emit_x86.h:8633-8654).
pub unsafe fn ir_emit_overflow(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let type_: ir_type = (*(*ctx).ir_base.offset((*insn).op1 as isize)).type_ as ir_type;

    debug_assert!(def_reg != IR_REG_NONE);
    debug_assert!(ir_is_type_int(type_ as u8));
    if ir_is_type_signed(type_ as u8) {
        // seto Rb(def_reg)
        dasm_put(Dst, 4830, def_reg as c_int);
    } else {
        // setc Rb(def_reg)
        dasm_put(Dst, 4837, def_reg as c_int);
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, (*insn).type_ as ir_type, def, def_reg);
    }
}

/// ir_emit_overflow_and_branch (ir_emit_x86.h:8656-8701).
pub unsafe fn ir_emit_overflow_and_branch(ctx: *mut ir_ctx, b: u32, _def: ir_ref, insn: *mut ir_insn, next_block: u32)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let overflow_insn: *mut ir_insn = (*ctx).ir_base.offset((*insn).op2 as isize);
    let type_: ir_type = (*(*ctx).ir_base.offset((*overflow_insn).op1 as isize)).type_ as ir_type;
    let mut true_block: u32 = 0;
    let mut false_block: u32 = 0;
    let mut reverse: bool = false;

    ir_get_true_false_blocks(ctx, b, &mut true_block, &mut false_block);
    if true_block == next_block {
        reverse = true;
        true_block = false_block;
        false_block = 0;
    } else if false_block == next_block {
        false_block = 0;
    }

    if ir_is_type_signed(type_ as u8) {
        if reverse {
            // jno =>true_block
            dasm_put(Dst, 4844, true_block as c_int);
        } else {
            // jo =>true_block
            dasm_put(Dst, 4848, true_block as c_int);
        }
    } else {
        if reverse {
            // jnc =>true_block
            dasm_put(Dst, 4852, true_block as c_int);
        } else {
            // jc =>true_block
            dasm_put(Dst, 4856, true_block as c_int);
        }
    }
    if false_block != 0 {
        // jmp =>false_block
        dasm_put(Dst, 4860, false_block as c_int);
    }
}

/// ir_emit_mem_binop_int (ir_emit_x86.h:8702-10660).
pub unsafe fn ir_emit_mem_binop_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let op_insn: *mut ir_insn = (*ctx).ir_base.offset((*insn).op3 as isize);
    let type_: ir_type = (*op_insn).type_ as ir_type;
    let op2: ir_ref = (*op_insn).op2;
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset((*insn).op3 as isize))[2];
    let mem: ir_mem;

    if (*insn).op == IR_STORE {
        mem = ir_fuse_mem(ctx, def, def, insn, (*(*ctx).regs.offset(def as isize))[2]);
    } else {
        debug_assert!((*insn).op == IR_VSTORE);
        mem = ir_var_spill_slot(ctx, (*insn).op2);
    }

    if op2_reg == IR_REG_NONE {
        let val: i32 = ir_fuse_imm(ctx, op2);

        match (*op_insn).op {
            IR_ADD | IR_ADD_OV => {
                // ASM_MEM_IMM_OP add, type, mem, val
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4864, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 4870, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 4878, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 4885, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4864, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4893, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 4902, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 4912, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 4921, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4893, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4930, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 4939, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 4950, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 4960, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4930, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4970, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 4982, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 4995, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5007, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4970, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5019, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5028, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5039, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5049, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5019, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5059, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5071, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5084, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5096, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5059, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5108, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5117, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5128, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5138, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5108, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5148, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5160, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5173, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5185, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5148, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4893, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 4902, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 4912, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 4921, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4893, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5197, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5209, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5222, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5234, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5197, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        }
                    }
            }
            IR_SUB | IR_SUB_OV => {
                // ASM_MEM_IMM_OP sub, type, mem, val
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5246, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5252, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5260, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5267, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5246, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5275, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5284, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5294, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5303, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5275, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5312, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5321, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5332, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5342, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5312, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5352, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5364, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5377, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5389, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5352, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5401, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5410, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5421, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5431, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5401, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5441, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5453, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5466, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5478, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5441, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5490, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5499, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5510, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5520, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5490, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5530, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5542, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5555, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5567, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5530, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5275, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5284, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5294, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5303, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5275, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5579, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5591, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5604, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5616, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5579, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        }
                    }
            }
            IR_OR => {
                // ASM_MEM_IMM_OP or, type, mem, val
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5628, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5634, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5642, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5649, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5628, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5657, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5666, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5676, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5685, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5657, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5694, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5703, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5714, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5724, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5694, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5734, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5746, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5759, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5771, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5734, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5783, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5792, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5803, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5813, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5783, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5823, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5835, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5848, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5860, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5823, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5872, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5881, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5892, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5902, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5872, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5912, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5924, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5937, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5949, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5912, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5657, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5666, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5676, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5685, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5657, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5961, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5973, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5986, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5998, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5961, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        }
                    }
            }
            IR_AND => {
                // ASM_MEM_IMM_OP and, type, mem, val
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6010, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6016, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6024, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6031, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6010, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6039, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6048, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6058, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6067, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6039, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6076, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6085, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6096, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6106, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6076, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6116, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6128, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6141, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6153, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6116, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6165, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6174, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6185, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6195, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6165, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6205, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6217, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6230, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6242, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6205, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6254, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6263, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6274, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6284, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6254, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6294, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6306, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6319, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6331, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6294, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6039, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6048, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6058, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6067, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6039, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6343, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6355, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6368, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6380, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6343, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        }
                    }
            }
            IR_XOR => {
                // ASM_MEM_IMM_OP xor, type, mem, val
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6392, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6398, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6406, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6413, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6392, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6421, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6430, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6440, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6449, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6421, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6458, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6467, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6478, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6488, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6458, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6498, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6510, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6523, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6535, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6498, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6547, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6556, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6567, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6577, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6547, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6587, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6599, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6612, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6624, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6587, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6636, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6645, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6656, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6666, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6636, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6676, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6688, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6701, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6713, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6676, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6421, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6430, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6440, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6449, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6421, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6725, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 6737, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 6750, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 6762, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6725, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        }
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_MEM_IMM_OP add, type, mem, val
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4864, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 4870, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 4878, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 4885, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4864, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4893, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 4902, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 4912, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 4921, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4893, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4930, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 4939, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 4950, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 4960, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4930, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4970, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 4982, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 4995, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5007, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4970, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5019, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5028, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5039, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5049, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5019, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5059, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5071, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5084, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5096, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5059, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5108, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5117, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5128, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5138, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5108, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5148, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5160, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5173, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5185, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5148, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 4893, index as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 4902, index as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 4912, index as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 4921, index as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 4893, index as c_int, offset, val & 0xff);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 5197, index as c_int, base as c_int, offset, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 5209, index as c_int, base as c_int, offset, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 5222, index as c_int, base as c_int, offset, val);
                        }
                        8 => {
                dasm_put(Dst, 5234, index as c_int, base as c_int, offset, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 5197, index as c_int, base as c_int, offset, val & 0xff);
                        }
                    }
                            }
                        }
                    }
            }
        }
    } else {
        if ir_reg_spilled(op2_reg) {
            op2_reg = ir_reg_num(op2_reg);
            ir_emit_load(ctx, type_, op2_reg, op2);
        }
        match (*op_insn).op {
            IR_ADD | IR_ADD_OV => {
                // ASM_MEM_REG_OP add, type, mem, op2_reg
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6774, op2_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6782, op2_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6783, op2_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6791, op2_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6774, op2_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6799, op2_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6809, op2_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6810, op2_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6820, op2_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6799, op2_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6830, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6840, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6841, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6851, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6830, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6861, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6874, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6875, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6888, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6861, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6901, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6911, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6912, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6922, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6901, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6932, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6945, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6946, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6959, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6932, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6972, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6982, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6983, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6993, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6972, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7003, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7016, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7017, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7030, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7003, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6799, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6809, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6810, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6820, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6799, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7043, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7056, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7057, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7070, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7043, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            IR_SUB | IR_SUB_OV => {
                // ASM_MEM_REG_OP sub, type, mem, op2_reg
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7083, op2_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7091, op2_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7092, op2_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7100, op2_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7083, op2_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7108, op2_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7118, op2_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7119, op2_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7129, op2_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7108, op2_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7139, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7149, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7150, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7160, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7139, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7170, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7183, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7184, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7197, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7170, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7210, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7220, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7221, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7231, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7210, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7241, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7254, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7255, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7268, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7241, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7281, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7291, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7292, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7302, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7281, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7312, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7325, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7326, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7339, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7312, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7108, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7118, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7119, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7129, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7108, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7352, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7365, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7366, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7379, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7352, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            IR_OR => {
                // ASM_MEM_REG_OP or, type, mem, op2_reg
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7392, op2_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7400, op2_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7401, op2_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7409, op2_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7392, op2_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7417, op2_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7427, op2_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7428, op2_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7438, op2_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7417, op2_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7448, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7458, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7459, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7469, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7448, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7479, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7492, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7493, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7506, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7479, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7519, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7529, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7530, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7540, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7519, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7550, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7563, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7564, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7577, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7550, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7590, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7600, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7601, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7611, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7590, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7621, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7634, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7635, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7648, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7621, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7417, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7427, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7428, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7438, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7417, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7661, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7674, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7675, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7688, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7661, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            IR_AND => {
                // ASM_MEM_REG_OP and, type, mem, op2_reg
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7701, op2_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7709, op2_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7710, op2_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7718, op2_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7701, op2_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7726, op2_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7736, op2_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7737, op2_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7747, op2_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7726, op2_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7757, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7767, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7768, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7778, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7757, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7788, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7801, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7802, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7815, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7788, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7828, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7838, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7839, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7849, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7828, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7859, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7872, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7873, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7886, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7859, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7899, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7909, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7910, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7920, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7899, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7930, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7943, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7944, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7957, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7930, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7726, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7736, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7737, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7747, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7726, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7970, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7983, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7984, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7997, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7970, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            IR_XOR => {
                // ASM_MEM_REG_OP xor, type, mem, op2_reg
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 8010, op2_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 8018, op2_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 8019, op2_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 8027, op2_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 8010, op2_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 8035, op2_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 8045, op2_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 8046, op2_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 8056, op2_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 8035, op2_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 8066, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 8076, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 8077, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 8087, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 8066, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 8097, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 8110, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 8111, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 8124, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 8097, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 8137, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 8147, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 8148, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 8158, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 8137, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 8168, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 8181, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 8182, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 8195, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 8168, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 8208, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 8218, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 8219, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 8229, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 8208, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 8239, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 8252, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 8253, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 8266, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 8239, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 8035, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 8045, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 8046, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 8056, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 8035, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 8279, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 8292, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 8293, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 8306, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 8279, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_MEM_REG_OP add, type, mem, op2_reg
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6774, op2_reg as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6782, op2_reg as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6783, op2_reg as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6791, op2_reg as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6774, op2_reg as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6799, op2_reg as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6809, op2_reg as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6810, op2_reg as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6820, op2_reg as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6799, op2_reg as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6830, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6840, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6841, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6851, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6830, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6861, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6874, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6875, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6888, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6861, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6901, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6911, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6912, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6922, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6901, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6932, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6945, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6946, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6959, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6932, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6972, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6982, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6983, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6993, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6972, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7003, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7016, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7017, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7030, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7003, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 6799, op2_reg as c_int, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 6809, op2_reg as c_int, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 6810, op2_reg as c_int, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 6820, op2_reg as c_int, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 6799, op2_reg as c_int, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 7043, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 7056, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 7057, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 7070, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 7043, op2_reg as c_int, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
        }
    }
}

/// ir_emit_reg_binop_int (ir_emit_x86.h:10662-10892).
pub unsafe fn ir_emit_reg_binop_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let op_insn: *mut ir_insn = (*ctx).ir_base.offset((*insn).op2 as isize);
    let type_: ir_type = (*op_insn).type_ as ir_type;
    let op2: ir_ref = (*op_insn).op2;
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset((*insn).op2 as isize))[2];
    let reg: ir_reg;

    debug_assert!((*insn).op == IR_RSTORE);
    reg = (*insn).op3 as ir_reg;

    if op2_reg == IR_REG_NONE {
        let val: i32 = ir_fuse_imm(ctx, op2);

        match (*op_insn).op {
            IR_ADD => {
                // ASM_REG_IMM_OP add, type, reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2446, reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2453, reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2461, reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2303, reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2446, reg as c_int, val & 0xff);
                        }
                    }
            }
            IR_SUB => {
                // ASM_REG_IMM_OP sub, type, reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2468, reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2475, reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2483, reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2275, reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2468, reg as c_int, val & 0xff);
                        }
                    }
            }
            IR_OR => {
                // ASM_REG_IMM_OP or, type, reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2518, reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2525, reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2533, reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2540, reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2518, reg as c_int, val & 0xff);
                        }
                    }
            }
            IR_AND => {
                // ASM_REG_IMM_OP and, type, reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2547, reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2554, reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2562, reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2569, reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2547, reg as c_int, val & 0xff);
                        }
                    }
            }
            IR_XOR => {
                // ASM_REG_IMM_OP xor, type, reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2576, reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2584, reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2593, reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2601, reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2576, reg as c_int, val & 0xff);
                        }
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_REG_IMM_OP add, type, reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2446, reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 2453, reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 2461, reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 2303, reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2446, reg as c_int, val & 0xff);
                        }
                    }
            }
        }
    } else {
        if ir_reg_spilled(op2_reg) {
            op2_reg = ir_reg_num(op2_reg);
            ir_emit_load(ctx, type_, op2_reg, op2);
        }
        match (*op_insn).op {
            IR_ADD => {
                // ASM_REG_REG_OP add, type, reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2327, op2_reg as c_int, reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 2335, op2_reg as c_int, reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2336, op2_reg as c_int, reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2344, op2_reg as c_int, reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2327, op2_reg as c_int, reg as c_int);
                        }
                    }
            }
            IR_SUB => {
                // ASM_REG_REG_OP sub, type, reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2352, op2_reg as c_int, reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 2360, op2_reg as c_int, reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2361, op2_reg as c_int, reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2369, op2_reg as c_int, reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2352, op2_reg as c_int, reg as c_int);
                        }
                    }
            }
            IR_OR => {
                // ASM_REG_REG_OP or, type, reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2396, op2_reg as c_int, reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 2404, op2_reg as c_int, reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2405, op2_reg as c_int, reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2413, op2_reg as c_int, reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2396, op2_reg as c_int, reg as c_int);
                        }
                    }
            }
            IR_AND => {
                // ASM_REG_REG_OP and, type, reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2421, op2_reg as c_int, reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 2429, op2_reg as c_int, reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2430, op2_reg as c_int, reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2438, op2_reg as c_int, reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2421, op2_reg as c_int, reg as c_int);
                        }
                    }
            }
            IR_XOR => {
                // ASM_REG_REG_OP xor, type, reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 40, op2_reg as c_int, reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 48, op2_reg as c_int, reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 49, op2_reg as c_int, reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 57, op2_reg as c_int, reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 40, op2_reg as c_int, reg as c_int);
                        }
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_REG_REG_OP add, type, reg, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 2327, op2_reg as c_int, reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 2335, op2_reg as c_int, reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 2336, op2_reg as c_int, reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 2344, op2_reg as c_int, reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 2327, op2_reg as c_int, reg as c_int);
                        }
                    }
            }
        }
    }
}

/// ir_emit_mul_div_mod_pwr2 (ir_emit_x86.h:10894-11036).
pub unsafe fn ir_emit_mul_div_mod_pwr2(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];

    debug_assert!(ir_is_const_ref((*insn).op2));
    debug_assert!(!ir_is_sym_const((*(*ctx).ir_base.offset((*insn).op2 as isize)).op));
    debug_assert!(def_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if def_reg != op1_reg {
        if op1_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, def_reg, op1_reg);
        } else {
            ir_emit_load(ctx, type_, def_reg, op1);
        }
    }
    if (*insn).op == IR_MUL {
        let shift: u32 = ir_ntzl((*(*ctx).ir_base.offset((*insn).op2 as isize)).val().u64_);

        if shift == 1 {
            // ASM_REG_REG_OP add, type, def_reg, def_reg
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 2327, def_reg as c_int, def_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 2335, def_reg as c_int, def_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 2336, def_reg as c_int, def_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 2344, def_reg as c_int, def_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 2327, def_reg as c_int, def_reg as c_int);
                    }
                }
        } else {
            // ASM_REG_IMM_OP shl, type, def_reg, shift
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8319, def_reg as c_int, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8326, def_reg as c_int, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8327, def_reg as c_int, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8334, def_reg as c_int, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8319, def_reg as c_int, (shift & 0xff));
                    }
                }
        }
    } else if (*insn).op == IR_DIV {
        let shift: u32 = ir_ntzl((*(*ctx).ir_base.offset((*insn).op2 as isize)).val().u64_);

        // ASM_REG_IMM_OP shr, type, def_reg, shift
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8341, def_reg as c_int, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8348, def_reg as c_int, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8349, def_reg as c_int, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8356, def_reg as c_int, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8341, def_reg as c_int, (shift & 0xff));
                }
            }
    } else {
        debug_assert!((*insn).op == IR_MOD);
        let mask: u64 = (*(*ctx).ir_base.offset((*insn).op2 as isize)).val().u64_ - 1;

        if ir_type_size[type_ as usize] == 8 && (*(*ctx).regs.offset(def as isize))[2] != IR_REG_NONE {
            let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];

            op2_reg = ir_reg_num(op2_reg);
            ir_emit_load_imm_int(ctx, type_, op2_reg, mask as i64);
            // ASM_REG_REG_OP and, type, def_reg, op2_reg
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 2421, op2_reg as c_int, def_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 2429, op2_reg as c_int, def_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 2430, op2_reg as c_int, def_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 2438, op2_reg as c_int, def_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 2421, op2_reg as c_int, def_reg as c_int);
                    }
                }
        } else {
            // ASM_REG_IMM_OP and, type, def_reg, mask
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 2547, def_reg as c_int, (mask & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 2554, def_reg as c_int, (mask & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 2562, def_reg as c_int, mask);
                    }
                    8 => {
            dasm_put(Dst, 2569, def_reg as c_int, mask);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 2547, def_reg as c_int, (mask & 0xff));
                    }
                }
        }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_bit_op (ir_emit_x86.h:11038-11105).
pub unsafe fn ir_emit_bit_op(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];

    debug_assert!(ir_is_const_ref((*insn).op2));
    debug_assert!(!ir_is_sym_const((*(*ctx).ir_base.offset((*insn).op2 as isize)).op));
    debug_assert!(def_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if def_reg != op1_reg {
        if op1_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, def_reg, op1_reg);
        } else {
            ir_emit_load(ctx, type_, def_reg, op1);
        }
    }
    if (*insn).op == IR_OR {
        let bit: u32 = ir_ntzl((*(*ctx).ir_base.offset((*insn).op2 as isize)).val().u64_);

        // ASM_REG16_IMM_OP, bts, type, def_reg, bit
            match ir_type_size[type_ as usize] {
                1 | 2 => {
        dasm_put(Dst, 8363, def_reg as c_int, (bit & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8364, def_reg as c_int, bit as c_int);
                }
                8 => {
        dasm_put(Dst, 8372, def_reg as c_int, bit as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8363, def_reg as c_int, (bit & 0xffff));
                }
            }
    } else {
        debug_assert!((*insn).op == IR_AND);
        let bit: u32 = ir_ntzl(!(*(*ctx).ir_base.offset((*insn).op2 as isize)).val().u64_);

        // ASM_REG16_IMM_OP, btr, type, def_reg, bit
            match ir_type_size[type_ as usize] {
                1 | 2 => {
        dasm_put(Dst, 8380, def_reg as c_int, (bit & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8381, def_reg as c_int, bit as c_int);
                }
                8 => {
        dasm_put(Dst, 8390, def_reg as c_int, bit as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8380, def_reg as c_int, (bit & 0xffff));
                }
            }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_sdiv_pwr2 (ir_emit_x86.h:11107-11263).
pub unsafe fn ir_emit_sdiv_pwr2(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let shift: u32 = ir_ntzl((*(*ctx).ir_base.offset((*insn).op2 as isize)).val().u64_);
    let offset: i64 = (*(*ctx).ir_base.offset((*insn).op2 as isize)).val().u64_ as i64 - 1;

    debug_assert!(shift != 0);
    debug_assert!(ir_is_const_ref((*insn).op2));
    debug_assert!(!ir_is_sym_const((*(*ctx).ir_base.offset((*insn).op2 as isize)).op));
    debug_assert!(op1_reg != IR_REG_NONE && def_reg != IR_REG_NONE && op1_reg != def_reg);

    if ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }

    if shift == 1 {
        if ir_type_size[type_ as usize] == 8 {
            // mov Rq(def_reg), Rq(op1_reg)
            // ASM_REG_IMM_OP shr, type, def_reg, 63
            dasm_put(Dst, 945, op1_reg as c_int, def_reg as c_int);
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8341, def_reg as c_int, (63 & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8348, def_reg as c_int, (63 & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8399, def_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8406, def_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8341, def_reg as c_int, (63 & 0xff));
                    }
                }
            // add Rq(def_reg), Rq(op1_reg)
dasm_put(Dst, 2344, op1_reg as c_int, def_reg as c_int);
        } else {
            // mov Rd(def_reg), Rd(op1_reg)
            // ASM_REG_IMM_OP shr, type, def_reg, (ir_type_size[type]*8-1)
            dasm_put(Dst, 2157, op1_reg as c_int, def_reg as c_int);
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8341, def_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-1) & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8348, def_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-1) & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8349, def_reg as c_int, (ir_type_size[type_ as usize] as c_int*8-1));
                    }
                    8 => {
            dasm_put(Dst, 8356, def_reg as c_int, (ir_type_size[type_ as usize] as c_int*8-1));
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8341, def_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-1) & 0xff));
                    }
                }
            // add Rd(def_reg), Rd(op1_reg)
dasm_put(Dst, 2336, op1_reg as c_int, def_reg as c_int);
        }
    } else {
        if ir_type_size[type_ as usize] == 8 {
            let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];

            if op2_reg != IR_REG_NONE {
                op2_reg =  ir_reg_num(op2_reg);
                ir_emit_load_imm_int(ctx, type_, op2_reg, offset);
                // lea Rq(def_reg), [Rq(op1_reg)+Rq(op2_reg)]
dasm_put(Dst, 8413, def_reg as c_int, op2_reg as c_int, op1_reg as c_int, 0);
            } else {
                // lea Rq(def_reg), [Rq(op1_reg)+offset as i32]
dasm_put(Dst, 953, def_reg as c_int, op1_reg as c_int, offset as i32);
            }
        } else {
            // lea Rd(def_reg), [Rd(op1_reg)+offset as i32]
dasm_put(Dst, 8426, def_reg as c_int, op1_reg as c_int, offset as i32);
        }
        // ASM_REG_REG_OP test, type, op1_reg, op1_reg
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8436, op1_reg as c_int, op1_reg as c_int);
                }
                2 => {
        dasm_put(Dst, 8444, op1_reg as c_int, op1_reg as c_int);
                }
                4 => {
        dasm_put(Dst, 8445, op1_reg as c_int, op1_reg as c_int);
                }
                8 => {
        dasm_put(Dst, 8453, op1_reg as c_int, op1_reg as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8436, op1_reg as c_int, op1_reg as c_int);
                }
            }
        // ASM_REG_REG_OP2 cmovns, type, def_reg, op1_reg
            match ir_type_size[type_ as usize] {
                1 | 2 => {
        dasm_put(Dst, 8461, def_reg as c_int, op1_reg as c_int);
                }
                4 => {
        dasm_put(Dst, 8462, def_reg as c_int, op1_reg as c_int);
                }
                8 => {
        dasm_put(Dst, 8471, def_reg as c_int, op1_reg as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8461, def_reg as c_int, op1_reg as c_int);
                }
            }
    }
    // ASM_REG_IMM_OP sar, type, def_reg, shift
        match ir_type_size[type_ as usize] {
            1 => {
    dasm_put(Dst, 8480, def_reg as c_int, (shift & 0xff));
            }
            2 => {
    dasm_put(Dst, 8488, def_reg as c_int, (shift & 0xffff));
            }
            4 => {
    dasm_put(Dst, 8489, def_reg as c_int, shift as c_int);
            }
            8 => {
    dasm_put(Dst, 8497, def_reg as c_int, shift as c_int);
            }
            _ => {
                debug_assert!(false);
    dasm_put(Dst, 8480, def_reg as c_int, (shift & 0xff));
            }
        }

    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_smod_pwr2 (ir_emit_x86.h:11265-11445).
pub unsafe fn ir_emit_smod_pwr2(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let tmp_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[3];
    let shift: u32 = ir_ntzl((*(*ctx).ir_base.offset((*insn).op2 as isize)).val().u64_);
    let mask: u64 = (*(*ctx).ir_base.offset((*insn).op2 as isize)).val().u64_ - 1;

    debug_assert!(shift != 0);
    debug_assert!(ir_is_const_ref((*insn).op2));
    debug_assert!(!ir_is_sym_const((*(*ctx).ir_base.offset((*insn).op2 as isize)).op));
    debug_assert!(def_reg != IR_REG_NONE && tmp_reg != IR_REG_NONE && def_reg != tmp_reg);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if def_reg != op1_reg {
        if op1_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, def_reg, op1_reg);
        } else {
            ir_emit_load(ctx, type_, def_reg, op1);
        }
    }
    if tmp_reg != op1_reg {
        ir_emit_mov(ctx, type_, tmp_reg, def_reg);
    }


    if shift == 1 {
        // ASM_REG_IMM_OP shr, type, tmp_reg, (ir_type_size[type]*8-1)
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8341, tmp_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-1) & 0xff));
                }
                2 => {
        dasm_put(Dst, 8348, tmp_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-1) & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8349, tmp_reg as c_int, (ir_type_size[type_ as usize] as c_int*8-1));
                }
                8 => {
        dasm_put(Dst, 8356, tmp_reg as c_int, (ir_type_size[type_ as usize] as c_int*8-1));
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8341, tmp_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-1) & 0xff));
                }
            }
    } else {
        // ASM_REG_IMM_OP sar, type, tmp_reg, (ir_type_size[type]*8-1)
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8480, tmp_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-1) & 0xff));
                }
                2 => {
        dasm_put(Dst, 8488, tmp_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-1) & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8489, tmp_reg as c_int, (ir_type_size[type_ as usize] as c_int*8-1));
                }
                8 => {
        dasm_put(Dst, 8497, tmp_reg as c_int, (ir_type_size[type_ as usize] as c_int*8-1));
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8480, tmp_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-1) & 0xff));
                }
            }
        // ASM_REG_IMM_OP shr, type, tmp_reg, (ir_type_size[type]*8-shift)
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8341, tmp_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-shift as c_int) & 0xff));
                }
                2 => {
        dasm_put(Dst, 8348, tmp_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-shift as c_int) & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8349, tmp_reg as c_int, (ir_type_size[type_ as usize] as c_int*8-shift as c_int));
                }
                8 => {
        dasm_put(Dst, 8356, tmp_reg as c_int, (ir_type_size[type_ as usize] as c_int*8-shift as c_int));
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8341, tmp_reg as c_int, ((ir_type_size[type_ as usize] as c_int*8-shift as c_int) & 0xff));
                }
            }
    }
    // ASM_REG_REG_OP add, type, def_reg, tmp_reg
        match ir_type_size[type_ as usize] {
            1 => {
    dasm_put(Dst, 2327, tmp_reg as c_int, def_reg as c_int);
            }
            2 => {
    dasm_put(Dst, 2335, tmp_reg as c_int, def_reg as c_int);
            }
            4 => {
    dasm_put(Dst, 2336, tmp_reg as c_int, def_reg as c_int);
            }
            8 => {
    dasm_put(Dst, 2344, tmp_reg as c_int, def_reg as c_int);
            }
            _ => {
                debug_assert!(false);
    dasm_put(Dst, 2327, tmp_reg as c_int, def_reg as c_int);
            }
        }

    if ir_type_size[type_ as usize] == 8 && (*(*ctx).regs.offset(def as isize))[2] != IR_REG_NONE {
        let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];

        op2_reg = ir_reg_num(op2_reg);
        ir_emit_load_imm_int(ctx, type_, op2_reg, mask as i64);
        // ASM_REG_REG_OP and, type, def_reg, op2_reg
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 2421, op2_reg as c_int, def_reg as c_int);
                }
                2 => {
        dasm_put(Dst, 2429, op2_reg as c_int, def_reg as c_int);
                }
                4 => {
        dasm_put(Dst, 2430, op2_reg as c_int, def_reg as c_int);
                }
                8 => {
        dasm_put(Dst, 2438, op2_reg as c_int, def_reg as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 2421, op2_reg as c_int, def_reg as c_int);
                }
            }
    } else {
        // ASM_REG_IMM_OP and, type, def_reg, mask
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 2547, def_reg as c_int, (mask & 0xff));
                }
                2 => {
        dasm_put(Dst, 2554, def_reg as c_int, (mask & 0xffff));
                }
                4 => {
        dasm_put(Dst, 2562, def_reg as c_int, mask);
                }
                8 => {
        dasm_put(Dst, 2569, def_reg as c_int, mask);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 2547, def_reg as c_int, (mask & 0xff));
                }
            }
    }

    // ASM_REG_REG_OP sub, type, def_reg, tmp_reg
        match ir_type_size[type_ as usize] {
            1 => {
    dasm_put(Dst, 2352, tmp_reg as c_int, def_reg as c_int);
            }
            2 => {
    dasm_put(Dst, 2360, tmp_reg as c_int, def_reg as c_int);
            }
            4 => {
    dasm_put(Dst, 2361, tmp_reg as c_int, def_reg as c_int);
            }
            8 => {
    dasm_put(Dst, 2369, tmp_reg as c_int, def_reg as c_int);
            }
            _ => {
                debug_assert!(false);
    dasm_put(Dst, 2352, tmp_reg as c_int, def_reg as c_int);
            }
        }

    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_mem_mul_div_mod_pwr2 (ir_emit_x86.h:11446-12043).
pub unsafe fn ir_emit_mem_mul_div_mod_pwr2(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let op_insn: *mut ir_insn = (*ctx).ir_base.offset((*insn).op3 as isize);
    let type_: ir_type = (*op_insn).type_ as ir_type;
    let mem: ir_mem;

    debug_assert!(ir_is_const_ref((*op_insn).op2));
    debug_assert!(!ir_is_sym_const((*(*ctx).ir_base.offset((*op_insn).op2 as isize)).op));

    if (*insn).op == IR_STORE {
        mem = ir_fuse_mem(ctx, def, def, insn, (*(*ctx).regs.offset(def as isize))[2]);
    } else {
        debug_assert!((*insn).op == IR_VSTORE);
        mem = ir_var_spill_slot(ctx, (*insn).op2);
    }

    if (*op_insn).op == IR_MUL {
        let shift: u32 = ir_ntzl((*(*ctx).ir_base.offset((*op_insn).op2 as isize)).val().u64_);
        // ASM_MEM_IMM_OP shl, type, mem, shift
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8505, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8511, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8512, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8518, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8505, offset, (shift & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8525, base as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8534, base as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8535, base as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8544, base as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8525, base as c_int, offset, (shift & 0xff));
                }
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8553, index as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8562, index as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8563, index as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8572, index as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8553, index as c_int, offset, (shift & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8581, index as c_int, base as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8593, index as c_int, base as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8594, index as c_int, base as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8606, index as c_int, base as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8581, index as c_int, base as c_int, offset, (shift & 0xff));
                }
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8618, index as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8627, index as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8628, index as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8637, index as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8618, index as c_int, offset, (shift & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8646, index as c_int, base as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8658, index as c_int, base as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8659, index as c_int, base as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8671, index as c_int, base as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8646, index as c_int, base as c_int, offset, (shift & 0xff));
                }
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8683, index as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8692, index as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8693, index as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8702, index as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8683, index as c_int, offset, (shift & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8711, index as c_int, base as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8723, index as c_int, base as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8724, index as c_int, base as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8736, index as c_int, base as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8711, index as c_int, base as c_int, offset, (shift & 0xff));
                }
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8525, index as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8534, index as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8535, index as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8544, index as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8525, index as c_int, offset, (shift & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8748, index as c_int, base as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8760, index as c_int, base as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8761, index as c_int, base as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8773, index as c_int, base as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8748, index as c_int, base as c_int, offset, (shift & 0xff));
                }
            }
                    }
                }
            }
    } else if (*op_insn).op == IR_DIV {
        let shift: u32 = ir_ntzl((*(*ctx).ir_base.offset((*op_insn).op2 as isize)).val().u64_);
        // ASM_MEM_IMM_OP shr, type, mem, shift
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8785, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8791, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8792, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8798, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8785, offset, (shift & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8805, base as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8814, base as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8815, base as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8824, base as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8805, base as c_int, offset, (shift & 0xff));
                }
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8833, index as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8842, index as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8843, index as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8852, index as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8833, index as c_int, offset, (shift & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8861, index as c_int, base as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8873, index as c_int, base as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8874, index as c_int, base as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8886, index as c_int, base as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8861, index as c_int, base as c_int, offset, (shift & 0xff));
                }
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8898, index as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8907, index as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8908, index as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8917, index as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8898, index as c_int, offset, (shift & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8926, index as c_int, base as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8938, index as c_int, base as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8939, index as c_int, base as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8951, index as c_int, base as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8926, index as c_int, base as c_int, offset, (shift & 0xff));
                }
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8963, index as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8972, index as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8973, index as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8982, index as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8963, index as c_int, offset, (shift & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8991, index as c_int, base as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 9003, index as c_int, base as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 9004, index as c_int, base as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 9016, index as c_int, base as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8991, index as c_int, base as c_int, offset, (shift & 0xff));
                }
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8805, index as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 8814, index as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 8815, index as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 8824, index as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8805, index as c_int, offset, (shift & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 9028, index as c_int, base as c_int, offset, (shift & 0xff));
                }
                2 => {
        dasm_put(Dst, 9040, index as c_int, base as c_int, offset, (shift & 0xffff));
                }
                4 => {
        dasm_put(Dst, 9041, index as c_int, base as c_int, offset, shift as c_int);
                }
                8 => {
        dasm_put(Dst, 9053, index as c_int, base as c_int, offset, shift as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 9028, index as c_int, base as c_int, offset, (shift & 0xff));
                }
            }
                    }
                }
            }
    } else {
        debug_assert!((*op_insn).op == IR_MOD);
        let mask: u64 = (*(*ctx).ir_base.offset((*op_insn).op2 as isize)).val().u64_ - 1;
        debug_assert!(mask <= 0xffffffff);
        // ASM_MEM_IMM_OP and, type, mem, mask
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 6010, offset, (mask & 0xff) as c_int);
                }
                2 => {
        dasm_put(Dst, 6016, offset, (mask & 0xffff) as c_int);
                }
                4 => {
        dasm_put(Dst, 6024, offset, mask as c_int);
                }
                8 => {
        dasm_put(Dst, 6031, offset, mask as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 6010, offset, (mask & 0xff) as c_int);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 6039, base as c_int, offset, (mask & 0xff) as c_int);
                }
                2 => {
        dasm_put(Dst, 6048, base as c_int, offset, (mask & 0xffff) as c_int);
                }
                4 => {
        dasm_put(Dst, 6058, base as c_int, offset, mask as c_int);
                }
                8 => {
        dasm_put(Dst, 6067, base as c_int, offset, mask as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 6039, base as c_int, offset, (mask & 0xff) as c_int);
                }
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 6076, index as c_int, offset, (mask & 0xff) as c_int);
                }
                2 => {
        dasm_put(Dst, 6085, index as c_int, offset, (mask & 0xffff) as c_int);
                }
                4 => {
        dasm_put(Dst, 6096, index as c_int, offset, mask as c_int);
                }
                8 => {
        dasm_put(Dst, 6106, index as c_int, offset, mask as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 6076, index as c_int, offset, (mask & 0xff) as c_int);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 6116, index as c_int, base as c_int, offset, (mask & 0xff) as c_int);
                }
                2 => {
        dasm_put(Dst, 6128, index as c_int, base as c_int, offset, (mask & 0xffff) as c_int);
                }
                4 => {
        dasm_put(Dst, 6141, index as c_int, base as c_int, offset, mask as c_int);
                }
                8 => {
        dasm_put(Dst, 6153, index as c_int, base as c_int, offset, mask as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 6116, index as c_int, base as c_int, offset, (mask & 0xff) as c_int);
                }
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 6165, index as c_int, offset, (mask & 0xff) as c_int);
                }
                2 => {
        dasm_put(Dst, 6174, index as c_int, offset, (mask & 0xffff) as c_int);
                }
                4 => {
        dasm_put(Dst, 6185, index as c_int, offset, mask as c_int);
                }
                8 => {
        dasm_put(Dst, 6195, index as c_int, offset, mask as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 6165, index as c_int, offset, (mask & 0xff) as c_int);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 6205, index as c_int, base as c_int, offset, (mask & 0xff) as c_int);
                }
                2 => {
        dasm_put(Dst, 6217, index as c_int, base as c_int, offset, (mask & 0xffff) as c_int);
                }
                4 => {
        dasm_put(Dst, 6230, index as c_int, base as c_int, offset, mask as c_int);
                }
                8 => {
        dasm_put(Dst, 6242, index as c_int, base as c_int, offset, mask as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 6205, index as c_int, base as c_int, offset, (mask & 0xff) as c_int);
                }
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 6254, index as c_int, offset, (mask & 0xff) as c_int);
                }
                2 => {
        dasm_put(Dst, 6263, index as c_int, offset, (mask & 0xffff) as c_int);
                }
                4 => {
        dasm_put(Dst, 6274, index as c_int, offset, mask as c_int);
                }
                8 => {
        dasm_put(Dst, 6284, index as c_int, offset, mask as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 6254, index as c_int, offset, (mask & 0xff) as c_int);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 6294, index as c_int, base as c_int, offset, (mask & 0xff) as c_int);
                }
                2 => {
        dasm_put(Dst, 6306, index as c_int, base as c_int, offset, (mask & 0xffff) as c_int);
                }
                4 => {
        dasm_put(Dst, 6319, index as c_int, base as c_int, offset, mask as c_int);
                }
                8 => {
        dasm_put(Dst, 6331, index as c_int, base as c_int, offset, mask as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 6294, index as c_int, base as c_int, offset, (mask & 0xff) as c_int);
                }
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 6039, index as c_int, offset, (mask & 0xff) as c_int);
                }
                2 => {
        dasm_put(Dst, 6048, index as c_int, offset, (mask & 0xffff) as c_int);
                }
                4 => {
        dasm_put(Dst, 6058, index as c_int, offset, mask as c_int);
                }
                8 => {
        dasm_put(Dst, 6067, index as c_int, offset, mask as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 6039, index as c_int, offset, (mask & 0xff) as c_int);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 6343, index as c_int, base as c_int, offset, (mask & 0xff) as c_int);
                }
                2 => {
        dasm_put(Dst, 6355, index as c_int, base as c_int, offset, (mask & 0xffff) as c_int);
                }
                4 => {
        dasm_put(Dst, 6368, index as c_int, base as c_int, offset, mask as c_int);
                }
                8 => {
        dasm_put(Dst, 6380, index as c_int, base as c_int, offset, mask as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 6343, index as c_int, base as c_int, offset, (mask & 0xff) as c_int);
                }
            }
                    }
                }
            }
    }
}

/// ir_emit_shift (ir_emit_x86.h:12045-12188).
pub unsafe fn ir_emit_shift(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];

    debug_assert!(def_reg != IR_REG_NONE && def_reg != IR_REG_RCX);
    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, (*insn).op1);
    }
    if op2_reg != IR_REG_NONE && ir_reg_spilled(op2_reg) {
        op2_reg = ir_reg_num(op2_reg);
        ir_emit_load(ctx, type_, op2_reg, (*insn).op2);
    }
    if op2_reg != IR_REG_RCX {
        if op1_reg == IR_REG_RCX {
            ir_emit_mov(ctx, type_, def_reg, op1_reg);
            op1_reg = def_reg;
        }
        if op2_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, IR_REG_RCX, op2_reg);
        } else {
            ir_emit_load(ctx, type_, IR_REG_RCX, (*insn).op2);
        }
    }
    if def_reg != op1_reg {
        if op1_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, def_reg, op1_reg);
        } else {
            ir_emit_load(ctx, type_, def_reg, (*insn).op1);
        }
    }
    match (*insn).op {
        IR_SHL => {
            // ASM_REG_TXT_OP shl, insn->type, def_reg, cl
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 9065, def_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 9071, def_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 9072, def_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 9078, def_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9065, def_reg as c_int);
                    }
                }
        }
        IR_SHR => {
            // ASM_REG_TXT_OP shr, insn->type, def_reg, cl
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 9084, def_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 9090, def_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 9091, def_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 9097, def_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9084, def_reg as c_int);
                    }
                }
        }
        IR_SAR => {
            // ASM_REG_TXT_OP sar, insn->type, def_reg, cl
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 9103, def_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 9110, def_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 9111, def_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 9118, def_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9103, def_reg as c_int);
                    }
                }
        }
        IR_ROL => {
            // ASM_REG_TXT_OP rol, insn->type, def_reg, cl
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 9125, def_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 9131, def_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 9132, def_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 9138, def_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9125, def_reg as c_int);
                    }
                }
        }
        IR_ROR => {
            // ASM_REG_TXT_OP ror, insn->type, def_reg, cl
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 9144, def_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 9150, def_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 9151, def_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 9157, def_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9144, def_reg as c_int);
                    }
                }
        }
        _ => {
            debug_assert!(false);
            // ASM_REG_TXT_OP shl, insn->type, def_reg, cl
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 9065, def_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 9071, def_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 9072, def_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 9078, def_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9065, def_reg as c_int);
                    }
                }
        }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_mem_shift (ir_emit_x86.h:12190-13182).
pub unsafe fn ir_emit_mem_shift(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let op_insn: *mut ir_insn = (*ctx).ir_base.offset((*insn).op3 as isize);
    let type_: ir_type = (*op_insn).type_ as ir_type;
    let op2: ir_ref = (*op_insn).op2;
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset((*insn).op3 as isize))[2];
    let mem: ir_mem;

    if (*insn).op == IR_STORE {
        mem = ir_fuse_mem(ctx, def, def, insn, (*(*ctx).regs.offset(def as isize))[2]);
    } else {
        debug_assert!((*insn).op == IR_VSTORE);
        mem = ir_var_spill_slot(ctx, (*insn).op2);
    }

    if op2_reg != IR_REG_NONE && ir_reg_spilled(op2_reg) {
        op2_reg = ir_reg_num(op2_reg);
        ir_emit_load(ctx, type_, op2_reg, op2);
    }
    if op2_reg != IR_REG_RCX {
        if op2_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, IR_REG_RCX, op2_reg);
        } else {
            ir_emit_load(ctx, type_, IR_REG_RCX, op2);
        }
    }
    match (*op_insn).op {
        IR_SHL => {
            // ASM_MEM_TXT_OP shl, type, mem, cl
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9163, offset);
                    }
                    2 => {
            dasm_put(Dst, 9168, offset);
                    }
                    4 => {
            dasm_put(Dst, 9169, offset);
                    }
                    8 => {
            dasm_put(Dst, 9174, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9163, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9180, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9188, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9189, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9197, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9180, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9205, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9213, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9214, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9222, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9205, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9230, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9241, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9242, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9253, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9230, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9264, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9272, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9273, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9281, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9264, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9289, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9300, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9301, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9312, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9289, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9323, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9331, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9332, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9340, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9323, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9348, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9359, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9360, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9371, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9348, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9180, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9188, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9189, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9197, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9180, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9382, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9393, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9394, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9405, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9382, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    }
                }
        }
        IR_SHR => {
            // ASM_MEM_TXT_OP shr, type, mem, cl
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9416, offset);
                    }
                    2 => {
            dasm_put(Dst, 9421, offset);
                    }
                    4 => {
            dasm_put(Dst, 9422, offset);
                    }
                    8 => {
            dasm_put(Dst, 9427, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9416, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9433, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9441, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9442, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9450, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9433, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9458, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9466, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9467, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9475, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9458, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9483, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9494, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9495, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9506, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9483, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9517, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9525, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9526, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9534, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9517, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9542, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9553, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9554, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9565, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9542, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9576, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9584, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9585, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9593, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9576, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9601, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9612, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9613, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9624, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9601, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9433, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9441, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9442, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9450, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9433, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9635, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9646, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9647, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9658, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9635, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    }
                }
        }
        IR_SAR => {
            // ASM_MEM_TXT_OP sar, type, mem, cl
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9669, offset);
                    }
                    2 => {
            dasm_put(Dst, 9674, offset);
                    }
                    4 => {
            dasm_put(Dst, 9675, offset);
                    }
                    8 => {
            dasm_put(Dst, 9680, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9669, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9686, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9694, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9695, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9703, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9686, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9711, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9719, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9720, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9728, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9711, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9736, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9747, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9748, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9759, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9736, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9770, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9778, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9779, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9787, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9770, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9795, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9806, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9807, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9818, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9795, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9829, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9837, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9838, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9846, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9829, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9854, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9865, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9866, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9877, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9854, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9686, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9694, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9695, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9703, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9686, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9888, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9899, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9900, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9911, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9888, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    }
                }
        }
        IR_ROL => {
            // ASM_MEM_TXT_OP rol, type, mem, cl
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9922, offset);
                    }
                    2 => {
            dasm_put(Dst, 9927, offset);
                    }
                    4 => {
            dasm_put(Dst, 9928, offset);
                    }
                    8 => {
            dasm_put(Dst, 9933, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9922, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9939, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9947, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9948, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9956, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9939, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9964, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9972, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9973, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9981, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9964, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9989, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10000, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10001, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10012, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9989, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10023, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10031, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10032, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10040, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10023, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10048, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10059, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10060, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10071, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10048, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10082, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10090, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10091, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10099, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10082, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10107, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10118, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10119, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10130, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10107, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9939, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9947, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9948, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9956, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9939, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10141, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10152, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10153, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10164, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10141, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    }
                }
        }
        IR_ROR => {
            // ASM_MEM_TXT_OP ror, type, mem, cl
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10175, offset);
                    }
                    2 => {
            dasm_put(Dst, 10180, offset);
                    }
                    4 => {
            dasm_put(Dst, 10181, offset);
                    }
                    8 => {
            dasm_put(Dst, 10186, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10175, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10192, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10200, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10201, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10209, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10192, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10217, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10225, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10226, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10234, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10217, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10242, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10253, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10254, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10265, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10242, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10276, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10284, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10285, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10293, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10276, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10301, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10312, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10313, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10324, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10301, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10335, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10343, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10344, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10352, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10335, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10360, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10371, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10372, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10383, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10360, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10192, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10200, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10201, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10209, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10192, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10394, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 10405, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 10406, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 10417, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10394, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    }
                }
        }
        _ => {
            debug_assert!(false);
            // ASM_MEM_TXT_OP shl, type, mem, cl
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9163, offset);
                    }
                    2 => {
            dasm_put(Dst, 9168, offset);
                    }
                    4 => {
            dasm_put(Dst, 9169, offset);
                    }
                    8 => {
            dasm_put(Dst, 9174, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9163, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9180, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9188, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9189, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9197, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9180, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9205, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9213, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9214, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9222, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9205, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9230, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9241, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9242, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9253, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9230, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9264, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9272, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9273, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9281, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9264, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9289, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9300, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9301, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9312, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9289, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9323, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9331, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9332, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9340, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9323, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9348, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9359, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9360, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9371, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9348, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9180, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9188, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9189, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9197, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9180, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9382, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 9393, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 9394, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 9405, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9382, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    }
                }
        }
    }
}

/// ir_emit_shift_const (ir_emit_x86.h:13184-13317).
pub unsafe fn ir_emit_shift_const(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let shift: i32;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];

    debug_assert!(!ir_is_sym_const((*(*ctx).ir_base.offset((*insn).op2 as isize)).op));
    debug_assert!(ir_is_signed_32bit_m((*(*ctx).ir_base.offset((*insn).op2 as isize)).val().i64_));
    shift = (*(*ctx).ir_base.offset((*insn).op2 as isize)).val().i32_;
    debug_assert!(def_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if def_reg != op1_reg {
        if op1_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, def_reg, op1_reg);
        } else {
            ir_emit_load(ctx, type_, def_reg, op1);
        }
    }
    match (*insn).op {
        IR_SHL => {
            // ASM_REG_IMM_OP shl, insn->type, def_reg, shift
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 8319, def_reg as c_int, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8326, def_reg as c_int, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8327, def_reg as c_int, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8334, def_reg as c_int, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8319, def_reg as c_int, (shift & 0xff));
                    }
                }
        }
        IR_SHR => {
            // ASM_REG_IMM_OP shr, insn->type, def_reg, shift
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 8341, def_reg as c_int, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8348, def_reg as c_int, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8349, def_reg as c_int, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8356, def_reg as c_int, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8341, def_reg as c_int, (shift & 0xff));
                    }
                }
        }
        IR_SAR => {
            // ASM_REG_IMM_OP sar, insn->type, def_reg, shift
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 8480, def_reg as c_int, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8488, def_reg as c_int, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8489, def_reg as c_int, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8497, def_reg as c_int, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8480, def_reg as c_int, (shift & 0xff));
                    }
                }
        }
        IR_ROL => {
            // ASM_REG_IMM_OP rol, insn->type, def_reg, shift
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 10428, def_reg as c_int, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10435, def_reg as c_int, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10436, def_reg as c_int, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10443, def_reg as c_int, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10428, def_reg as c_int, (shift & 0xff));
                    }
                }
        }
        IR_ROR => {
            // ASM_REG_IMM_OP ror, insn->type, def_reg, shift
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 10450, def_reg as c_int, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10457, def_reg as c_int, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10458, def_reg as c_int, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10465, def_reg as c_int, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10450, def_reg as c_int, (shift & 0xff));
                    }
                }
        }
        _ => {
            debug_assert!(false);
            // ASM_REG_IMM_OP shl, insn->type, def_reg, shift
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 8319, def_reg as c_int, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8326, def_reg as c_int, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8327, def_reg as c_int, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8334, def_reg as c_int, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8319, def_reg as c_int, (shift & 0xff));
                    }
                }
        }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_mem_shift_const (ir_emit_x86.h:13319-14304).
pub unsafe fn ir_emit_mem_shift_const(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let op_insn: *mut ir_insn = (*ctx).ir_base.offset((*insn).op3 as isize);
    let type_: ir_type = (*op_insn).type_ as ir_type;
    let shift: i32;
    let mem: ir_mem;

    debug_assert!(ir_is_const_ref((*op_insn).op2));
    debug_assert!(!ir_is_sym_const((*(*ctx).ir_base.offset((*op_insn).op2 as isize)).op));
    debug_assert!(ir_is_signed_32bit_m((*(*ctx).ir_base.offset((*op_insn).op2 as isize)).val().i64_));
    shift = (*(*ctx).ir_base.offset((*op_insn).op2 as isize)).val().i32_;
    if (*insn).op == IR_STORE {
        mem = ir_fuse_mem(ctx, def, def, insn, (*(*ctx).regs.offset(def as isize))[2]);
    } else {
        debug_assert!((*insn).op == IR_VSTORE);
        mem = ir_var_spill_slot(ctx, (*insn).op2);
    }

    match (*op_insn).op {
        IR_SHL => {
            // ASM_MEM_IMM_OP shl, type, mem, shift
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8505, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8511, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8512, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8518, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8505, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8525, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8534, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8535, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8544, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8525, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8553, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8562, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8563, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8572, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8553, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8581, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8593, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8594, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8606, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8581, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8618, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8627, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8628, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8637, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8618, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8646, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8658, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8659, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8671, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8646, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8683, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8692, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8693, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8702, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8683, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8711, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8723, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8724, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8736, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8711, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8525, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8534, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8535, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8544, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8525, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8748, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8760, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8761, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8773, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8748, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    }
                }
        }
        IR_SHR => {
            // ASM_MEM_IMM_OP shr, type, mem, shift
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8785, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8791, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8792, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8798, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8785, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8805, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8814, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8815, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8824, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8805, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8833, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8842, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8843, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8852, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8833, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8861, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8873, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8874, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8886, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8861, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8898, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8907, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8908, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8917, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8898, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8926, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8938, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8939, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8951, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8926, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8963, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8972, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8973, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8982, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8963, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8991, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 9003, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 9004, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 9016, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8991, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8805, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8814, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8815, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8824, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8805, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 9028, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 9040, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 9041, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 9053, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 9028, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    }
                }
        }
        IR_SAR => {
            // ASM_MEM_IMM_OP sar, type, mem, shift
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10472, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10478, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10479, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10485, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10472, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10492, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10501, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10502, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10511, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10492, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10520, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10529, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10530, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10539, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10520, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10548, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10560, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10561, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10573, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10548, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10585, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10594, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10595, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10604, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10585, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10613, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10625, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10626, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10638, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10613, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10650, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10659, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10660, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10669, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10650, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10678, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10690, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10691, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10703, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10678, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10492, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10501, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10502, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10511, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10492, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10715, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10727, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10728, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10740, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10715, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    }
                }
        }
        IR_ROL => {
            // ASM_MEM_IMM_OP rol, type, mem, shift
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10752, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10758, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10759, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10765, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10752, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10772, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10781, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10782, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10791, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10772, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10800, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10809, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10810, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10819, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10800, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10828, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10840, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10841, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10853, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10828, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10865, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10874, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10875, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10884, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10865, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10893, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10905, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10906, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10918, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10893, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10930, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10939, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10940, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10949, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10930, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10958, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10970, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10971, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10983, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10958, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10772, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 10781, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 10782, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 10791, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10772, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 10995, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11007, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11008, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11020, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 10995, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    }
                }
        }
        IR_ROR => {
            // ASM_MEM_IMM_OP ror, type, mem, shift
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 11032, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11038, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11039, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11045, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 11032, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 11052, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11061, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11062, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11071, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 11052, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 11080, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11089, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11090, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11099, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 11080, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 11108, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11120, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11121, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11133, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 11108, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 11145, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11154, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11155, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11164, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 11145, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 11173, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11185, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11186, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11198, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 11173, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 11210, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11219, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11220, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11229, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 11210, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 11238, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11250, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11251, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11263, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 11238, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 11052, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11061, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11062, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11071, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 11052, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 11275, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 11287, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 11288, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 11300, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 11275, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    }
                }
        }
        _ => {
            debug_assert!(false);
            // ASM_MEM_IMM_OP shl, type, mem, shift
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8505, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8511, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8512, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8518, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8505, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8525, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8534, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8535, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8544, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8525, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8553, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8562, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8563, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8572, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8553, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8581, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8593, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8594, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8606, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8581, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8618, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8627, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8628, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8637, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8618, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8646, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8658, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8659, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8671, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8646, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8683, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8692, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8693, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8702, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8683, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8711, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8723, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8724, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8736, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8711, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8525, index as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8534, index as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8535, index as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8544, index as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8525, index as c_int, offset, (shift & 0xff));
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8748, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 8760, index as c_int, base as c_int, offset, (shift & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 8761, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8773, index as c_int, base as c_int, offset, shift as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8748, index as c_int, base as c_int, offset, (shift & 0xff));
                    }
                }
                        }
                    }
                }
        }
    }
}

/// ir_emit_op_int (ir_emit_x86.h:14305-14426).
pub unsafe fn ir_emit_op_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn, rule: u32)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];

    debug_assert!(def_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if def_reg != op1_reg {
        if op1_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, def_reg, op1_reg);
        } else {
            ir_emit_load(ctx, type_, def_reg, op1);
        }
    }
    if rule == IR_INC {
        // ASM_REG_OP inc, insn->type, def_reg
            match ir_type_size[(*insn).type_ as usize] {
                1 => {
        dasm_put(Dst, 11312, def_reg as c_int);
                }
                2 => {
        dasm_put(Dst, 11319, def_reg as c_int);
                }
                4 => {
        dasm_put(Dst, 11320, def_reg as c_int);
                }
                8 => {
        dasm_put(Dst, 11327, def_reg as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 11312, def_reg as c_int);
                }
            }
    } else if rule == IR_DEC {
        // ASM_REG_OP dec, insn->type, def_reg
            match ir_type_size[(*insn).type_ as usize] {
                1 => {
        dasm_put(Dst, 11334, def_reg as c_int);
                }
                2 => {
        dasm_put(Dst, 11341, def_reg as c_int);
                }
                4 => {
        dasm_put(Dst, 11342, def_reg as c_int);
                }
                8 => {
        dasm_put(Dst, 11349, def_reg as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 11334, def_reg as c_int);
                }
            }
    } else if (*insn).op == IR_NOT {
        // ASM_REG_OP not, insn->type, def_reg
            match ir_type_size[(*insn).type_ as usize] {
                1 => {
        dasm_put(Dst, 11356, def_reg as c_int);
                }
                2 => {
        dasm_put(Dst, 11363, def_reg as c_int);
                }
                4 => {
        dasm_put(Dst, 11364, def_reg as c_int);
                }
                8 => {
        dasm_put(Dst, 11371, def_reg as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 11356, def_reg as c_int);
                }
            }
    } else if (*insn).op == IR_NEG {
        // ASM_REG_OP neg, insn->type, def_reg
            match ir_type_size[(*insn).type_ as usize] {
                1 => {
        dasm_put(Dst, 11378, def_reg as c_int);
                }
                2 => {
        dasm_put(Dst, 11385, def_reg as c_int);
                }
                4 => {
        dasm_put(Dst, 11386, def_reg as c_int);
                }
                8 => {
        dasm_put(Dst, 11393, def_reg as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 11378, def_reg as c_int);
                }
            }
    } else {
        debug_assert!((*insn).op == IR_BSWAP);
        match ir_type_size[(*insn).type_ as usize] {
            4 => {
                // bswap Rd(def_reg)
                dasm_put(Dst, 11400, def_reg as c_int);
            }
            8 => {
                debug_assert!(core::mem::size_of::<*mut c_void>() == 8);
                // bswap Rq(def_reg)
dasm_put(Dst, 11406, def_reg as c_int);
            }
            _ => {
                debug_assert!(false);
                // bswap Rd(def_reg)
                dasm_put(Dst, 11400, def_reg as c_int);
            }
        }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_bit_count (ir_emit_x86.h:14428-15220).
pub unsafe fn ir_emit_bit_count(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];

    debug_assert!(def_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE {
        if ir_reg_spilled(op1_reg) {
            op1_reg = ir_reg_num(op1_reg);
            ir_emit_load(ctx, type_, op1_reg, op1);
        }
        match ir_type_size[(*insn).type_ as usize] {
            2 => {
                if (*insn).op == IR_CTLZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // lzcnt Rw(def_reg), Rw(op1_reg)
                        dasm_put(Dst, 11412, def_reg as c_int, op1_reg as c_int);
                    } else {
                        // bsr Rw(def_reg), Rw(op1_reg)
                        // xor Rw(def_reg), 0xf
                        dasm_put(Dst, 11424, def_reg as c_int, op1_reg as c_int, def_reg as c_int);
                    }
                } else if (*insn).op == IR_CTTZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // tzcnt Rw(def_reg), Rw(op1_reg)
                        dasm_put(Dst, 11442, def_reg as c_int, op1_reg as c_int);
                    } else {
                        // bsf Rw(def_reg), Rw(op1_reg)
                        dasm_put(Dst, 11454, def_reg as c_int, op1_reg as c_int);
                    }
                } else {
                    debug_assert!((*insn).op == IR_CTPOP);
                    // popcnt Rw(def_reg), Rw(op1_reg)
                    dasm_put(Dst, 11464, def_reg as c_int, op1_reg as c_int);
                }
            }
            1 => {
'fallthrough: {
                //   movzx Rd(op1_reg), Rb(op1_reg)
                dasm_put(Dst, 2219, op1_reg as c_int, op1_reg as c_int);
                if (*insn).op == IR_CTLZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // lzcnt Rd(def_reg), Rd(op1_reg)
                        // sub Rd(def_reg), 24
                        dasm_put(Dst, 11476, def_reg as c_int, op1_reg as c_int, def_reg as c_int);
                    } else {
                        // bsr Rd(def_reg), Rd(op1_reg)
                        // xor Rw(def_reg), 0x7
                        dasm_put(Dst, 11493, def_reg as c_int, op1_reg as c_int, def_reg as c_int);
                    }
                    break 'fallthrough;
                }
                // fallthrough
                if (*insn).op == IR_CTLZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // lzcnt Rd(def_reg), Rd(op1_reg)
                        dasm_put(Dst, 11413, def_reg as c_int, op1_reg as c_int);
                    } else {
                        // bsr Rd(def_reg), Rd(op1_reg)
                        // xor Rw(def_reg), 0x1f
                        dasm_put(Dst, 11510, def_reg as c_int, op1_reg as c_int, def_reg as c_int);
                    }
                } else if (*insn).op == IR_CTTZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // tzcnt Rd(def_reg), Rd(op1_reg)
                        dasm_put(Dst, 11443, def_reg as c_int, op1_reg as c_int);
                    } else {
                        // bsf Rd(def_reg), Rd(op1_reg)
                        dasm_put(Dst, 11445, def_reg as c_int, op1_reg as c_int);
                    }
                } else {
                    debug_assert!((*insn).op == IR_CTPOP);
                    // popcnt Rd(def_reg), Rd(op1_reg)
                    dasm_put(Dst, 11465, def_reg as c_int, op1_reg as c_int);
                }
}
            }
            4 => {
                if (*insn).op == IR_CTLZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // lzcnt Rd(def_reg), Rd(op1_reg)
                        dasm_put(Dst, 11413, def_reg as c_int, op1_reg as c_int);
                    } else {
                        // bsr Rd(def_reg), Rd(op1_reg)
                        // xor Rw(def_reg), 0x1f
                        dasm_put(Dst, 11510, def_reg as c_int, op1_reg as c_int, def_reg as c_int);
                    }
                } else if (*insn).op == IR_CTTZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // tzcnt Rd(def_reg), Rd(op1_reg)
                        dasm_put(Dst, 11443, def_reg as c_int, op1_reg as c_int);
                    } else {
                        // bsf Rd(def_reg), Rd(op1_reg)
                        dasm_put(Dst, 11445, def_reg as c_int, op1_reg as c_int);
                    }
                } else {
                    debug_assert!((*insn).op == IR_CTPOP);
                    // popcnt Rd(def_reg), Rd(op1_reg)
                    dasm_put(Dst, 11465, def_reg as c_int, op1_reg as c_int);
                }
            }
            8 => {
                if (*insn).op == IR_CTLZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // lzcnt Rq(def_reg), Rq(op1_reg)
                        dasm_put(Dst, 11527, def_reg as c_int, op1_reg as c_int);
                    } else {
                        // bsr Rq(def_reg), Rq(op1_reg)
                        // xor Rw(def_reg), 0x3f
                        dasm_put(Dst, 11538, def_reg as c_int, op1_reg as c_int, def_reg as c_int);
                    }
                } else if (*insn).op == IR_CTTZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // tzcnt Rq(def_reg), Rq(op1_reg)
                        dasm_put(Dst, 11555, def_reg as c_int, op1_reg as c_int);
                    } else {
                        // bsf Rq(def_reg), Rq(op1_reg)
                        dasm_put(Dst, 11557, def_reg as c_int, op1_reg as c_int);
                    }
                } else {
                    debug_assert!((*insn).op == IR_CTPOP);
                    // popcnt Rq(def_reg), Rq(op1_reg)
                    dasm_put(Dst, 11566, def_reg as c_int, op1_reg as c_int);
                }
            }
            _ => {
                debug_assert!(false);
                if (*insn).op == IR_CTLZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // lzcnt Rw(def_reg), Rw(op1_reg)
                        dasm_put(Dst, 11412, def_reg as c_int, op1_reg as c_int);
                    } else {
                        // bsr Rw(def_reg), Rw(op1_reg)
                        // xor Rw(def_reg), 0xf
                        dasm_put(Dst, 11424, def_reg as c_int, op1_reg as c_int, def_reg as c_int);
                    }
                } else if (*insn).op == IR_CTTZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // tzcnt Rw(def_reg), Rw(op1_reg)
                        dasm_put(Dst, 11442, def_reg as c_int, op1_reg as c_int);
                    } else {
                        // bsf Rw(def_reg), Rw(op1_reg)
                        dasm_put(Dst, 11454, def_reg as c_int, op1_reg as c_int);
                    }
                } else {
                    debug_assert!((*insn).op == IR_CTPOP);
                    // popcnt Rw(def_reg), Rw(op1_reg)
                    dasm_put(Dst, 11464, def_reg as c_int, op1_reg as c_int);
                }
            }
        }
    } else {
        let mem: ir_mem;

        if ir_rule(ctx, op1) & IR_FUSED != 0 {
            mem = ir_fuse_load(ctx, def, op1);
        } else {
            mem = ir_ref_spill_slot(ctx, op1);
        }
        match ir_type_size[(*insn).type_ as usize] {
            2 => {
                if (*insn).op == IR_CTLZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // ASM_TXT_TMEM_OP lzcnt, Rw(def_reg), word, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11577, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11589, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11603, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11617, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11634, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11648, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11665, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11679, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11589, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11696, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    } else {
                        // ASM_TXT_TMEM_OP bsr, Rw(def_reg), word, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11713, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11723, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11735, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11747, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11762, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11774, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11789, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11801, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11723, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11816, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                        // xor Rw(def_reg), 0xf
                        dasm_put(Dst, 11433, def_reg as c_int);
                    }
                } else if (*insn).op == IR_CTTZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // ASM_TXT_TMEM_OP tzcnt, Rw(def_reg), word, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11831, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11843, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11857, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11871, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11888, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11902, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11919, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11933, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11843, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11950, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    } else {
                        // ASM_TXT_TMEM_OP bsf, Rw(def_reg), word, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11967, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11977, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11989, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12001, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12016, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12028, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12043, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12055, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11977, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12070, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    }
                } else {
                    // ASM_TXT_TMEM_OP popcnt, Rw(def_reg), word, mem
                        {
                            let offset: i32 = ir_mem_offset(mem);
                            let base: i32 = ir_mem_base(mem) as i32;
                            let index: i32 = ir_mem_index(mem) as i32;
                            let scale: i32 = ir_mem_scale(mem);
                        if index == IR_REG_NONE as i32 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12085, def_reg as c_int, offset);
                                } else {
                    dasm_put(Dst, 12097, def_reg as c_int, base as c_int, offset);
                                }
                            } else if scale == 8 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12111, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12125, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else if scale == 4 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12142, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12156, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else if scale == 2 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12173, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12187, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else {
                                debug_assert!(scale == 1);
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12097, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12204, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            }
                        }
                }
            }
            4 => {
                if (*insn).op == IR_CTLZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // ASM_TXT_TMEM_OP lzcnt, Rd(def_reg), dword, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11578, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11590, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11604, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11618, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11635, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11649, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11666, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11680, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11590, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11697, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    } else {
                        // ASM_TXT_TMEM_OP bsr, Rd(def_reg), dword, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11580, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11592, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11606, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11620, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11637, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11651, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11668, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11682, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11592, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11699, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                        // xor Rw(def_reg), 0x1f
                        dasm_put(Dst, 11518, def_reg as c_int);
                    }
                } else if (*insn).op == IR_CTTZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // ASM_TXT_TMEM_OP tzcnt, Rd(def_reg), dword, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11832, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11844, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11858, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11872, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11889, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11903, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11920, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11934, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11844, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11951, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    } else {
                        // ASM_TXT_TMEM_OP bsf, Rd(def_reg), dword, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11834, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11846, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11860, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11874, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11891, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11905, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11922, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11936, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11846, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11953, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    }
                } else {
                    // ASM_TXT_TMEM_OP popcnt, Rd(def_reg), dword, mem
                        {
                            let offset: i32 = ir_mem_offset(mem);
                            let base: i32 = ir_mem_base(mem) as i32;
                            let index: i32 = ir_mem_index(mem) as i32;
                            let scale: i32 = ir_mem_scale(mem);
                        if index == IR_REG_NONE as i32 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12086, def_reg as c_int, offset);
                                } else {
                    dasm_put(Dst, 12098, def_reg as c_int, base as c_int, offset);
                                }
                            } else if scale == 8 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12112, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12126, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else if scale == 4 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12143, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12157, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else if scale == 2 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12174, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12188, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else {
                                debug_assert!(scale == 1);
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12098, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12205, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            }
                        }
                }
            }
            8 => {
                if (*insn).op == IR_CTLZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // ASM_TXT_TMEM_OP lzcnt, Rq(def_reg), qword, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12221, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12232, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12245, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12258, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12274, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12287, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12303, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12316, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12232, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12332, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    } else {
                        // ASM_TXT_TMEM_OP bsr, Rq(def_reg), qword, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12223, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12234, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12247, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12260, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12276, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12289, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12305, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12318, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12234, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12334, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                        // xor Rw(def_reg), 0x3f
                        dasm_put(Dst, 11546, def_reg as c_int);
                    }
                } else if (*insn).op == IR_CTTZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // ASM_TXT_TMEM_OP tzcnt, Rq(def_reg), qword, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12348, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12359, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12372, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12385, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12401, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12414, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12430, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12443, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12359, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12459, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    } else {
                        // ASM_TXT_TMEM_OP bsf, Rq(def_reg), qword, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12350, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12361, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12374, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12387, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12403, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12416, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12432, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12445, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12361, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12461, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    }
                } else {
                    // ASM_TXT_TMEM_OP popcnt, Rq(def_reg), qword, mem
                        {
                            let offset: i32 = ir_mem_offset(mem);
                            let base: i32 = ir_mem_base(mem) as i32;
                            let index: i32 = ir_mem_index(mem) as i32;
                            let scale: i32 = ir_mem_scale(mem);
                        if index == IR_REG_NONE as i32 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12475, def_reg as c_int, offset);
                                } else {
                    dasm_put(Dst, 12486, def_reg as c_int, base as c_int, offset);
                                }
                            } else if scale == 8 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12499, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12512, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else if scale == 4 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12528, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12541, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else if scale == 2 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12557, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12570, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else {
                                debug_assert!(scale == 1);
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12486, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12586, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            }
                        }
                }
            }
            _ => {
                debug_assert!(false);
                if (*insn).op == IR_CTLZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // ASM_TXT_TMEM_OP lzcnt, Rw(def_reg), word, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11577, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11589, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11603, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11617, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11634, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11648, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11665, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11679, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11589, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11696, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    } else {
                        // ASM_TXT_TMEM_OP bsr, Rw(def_reg), word, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11713, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11723, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11735, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11747, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11762, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11774, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11789, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11801, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11723, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11816, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                        // xor Rw(def_reg), 0xf
                        dasm_put(Dst, 11433, def_reg as c_int);
                    }
                } else if (*insn).op == IR_CTTZ {
                    if (*ctx).mflags & IR_X86_BMI1 != 0 {
                        // ASM_TXT_TMEM_OP tzcnt, Rw(def_reg), word, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11831, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11843, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11857, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11871, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11888, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11902, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11919, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11933, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11843, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11950, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    } else {
                        // ASM_TXT_TMEM_OP bsf, Rw(def_reg), word, mem
                            {
                                let offset: i32 = ir_mem_offset(mem);
                                let base: i32 = ir_mem_base(mem) as i32;
                                let index: i32 = ir_mem_index(mem) as i32;
                                let scale: i32 = ir_mem_scale(mem);
                            if index == IR_REG_NONE as i32 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11967, def_reg as c_int, offset);
                                    } else {
                        dasm_put(Dst, 11977, def_reg as c_int, base as c_int, offset);
                                    }
                                } else if scale == 8 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11989, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12001, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 4 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12016, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12028, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else if scale == 2 {
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 12043, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12055, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                } else {
                                    debug_assert!(scale == 1);
                                    if base == IR_REG_NONE as i32 {
                        dasm_put(Dst, 11977, def_reg as c_int, index as c_int, offset);
                                    } else {
                        dasm_put(Dst, 12070, def_reg as c_int, index as c_int, base as c_int, offset);
                                    }
                                }
                            }
                    }
                } else {
                    // ASM_TXT_TMEM_OP popcnt, Rw(def_reg), word, mem
                        {
                            let offset: i32 = ir_mem_offset(mem);
                            let base: i32 = ir_mem_base(mem) as i32;
                            let index: i32 = ir_mem_index(mem) as i32;
                            let scale: i32 = ir_mem_scale(mem);
                        if index == IR_REG_NONE as i32 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12085, def_reg as c_int, offset);
                                } else {
                    dasm_put(Dst, 12097, def_reg as c_int, base as c_int, offset);
                                }
                            } else if scale == 8 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12111, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12125, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else if scale == 4 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12142, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12156, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else if scale == 2 {
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12173, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12187, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            } else {
                                debug_assert!(scale == 1);
                                if base == IR_REG_NONE as i32 {
                    dasm_put(Dst, 12097, def_reg as c_int, index as c_int, offset);
                                } else {
                    dasm_put(Dst, 12204, def_reg as c_int, index as c_int, base as c_int, offset);
                                }
                            }
                        }
                }
            }
        }
    }

    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_ctpop (ir_emit_x86.h:15222-15376).
pub unsafe fn ir_emit_ctpop(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let tmp_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];
    let const_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[3];

    debug_assert!(def_reg != IR_REG_NONE && tmp_reg != IR_REG_NONE);
    if op1_reg == IR_REG_NONE {
        ir_emit_load(ctx, type_, def_reg, op1);
        if ir_type_size[(*insn).type_ as usize] == 1 {
            // movzx Rd(def_reg), Rb(def_reg)
            dasm_put(Dst, 2219, def_reg as c_int, def_reg as c_int);
        } else if ir_type_size[(*insn).type_ as usize] == 2 {
            // movzx Rd(def_reg), Rw(def_reg)
            dasm_put(Dst, 2201, def_reg as c_int, def_reg as c_int);
        }
    } else {
        if ir_reg_spilled(op1_reg) {
            op1_reg = ir_reg_num(op1_reg);
            ir_emit_load(ctx, type_, op1_reg, op1);
        }
        match ir_type_size[(*insn).type_ as usize] {
            1 => {
                // movzx Rd(def_reg), Rb(op1_reg)
                dasm_put(Dst, 2219, def_reg as c_int, op1_reg as c_int);
            }
            2 => {
                // movzx Rd(def_reg), Rw(op1_reg)
                dasm_put(Dst, 2201, def_reg as c_int, op1_reg as c_int);
            }
            4 => {
                // mov Rd(def_reg), Rd(op1_reg)
                dasm_put(Dst, 2157, op1_reg as c_int, def_reg as c_int);
            }
            8 => {
                // mov Rq(def_reg), Rq(op1_reg)
dasm_put(Dst, 945, op1_reg as c_int, def_reg as c_int);
            }
            _ => {
                debug_assert!(false);
                // movzx Rd(def_reg), Rb(op1_reg)
                dasm_put(Dst, 2219, def_reg as c_int, op1_reg as c_int);
            }
        }
    }
    match ir_type_size[(*insn).type_ as usize] {
        1 => {
            // mov Rd(tmp_reg), Rd(def_reg)
            // shr Rd(def_reg), 1
            // and Rd(def_reg), 0x55
            // sub Rd(tmp_reg), Rd(def_reg)
            // mov Rd(def_reg), Rd(tmp_reg)
            // and Rd(def_reg), 0x33
            // shr Rd(tmp_reg), 2
            // and Rd(tmp_reg), 0x33
            // add Rd(tmp_reg), Rd(def_reg)
            // mov Rd(def_reg), Rd(tmp_reg)
            // shr Rd(def_reg), 4
            // add Rd(def_reg), Rd(tmp_reg)
            // and Rd(def_reg), 0x0f
            dasm_put(Dst, 12602, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int);
        }
        2 => {
            // mov Rd(tmp_reg), Rd(def_reg)
            // shr Rd(def_reg), 1
            // and Rd(def_reg), 0x5555
            // sub Rd(tmp_reg), Rd(def_reg)
            // mov Rd(def_reg), Rd(tmp_reg)
            // and Rd(def_reg), 0x3333
            // shr Rd(tmp_reg), 2
            // and Rd(tmp_reg), 0x3333
            // add Rd(tmp_reg), Rd(def_reg)
            // mov Rd(def_reg), Rd(tmp_reg)
            // shr Rd(def_reg), 4
            // add Rd(def_reg), Rd(tmp_reg)
            // and Rd(def_reg), 0x0f0f
            // mov Rd(tmp_reg), Rd(def_reg)
            dasm_put(Dst, 12686, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int);
            // shr Rd(tmp_reg), 8
            // and Rd(def_reg), 0x0f
            // add Rd(def_reg), Rd(tmp_reg)
            dasm_put(Dst, 12782, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int, def_reg as c_int);
        }
        4 => {
            // mov Rd(tmp_reg), Rd(def_reg)
            // shr Rd(def_reg), 1
            // and Rd(def_reg), 0x55555555
            // sub Rd(tmp_reg), Rd(def_reg)
            // mov Rd(def_reg), Rd(tmp_reg)
            // and Rd(def_reg), 0x33333333
            // shr Rd(tmp_reg), 2
            // and Rd(tmp_reg), 0x33333333
            // add Rd(tmp_reg), Rd(def_reg)
            // mov Rd(def_reg), Rd(tmp_reg)
            // shr Rd(def_reg), 4
            // add Rd(def_reg), Rd(tmp_reg)
            // and Rd(def_reg), 0x0f0f0f0f
            // imul Rd(def_reg), 0x01010101
            dasm_put(Dst, 12809, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int);
            // shr Rd(def_reg), 24
            dasm_put(Dst, 12905, def_reg as c_int, def_reg as c_int, def_reg as c_int);
        }
        8 => {
            debug_assert!(const_reg != IR_REG_NONE);
            // mov Rq(tmp_reg), Rq(def_reg)
            // shr Rq(def_reg), 1
            // mov64 Rq(const_reg), 0x5555555555555555
            // and Rq(def_reg), Rq(const_reg)
            // sub Rq(tmp_reg), Rq(def_reg)
            // mov Rq(def_reg), Rq(tmp_reg)
            // mov64 Rq(const_reg), 0x3333333333333333
            // and Rq(def_reg), Rq(const_reg)
            // shr Rq(tmp_reg), 2
            // and Rq(tmp_reg), Rq(const_reg)
            // add Rq(tmp_reg), Rq(def_reg)
            dasm_put(Dst, 12923, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, const_reg as c_int, (0x5555555555555555u64 as u32) as c_int, ((0x5555555555555555u64 >> 32) as u32) as c_int, const_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, const_reg as c_int, (0x3333333333333333u64 as u32) as c_int, ((0x3333333333333333u64 >> 32) as u32) as c_int, const_reg as c_int, def_reg as c_int, tmp_reg as c_int, const_reg as c_int, tmp_reg as c_int);
            // mov Rq(def_reg), Rq(tmp_reg)
            // shr Rq(def_reg), 4
            // add Rq(def_reg), Rq(tmp_reg)
            // mov64 Rq(const_reg), 0x0f0f0f0f0f0f0f0f
            // and Rq(def_reg), Rq(const_reg)
            // mov64 Rq(const_reg), 0x0101010101010101
            // imul Rq(def_reg), Rq(const_reg)
            // shr Rq(def_reg), 56
dasm_put(Dst, 12989, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, const_reg as c_int, (0x0f0f0f0f0f0f0f0fu64 as u32) as c_int, ((0x0f0f0f0f0f0f0f0fu64 >> 32) as u32) as c_int, const_reg as c_int, def_reg as c_int, const_reg as c_int, (0x0101010101010101u64 as u32) as c_int, ((0x0101010101010101u64 >> 32) as u32) as c_int, def_reg as c_int, const_reg as c_int, def_reg as c_int);
        }
        _ => {
            debug_assert!(false);
            // mov Rd(tmp_reg), Rd(def_reg)
            // shr Rd(def_reg), 1
            // and Rd(def_reg), 0x55
            // sub Rd(tmp_reg), Rd(def_reg)
            // mov Rd(def_reg), Rd(tmp_reg)
            // and Rd(def_reg), 0x33
            // shr Rd(tmp_reg), 2
            // and Rd(tmp_reg), 0x33
            // add Rd(tmp_reg), Rd(def_reg)
            // mov Rd(def_reg), Rd(tmp_reg)
            // shr Rd(def_reg), 4
            // add Rd(def_reg), Rd(tmp_reg)
            // and Rd(def_reg), 0x0f
            dasm_put(Dst, 12602, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, def_reg as c_int);
        }
    }

    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_mem_op_int (ir_emit_x86.h:15378-16159).
pub unsafe fn ir_emit_mem_op_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn, rule: u32)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let op_insn: *mut ir_insn = (*ctx).ir_base.offset((*insn).op3 as isize);
    let type_: ir_type = (*op_insn).type_ as ir_type;
    let mem: ir_mem;

    if (*insn).op == IR_STORE {
        mem = ir_fuse_mem(ctx, def, def, insn, (*(*ctx).regs.offset(def as isize))[2]);
    } else {
        debug_assert!((*insn).op == IR_VSTORE);
        mem = ir_var_spill_slot(ctx, (*insn).op2);
    }

    if rule == IR_MEM_INC {
        // ASM_MEM_OP inc, type, mem
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13050, offset);
                }
                2 => {
        dasm_put(Dst, 13056, offset);
                }
                4 => {
        dasm_put(Dst, 13057, offset);
                }
                8 => {
        dasm_put(Dst, 13063, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13050, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13070, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13079, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13080, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13089, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13070, base as c_int, offset);
                }
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13098, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13107, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13108, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13117, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13098, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13126, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13138, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13139, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13151, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13126, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13163, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13172, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13173, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13182, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13163, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13191, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13203, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13204, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13216, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13191, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13228, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13237, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13238, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13247, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13228, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13256, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13268, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13269, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13281, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13256, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13070, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13079, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13080, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13089, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13070, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13293, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13305, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13306, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13318, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13293, index as c_int, base as c_int, offset);
                }
            }
                    }
                }
            }
    } else if rule == IR_MEM_DEC {
        // ASM_MEM_OP dec, type, mem
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13330, offset);
                }
                2 => {
        dasm_put(Dst, 13336, offset);
                }
                4 => {
        dasm_put(Dst, 13337, offset);
                }
                8 => {
        dasm_put(Dst, 13343, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13330, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13350, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13359, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13360, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13369, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13350, base as c_int, offset);
                }
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13378, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13387, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13388, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13397, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13378, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13406, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13418, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13419, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13431, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13406, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13443, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13452, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13453, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13462, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13443, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13471, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13483, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13484, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13496, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13471, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13508, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13517, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13518, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13527, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13508, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13536, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13548, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13549, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13561, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13536, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13350, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13359, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13360, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13369, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13350, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13573, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13585, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13586, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13598, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13573, index as c_int, base as c_int, offset);
                }
            }
                    }
                }
            }
    } else if (*op_insn).op == IR_NOT {
        // ASM_MEM_OP not, type, mem
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13610, offset);
                }
                2 => {
        dasm_put(Dst, 13616, offset);
                }
                4 => {
        dasm_put(Dst, 13617, offset);
                }
                8 => {
        dasm_put(Dst, 13623, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13610, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13630, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13639, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13640, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13649, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13630, base as c_int, offset);
                }
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13658, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13667, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13668, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13677, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13658, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13686, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13698, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13699, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13711, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13686, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13723, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13732, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13733, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13742, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13723, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13751, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13763, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13764, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13776, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13751, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13788, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13797, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13798, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13807, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13788, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13816, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13828, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13829, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13841, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13816, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13630, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13639, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13640, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13649, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13630, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13853, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13865, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13866, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13878, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13853, index as c_int, base as c_int, offset);
                }
            }
                    }
                }
            }
    } else {
        debug_assert!((*op_insn).op == IR_NEG);
        // ASM_MEM_OP neg, type, mem
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13890, offset);
                }
                2 => {
        dasm_put(Dst, 13896, offset);
                }
                4 => {
        dasm_put(Dst, 13897, offset);
                }
                8 => {
        dasm_put(Dst, 13903, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13890, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13910, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13919, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13920, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13929, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13910, base as c_int, offset);
                }
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13938, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13947, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13948, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13957, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13938, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13966, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13978, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13979, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13991, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13966, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14003, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 14012, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 14013, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14022, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14003, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14031, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 14043, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 14044, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14056, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14031, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14068, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 14077, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 14078, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14087, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14068, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14096, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 14108, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 14109, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14121, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14096, index as c_int, base as c_int, offset);
                }
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 13910, index as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 13919, index as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 13920, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 13929, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 13910, index as c_int, offset);
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14133, index as c_int, base as c_int, offset);
                }
                2 => {
        dasm_put(Dst, 14145, index as c_int, base as c_int, offset);
                }
                4 => {
        dasm_put(Dst, 14146, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14158, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14133, index as c_int, base as c_int, offset);
                }
            }
                    }
                }
            }
    }
}

/// ir_emit_abs_int (ir_emit_x86.h:16161-16217).
pub unsafe fn ir_emit_abs_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];

    debug_assert!(def_reg != IR_REG_NONE && op1_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }

    debug_assert!(def_reg != op1_reg);

    ir_emit_mov(ctx, (*insn).type_ as ir_type, def_reg, op1_reg);
    // ASM_REG_OP neg, insn->type, def_reg
        match ir_type_size[(*insn).type_ as usize] {
            1 => {
    dasm_put(Dst, 11378, def_reg as c_int);
            }
            2 => {
    dasm_put(Dst, 11385, def_reg as c_int);
            }
            4 => {
    dasm_put(Dst, 11386, def_reg as c_int);
            }
            8 => {
    dasm_put(Dst, 11393, def_reg as c_int);
            }
            _ => {
                debug_assert!(false);
    dasm_put(Dst, 11378, def_reg as c_int);
            }
        }
    // ASM_REG_REG_OP2, cmovs, type, def_reg, op1_reg
        match ir_type_size[type_ as usize] {
            1 | 2 => {
    dasm_put(Dst, 14170, def_reg as c_int, op1_reg as c_int);
            }
            4 => {
    dasm_put(Dst, 14171, def_reg as c_int, op1_reg as c_int);
            }
            8 => {
    dasm_put(Dst, 14180, def_reg as c_int, op1_reg as c_int);
            }
            _ => {
                debug_assert!(false);
    dasm_put(Dst, 14170, def_reg as c_int, op1_reg as c_int);
            }
        }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_bool_not (ir_emit_x86.h:16219-16248).
pub unsafe fn ir_emit_bool_not(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*(*ctx).ir_base.offset((*insn).op1 as isize)).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];

    debug_assert!(def_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }

    if def_reg != op1_reg {
        // mov Rb(def_reg), Rb(op1_reg)
        dasm_put(Dst, 2148, op1_reg as c_int, def_reg as c_int);
    }

    // xor Rb(def_reg), 1
    dasm_put(Dst, 14189, def_reg as c_int);

    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_bool_not_int (ir_emit_x86.h:16250-16486).
pub unsafe fn ir_emit_bool_not_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*(*ctx).ir_base.offset((*insn).op1 as isize)).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];

    debug_assert!(def_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }

    if op1_reg != IR_REG_NONE {
        // ASM_REG_REG_OP test, type, op1_reg, op1_reg
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8436, op1_reg as c_int, op1_reg as c_int);
                }
                2 => {
        dasm_put(Dst, 8444, op1_reg as c_int, op1_reg as c_int);
                }
                4 => {
        dasm_put(Dst, 8445, op1_reg as c_int, op1_reg as c_int);
                }
                8 => {
        dasm_put(Dst, 8453, op1_reg as c_int, op1_reg as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8436, op1_reg as c_int, op1_reg as c_int);
                }
            }
    } else {
        let mem: ir_mem = ir_ref_spill_slot(ctx, op1);

        // ASM_MEM_IMM_OP cmp, type, mem, 0
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14197, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14203, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14211, offset);
                }
                8 => {
        dasm_put(Dst, 14217, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14197, offset, (0 & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14224, base as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14233, base as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14243, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14252, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14224, base as c_int, offset, (0 & 0xff));
                }
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14261, index as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14270, index as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14281, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14290, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14261, index as c_int, offset, (0 & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14299, index as c_int, base as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14311, index as c_int, base as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14324, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14336, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14299, index as c_int, base as c_int, offset, (0 & 0xff));
                }
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14348, index as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14357, index as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14368, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14377, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14348, index as c_int, offset, (0 & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14386, index as c_int, base as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14398, index as c_int, base as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14411, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14423, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14386, index as c_int, base as c_int, offset, (0 & 0xff));
                }
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14435, index as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14444, index as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14455, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14464, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14435, index as c_int, offset, (0 & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14473, index as c_int, base as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14485, index as c_int, base as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14498, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14510, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14473, index as c_int, base as c_int, offset, (0 & 0xff));
                }
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14224, index as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14233, index as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14243, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14252, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14224, index as c_int, offset, (0 & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14522, index as c_int, base as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14534, index as c_int, base as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14547, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14559, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14522, index as c_int, base as c_int, offset, (0 & 0xff));
                }
            }
                    }
                }
            }
    }
    // sete Rb(def_reg)
    dasm_put(Dst, 14571, def_reg as c_int);

    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, type_, def, def_reg);
    }
}

/// ir_emit_mul_div_mod (ir_emit_x86.h:16488-17487).
pub unsafe fn ir_emit_mul_div_mod(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let op2: ir_ref = (*insn).op2;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];
    let mem: ir_mem;

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if op1_reg != IR_REG_RAX {
        if op1_reg != IR_REG_NONE {
            ir_emit_mov(ctx, type_, IR_REG_RAX, op1_reg);
        } else {
            ir_emit_load(ctx, type_, IR_REG_RAX, op1);
        }
    }
    if op2_reg == IR_REG_NONE && op1 == op2 {
        op2_reg = IR_REG_RAX;
    } else if op2_reg != IR_REG_NONE {
        if ir_reg_spilled(op2_reg) {
            op2_reg = ir_reg_num(op2_reg);
            ir_emit_load(ctx, type_, op2_reg, op2);
        }
    } else if (ir_is_const_ref(op2)
     && ((*insn).op == IR_MUL || (*insn).op == IR_MUL_OV)) {
        op2_reg = IR_REG_RDX;
        ir_emit_load(ctx, type_, op2_reg, op2);
    }
    if (*insn).op == IR_MUL || (*insn).op == IR_MUL_OV {
        if ir_is_type_signed((*insn).type_) {
            if op2_reg != IR_REG_NONE {
                // ASM_REG_OP imul, type, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14578, op2_reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 14585, op2_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 14586, op2_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 14593, op2_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14578, op2_reg as c_int);
                        }
                    }
            } else {
                if ir_rule(ctx, op2) & IR_FUSED != 0 {
                    mem = ir_fuse_load(ctx, def, op2);
                } else {
                    mem = ir_ref_spill_slot(ctx, op2);
                }
                // ASM_MEM_OP imul, type, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14600, offset);
                        }
                        2 => {
                dasm_put(Dst, 14606, offset);
                        }
                        4 => {
                dasm_put(Dst, 14607, offset);
                        }
                        8 => {
                dasm_put(Dst, 14613, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14600, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14620, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14629, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14630, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14639, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14620, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14648, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14657, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14658, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14667, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14648, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14676, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14688, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14689, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14701, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14676, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14713, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14722, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14723, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14732, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14713, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14741, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14753, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14754, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14766, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14741, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14778, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14787, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14788, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14797, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14778, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14806, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14818, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14819, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14831, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14806, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14620, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14629, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14630, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14639, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14620, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14843, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14855, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14856, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14868, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14843, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
        } else {
            if op2_reg != IR_REG_NONE {
                // ASM_REG_OP mul, type, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14880, op2_reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 14887, op2_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 14888, op2_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 14895, op2_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14880, op2_reg as c_int);
                        }
                    }
            } else {
                if ir_rule(ctx, op2) & IR_FUSED != 0 {
                    mem = ir_fuse_load(ctx, def, op2);
                } else {
                    mem = ir_ref_spill_slot(ctx, op2);
                }
                // ASM_MEM_OP mul, type, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14902, offset);
                        }
                        2 => {
                dasm_put(Dst, 14908, offset);
                        }
                        4 => {
                dasm_put(Dst, 14909, offset);
                        }
                        8 => {
                dasm_put(Dst, 14915, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14902, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14922, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14931, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14932, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14941, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14922, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14950, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14959, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14960, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14969, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14950, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14978, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14990, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14991, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15003, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14978, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15015, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15024, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15025, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15034, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15015, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15043, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15055, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15056, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15068, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15043, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15080, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15089, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15090, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15099, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15080, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15108, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15120, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15121, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15133, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15108, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 14922, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 14931, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 14932, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 14941, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 14922, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15145, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15157, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15158, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15170, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15145, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
        }
    } else {
        if ir_is_type_signed(type_ as u8) {
            if ir_type_size[type_ as usize] == 8 {
                // cqo
                dasm_put(Dst, 15182);
            } else if ir_type_size[type_ as usize] == 4 {
                // cdq
                dasm_put(Dst, 15183);
            } else if ir_type_size[type_ as usize] == 2 {
                // cwd
                dasm_put(Dst, 15185);
            } else {
                // cbw
                dasm_put(Dst, 15188);
            }
            if op2_reg != IR_REG_NONE {
                // ASM_REG_OP idiv, type, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15191, op2_reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 15199, op2_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 15200, op2_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 15208, op2_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15191, op2_reg as c_int);
                        }
                    }
            } else {
                if ir_rule(ctx, op2) & IR_FUSED != 0 {
                    mem = ir_fuse_load(ctx, def, op2);
                } else {
                    mem = ir_ref_spill_slot(ctx, op2);
                }
                // ASM_MEM_OP idiv, type, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15216, offset);
                        }
                        2 => {
                dasm_put(Dst, 15222, offset);
                        }
                        4 => {
                dasm_put(Dst, 15223, offset);
                        }
                        8 => {
                dasm_put(Dst, 15229, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15216, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15236, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15245, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15246, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15255, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15236, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15264, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15273, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15274, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15283, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15264, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15292, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15304, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15305, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15317, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15292, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15329, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15338, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15339, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15348, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15329, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15357, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15369, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15370, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15382, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15357, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15394, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15403, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15404, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15413, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15394, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15422, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15434, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15435, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15447, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15422, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15236, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15245, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15246, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15255, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15236, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15459, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15471, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15472, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15484, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15459, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
        } else {
            if ir_type_size[type_ as usize] == 1 {
                // movzx ax, al
                dasm_put(Dst, 15496);
            } else {
                // ASM_REG_REG_OP xor, type, IR_REG_RDX, IR_REG_RDX
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 40, IR_REG_RDX as c_int, IR_REG_RDX as c_int);
                        }
                        2 => {
                dasm_put(Dst, 48, IR_REG_RDX as c_int, IR_REG_RDX as c_int);
                        }
                        4 => {
                dasm_put(Dst, 49, IR_REG_RDX as c_int, IR_REG_RDX as c_int);
                        }
                        8 => {
                dasm_put(Dst, 57, IR_REG_RDX as c_int, IR_REG_RDX as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 40, IR_REG_RDX as c_int, IR_REG_RDX as c_int);
                        }
                    }
            }
            if op2_reg != IR_REG_NONE {
                // ASM_REG_OP div, type, op2_reg
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15501, op2_reg as c_int);
                        }
                        2 => {
                dasm_put(Dst, 15509, op2_reg as c_int);
                        }
                        4 => {
                dasm_put(Dst, 15510, op2_reg as c_int);
                        }
                        8 => {
                dasm_put(Dst, 15518, op2_reg as c_int);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15501, op2_reg as c_int);
                        }
                    }
            } else {
                if ir_rule(ctx, op2) & IR_FUSED != 0 {
                    mem = ir_fuse_load(ctx, def, op2);
                } else {
                    mem = ir_ref_spill_slot(ctx, op2);
                }
                // ASM_MEM_OP div, type, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15526, offset);
                        }
                        2 => {
                dasm_put(Dst, 15532, offset);
                        }
                        4 => {
                dasm_put(Dst, 15533, offset);
                        }
                        8 => {
                dasm_put(Dst, 15539, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15526, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15546, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15555, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15556, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15565, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15546, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15574, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15583, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15584, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15593, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15574, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15602, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15614, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15615, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15627, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15602, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15639, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15648, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15649, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15658, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15639, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15667, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15679, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15680, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15692, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15667, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15704, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15713, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15714, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15723, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15704, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15732, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15744, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15745, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15757, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15732, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15546, index as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15555, index as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15556, index as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15565, index as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15546, index as c_int, offset);
                        }
                    }
                            } else {
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 15769, index as c_int, base as c_int, offset);
                        }
                        2 => {
                dasm_put(Dst, 15781, index as c_int, base as c_int, offset);
                        }
                        4 => {
                dasm_put(Dst, 15782, index as c_int, base as c_int, offset);
                        }
                        8 => {
                dasm_put(Dst, 15794, index as c_int, base as c_int, offset);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 15769, index as c_int, base as c_int, offset);
                        }
                    }
                            }
                        }
                    }
            }
        }
    }

    if (*insn).op == IR_MUL || (*insn).op == IR_MUL_OV || (*insn).op == IR_DIV {
        if def_reg != IR_REG_NONE {
            if def_reg != IR_REG_RAX {
                ir_emit_mov(ctx, type_, def_reg, IR_REG_RAX);
            }
            if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
                ir_emit_store(ctx, type_, def, def_reg);
            }
        } else {
            ir_emit_store(ctx, type_, def, IR_REG_RAX);
        }
    } else {
        debug_assert!((*insn).op == IR_MOD);
        if ir_type_size[type_ as usize] == 1 {
            if def_reg != IR_REG_NONE {
                // mov al, ah
                dasm_put(Dst, 15806);
                if def_reg != IR_REG_RAX {
                    // mov Rb(def_reg), al
                    dasm_put(Dst, 15809, def_reg as c_int);
                }
                if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
                    ir_emit_store(ctx, type_, def, def_reg);
                }
            } else {
                let mut fp: ir_reg = 0;
                let offset: i32 = ir_ref_spill_slot_offset(ctx, def, &mut fp);

//?????
                // mov byte [Ra(fp)+offset], ah
                dasm_put(Dst, 15815, fp as c_int, offset);
            }
        } else {
            if def_reg != IR_REG_NONE {
                if def_reg != IR_REG_RDX {
                    ir_emit_mov(ctx, type_, def_reg, IR_REG_RDX);
                }
                if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
                    ir_emit_store(ctx, type_, def, def_reg);
                }
            } else {
                ir_emit_store(ctx, type_, def, IR_REG_RDX);
            }
        }
    }
}

/// ir_rodata (ir_emit_x86.h:17488-17502).
pub unsafe fn ir_rodata(ctx: *mut ir_ctx)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    dasm_put(Dst, 15823);
    if (*data).rodata_label == 0 {
        let label: c_int = { (*data).rodata_label = (*ctx).cfg_blocks_count as c_int + (*ctx).consts_count + 2; (*data).rodata_label };
        //=>label:
        dasm_put(Dst, 15825, label);
    }
}

/// ir_emit_op_fp (ir_emit_x86.h:17504-17617).
pub unsafe fn ir_emit_op_fp(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];

    debug_assert!(def_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if def_reg != op1_reg {
        if op1_reg != IR_REG_NONE {
            ir_emit_fp_mov(ctx, type_, def_reg, op1_reg);
        } else {
            ir_emit_load(ctx, type_, def_reg, op1);
        }
    }
    if (*insn).op == IR_NEG {
        if (*insn).type_ as ir_type == IR_DOUBLE as ir_type {
            if !(*data).double_neg_const {
                (*data).double_neg_const = true;
                ir_rodata(ctx);
                //->double_neg_const:
                dasm_put(Dst, 15827);
            }
            if (*ctx).mflags & IR_X86_AVX != 0 {
                // vxorpd xmm(def_reg-IR_REG_FP_FIRST), xmm(def_reg-IR_REG_FP_FIRST), [->double_neg_const]
                dasm_put(Dst, 15849, (def_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int);
            } else {
                // xorpd xmm(def_reg-IR_REG_FP_FIRST), [->double_neg_const]
                dasm_put(Dst, 15861, (def_reg - IR_REG_FP_FIRST) as c_int);
            }
        } else {
            debug_assert!((*insn).type_ as ir_type == IR_FLOAT as ir_type);
            if !(*data).float_neg_const {
                (*data).float_neg_const = true;
                ir_rodata(ctx);
                //->float_neg_const:
                dasm_put(Dst, 15871);
            }
            if (*ctx).mflags & IR_X86_AVX != 0 {
                // vxorps xmm(def_reg-IR_REG_FP_FIRST), xmm(def_reg-IR_REG_FP_FIRST), [->float_neg_const]
                dasm_put(Dst, 15893, (def_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int);
            } else {
                // xorps xmm(def_reg-IR_REG_FP_FIRST), [->float_neg_const]
                dasm_put(Dst, 15905, (def_reg - IR_REG_FP_FIRST) as c_int);
            }
        }
    } else {
        debug_assert!((*insn).op == IR_ABS);
        if (*insn).type_ as ir_type == IR_DOUBLE as ir_type {
            if !(*data).double_abs_const {
                (*data).double_abs_const = true;
                ir_rodata(ctx);
                //->double_abs_const:
                dasm_put(Dst, 15914);
            }
            if (*ctx).mflags & IR_X86_AVX != 0 {
                // vandpd xmm(def_reg-IR_REG_FP_FIRST), xmm(def_reg-IR_REG_FP_FIRST), [->double_abs_const]
                dasm_put(Dst, 15943, (def_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int);
            } else {
                // andpd xmm(def_reg-IR_REG_FP_FIRST), [->double_abs_const]
                dasm_put(Dst, 15955, (def_reg - IR_REG_FP_FIRST) as c_int);
            }
        } else {
            debug_assert!((*insn).type_ as ir_type == IR_FLOAT as ir_type);
            if !(*data).float_abs_const {
                (*data).float_abs_const = true;
                ir_rodata(ctx);
                //->float_abs_const:
                dasm_put(Dst, 15965);
            }
            if (*ctx).mflags & IR_X86_AVX != 0 {
                // vandps xmm(def_reg-IR_REG_FP_FIRST), xmm(def_reg-IR_REG_FP_FIRST), [->float_abs_const]
                dasm_put(Dst, 15990, (def_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int);
            } else {
                // andps xmm(def_reg-IR_REG_FP_FIRST), [->float_abs_const]
                dasm_put(Dst, 16002, (def_reg - IR_REG_FP_FIRST) as c_int);
            }
        }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, (*insn).type_ as ir_type, def, def_reg);
    }
}

/// ir_emit_binop_sse2 (ir_emit_x86.h:17619-18352).
pub unsafe fn ir_emit_binop_sse2(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let op2: ir_ref = (*insn).op2;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];

    debug_assert!(def_reg != IR_REG_NONE);

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if def_reg != op1_reg {
        if op1_reg != IR_REG_NONE {
            ir_emit_fp_mov(ctx, type_, def_reg, op1_reg);
        } else {
            ir_emit_load(ctx, type_, def_reg, op1);
        }
        if op1 == op2 {
            op2_reg = def_reg;
        }
    }
    if op2_reg != IR_REG_NONE {
        if ir_reg_spilled(op2_reg) {
            op2_reg = ir_reg_num(op2_reg);
            if op1 != op2 {
                ir_emit_load(ctx, type_, op2_reg, op2);
            }
        }
        match (*insn).op {
            IR_ADD => {
                // ASM_SSE2_REG_REG_OP adds, type, def_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16011, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16022, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            IR_SUB => {
                // ASM_SSE2_REG_REG_OP subs, type, def_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16033, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16044, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            IR_MUL => {
                // ASM_SSE2_REG_REG_OP muls, type, def_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16055, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16066, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            IR_DIV => {
                // ASM_SSE2_REG_REG_OP divs, type, def_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16077, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16088, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            IR_MIN => {
                // ASM_SSE2_REG_REG_OP mins, type, def_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16099, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16110, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            IR_MAX => {
                // ASM_SSE2_REG_REG_OP maxs, type, def_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16121, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16132, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_SSE2_REG_REG_OP adds, type, def_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16011, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16022, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
        }
    } else if ir_is_const_ref(op2) {
        let label: c_int = ir_get_const_label(ctx, op2);

        match (*insn).op {
            IR_ADD => {
                // ASM_SSE2_REG_TXT_OP adds, type, def_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16143, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16153, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            IR_SUB => {
                // ASM_SSE2_REG_TXT_OP subs, type, def_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16163, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16173, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            IR_MUL => {
                // ASM_SSE2_REG_TXT_OP muls, type, def_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16183, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16193, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            IR_DIV => {
                // ASM_SSE2_REG_TXT_OP divs, type, def_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16203, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16213, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            IR_MIN => {
                // ASM_SSE2_REG_TXT_OP mins, type, def_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16223, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16233, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            IR_MAX => {
                // ASM_SSE2_REG_TXT_OP maxs, type, def_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16243, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16253, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_SSE2_REG_TXT_OP adds, type, def_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16143, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16153, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
        }
    } else {
        let mem: ir_mem;

        if ir_rule(ctx, op2) & IR_FUSED != 0 {
            mem = ir_fuse_load(ctx, def, op2);
        } else {
            mem = ir_ref_spill_slot(ctx, op2);
        }
        match (*insn).op {
            IR_ADD => {
                // ASM_SSE2_REG_MEM_OP adds, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16263, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16274, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16285, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16298, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16311, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16324, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16337, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16353, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16369, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16382, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16395, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16411, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16427, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16440, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16453, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16469, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16285, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16298, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16485, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16501, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            IR_SUB => {
                // ASM_SSE2_REG_MEM_OP subs, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16517, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16528, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16539, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16552, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16565, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16578, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16591, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16607, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16623, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16636, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16649, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16665, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16681, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16694, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16707, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16723, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16539, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16552, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16739, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16755, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            IR_MUL => {
                // ASM_SSE2_REG_MEM_OP muls, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16771, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16782, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16793, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16806, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16819, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16832, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16845, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16861, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16877, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16890, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16903, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16919, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16935, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16948, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16961, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16977, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16793, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16806, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16993, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17009, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            IR_DIV => {
                // ASM_SSE2_REG_MEM_OP divs, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17025, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17036, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17047, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17060, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17073, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17086, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17099, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17115, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17131, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17144, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17157, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17173, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17189, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17202, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17215, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17231, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17047, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17060, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17247, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17263, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            IR_MIN => {
                // ASM_SSE2_REG_MEM_OP mins, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17279, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17290, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17301, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17314, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17327, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17340, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17353, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17369, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17385, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17398, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17411, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17427, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17443, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17456, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17469, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17485, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17301, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17314, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17501, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17517, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            IR_MAX => {
                // ASM_SSE2_REG_MEM_OP maxs, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17533, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17544, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17555, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17568, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17581, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17594, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17607, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17623, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17639, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17652, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17665, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17681, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17697, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17710, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17723, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17739, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17555, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17568, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17755, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17771, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_SSE2_REG_MEM_OP adds, type, def_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16263, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16274, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16285, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16298, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16311, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16324, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16337, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16353, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16369, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16382, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16395, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16411, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16427, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16440, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16453, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16469, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16285, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16298, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 16485, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 16501, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
        }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, (*insn).type_ as ir_type, def, def_reg);
    }
}

/// ir_emit_binop_avx (ir_emit_x86.h:18354-19077).
pub unsafe fn ir_emit_binop_avx(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*insn).type_ as ir_type;
    let op1: ir_ref = (*insn).op1;
    let op2: ir_ref = (*insn).op2;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];

    debug_assert!(def_reg != IR_REG_NONE && op1_reg != IR_REG_NONE);

    if ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if op2_reg != IR_REG_NONE {
        if ir_reg_spilled(op2_reg) {
            op2_reg = ir_reg_num(op2_reg);
            if op1 != op2 {
                ir_emit_load(ctx, type_, op2_reg, op2);
            }
        }
        match (*insn).op {
            IR_ADD => {
                // ASM_AVX_REG_REG_REG_OP vadds, type, def_reg, op1_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17787, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17799, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            IR_SUB => {
                // ASM_AVX_REG_REG_REG_OP vsubs, type, def_reg, op1_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17811, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17823, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            IR_MUL => {
                // ASM_AVX_REG_REG_REG_OP vmuls, type, def_reg, op1_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17835, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17847, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            IR_DIV => {
                // ASM_AVX_REG_REG_REG_OP vdivs, type, def_reg, op1_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17859, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17871, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            IR_MIN => {
                // ASM_AVX_REG_REG_REG_OP vmins, type, def_reg, op1_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17883, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17895, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            IR_MAX => {
                // ASM_AVX_REG_REG_REG_OP vmaxs, type, def_reg, op1_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17907, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17919, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_AVX_REG_REG_REG_OP vadds, type, def_reg, op1_reg, op2_reg
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17787, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17799, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
                    }
            }
        }
    } else if ir_is_const_ref(op2) {
        let label: c_int = ir_get_const_label(ctx, op2);

        match (*insn).op {
            IR_ADD => {
                // ASM_AVX_REG_REG_TXT_OP vadds, type, def_reg, op1_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17931, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17942, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            IR_SUB => {
                // ASM_AVX_REG_REG_TXT_OP vsubs, type, def_reg, op1_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17953, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17964, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            IR_MUL => {
                // ASM_AVX_REG_REG_TXT_OP vmuls, type, def_reg, op1_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17975, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17986, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            IR_DIV => {
                // ASM_AVX_REG_REG_TXT_OP vdivs, type, def_reg, op1_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17997, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18008, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            IR_MIN => {
                // ASM_AVX_REG_REG_TXT_OP vmins, type, def_reg, op1_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18019, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18030, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            IR_MAX => {
                // ASM_AVX_REG_REG_TXT_OP vmaxs, type, def_reg, op1_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18041, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18052, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_AVX_REG_REG_TXT_OP vadds, type, def_reg, op1_reg, [=>label]
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 17931, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 17942, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, label);
                    }
            }
        }
    } else {
        let mem: ir_mem;

        if ir_rule(ctx, op2) & IR_FUSED != 0 {
            mem = ir_fuse_load(ctx, def, op2);
        } else {
            mem = ir_ref_spill_slot(ctx, op2);
        }
        match (*insn).op {
            IR_ADD => {
                // ASM_AVX_REG_REG_MEM_OP vadds, type, def_reg, op1_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18063, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18075, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18087, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18101, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18115, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18129, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18143, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18160, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18177, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18191, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18205, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18222, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18239, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18253, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18267, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18284, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18087, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18101, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18301, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18318, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            IR_SUB => {
                // ASM_AVX_REG_REG_MEM_OP vsubs, type, def_reg, op1_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18335, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18347, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18359, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18373, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18387, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18401, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18415, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18432, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18449, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18463, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18477, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18494, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18511, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18525, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18539, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18556, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18359, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18373, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18573, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18590, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            IR_MUL => {
                // ASM_AVX_REG_REG_MEM_OP vmuls, type, def_reg, op1_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18607, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18619, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18631, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18645, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18659, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18673, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18687, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18704, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18721, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18735, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18749, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18766, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18783, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18797, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18811, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18828, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18631, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18645, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18845, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18862, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            IR_DIV => {
                // ASM_AVX_REG_REG_MEM_OP vdivs, type, def_reg, op1_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18879, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18891, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18903, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18917, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18931, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18945, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18959, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18976, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18993, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19007, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19021, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19038, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19055, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19069, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19083, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19100, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18903, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18917, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19117, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19134, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            IR_MIN => {
                // ASM_AVX_REG_REG_MEM_OP vmins, type, def_reg, op1_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19151, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19163, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19175, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19189, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19203, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19217, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19231, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19248, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19265, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19279, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19293, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19310, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19327, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19341, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19355, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19372, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19175, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19189, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19389, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19406, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            IR_MAX => {
                // ASM_AVX_REG_REG_MEM_OP vmaxs, type, def_reg, op1_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19423, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19435, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19447, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19461, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19475, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19489, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19503, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19520, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19537, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19551, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19565, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19582, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19599, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19613, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19627, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19644, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19447, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19461, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 19661, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 19678, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // ASM_AVX_REG_REG_MEM_OP vadds, type, def_reg, op1_reg, mem
                    {
                        let offset: i32 = ir_mem_offset(mem);
                        let base: i32 = ir_mem_base(mem) as i32;
                        let index: i32 = ir_mem_index(mem) as i32;
                        let scale: i32 = ir_mem_scale(mem);
                    if index == IR_REG_NONE as i32 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18063, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18075, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18087, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18101, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 8 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18115, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18129, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18143, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18160, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 4 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18177, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18191, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18205, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18222, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else if scale == 2 {
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18239, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18253, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18267, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18284, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        } else {
                            debug_assert!(scale == 1);
                            if base == IR_REG_NONE as i32 {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18087, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18101, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
                    }
                            } else {
                    if type_ == IR_DOUBLE as ir_type {
                dasm_put(Dst, 18301, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    } else {
                        debug_assert!(type_ == IR_FLOAT as ir_type);
                dasm_put(Dst, 18318, (op1_reg - IR_REG_FP_FIRST) as c_int, (def_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
                    }
                            }
                        }
                    }
            }
        }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, (*insn).type_ as ir_type, def, def_reg);
    }
}

/// ir_emit_cmp_int_common (ir_emit_x86.h:19079-19738).
pub unsafe fn ir_emit_cmp_int_common(ctx: *mut ir_ctx, type_: ir_type, root: ir_ref, insn: *mut ir_insn, mut op1_reg: ir_reg, op1: ir_ref, mut op2_reg: ir_reg, op2: ir_ref)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    if op1_reg != IR_REG_NONE {
        if op2_reg != IR_REG_NONE {
            // ASM_REG_REG_OP cmp, type, op1_reg, op2_reg
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 4729, op2_reg as c_int, op1_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 4737, op2_reg as c_int, op1_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 4738, op2_reg as c_int, op1_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 4746, op2_reg as c_int, op1_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 4729, op2_reg as c_int, op1_reg as c_int);
                    }
                }
        } else if ir_is_const_ref(op2) && !ir_is_sym_const((*(*ctx).ir_base.offset(op2 as isize)).op) && (*(*ctx).ir_base.offset(op2 as isize)).val().u64_ == 0 {
            // ASM_REG_REG_OP test, type, op1_reg, op1_reg
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8436, op1_reg as c_int, op1_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 8444, op1_reg as c_int, op1_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 8445, op1_reg as c_int, op1_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8453, op1_reg as c_int, op1_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8436, op1_reg as c_int, op1_reg as c_int);
                    }
                }
        } else if ir_is_const_ref(op2) {
            let val: i32 = ir_fuse_imm(ctx, op2);
            // ASM_REG_IMM_OP cmp, type, op1_reg, val
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19695, op1_reg as c_int, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 19703, op1_reg as c_int, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 19712, op1_reg as c_int, val);
                    }
                    8 => {
            dasm_put(Dst, 19720, op1_reg as c_int, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19695, op1_reg as c_int, val & 0xff);
                    }
                }
        } else {
            let mem: ir_mem;

            if ir_rule(ctx, op2) & IR_FUSED != 0 {
                mem = ir_fuse_load(ctx, root, op2);
            } else {
                mem = ir_ref_spill_slot(ctx, op2);
            }
            // ASM_REG_MEM_OP cmp, type, op1_reg, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19728, op1_reg as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 19736, op1_reg as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 19737, op1_reg as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 19745, op1_reg as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19728, op1_reg as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19753, op1_reg as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 19763, op1_reg as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 19764, op1_reg as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 19774, op1_reg as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19753, op1_reg as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19784, op1_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 19794, op1_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 19795, op1_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 19805, op1_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19784, op1_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19815, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 19828, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 19829, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 19842, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19815, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19855, op1_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 19865, op1_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 19866, op1_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 19876, op1_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19855, op1_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19886, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 19899, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 19900, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 19913, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19886, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19926, op1_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 19936, op1_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 19937, op1_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 19947, op1_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19926, op1_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19957, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 19970, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 19971, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 19984, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19957, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19753, op1_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 19763, op1_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 19764, op1_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 19774, op1_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19753, op1_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 19997, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20010, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20011, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20024, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 19997, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    }
                }
        }
    } else if ir_is_const_ref(op1) {
        debug_assert!(false);
    } else {
        let mem: ir_mem;

        if ir_rule(ctx, op1) & IR_FUSED != 0 {
            mem = ir_fuse_load(ctx, root, op1);
        } else {
            mem = ir_ref_spill_slot(ctx, op1);
        }
        if op2_reg != IR_REG_NONE {
            // ASM_MEM_REG_OP cmp, type, mem, op2_reg
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 20037, op2_reg as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20045, op2_reg as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20046, op2_reg as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20054, op2_reg as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 20037, op2_reg as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 20062, op2_reg as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20072, op2_reg as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20073, op2_reg as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20083, op2_reg as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 20062, op2_reg as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 20093, op2_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20103, op2_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20104, op2_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20114, op2_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 20093, op2_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 20124, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20137, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20138, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20151, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 20124, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 20164, op2_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20174, op2_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20175, op2_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20185, op2_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 20164, op2_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 20195, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20208, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20209, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20222, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 20195, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 20235, op2_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20245, op2_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20246, op2_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20256, op2_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 20235, op2_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 20266, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20279, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20280, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20293, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 20266, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 20062, op2_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20072, op2_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20073, op2_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20083, op2_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 20062, op2_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 20306, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 20319, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 20320, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 20333, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 20306, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    }
                }
        } else {
            let val: i32 = ir_fuse_imm(ctx, op2);
            // ASM_MEM_IMM_OP cmp, type, mem, val
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 14197, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 14203, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 20346, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 20353, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 14197, offset, val & 0xff);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 14224, base as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 14233, base as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 20361, base as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 20370, base as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 14224, base as c_int, offset, val & 0xff);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 14261, index as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 14270, index as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 20379, index as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 20389, index as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 14261, index as c_int, offset, val & 0xff);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 14299, index as c_int, base as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 14311, index as c_int, base as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 20399, index as c_int, base as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 20411, index as c_int, base as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 14299, index as c_int, base as c_int, offset, val & 0xff);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 14348, index as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 14357, index as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 20423, index as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 20433, index as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 14348, index as c_int, offset, val & 0xff);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 14386, index as c_int, base as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 14398, index as c_int, base as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 20443, index as c_int, base as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 20455, index as c_int, base as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 14386, index as c_int, base as c_int, offset, val & 0xff);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 14435, index as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 14444, index as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 20467, index as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 20477, index as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 14435, index as c_int, offset, val & 0xff);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 14473, index as c_int, base as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 14485, index as c_int, base as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 20487, index as c_int, base as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 20499, index as c_int, base as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 14473, index as c_int, base as c_int, offset, val & 0xff);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 14224, index as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 14233, index as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 20361, index as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 20370, index as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 14224, index as c_int, offset, val & 0xff);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 14522, index as c_int, base as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 14534, index as c_int, base as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 20511, index as c_int, base as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 20523, index as c_int, base as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 14522, index as c_int, base as c_int, offset, val & 0xff);
                    }
                }
                        }
                    }
                }
        }
    }
}

/// ir_emit_cmp_int_common2 (ir_emit_x86.h:19739-19766).
pub unsafe fn ir_emit_cmp_int_common2(ctx: *mut ir_ctx, root: ir_ref, ref_: ir_ref, cmp_insn: *mut ir_insn)
{
    let type_: ir_type = (*(*ctx).ir_base.offset((*cmp_insn).op1 as isize)).type_ as ir_type;
    let mut op1: ir_ref = (*cmp_insn).op1;
    let mut op2: ir_ref = (*cmp_insn).op2;
    let mut op1_reg: ir_reg;
    let mut op2_reg: ir_reg;

    if *(*ctx).rules.offset(ref_ as isize) & IR_FUSED_REG != 0 {
        op1_reg = ir_get_fused_reg(ctx, root, ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1);
        op2_reg = ir_get_fused_reg(ctx, root, ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 2);
    } else {
        op1_reg = (*(*ctx).regs.offset(ref_ as isize))[1];
        op2_reg = (*(*ctx).regs.offset(ref_ as isize))[2];
    }

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if op2_reg != IR_REG_NONE && ir_reg_spilled(op2_reg) {
        op2_reg = ir_reg_num(op2_reg);
        if op1 != op2 {
            ir_emit_load(ctx, type_, op2_reg, op2);
        }
    }

    ir_emit_cmp_int_common(ctx, type_, root, cmp_insn, op1_reg, op1, op2_reg, op2);
}

/// _ir_emit_setcc_int (ir_emit_x86.h:19768-19839).
pub unsafe fn _ir_emit_setcc_int(ctx: *mut ir_ctx, op: u8, def_reg: ir_reg, after_op: bool)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    match op {
        IR_EQ => {
            // sete Rb(def_reg)
            dasm_put(Dst, 14571, def_reg as c_int);
        }
        IR_NE => {
            // setne Rb(def_reg)
            dasm_put(Dst, 20535, def_reg as c_int);
        }
        IR_LT => {
            if after_op {
                // sets Rb(def_reg)
                dasm_put(Dst, 20542, def_reg as c_int);
            } else {
                // setl Rb(def_reg)
                dasm_put(Dst, 20549, def_reg as c_int);
            }
        }
        IR_GE => {
            if after_op {
                // setns Rb(def_reg)
                dasm_put(Dst, 20556, def_reg as c_int);
            } else {
                // setge Rb(def_reg)
                dasm_put(Dst, 20563, def_reg as c_int);
            }
        }
        IR_LE => {
            // setle Rb(def_reg)
            dasm_put(Dst, 20570, def_reg as c_int);
        }
        IR_GT => {
            // setg Rb(def_reg)
            dasm_put(Dst, 20577, def_reg as c_int);
        }
        IR_ULT => {
            // setb Rb(def_reg)
            dasm_put(Dst, 4837, def_reg as c_int);
        }
        IR_UGE => {
            // setae Rb(def_reg)
            dasm_put(Dst, 20584, def_reg as c_int);
        }
        IR_ULE => {
            // setbe Rb(def_reg)
            dasm_put(Dst, 20591, def_reg as c_int);
        }
        IR_UGT => {
            // seta Rb(def_reg)
            dasm_put(Dst, 20598, def_reg as c_int);
        }
        _ => {
            debug_assert!(false, "NIY binary op");
            // sete Rb(def_reg)
            dasm_put(Dst, 14571, def_reg as c_int);
        }
    }
}

/// _ir_emit_setcc_int_mem (ir_emit_x86.h:19841-20271).
pub unsafe fn _ir_emit_setcc_int_mem(ctx: *mut ir_ctx, op: u8, mem: ir_mem)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;


    match op {
        IR_EQ => {
            // ASM_TMEM_OP sete, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20605, offset);
                        } else {
            dasm_put(Dst, 20611, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20620, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20629, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20641, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20650, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20662, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20671, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20611, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20683, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
        IR_NE => {
            // ASM_TMEM_OP setne, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20695, offset);
                        } else {
            dasm_put(Dst, 20701, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20710, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20719, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20731, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20740, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20752, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20761, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20701, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20773, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
        IR_LT => {
            // ASM_TMEM_OP setl, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20785, offset);
                        } else {
            dasm_put(Dst, 20791, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20800, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20809, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20821, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20830, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20842, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20851, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20791, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20863, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
        IR_GE => {
            // ASM_TMEM_OP setge, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20875, offset);
                        } else {
            dasm_put(Dst, 20881, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20890, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20899, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20911, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20920, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20932, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20941, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20881, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20953, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
        IR_LE => {
            // ASM_TMEM_OP setle, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20965, offset);
                        } else {
            dasm_put(Dst, 20971, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20980, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20989, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21001, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21010, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21022, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21031, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20971, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21043, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
        IR_GT => {
            // ASM_TMEM_OP setg, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21055, offset);
                        } else {
            dasm_put(Dst, 21061, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21070, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21079, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21091, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21100, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21112, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21121, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21061, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21133, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
        IR_ULT => {
            // ASM_TMEM_OP setb, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21145, offset);
                        } else {
            dasm_put(Dst, 21151, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21160, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21169, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21181, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21190, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21202, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21211, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21151, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21223, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
        IR_UGE => {
            // ASM_TMEM_OP setae, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21235, offset);
                        } else {
            dasm_put(Dst, 21241, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21250, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21259, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21271, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21280, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21292, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21301, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21241, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21313, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
        IR_ULE => {
            // ASM_TMEM_OP setbe, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21325, offset);
                        } else {
            dasm_put(Dst, 21331, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21340, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21349, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21361, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21370, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21382, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21391, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21331, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21403, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
        IR_UGT => {
            // ASM_TMEM_OP seta, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21415, offset);
                        } else {
            dasm_put(Dst, 21421, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21430, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21439, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21451, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21460, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21472, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21481, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 21421, index as c_int, offset);
                        } else {
            dasm_put(Dst, 21493, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
        _ => {
            debug_assert!(false, "NIY binary op");
            // ASM_TMEM_OP sete, byte, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20605, offset);
                        } else {
            dasm_put(Dst, 20611, base as c_int, offset);
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20620, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20629, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20641, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20650, index as c_int, base as c_int, offset);
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20662, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20671, index as c_int, base as c_int, offset);
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
            dasm_put(Dst, 20611, index as c_int, offset);
                        } else {
            dasm_put(Dst, 20683, index as c_int, base as c_int, offset);
                        }
                    }
                }
        }
    }
}

/// ir_emit_cmp_int (ir_emit_x86.h:20273-20341).
pub unsafe fn ir_emit_cmp_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*(*ctx).ir_base.offset((*insn).op1 as isize)).type_ as ir_type;
    let mut op: ir_op = (*insn).op as ir_op;
    let op1: ir_ref = (*insn).op1;
    let mut op2: ir_ref = (*insn).op2;
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let mut op1_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[1];
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];

    debug_assert!(def_reg != IR_REG_NONE);
    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if op2_reg != IR_REG_NONE && ir_reg_spilled(op2_reg) {
        op2_reg = ir_reg_num(op2_reg);
        if op1 != op2 {
            ir_emit_load(ctx, type_, op2_reg, op2);
        }
    }
    if ir_is_const_ref(op2) && !ir_is_sym_const((*(*ctx).ir_base.offset(op2 as isize)).op) && (*(*ctx).ir_base.offset(op2 as isize)).val().u64_ == 0 {
        if op == IR_ULT as ir_op {
            /* always false */
            // xor Ra(def_reg), Ra(def_reg)
            dasm_put(Dst, 57, def_reg as c_int, def_reg as c_int);
            if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
                ir_emit_store(ctx, (*insn).type_ as ir_type, def, def_reg);
            }
            return;
        } else if op == IR_UGE as ir_op {
            /* always true */
            // ASM_REG_IMM_OP mov, insn->type, def_reg, 1
                match ir_type_size[(*insn).type_ as usize] {
                    1 => {
            dasm_put(Dst, 27, def_reg as c_int, (1 & 0xff));
                    }
                    2 => {
            dasm_put(Dst, 33, def_reg as c_int, (1 & 0xffff));
                    }
                    4 => {
            dasm_put(Dst, 21505, def_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 21514, def_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 27, def_reg as c_int, (1 & 0xff));
                    }
                }
            if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
                ir_emit_store(ctx, (*insn).type_ as ir_type, def, def_reg);
            }
            return;
        } else if op == IR_ULE as ir_op {
            op = IR_EQ as ir_op;
        } else if op == IR_UGT as ir_op {
            op = IR_NE as ir_op;
        }
    }
    ir_emit_cmp_int_common(ctx, type_, def, insn, op1_reg, op1, op2_reg, op2);
    _ir_emit_setcc_int(ctx, op as u8, def_reg, false);
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, (*insn).type_ as ir_type, def, def_reg);
    }
}

/// ir_emit_test_int_common (ir_emit_x86.h:20343-21048).
pub unsafe fn ir_emit_test_int_common(ctx: *mut ir_ctx, root: ir_ref, ref_: ir_ref, op: ir_op)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let binop_insn: *mut ir_insn = (*ctx).ir_base.offset(ref_ as isize);
    let type_: ir_type = (*binop_insn).type_ as ir_type;
    let op1: ir_ref = (*binop_insn).op1;
    let op2: ir_ref = (*binop_insn).op2;
    let mut op1_reg: ir_reg;
    let mut op2_reg: ir_reg;

    if *(*ctx).rules.offset(ref_ as isize) & IR_FUSED_REG != 0 {
        op1_reg = ir_get_fused_reg(ctx, root, ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 1);
        op2_reg = ir_get_fused_reg(ctx, root, ref_ * core::mem::size_of::<ir_ref>() as ir_ref + 2);
    } else {
        op1_reg = (*(*ctx).regs.offset(ref_ as isize))[1];
        op2_reg = (*(*ctx).regs.offset(ref_ as isize))[2];
    }

    debug_assert!((*binop_insn).op == IR_AND);
    if op1_reg != IR_REG_NONE {
        if ir_reg_spilled(op1_reg) {
            op1_reg = ir_reg_num(op1_reg);
            ir_emit_load(ctx, type_, op1_reg, op1);
        }
        if op2_reg != IR_REG_NONE {
            if ir_reg_spilled(op2_reg) {
                op2_reg = ir_reg_num(op2_reg);
                if op1 != op2 {
                    ir_emit_load(ctx, type_, op2_reg, op2);
                }
            }
            // ASM_REG_REG_OP test, type, op1_reg, op2_reg
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 8436, op2_reg as c_int, op1_reg as c_int);
                    }
                    2 => {
            dasm_put(Dst, 8444, op2_reg as c_int, op1_reg as c_int);
                    }
                    4 => {
            dasm_put(Dst, 8445, op2_reg as c_int, op1_reg as c_int);
                    }
                    8 => {
            dasm_put(Dst, 8453, op2_reg as c_int, op1_reg as c_int);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 8436, op2_reg as c_int, op1_reg as c_int);
                    }
                }
        } else if ir_is_const_ref(op2) {
            let val: i32 = ir_fuse_imm(ctx, op2);

            if (op == IR_EQ as ir_op || op == IR_NE as ir_op) && val == 0xff && (core::mem::size_of::<*mut c_void>() == 8 || op1_reg <= IR_REG_RBX) {
                // test Rb(op1_reg), Rb(op1_reg)
                dasm_put(Dst, 8436, op1_reg as c_int, op1_reg as c_int);
            } else if (op == IR_EQ as ir_op || op == IR_NE as ir_op) && val == 0xff00 && op1_reg <= IR_REG_RBX {
                if op1_reg == IR_REG_RAX {
                    // test ah, ah
                    dasm_put(Dst, 21524);
                } else if op1_reg == IR_REG_RBX {
                    // test bh, bh
                    dasm_put(Dst, 21527);
                } else if op1_reg == IR_REG_RCX {
                    // test ch, ch
                    dasm_put(Dst, 21531);
                } else if op1_reg == IR_REG_RDX {
                    // test dh, dh
                    dasm_put(Dst, 21535);
                } else {
                    debug_assert!(false);
                }
            } else if (op == IR_EQ as ir_op || op == IR_NE as ir_op) && val == 0xffff {
                // test Rw(op1_reg), Rw(op1_reg)
                dasm_put(Dst, 8444, op1_reg as c_int, op1_reg as c_int);
            } else if (op == IR_EQ as ir_op || op == IR_NE as ir_op) && val == -1 {
                // test Rd(op1_reg), Rd(op1_reg)
                dasm_put(Dst, 8445, op1_reg as c_int, op1_reg as c_int);
            } else {
                // ASM_REG_IMM_OP test, type, op1_reg, val
                    match ir_type_size[type_ as usize] {
                        1 => {
                dasm_put(Dst, 21539, op1_reg as c_int, val & 0xff);
                        }
                        2 => {
                dasm_put(Dst, 21547, op1_reg as c_int, val & 0xffff);
                        }
                        4 => {
                dasm_put(Dst, 21556, op1_reg as c_int, val);
                        }
                        8 => {
                dasm_put(Dst, 21564, op1_reg as c_int, val);
                        }
                        _ => {
                            debug_assert!(false);
                dasm_put(Dst, 21539, op1_reg as c_int, val & 0xff);
                        }
                    }
            }
        } else {
            let mem: ir_mem;

            if ir_rule(ctx, op2) & IR_FUSED != 0 {
                mem = ir_fuse_load(ctx, root, op2);
            } else {
                mem = ir_ref_spill_slot(ctx, op2);
            }
            // ASM_REG_MEM_OP test, type, op1_reg, mem
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21572, op1_reg as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21580, op1_reg as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21581, op1_reg as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21589, op1_reg as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21572, op1_reg as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21597, op1_reg as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21607, op1_reg as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21608, op1_reg as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21618, op1_reg as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21597, op1_reg as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21628, op1_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21638, op1_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21639, op1_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21649, op1_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21628, op1_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21659, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21672, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21673, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21686, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21659, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21699, op1_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21709, op1_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21710, op1_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21720, op1_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21699, op1_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21730, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21743, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21744, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21757, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21730, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21770, op1_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21780, op1_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21781, op1_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21791, op1_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21770, op1_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21801, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21814, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21815, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21828, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21801, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21597, op1_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21607, op1_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21608, op1_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21618, op1_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21597, op1_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21841, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21854, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21855, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21868, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21841, op1_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    }
                }
        }
    } else if ir_is_const_ref(op1) {
        debug_assert!(false);
    } else {
        let mem: ir_mem;

        if ir_rule(ctx, op1) & IR_FUSED != 0 {
            mem = ir_fuse_load(ctx, root, op1);
        } else {
            mem = ir_ref_spill_slot(ctx, op1);
        }
        if op2_reg != IR_REG_NONE {
            if ir_reg_spilled(op2_reg) {
                op2_reg = ir_reg_num(op2_reg);
                if op1 != op2 {
                    ir_emit_load(ctx, type_, op2_reg, op2);
                }
            }
            // ASM_MEM_REG_OP test, type, mem, op2_reg
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21572, op2_reg as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21580, op2_reg as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21581, op2_reg as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21589, op2_reg as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21572, op2_reg as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21597, op2_reg as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21607, op2_reg as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21608, op2_reg as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21618, op2_reg as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21597, op2_reg as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21628, op2_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21638, op2_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21639, op2_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21649, op2_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21628, op2_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21659, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21672, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21673, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21686, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21659, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21699, op2_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21709, op2_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21710, op2_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21720, op2_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21699, op2_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21730, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21743, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21744, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21757, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21730, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21770, op2_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21780, op2_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21781, op2_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21791, op2_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21770, op2_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21801, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21814, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21815, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21828, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21801, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21597, op2_reg as c_int, index as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21607, op2_reg as c_int, index as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21608, op2_reg as c_int, index as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21618, op2_reg as c_int, index as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21597, op2_reg as c_int, index as c_int, offset);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21841, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    2 => {
            dasm_put(Dst, 21854, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    4 => {
            dasm_put(Dst, 21855, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    8 => {
            dasm_put(Dst, 21868, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21841, op2_reg as c_int, index as c_int, base as c_int, offset);
                    }
                }
                        }
                    }
                }
        } else {
            debug_assert!(!ir_is_const_ref(op1));
            let val: i32 = ir_fuse_imm(ctx, op2);
            // ASM_MEM_IMM_OP test, type, mem, val
                {
                    let offset: i32 = ir_mem_offset(mem);
                    let base: i32 = ir_mem_base(mem) as i32;
                    let index: i32 = ir_mem_index(mem) as i32;
                    let scale: i32 = ir_mem_scale(mem);
                if index == IR_REG_NONE as i32 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21881, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 21888, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 21896, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 21903, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21881, offset, val & 0xff);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21911, base as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 21921, base as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 21932, base as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 21942, base as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21911, base as c_int, offset, val & 0xff);
                    }
                }
                        }
                    } else if scale == 8 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21952, index as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 21962, index as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 21973, index as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 21983, index as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21952, index as c_int, offset, val & 0xff);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21993, index as c_int, base as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 22006, index as c_int, base as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 22020, index as c_int, base as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 22033, index as c_int, base as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21993, index as c_int, base as c_int, offset, val & 0xff);
                    }
                }
                        }
                    } else if scale == 4 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 22046, index as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 22056, index as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 22067, index as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 22077, index as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 22046, index as c_int, offset, val & 0xff);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 22087, index as c_int, base as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 22100, index as c_int, base as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 22114, index as c_int, base as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 22127, index as c_int, base as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 22087, index as c_int, base as c_int, offset, val & 0xff);
                    }
                }
                        }
                    } else if scale == 2 {
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 22140, index as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 22150, index as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 22161, index as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 22171, index as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 22140, index as c_int, offset, val & 0xff);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 22181, index as c_int, base as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 22194, index as c_int, base as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 22208, index as c_int, base as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 22221, index as c_int, base as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 22181, index as c_int, base as c_int, offset, val & 0xff);
                    }
                }
                        }
                    } else {
                        debug_assert!(scale == 1);
                        if base == IR_REG_NONE as i32 {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 21911, index as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 21921, index as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 21932, index as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 21942, index as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 21911, index as c_int, offset, val & 0xff);
                    }
                }
                        } else {
                match ir_type_size[type_ as usize] {
                    1 => {
            dasm_put(Dst, 22234, index as c_int, base as c_int, offset, val & 0xff);
                    }
                    2 => {
            dasm_put(Dst, 22247, index as c_int, base as c_int, offset, val & 0xffff);
                    }
                    4 => {
            dasm_put(Dst, 22261, index as c_int, base as c_int, offset, val);
                    }
                    8 => {
            dasm_put(Dst, 22274, index as c_int, base as c_int, offset, val);
                    }
                    _ => {
                        debug_assert!(false);
            dasm_put(Dst, 22234, index as c_int, base as c_int, offset, val & 0xff);
                    }
                }
                        }
                    }
                }
        }
    }
}

/// ir_emit_testcc_int (ir_emit_x86.h:21050-21060).
pub unsafe fn ir_emit_testcc_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);

    debug_assert!(def_reg != IR_REG_NONE);
    ir_emit_test_int_common(ctx, def, (*insn).op1, (*insn).op as ir_op);
    _ir_emit_setcc_int(ctx, (*insn).op, def_reg, false);
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, (*insn).type_ as ir_type, def, def_reg);
    }
}

/// ir_emit_setcc_int (ir_emit_x86.h:21062-21071).
pub unsafe fn ir_emit_setcc_int(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);

    debug_assert!(def_reg != IR_REG_NONE);
    _ir_emit_setcc_int(ctx, (*insn).op, def_reg, true);
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, (*insn).type_ as ir_type, def, def_reg);
    }
}

/// ir_emit_cmp_fp_common (ir_emit_x86.h:21073-21342).
pub unsafe fn ir_emit_cmp_fp_common(ctx: *mut ir_ctx, root: ir_ref, cmp_ref: ir_ref, cmp_insn: *mut ir_insn) -> ir_op
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let type_: ir_type = (*(*ctx).ir_base.offset((*cmp_insn).op1 as isize)).type_ as ir_type;
    let mut op: ir_op = (*cmp_insn).op as ir_op;
    let mut op1: ir_ref;
    let mut op2: ir_ref;
    let mut op1_reg: ir_reg;
    let mut op2_reg: ir_reg;

    op1 = (*cmp_insn).op1;
    op2 = (*cmp_insn).op2;
    if *(*ctx).rules.offset(cmp_ref as isize) & IR_FUSED_REG != 0 {
        op1_reg = ir_get_fused_reg(ctx, root, cmp_ref * core::mem::size_of::<ir_ref>() as ir_ref + 1);
        op2_reg = ir_get_fused_reg(ctx, root, cmp_ref * core::mem::size_of::<ir_ref>() as ir_ref + 2);
    } else {
        op1_reg = (*(*ctx).regs.offset(cmp_ref as isize))[1];
        op2_reg = (*(*ctx).regs.offset(cmp_ref as isize))[2];
    }

    if op1_reg == IR_REG_NONE && op2_reg != IR_REG_NONE && (op == IR_EQ as ir_op || op == IR_NE as ir_op) {
        let mut tmp_reg: ir_reg;

        core::mem::swap(&mut op1, &mut op2);
        tmp_reg = op1_reg;
        op1_reg = op2_reg;
        op2_reg = tmp_reg;
    }


    debug_assert!(op1_reg != IR_REG_NONE);
    if ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if op2_reg != IR_REG_NONE {
        if ir_reg_spilled(op2_reg) {
            op2_reg = ir_reg_num(op2_reg);
            if op1 != op2 {
                ir_emit_load(ctx, type_, op2_reg, op2);
            }
        }
        // ASM_FP_REG_REG_OP ucomis, type, op1_reg, op2_reg
            if (*ctx).mflags & IR_X86_AVX != 0 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22287, (op1_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22297, (op1_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
            }
            } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22307, (op1_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22308, (op1_reg - IR_REG_FP_FIRST) as c_int, (op2_reg - IR_REG_FP_FIRST) as c_int);
            }
            }
    } else if ir_is_const_ref(op2) {
        let label: c_int = ir_get_const_label(ctx, op2);

        // ASM_FP_REG_TXT_OP ucomis, type, op1_reg, [=>label]
            if (*ctx).mflags & IR_X86_AVX != 0 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22317, (op1_reg - IR_REG_FP_FIRST) as c_int, label);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22326, (op1_reg - IR_REG_FP_FIRST) as c_int, label);
            }
            } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22335, (op1_reg - IR_REG_FP_FIRST) as c_int, label);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22336, (op1_reg - IR_REG_FP_FIRST) as c_int, label);
            }
            }
    } else {
        let mem: ir_mem;

        if ir_rule(ctx, op2) & IR_FUSED != 0 {
            mem = ir_fuse_load(ctx, root, op2);
        } else {
            mem = ir_ref_spill_slot(ctx, op2);
        }
        // ASM_FP_REG_MEM_OP ucomis, type, op1_reg, mem
            if (*ctx).mflags & IR_X86_AVX != 0 {
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22344, (op1_reg - IR_REG_FP_FIRST) as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22354, (op1_reg - IR_REG_FP_FIRST) as c_int, offset);
            }
                    } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22364, (op1_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22376, (op1_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22388, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22400, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
                    } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22412, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22427, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22442, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22454, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
                    } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22466, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22481, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22496, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22508, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
                    } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22520, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22535, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22364, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22376, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
                    } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22550, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22565, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
                    }
                }
            }
            } else {
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22580, (op1_reg - IR_REG_FP_FIRST) as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22581, (op1_reg - IR_REG_FP_FIRST) as c_int, offset);
            }
                    } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22590, (op1_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22591, (op1_reg - IR_REG_FP_FIRST) as c_int, base as c_int, offset);
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22602, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22603, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
                    } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22614, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22615, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22629, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22630, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
                    } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22641, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22642, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22656, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22657, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
                    } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22668, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22669, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22590, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22591, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, offset);
            }
                    } else {
            if type_ == IR_DOUBLE as ir_type {
        dasm_put(Dst, 22683, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            } else {
                debug_assert!(type_ == IR_FLOAT as ir_type);
        dasm_put(Dst, 22684, (op1_reg - IR_REG_FP_FIRST) as c_int, index as c_int, base as c_int, offset);
            }
                    }
                }
            }
            }
    }
    return op;
}

/// ir_emit_cmp_fp (ir_emit_x86.h:21344-21432).
pub unsafe fn ir_emit_cmp_fp(ctx: *mut ir_ctx, def: ir_ref, insn: *mut ir_insn)
{
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;
    let op: ir_op = ir_emit_cmp_fp_common(ctx, def, def, insn);
    let def_reg: ir_reg = ir_reg_num((*(*ctx).regs.offset(def as isize))[0]);
    let tmp_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[3];

    debug_assert!(def_reg != IR_REG_NONE);
    match op as u8 {
        IR_EQ => {
            // setnp Rb(def_reg)
            // mov Rd(tmp_reg), 0
            // cmovne Rd(def_reg), Rd(tmp_reg)
            dasm_put(Dst, 22698, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int);
        }
        IR_NE => {
            // setp Rb(def_reg)
            // mov Rd(tmp_reg), 1
            // cmovne Rd(def_reg), Rd(tmp_reg)
            dasm_put(Dst, 22721, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int);
        }
        IR_LT => {
            // setnp Rb(def_reg)
            // mov Rd(tmp_reg), 0
            // cmovae Rd(def_reg), Rd(tmp_reg)
            dasm_put(Dst, 22744, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int);
        }
        IR_GE => {
            // setae Rb(def_reg)
            dasm_put(Dst, 20584, def_reg as c_int);
        }
        IR_LE => {
            // setnp Rb(def_reg)
            // mov Rd(tmp_reg), 0
            // cmova Rd(def_reg), Rd(tmp_reg)
            dasm_put(Dst, 22767, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int);
        }
        IR_GT => {
            // seta Rb(def_reg)
            dasm_put(Dst, 20598, def_reg as c_int);
        }
        IR_ULT => {
            // setb Rb(def_reg)
            dasm_put(Dst, 4837, def_reg as c_int);
        }
        IR_UGE => {
            // setp Rb(def_reg)
            // mov Rd(tmp_reg), 1
            // cmovae Rd(def_reg), Rd(tmp_reg)
            dasm_put(Dst, 22790, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int);
        }
        IR_ULE => {
            // setbe Rb(def_reg)
            dasm_put(Dst, 20591, def_reg as c_int);
        }
        IR_UGT => {
            // setp Rb(def_reg)
            // mov Rd(tmp_reg), 1
            // cmova Rd(def_reg), Rd(tmp_reg)
            dasm_put(Dst, 22813, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int);
        }
        IR_ORDERED => {
            // setnp Rb(def_reg)
            dasm_put(Dst, 22836, def_reg as c_int);
        }
        IR_UNORDERED => {
            // setp Rb(def_reg)
            dasm_put(Dst, 22843, def_reg as c_int);
        }
        _ => {
            debug_assert!(false, "NIY binary op");
            // setnp Rb(def_reg)
            // mov Rd(tmp_reg), 0
            // cmovne Rd(def_reg), Rd(tmp_reg)
            dasm_put(Dst, 22698, def_reg as c_int, tmp_reg as c_int, def_reg as c_int, tmp_reg as c_int);
        }
    }
    if ir_reg_spilled((*(*ctx).regs.offset(def as isize))[0]) {
        ir_emit_store(ctx, (*insn).type_ as ir_type, def, def_reg);
    }
}

/// ir_emit_jmp_true (ir_emit_x86.h:21434-21446).
pub unsafe fn ir_emit_jmp_true(ctx: *mut ir_ctx, b: u32, def: ir_ref, next_block: u32)
{
    let mut true_block: u32 = 0;
    let mut false_block: u32 = 0;
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    ir_get_true_false_blocks(ctx, b, &mut true_block, &mut false_block);
    if true_block != next_block {
        // jmp =>true_block
        dasm_put(Dst, 4860, true_block as c_int);
    }
}

/// ir_emit_jmp_false (ir_emit_x86.h:21448-21460).
pub unsafe fn ir_emit_jmp_false(ctx: *mut ir_ctx, b: u32, def: ir_ref, next_block: u32)
{
    let mut true_block: u32 = 0;
    let mut false_block: u32 = 0;
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    ir_get_true_false_blocks(ctx, b, &mut true_block, &mut false_block);
    if false_block != next_block {
        // jmp =>false_block
        dasm_put(Dst, 4860, false_block as c_int);
    }
}

/// ir_emit_jcc (ir_emit_x86.h:21462-21650).
pub unsafe fn ir_emit_jcc(ctx: *mut ir_ctx, b: u32, def: ir_ref, insn: *mut ir_insn, next_block: u32, mut op: u8, int_cmp: bool, after_op: bool)
{
    let mut true_block: u32 = 0;
    let mut false_block: u32 = 0;
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    ir_get_true_false_blocks(ctx, b, &mut true_block, &mut false_block);
    if true_block == next_block {
        /* swap to avoid unconditional JMP */
        if int_cmp || op == IR_EQ || op == IR_NE || op == IR_ORDERED || op == IR_UNORDERED {
            op ^= 1; // reverse
        } else {
            op ^= 5; // reverse
        }
        true_block = false_block;
        false_block = 0;
    } else if false_block == next_block {
        false_block = 0;
    }

    if int_cmp {
        match op {
            IR_EQ => {
                // je =>true_block
                dasm_put(Dst, 22850, true_block as c_int);
            }
            IR_NE => {
                // jne =>true_block
                dasm_put(Dst, 22854, true_block as c_int);
            }
            IR_LT => {
                if after_op {
                    // js =>true_block
                    dasm_put(Dst, 22858, true_block as c_int);
                } else {
                    // jl =>true_block
                    dasm_put(Dst, 22862, true_block as c_int);
                }
            }
            IR_GE => {
                if after_op {
                    // jns =>true_block
                    dasm_put(Dst, 22866, true_block as c_int);
                } else {
                    // jge =>true_block
                    dasm_put(Dst, 22870, true_block as c_int);
                }
            }
            IR_LE => {
                // jle =>true_block
                dasm_put(Dst, 22874, true_block as c_int);
            }
            IR_GT => {
                // jg =>true_block
                dasm_put(Dst, 22878, true_block as c_int);
            }
            IR_ULT => {
                // jb =>true_block
                dasm_put(Dst, 4856, true_block as c_int);
            }
            IR_UGE => {
                // jae =>true_block
                dasm_put(Dst, 4852, true_block as c_int);
            }
            IR_ULE => {
                // jbe =>true_block
                dasm_put(Dst, 22882, true_block as c_int);
            }
            IR_UGT => {
                // ja =>true_block
                dasm_put(Dst, 22886, true_block as c_int);
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                // je =>true_block
                dasm_put(Dst, 22850, true_block as c_int);
            }
        }
    } else {
        match op {
            IR_EQ => {
                if false_block == 0 {
                    // jp >1
                    // je =>true_block
                    //1:
                    dasm_put(Dst, 22890, true_block as c_int);
                } else {
                    // jp =>false_block
                    // je =>true_block
                    dasm_put(Dst, 22900, false_block, true_block as c_int);
                }
            }
            IR_NE => {
                // jne =>true_block
                // jp =>true_block
                dasm_put(Dst, 22907, true_block, true_block as c_int);
            }
            IR_LT => {
                if false_block == 0 {
                    // jp >1
                    // jb =>true_block
                    //1:
                    dasm_put(Dst, 22914, true_block as c_int);
                } else {
                    // jp =>false_block
                    // jb =>true_block
                    dasm_put(Dst, 22924, false_block, true_block as c_int);
                }
            }
            IR_GE => {
                // jae =>true_block
                dasm_put(Dst, 4852, true_block as c_int);
            }
            IR_LE => {
                if false_block == 0 {
                    // jp >1
                    // jbe =>true_block
                    //1:
                    dasm_put(Dst, 22931, true_block as c_int);
                } else {
                    // jp =>false_block
                    // jbe =>true_block
                    dasm_put(Dst, 22941, false_block, true_block as c_int);
                }
            }
            IR_GT => {
                // ja =>true_block
                dasm_put(Dst, 22886, true_block as c_int);
            }
            IR_ULT => {
                // jb =>true_block
                dasm_put(Dst, 4856, true_block as c_int);
            }
            IR_UGE => {
                // jp =>true_block
                // jae =>true_block
                dasm_put(Dst, 22948, true_block, true_block as c_int);
            }
            IR_ULE => {
                // jbe =>true_block
                dasm_put(Dst, 22882, true_block as c_int);
            }
            IR_UGT => {
                // jp =>true_block
                // ja =>true_block
                dasm_put(Dst, 22955, true_block, true_block as c_int);
            }
            IR_ORDERED => {
                // jnp =>true_block
                dasm_put(Dst, 22962, true_block as c_int);
            }
            IR_UNORDERED => {
                // jp =>true_block
                dasm_put(Dst, 22910, true_block as c_int);
            }
            _ => {
                debug_assert!(false, "NIY binary op");
                if false_block == 0 {
                    // jp >1
                    // je =>true_block
                    //1:
                    dasm_put(Dst, 22890, true_block as c_int);
                } else {
                    // jp =>false_block
                    // je =>true_block
                    dasm_put(Dst, 22900, false_block, true_block as c_int);
                }
            }
        }
    }
    if false_block != 0 {
        // jmp =>false_block
        dasm_put(Dst, 4860, false_block as c_int);
    }
}

/// ir_emit_cmp_and_branch_int (ir_emit_x86.h:21652-21710).
pub unsafe fn ir_emit_cmp_and_branch_int(ctx: *mut ir_ctx, b: u32, def: ir_ref, insn: *mut ir_insn, next_block: u32)
{
    let cmp_insn: *mut ir_insn = (*ctx).ir_base.offset((*insn).op2 as isize);
    let mut op: ir_op = (*cmp_insn).op as ir_op;
    let type_: ir_type = (*(*ctx).ir_base.offset((*cmp_insn).op1 as isize)).type_ as ir_type;
    let mut op1: ir_ref = (*cmp_insn).op1;
    let mut op2: ir_ref = (*cmp_insn).op2;
    let mut op1_reg: ir_reg;
    let mut op2_reg: ir_reg;

    if *(*ctx).rules.offset((*insn).op2 as isize) & IR_FUSED_REG != 0 {
        op1_reg = ir_get_fused_reg(ctx, def, (*insn).op2 * core::mem::size_of::<ir_ref>() as ir_ref + 1);
        op2_reg = ir_get_fused_reg(ctx, def, (*insn).op2 * core::mem::size_of::<ir_ref>() as ir_ref + 2);
    } else {
        op1_reg = (*(*ctx).regs.offset((*insn).op2 as isize))[1];
        op2_reg = (*(*ctx).regs.offset((*insn).op2 as isize))[2];
    }

    if op1_reg != IR_REG_NONE && ir_reg_spilled(op1_reg) {
        op1_reg = ir_reg_num(op1_reg);
        ir_emit_load(ctx, type_, op1_reg, op1);
    }
    if op2_reg != IR_REG_NONE && ir_reg_spilled(op2_reg) {
        op2_reg = ir_reg_num(op2_reg);
        if op1 != op2 {
            ir_emit_load(ctx, type_, op2_reg, op2);
        }
    }
    if ir_is_const_ref(op2) && !ir_is_sym_const((*(*ctx).ir_base.offset(op2 as isize)).op) && (*(*ctx).ir_base.offset(op2 as isize)).val().u64_ == 0 {
        if op == IR_ULT as ir_op {
            /* always false */
            ir_emit_jmp_false(ctx, b, def, next_block);
            return;
        } else if op == IR_UGE as ir_op {
            /* always true */
            ir_emit_jmp_true(ctx, b, def, next_block);
            return;
        } else if op == IR_ULE as ir_op {
            op = IR_EQ as ir_op;
        } else if op == IR_UGT as ir_op {
            op = IR_NE as ir_op;
        }
    }

    let mut same_comparison: bool = false;
    let mut prev_insn: *mut ir_insn = (*ctx).ir_base.offset((*insn).op1 as isize);
    if (*prev_insn).op == IR_IF_TRUE || (*prev_insn).op == IR_IF_FALSE {
        if ir_rule(ctx, (*prev_insn).op1) == IR_CMP_AND_BRANCH_INT {
            prev_insn = (*ctx).ir_base.offset((*prev_insn).op1 as isize);
            prev_insn = (*ctx).ir_base.offset((*prev_insn).op2 as isize);
            if (*prev_insn).op1 == (*cmp_insn).op1 && (*prev_insn).op2 == (*cmp_insn).op2 {
                same_comparison = true;
            }
        }
    }
    if !same_comparison {
        ir_emit_cmp_int_common(ctx, type_, def, cmp_insn, op1_reg, op1, op2_reg, op2);
    }
    ir_emit_jcc(ctx, b, def, insn, next_block, op as u8, true, false);
}

/// ir_emit_test_and_branch_int (ir_emit_x86.h:21712-21726).
pub unsafe fn ir_emit_test_and_branch_int(ctx: *mut ir_ctx, b: u32, def: ir_ref, insn: *mut ir_insn, next_block: u32)
{
    let mut op2: ir_ref = (*insn).op2;
    let mut op: ir_op = (*(*ctx).ir_base.offset(op2 as isize)).op as ir_op;

    if op >= IR_EQ as ir_op && op <= IR_UGT as ir_op {
        op2 = (*(*ctx).ir_base.offset(op2 as isize)).op1;
    } else {
        debug_assert!(op == IR_AND as ir_op);
        op = IR_NE as ir_op;
    }

    ir_emit_test_int_common(ctx, def, op2, op);
    ir_emit_jcc(ctx, b, def, insn, next_block, op as u8, true, false);
}

/// ir_emit_cmp_and_branch_fp (ir_emit_x86.h:21728-21732).
pub unsafe fn ir_emit_cmp_and_branch_fp(ctx: *mut ir_ctx, b: u32, def: ir_ref, insn: *mut ir_insn, next_block: u32)
{
    let op: ir_op = ir_emit_cmp_fp_common(ctx, def, (*insn).op2, (*ctx).ir_base.offset((*insn).op2 as isize));
    ir_emit_jcc(ctx, b, def, insn, next_block, op as u8, false, false);
}

/// ir_emit_if_int (ir_emit_x86.h:21734-21993).
pub unsafe fn ir_emit_if_int(ctx: *mut ir_ctx, b: u32, def: ir_ref, insn: *mut ir_insn, next_block: u32)
{
    let type_: ir_type = (*(*ctx).ir_base.offset((*insn).op2 as isize)).type_ as ir_type;
    let mut op2_reg: ir_reg = (*(*ctx).regs.offset(def as isize))[2];
    let data = (*ctx).data as *mut ir_backend_data;
    let Dst = &mut (*data).dasm_state as *mut *mut dasm_State;

    if op2_reg != IR_REG_NONE {
        if ir_reg_spilled(op2_reg) {
            op2_reg = ir_reg_num(op2_reg);
            ir_emit_load(ctx, type_, op2_reg, (*insn).op2);
        }
        // ASM_REG_REG_OP test, type, op2_reg, op2_reg
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 8436, op2_reg as c_int, op2_reg as c_int);
                }
                2 => {
        dasm_put(Dst, 8444, op2_reg as c_int, op2_reg as c_int);
                }
                4 => {
        dasm_put(Dst, 8445, op2_reg as c_int, op2_reg as c_int);
                }
                8 => {
        dasm_put(Dst, 8453, op2_reg as c_int, op2_reg as c_int);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 8436, op2_reg as c_int, op2_reg as c_int);
                }
            }
    } else if ir_is_const_ref((*insn).op2) {
        let mut true_block: u32 = 0;
    let mut false_block: u32 = 0;

        ir_get_true_false_blocks(ctx, b, &mut true_block, &mut false_block);
        if ir_const_is_true((*ctx).ir_base.offset((*insn).op2 as isize)) {
            if true_block != next_block {
                // jmp =>true_block
                dasm_put(Dst, 4860, true_block as c_int);
            }
        } else {
            if false_block != next_block {
                // jmp =>false_block
                dasm_put(Dst, 4860, false_block as c_int);
            }
        }
        return;
    } else if ir_rule(ctx, (*insn).op2) == IR_STATIC_ALLOCA {
        let mut true_block: u32 = 0;
    let mut false_block: u32 = 0;

        ir_get_true_false_blocks(ctx, b, &mut true_block, &mut false_block);
        if true_block != next_block {
            // jmp =>true_block
            dasm_put(Dst, 4860, true_block as c_int);
        }
        return;
    } else {
        let mem: ir_mem;

        if ir_rule(ctx, (*insn).op2) & IR_FUSED != 0 {
            mem = ir_fuse_load(ctx, def, (*insn).op2);
        } else {
            mem = ir_ref_spill_slot(ctx, (*insn).op2);
        }
        // ASM_MEM_IMM_OP cmp, type, mem, 0
            {
                let offset: i32 = ir_mem_offset(mem);
                let base: i32 = ir_mem_base(mem) as i32;
                let index: i32 = ir_mem_index(mem) as i32;
                let scale: i32 = ir_mem_scale(mem);
            if index == IR_REG_NONE as i32 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14197, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14203, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14211, offset);
                }
                8 => {
        dasm_put(Dst, 14217, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14197, offset, (0 & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14224, base as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14233, base as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14243, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14252, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14224, base as c_int, offset, (0 & 0xff));
                }
            }
                    }
                } else if scale == 8 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14261, index as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14270, index as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14281, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14290, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14261, index as c_int, offset, (0 & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14299, index as c_int, base as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14311, index as c_int, base as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14324, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14336, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14299, index as c_int, base as c_int, offset, (0 & 0xff));
                }
            }
                    }
                } else if scale == 4 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14348, index as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14357, index as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14368, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14377, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14348, index as c_int, offset, (0 & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14386, index as c_int, base as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14398, index as c_int, base as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14411, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14423, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14386, index as c_int, base as c_int, offset, (0 & 0xff));
                }
            }
                    }
                } else if scale == 2 {
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14435, index as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14444, index as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14455, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14464, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14435, index as c_int, offset, (0 & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14473, index as c_int, base as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14485, index as c_int, base as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14498, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14510, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14473, index as c_int, base as c_int, offset, (0 & 0xff));
                }
            }
                    }
                } else {
                    debug_assert!(scale == 1);
                    if base == IR_REG_NONE as i32 {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14224, index as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14233, index as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14243, index as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14252, index as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14224, index as c_int, offset, (0 & 0xff));
                }
            }
                    } else {
            match ir_type_size[type_ as usize] {
                1 => {
        dasm_put(Dst, 14522, index as c_int, base as c_int, offset, (0 & 0xff));
                }
                2 => {
        dasm_put(Dst, 14534, index as c_int, base as c_int, offset, (0 & 0xffff));
                }
                4 => {
        dasm_put(Dst, 14547, index as c_int, base as c_int, offset);
                }
                8 => {
        dasm_put(Dst, 14559, index as c_int, base as c_int, offset);
                }
                _ => {
                    debug_assert!(false);
        dasm_put(Dst, 14522, index as c_int, base as c_int, offset, (0 & 0xff));
                }
            }
                    }
                }
            }
    }
    ir_emit_jcc(ctx, b, def, insn, next_block, IR_NE, true, false);
}

