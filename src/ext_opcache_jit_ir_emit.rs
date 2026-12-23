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
//! Wiring is deferred to stage 8b, plainly: the
//! functions below call fourteen statics that live in
//! the DynASM-generated ir_emit_x86.h (ir_emit_mov,
//! ir_emit_fp_mov, ir_emit_mov_ext, ir_emit_swap,
//! ir_emit_load, ir_emit_load_mem,
//! ir_emit_load_mem_int, ir_emit_load_mem_fp,
//! ir_emit_store_mem, ir_emit_store_mem_imm,
//! ir_load_local_addr, ir_vreg_spill_slot,
//! ir_match_insn, ir_match_insn2), declared as externs
//! in the deferred section at the top of this file.
//! Until 8b translates the generated header those
//! symbols do not exist, so this module is not yet
//! added to lib.rs (linking it would fail, and stubbing
//! the fourteen would be exactly the silent-stub debt
//! this programme forbids). The file is compile- and
//! probe-verified standalone (see NOTES round 566);
//! 8b wires it once the generated-header translation
//! lands. `zend_jit_snapshot_handler` is likewise an
//! extern to the not-yet-translated zend_jit TU
//! (IR_SNAPSHOT_HANDLER, ir_php.h).
//!
//! x86_64 target facts used: IR_REG_NUM is 32,
//! IR_HAVE_SWAP_INT is defined (ir_emit_x86.h:6135,
//! inside the generated header included before the
//! parallel-copy code) and IR_HAVE_SWAP_FP is not, so
//! the FP swap arms map to nothing; IR_DEBUG is not
//! defined, so ir_mem is a plain u64 and IR_ASSERT maps
//! to debug_assert!, matching the non-debug C build.

#![allow(non_camel_case_types, dead_code, unused_assignments)]

use ::core::ffi::{c_char, c_int, c_void};

use crate::ext_opcache_jit_ir::*;
use crate::ext_opcache_jit_ir_gcm::ir_build_prev_refs;
use crate::ext_opcache_jit_ir_ra::{
    ir_reg, ir_reg_alloc_data, ir_regset, ir_regset_in, ir_regset_pop_first,
    IR_LIVE_INTERVAL_SPILLED, IR_REG_GP_FIRST, IR_REG_GP_LAST,
    IR_REG_STACK_POINTER, IR_REGSET_EMPTY, IR_STATIC_ALLOCA, IR_USE_FRAME_POINTER,
};
use crate::ext_opcache_jit_ir_strtab::ir_strtab_find;

// ---- Deferred generated-header statics (stage 8b) ----
// Signatures from ir_emit_x86.h; definitions arrive
// with the mechanical translation of the generated
// header. Declared here so this TU compiles and its
// reachable subset can be probed; not stubs.
extern "C" {
    fn ir_emit_mov(ctx: *mut ir_ctx, type_: ir_type, dst: ir_reg, src: ir_reg);
    fn ir_emit_fp_mov(ctx: *mut ir_ctx, type_: ir_type, dst: ir_reg, src: ir_reg);
    fn ir_emit_mov_ext(ctx: *mut ir_ctx, type_: ir_type, dst: ir_reg, src: ir_reg);
    fn ir_emit_swap(ctx: *mut ir_ctx, type_: ir_type, dst: ir_reg, src: ir_reg);
    fn ir_emit_load(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, src: ir_ref);
    fn ir_emit_load_mem(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, mem: ir_mem);
    fn ir_emit_load_mem_int(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, mem: ir_mem);
    fn ir_emit_load_mem_fp(ctx: *mut ir_ctx, type_: ir_type, reg: ir_reg, mem: ir_mem);
    fn ir_emit_store_mem(ctx: *mut ir_ctx, type_: ir_type, mem: ir_mem, reg: ir_reg);
    fn ir_emit_store_mem_imm(ctx: *mut ir_ctx, type_: ir_type, mem: ir_mem, imm: i32);
    fn ir_load_local_addr(ctx: *mut ir_ctx, reg: ir_reg, src: ir_ref);
    fn ir_vreg_spill_slot(ctx: *mut ir_ctx, v: ir_ref) -> ir_mem;
    fn ir_match_insn(ctx: *mut ir_ctx, ref_: ir_ref) -> u32;
    fn ir_match_insn2(ctx: *mut ir_ctx, ref_: ir_ref, rule: u32);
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
/// itself (ir_match_insn/ir_match_insn2) is in the
/// generated header and lands in stage 8b.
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
