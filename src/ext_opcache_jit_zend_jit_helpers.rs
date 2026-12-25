//! Round 602 (JIT): zend_jit_helpers.c chunk 1
//! (lines 1-1644 of 3,498; its own upstream TU)
//! translated into this module; zend_jit.c /
//! zend_jit_ir.c / zend_jit_trace.c live in
//! ext_opcache_jit_zend_jit_ir.rs, whose types,
//! measured offsets and constants this module
//! imports, and zend_jit_vm_helpers.c in
//! ext_opcache_jit_zend_jit_vm_helpers.rs. JIT
//! stays degraded-disabled behind the shim gate;
//! nothing here enables it, entry points stay
//! unwired, check_support SUCCESS waits for the
//! genuine-enable round.
//!
//! Translated (x86_64, non-ZTS, ZEND_VM_KIND=
//! HYBRID, HAVE_GCC_GLOBAL_REGS=1, as built):
//! undef_result_after_exception and the
//! init_func_run_time_cache statics,
//! find_func/jmp_frameless/find_ns_func,
//! invalid_method_call(_tmp), unref,
//! find_method(_tmp), find_class,
//! find_static_method, push_this/static(_tmp)
//! method call frames, extend_stack and
//! int_extend_stack, symtable_find and the hash
//! lookup_rw/w family, undefined_op(_write)
//! (1-457); fetch_dim_r/is/isset/rw/w helpers
//! (458-1165); check_string_offset, the
//! fetch_dim_str family, fetch_dim_obj_r/is,
//! assign_to_string_offset and
//! fetch_dim_obj_w/rw (1166-1644; the
//! commented-out unset helper at 1640-1644 is a
//! comment upstream). Each exported helper is
//! #[no_mangle] with the upstream name, replacing
//! the jit_deferred_abort! stub of the same name
//! in the IR module (35 stubs replaced).
//!
//! ABI: ZEND_FASTCALL is empty on x86_64, so
//! every helper is a plain SysV function with
//! exactly its C signature; none takes
//! execute_data/opline from the r14/r15 GCC
//! global registers (the ones needing the current
//! frame read EG(current_execute_data)/EX(opline)
//! from memory, find_class/find_static_method
//! take execute_data explicitly), matching the
//! landed IR call sites. No naked trampoline,
//! unlike the vm_helpers module.
//!
//! Remaining helpers.c (1645-3498) lands in the
//! next chunk; its jit_deferred_abort! stubs in
//! the IR module stay loud until then.

#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use ::core::ffi::{c_char, c_int, c_void};

use crate::ext_opcache_jit_zend_jit_ir::{
    executor_globals, func_fn_flags, func_scope, func_type, CG_ARENA_OFFSET, CG_MAP_PTR_BASE_OFFSET, CE_CE_FLAGS_OFFSET, CE_CONSTRUCTOR_OFFSET, CE_NAME_OFFSET, EG_CURRENT_EXECUTE_DATA_OFFSET, EG_EXCEPTION_OFFSET, EG_FUNCTION_TABLE_OFFSET, EG_OPLINE_BEFORE_EXCEPTION_OFFSET, EG_UNINITIALIZED_ZVAL_OFFSET, EG_VM_STACK_END_OFFSET, EG_VM_STACK_TOP_OFFSET, E_WARNING, EX_FUNC_OFFSET, EX_OPLINE_OFFSET, EX_RUN_TIME_CACHE_OFFSET, EX_THIS_NUM_ARGS_OFFSET, EX_THIS_OFFSET, EX_THIS_TYPE_INFO_OFFSET, HASH_FLAG_PACKED, HASH_TABLE_U_FLAGS_OFFSET, IS_CONST, IS_CV, IS_OBJECT, IS_REFERENCE, IS_STRING, IS_TMP_VAR, IS_UNDEF, IS_UNUSED, IS_VAR, OBJECT_CE_OFFSET, OP_ARRAY_CACHE_SIZE_OFFSET, OP_ARRAY_LAST_VAR_OFFSET, OP_ARRAY_NUM_ARGS_OFFSET, OP_ARRAY_RUN_TIME_CACHE_OFFSET, OP_ARRAY_T_OFFSET, OP_ARRAY_VARS_OFFSET, ZEND_ACC_CALL_VIA_TRAMPOLINE, ZEND_ACC_TRAIT, ZEND_CALL_ALLOCATED, ZEND_CALL_FRAME_SLOT, ZEND_CALL_HAS_THIS, ZEND_CALL_NESTED_FUNCTION, ZEND_REFERENCE_VAL_OFFSET, ZEND_USER_FUNCTION, HashTable, zend_class_entry, zend_execute_data, zend_function, zend_long, zend_op, zend_op_array, zend_string, zend_ulong, znode_op, zval, z_lval_p, z_type_p, BP_VAR_IS, BP_VAR_R, BP_VAR_RW, HASH_TABLE_AR_PACKED_OFFSET, HASH_TABLE_N_NUM_USED_OFFSET, IS_DOUBLE, IS_FALSE, IS_LONG, IS_NULL, IS_RESOURCE, IS_TRUE, ZEND_ASSIGN_DIM, ZEND_HANDLE_EXCEPTION, ZEND_ISSET_ISEMPTY_DIM_OBJ, ZEND_STRING_LEN_OFFSET, ZEND_STRING_VAL_OFFSET, zend_string_release, BP_VAR_UNSET, BP_VAR_W, IS_ARRAY_EX, IS_INDIRECT, IS_STRING_EX, IS_STR_INTERNED, ZEND_FETCH_DIM_UNSET, ZEND_OP_DATA,
};

// ===== part A: zend_jit_helpers.c:1-457 =====
//
// Translated for the new module
// src/ext_opcache_jit_zend_jit_helpers.rs
// (integrator creates it; this fragment is spliced
// in after the module header/imports). Build shape:
// x86_64, non-ZTS, ZEND_VM_KIND=HYBRID (4),
// HAVE_GCC_GLOBAL_REGS=1 (all measured 2026-12-25
// against the php-src headers; see partA-notes.txt).
//
// ABI: ZEND_FASTCALL is empty on x86_64 (only i386
// GCC fastcall / MSVC vectorcall define it,
// zend_portability.h:327-333), so every helper here
// is a plain SysV function with exactly its C
// signature. Unlike the vm_helpers helpers, none of
// these takes execute_data/opline from the r14/r15
// GCC global registers: the ones that need the
// current frame read EG(current_execute_data) and
// EX(opline) from memory, and find_class /
// find_static_method take execute_data as an
// explicit first argument. The landed IR call sites
// agree: they emit ir_CALL_1/2/3 with the C argument
// list (find_class passes jit_FP as the explicit
// argument, ir.rs:15421; find_static_method passes
// FP + scope, ir.rs:15434; undefined_op_helper is
// called with one u32 and its int result is used
// as IR_I32 at ir.rs:9480/16611 and ignored as
// IR_VOID elsewhere). No naked trampoline is
// needed; r14/r15 are callee-saved in SysV and the
// Rust bodies preserve them. Each exported helper
// is #[no_mangle] with the upstream name, replacing
// the jit_deferred_abort! stub of the same name in
// the IR module (integrator deletes those stubs).
// The two upstream statics with no IR call site
// (undef_result_after_exception,
// _zend_jit_init_func_run_time_cache) are plain pub
// fns for the later helpers chunks in this module;
// undefined_op_helper_write likewise has no IR
// call site yet (its callers are later helpers
// chunks) but is #[no_mangle] like its sibling so
// the probe and later chunks share one symbol.
//
// Conditional compilation in 1-457: none. The whole
// range compiles unconditionally in this build
// shape (no #if in 1-457 at all).





// ---- new constants (measured 2026-12-25 against
// ---- the php-src headers; offsetof/sizeof probe,
// ---- values in partA-notes.txt) ----

// ZEND_ACC_PRIVATE (zend_compile.h:222), (1 << 2).
// (ZEND_ACC_TRAIT / ZEND_ACC_CALL_VIA_TRAMPOLINE
// already exist in the IR module and are imported.)
pub const ZEND_ACC_PRIVATE: u32 = 1 << 2;
// ZEND_ACC_NEVER_CACHE (zend_compile.h:371),
// (1 << 19). The vm_helpers module defines its own
// copy; this one is for the helpers module.
pub const ZEND_ACC_NEVER_CACHE: u32 = 1 << 19;
// ZEND_FETCH_CLASS_DEFAULT / _EXCEPTION
// (zend_compile.h:1027,1037).
pub const ZEND_FETCH_CLASS_DEFAULT: u32 = 0;
pub const ZEND_FETCH_CLASS_EXCEPTION: u32 = 0x0200;
// IS_ARRAY_IMMUTABLE = GC_IMMUTABLE
// (zend_types.h:825,868), (1 << 6). GC_FLAGS(p)
// masks with GC_FLAGS_MASK (0x3f0) first, so the
// test below is on the masked value.
pub const IS_ARRAY_IMMUTABLE: u32 = 1 << 6;
// offsetof(zend_object, handlers) (measured; ce is
// OBJECT_CE_OFFSET=16 in the IR module).
pub const OBJ_HANDLERS_OFFSET: usize = 24;
// offsetof(zend_class_entry, get_static_method)
// (measured; ce_flags/name/constructor offsets are
// imported from the IR module).
pub const CE_GET_STATIC_METHOD_OFFSET: usize = 400;
// offsetof(zend_object_handlers, get_method)
// (measured).
pub const HANDLERS_GET_METHOD_OFFSET: usize = 120;
// sizeof(zend_reference) (measured); val is at
// ZEND_REFERENCE_VAL_OFFSET=8 (IR module).
pub const SIZEOF_ZEND_REFERENCE: usize = 32;
// offsetof(zend_executor_globals, vm_stack)
// (measured; the vm_helpers module defines its own
// copy).
pub const EG_VM_STACK_OFFSET: usize = 496;
// ZEND_MM_ALIGNMENT (main/php_config.h, measured
// 8); ZEND_MM_ALIGNED_SIZE(size) =
// ((size + 7) & !7) (zend_alloc.h:35).
pub const ZEND_MM_ALIGNMENT: usize = 8;

/// `zend_object` opaque view: sizeof 56 (measured).
/// The IR module has no zend_object view yet; fields
/// are read raw at OBJECT_CE_OFFSET /
/// OBJ_HANDLERS_OFFSET, module precedent. The
/// integrator may hoist this into the IR module and
/// drop the local definition (dedupe against parts
/// B/C if they define it too).
#[repr(C)]
pub struct zend_object {
    pub _opaque: [u64; 7],
}

/// `zend_reference` opaque view: sizeof 32
/// (measured); val at ZEND_REFERENCE_VAL_OFFSET.
#[repr(C)]
pub struct zend_reference {
    pub _opaque: [u64; 4],
}

extern "C" {
    static mut compiler_globals: [u8;
    616];
    fn _emalloc(size: usize) -> *mut c_void;
    fn _efree_32(ptr: *mut c_void);
    fn zend_hash_find_known_hash(ht: *const HashTable, key: *const zend_string) -> *mut zval;
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_hash_index_find(ht: *const HashTable, h: zend_ulong) -> *mut zval;
    fn zend_hash_lookup(ht: *mut HashTable, key: *mut zend_string) -> *mut zval;
    fn zend_hash_index_lookup(ht: *mut HashTable, h: zend_ulong) -> *mut zval;
    fn _zend_handle_numeric_str_ex(
        key: *const c_char,
        length: usize,
        idx: *mut zend_ulong,
    ) -> bool;
    fn zend_array_destroy(ht: *mut HashTable);
    fn zend_init_func_run_time_cache(op_array: *mut zend_op_array);
    fn zend_undefined_method(ce: *const zend_class_entry, method: *const zend_string);
    fn zend_non_static_method_call(fbc: *const zend_function);
    fn zend_fetch_class(class_name: *mut zend_string, fetch_type: u32) -> *mut zend_class_entry;
    fn zend_fetch_class_by_name(
        class_name: *mut zend_string,
        lcname: *mut zend_string,
        fetch_type: u32,
    ) -> *mut zend_class_entry;
    fn zend_vm_stack_extend(size: usize) -> *mut c_void;
    fn zend_undefined_offset_write(ht: *mut HashTable, lval: zend_long) -> *mut zval;
    fn zend_undefined_index_write(ht: *mut HashTable, offset: *mut zend_string) -> *mut zval;
    fn zend_std_get_static_method(
        ce: *mut zend_class_entry,
        function_name_strval: *mut zend_string,
        key: *const zval,
    ) -> *mut zend_function;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
    fn zend_error_unchecked(level: c_int, format: *const c_char, ...);
    fn zend_throw_error(exception_ce: *mut c_void, format: *const c_char, ...);
    fn zend_zval_value_name(arg: *const zval) -> *const c_char;
    fn zend_objects_store_del(obj: *mut c_void);
    fn rc_dtor_func(p: *mut c_void);
    fn zend_error(level: c_int, format: *const c_char, ...);
    fn zend_illegal_container_offset(
        container: *const zend_string,
        offset: *const zval,
        type_: c_int,
    );
    fn zend_use_resource_as_offset(dim: *const zval);
    fn zend_incompatible_double_to_long_error(d: f64);
    fn zend_oob_double_to_long_error(d: f64);
    fn zend_dval_to_lval_slow(d: f64) -> zend_long;
    static mut zend_empty_string: *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
    fn _is_numeric_string_ex(
        str_: *const c_char,
        length: usize,
        lval: *mut zend_long,
        dval: *mut f64,
        allow_errors: bool,
        oflow_info: *mut c_int,
        trailing_data: *mut bool,
    ) -> u8;
    fn zval_get_long_func(op: *const zval, is_strict: bool) -> zend_long;
    fn zval_try_get_string_func(op: *mut zval) -> *mut zend_string;
    fn zend_false_to_array_deprecated();
    fn zend_wrong_string_offset_error();
    fn zend_hash_next_index_insert_new(ht: *mut HashTable, p_data: *mut zval) -> *mut zval;
    fn _zend_new_array_0() -> *mut HashTable;
    fn zend_array_dup(source: *const HashTable) -> *mut HashTable;
    fn _efree(ptr: *mut c_void);
    fn _safe_erealloc(
        ptr: *mut c_void,
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut c_void;
    static mut zend_one_char_string: [*mut zend_string;
    256];
    fn free(ptr: *mut c_void);
}

// ---- raw field access at measured offsets ----
// (helpa_ prefix so nothing collides with a part
// B/C helper of the same shape in this module.)

unsafe fn helpa_eg_read_ptr(offset: usize) -> *mut c_void {
    *((&raw const executor_globals as *const u8).add(offset) as *const *mut c_void)
}
unsafe fn helpa_eg_write_ptr(offset: usize, value: *mut c_void) {
    *((&raw mut executor_globals as *mut u8).add(offset) as *mut *mut c_void) = value;
}
unsafe fn helpa_ex_read_ptr(execute_data: *mut zend_execute_data, offset: usize) -> *mut c_void {
    *((execute_data as *const u8).add(offset) as *const *mut c_void)
}
unsafe fn helpa_ex_read_u32(execute_data: *mut zend_execute_data, offset: usize) -> u32 {
    *((execute_data as *const u8).add(offset) as *const u32)
}

/// EG(current_execute_data).
unsafe fn helpa_eg_current_execute_data() -> *mut zend_execute_data {
    helpa_eg_read_ptr(EG_CURRENT_EXECUTE_DATA_OFFSET) as *mut zend_execute_data
}

/// EG(exception) != NULL.
unsafe fn helpa_eg_exception() -> bool {
    !helpa_eg_read_ptr(EG_EXCEPTION_OFFSET).is_null()
}

/// EX(opline) read.
unsafe fn helpa_ex_opline(execute_data: *mut zend_execute_data) -> *const zend_op {
    helpa_ex_read_ptr(execute_data, EX_OPLINE_OFFSET) as *const zend_op
}

/// EX_VAR(n) (zend_compile.h:735): (zval*)((char*)ex
/// + n); n is a byte offset into the frame.
unsafe fn helpa_ex_var(execute_data: *mut zend_execute_data, n: u32) -> *mut zval {
    (execute_data as *mut u8).add(n as usize) as *mut zval
}

/// EX_VAR_TO_NUM(n) (zend_compile.h:738):
/// (uint32_t)(n / sizeof(zval) - ZEND_CALL_FRAME_SLOT).
unsafe fn helpa_ex_var_to_num(n: u32) -> u32 {
    (n / 16).wrapping_sub(ZEND_CALL_FRAME_SLOT)
}

/// RT_CONSTANT(opline, node) (zend_compile.h:820,
/// non-abs form): (zval*)((char*)opline +
/// (int32_t)node.constant).
unsafe fn helpa_rt_constant(opline: *const zend_op, node: znode_op) -> *mut zval {
    (opline as *const u8).offset(node.constant as i32 as isize) as *mut zval
}

/// Z_TYPE_P(zv) (zend_types.h:682,693).
unsafe fn helpa_z_type_p(zv: *const zval) -> u8 {
    (*zv).u1.v.type_
}

/// Z_PTR_P(zv) and friends (Z_FUNC_P / Z_STR_P /
/// Z_CE_P / Z_OBJ_P / Z_REF_P are all the value
/// word cast, zend_types.h:1026-1094).
unsafe fn helpa_z_ptr_p(zv: *const zval) -> *mut c_void {
    (*zv).value.ptr
}

/// Z_STRVAL_P(zv): ZSTR_VAL(Z_STR(zv)), zend_string
/// val@24 (measured).
unsafe fn helpa_z_strval_p(zv: *const zval) -> *const c_char {
    (helpa_z_ptr_p(zv) as *const u8).add(24) as *const c_char
}

/// ZSTR_VAL(str) for a bare zend_string*.
unsafe fn helpa_zstr_val(str_: *const zend_string) -> *const c_char {
    (str_ as *const u8).add(24) as *const c_char
}

/// ZVAL_UNDEF(z): Z_TYPE_INFO_P(z) = IS_UNDEF
/// (zend_types.h:1099-1106). The value word is left
/// untouched, exactly as upstream.
unsafe fn helpa_zval_undef(z: *mut zval) {
    (*z).u1.type_info = IS_UNDEF as u32;
}

// ---- static-inline expansions (no upstream
// ---- symbol exists, so an extern would not link)

/// GC_ADDREF(p) / GC_DELREF(p) / GC_REFCOUNT(p)
/// (zend_types.h:740-743,1373-1405): refcount is
/// the first u32 of the gc header.
unsafe fn helpa_gc_addref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    *refcount += 1;
    *refcount
}
unsafe fn helpa_gc_delref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    debug_assert!(*refcount > 0);
    *refcount -= 1;
    *refcount
}
unsafe fn helpa_gc_refcount(p: *const c_void) -> u32 {
    *(p as *const u32)
}

/// GC_FLAGS(p) (zend_types.h:801):
/// zval_gc_flags(GC_TYPE_INFO(p)) =
/// (type_info >> 0) & 0x3f0, type_info at gc+4.
unsafe fn helpa_gc_flags(p: *const c_void) -> u32 {
    let type_info = *((p as *const u8).add(4) as *const u32);
    type_info & 0x0000_03f0
}

/// Z_TRY_ADDREF_P(pz) (zend_types.h:1329-1338):
/// if Z_REFCOUNTED_P (type_flags != 0, the #if 1
/// form at zend_types.h:968) then Z_ADDREF_P, which
/// is GC_ADDREF(Z_COUNTED_P(pz)).
unsafe fn helpa_z_try_addref_p(pz: *mut zval) {
    if (*pz).u1.v.type_flags != 0 {
        helpa_gc_addref(helpa_z_ptr_p(pz));
    }
}

/// zval_ptr_dtor_nogc (zend_variables.h:33-38).
unsafe fn helpa_zval_ptr_dtor_nogc(zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags != 0 && helpa_gc_delref(helpa_z_ptr_p(zval_ptr)) == 0 {
        rc_dtor_func(helpa_z_ptr_p(zval_ptr));
    }
}

/// ZVAL_COPY_VALUE(z, v) (zend_types.h:1459-1470):
/// value word + type_info; u2 is not copied.
unsafe fn helpa_zval_copy_value(z: *mut zval, v: *const zval) {
    (*z).value.ptr = (*v).value.ptr;
    (*z).u1.type_info = (*v).u1.type_info;
}

/// instanceof_function (zend_operators.h:83-87):
/// instance_ce == ce || instanceof_function_slow.
unsafe fn helpa_instanceof_function(
    instance_ce: *const zend_class_entry,
    ce: *const zend_class_entry,
) -> bool {
    instance_ce == ce || instanceof_function_slow(instance_ce, ce)
}

/// zend_arena_alloc(&CG(arena), size)
/// (zend_arena.h:53-78, the non-tracked form;
/// ZEND_TRACK_ARENA_ALLOC is not defined in this
/// build). zend_arena is {char *ptr; char *end;
/// zend_arena *prev} (ptr@0, end@8, prev@16,
/// sizeof 24, measured).
unsafe fn helpa_zend_arena_alloc(arena_ptr: *mut *mut c_void, mut size: usize) -> *mut c_void {
    let arena = *arena_ptr as *mut u8;
    let ptr = *(arena as *const *mut u8);
    // size = ZEND_MM_ALIGNED_SIZE(size)
    size = (size + ZEND_MM_ALIGNMENT - 1) & !(ZEND_MM_ALIGNMENT - 1);
    if size <= (*(arena.add(8) as *const *mut u8) as usize).wrapping_sub(ptr as usize) {
        *(arena as *mut *mut u8) = ptr.add(size);
        ptr as *mut c_void
    } else {
        // size_t arena_size = (size +
        // ZEND_MM_ALIGNED_SIZE(sizeof(zend_arena)) >
        // (size_t)(arena->end - (char*)arena)) ?
        // (size + aligned) : (size_t)(arena->end -
        // (char*)arena); aligned sizeof is 24.
        let aligned_arena = (24 + ZEND_MM_ALIGNMENT - 1) & !(ZEND_MM_ALIGNMENT - 1);
        let old_span = (*(arena.add(8) as *const *mut u8) as usize).wrapping_sub(arena as usize);
        let arena_size = if size.wrapping_add(aligned_arena) > old_span {
            size.wrapping_add(aligned_arena)
        } else {
            old_span
        };
        let new_arena = _emalloc(arena_size) as *mut u8;
        let ptr = new_arena.add(aligned_arena);
        *(new_arena as *mut *mut u8) = new_arena.add(aligned_arena).add(size);
        *(new_arena.add(8) as *mut *mut u8) = new_arena.add(arena_size);
        *(new_arena.add(16) as *mut *mut c_void) = arena as *mut c_void;
        *arena_ptr = new_arena as *mut c_void;
        ptr as *mut c_void
    }
}

/// &CG(arena): compiler_globals + CG_ARENA_OFFSET.
unsafe fn helpa_cg_arena_ptr() -> *mut *mut c_void {
    (&raw mut compiler_globals as *mut u8).add(CG_ARENA_OFFSET) as *mut *mut c_void
}

/// ZEND_MAP_PTR_GET(op_array->run_time_cache)
/// (zend_map_ptr.h:54-57, PTR_OR_OFFSET kind): if
/// the stored word is odd it is an offset into
/// CG(map_ptr_base) and the real pointer is loaded
/// from there; otherwise the word is the pointer.
/// RUN_TIME_CACHE(op_array) (zend_compile.h:837).
unsafe fn helpa_run_time_cache(op_array: *const zend_op_array) -> *mut *mut c_void {
    let stored =
        *((op_array as *const u8).add(OP_ARRAY_RUN_TIME_CACHE_OFFSET) as *const usize);
    if stored & 1 != 0 {
        let base = *((&raw const compiler_globals as *const u8).add(CG_MAP_PTR_BASE_OFFSET)
            as *const usize);
        *((base.wrapping_add(stored)) as *const *mut *mut c_void)
    } else {
        stored as *mut *mut c_void
    }
}

/// ZEND_MAP_PTR_SET(op_array->run_time_cache, val)
/// (zend_map_ptr.h:60-66): offset form stores
/// through CG(map_ptr_base), pointer form stores
/// the word itself.
unsafe fn helpa_map_ptr_set_run_time_cache(
    op_array: *mut zend_op_array,
    val: *mut *mut c_void,
) {
    let slot = (op_array as *mut u8).add(OP_ARRAY_RUN_TIME_CACHE_OFFSET) as *mut usize;
    let stored = *slot;
    if stored & 1 != 0 {
        let base = *((&raw const compiler_globals as *const u8).add(CG_MAP_PTR_BASE_OFFSET)
            as *const usize);
        *((base.wrapping_add(stored)) as *mut *mut *mut c_void) = val;
    } else {
        *slot = val as usize;
    }
}

/// CACHED_PTR(num) (zend_execute.h:527-528):
/// ((void**)((char*)EX(run_time_cache) + num))[0].
unsafe fn helpa_cached_ptr(execute_data: *mut zend_execute_data, num: u32) -> *mut c_void {
    let rtc = helpa_ex_read_ptr(execute_data, EX_RUN_TIME_CACHE_OFFSET) as *const u8;
    *(rtc.add(num as usize) as *const *mut c_void)
}

/// CACHE_POLYMORPHIC_PTR(num, ce, ptr)
/// (zend_execute.h:539-543): slot[0] = ce,
/// slot[1] = ptr, slot = (void**)((char*)
/// EX(run_time_cache) + num). Note num is a byte
/// offset, as upstream.
unsafe fn helpa_cache_polymorphic_ptr(
    execute_data: *mut zend_execute_data,
    num: u32,
    ce: *mut c_void,
    ptr: *mut c_void,
) {
    let rtc = helpa_ex_read_ptr(execute_data, EX_RUN_TIME_CACHE_OFFSET) as *mut u8;
    let slot = rtc.add(num as usize) as *mut *mut c_void;
    *slot = ce;
    *slot.add(1) = ptr;
}

/// zend_vm_calc_used_stack + zend_vm_stack_push_
/// call_frame[_ex] + zend_vm_init_call_frame
/// (zend_execute.h:331-378), static-inline chain.
/// used_stack is uint32_t upstream; the
/// last_var - MIN(num_args, num_args) term is int
/// arithmetic converted to uint32_t, kept wrapping.
unsafe fn helpa_zend_vm_stack_push_call_frame(
    call_info: u32,
    func: *mut zend_function,
    num_args: u32,
    object_or_called_scope: *mut c_void,
) -> *mut zend_execute_data {
    // zend_vm_calc_used_stack(num_args, func)
    let mut used_stack: u32 = ZEND_CALL_FRAME_SLOT
        .wrapping_add(num_args)
        .wrapping_add(*((func as *const u8).add(OP_ARRAY_T_OFFSET) as *const u32));
    // ZEND_USER_CODE(func->type): type !=
    // ZEND_INTERNAL_FUNCTION (1)
    // (zend_compile.h:1070).
    if func_type(func) != 1 {
        let last_var = *((func as *const u8).add(OP_ARRAY_LAST_VAR_OFFSET) as *const i32);
        let func_num_args =
            *((func as *const u8).add(OP_ARRAY_NUM_ARGS_OFFSET) as *const u32);
        let min = if func_num_args < num_args {
            func_num_args
        } else {
            num_args
        };
        used_stack = used_stack
            .wrapping_add(last_var.wrapping_sub(min as i32) as u32);
    }
    let used_stack = used_stack.wrapping_mul(16) as usize; // * sizeof(zval)

    // zend_vm_stack_push_call_frame_ex
    let mut call = helpa_eg_read_ptr(EG_VM_STACK_TOP_OFFSET) as *mut zend_execute_data;
    // ZEND_ASSERT_VM_STACK_GLOBAL is debug-only; not
    // reproduced (vm_helpers precedent).
    if used_stack
        > (helpa_eg_read_ptr(EG_VM_STACK_END_OFFSET) as usize)
            .wrapping_sub(call as usize)
    {
        call = zend_vm_stack_extend(used_stack) as *mut zend_execute_data;
        helpa_zend_vm_init_call_frame(
            call,
            call_info | ZEND_CALL_ALLOCATED,
            func,
            num_args,
            object_or_called_scope,
        );
        call
    } else {
        helpa_eg_write_ptr(
            EG_VM_STACK_TOP_OFFSET,
            (call as *mut u8).add(used_stack) as *mut c_void,
        );
        helpa_zend_vm_init_call_frame(
            call,
            call_info,
            func,
            num_args,
            object_or_called_scope,
        );
        call
    }
}

/// zend_vm_init_call_frame (zend_execute.h:331-338):
/// call->func = func; Z_PTR(call->This) =
/// object_or_called_scope; ZEND_CALL_INFO(call) =
/// call_info (This.u1.type_info);
/// ZEND_CALL_NUM_ARGS(call) = num_args
/// (This.u2.num_args, EX_THIS_NUM_ARGS_OFFSET).
/// The scope assert is debug-only upstream.
unsafe fn helpa_zend_vm_init_call_frame(
    call: *mut zend_execute_data,
    call_info: u32,
    func: *mut zend_function,
    num_args: u32,
    object_or_called_scope: *mut c_void,
) {
    *((call as *mut u8).add(EX_FUNC_OFFSET) as *mut *mut zend_function) = func;
    *((call as *mut u8).add(EX_THIS_OFFSET) as *mut *mut c_void) = object_or_called_scope;
    *((call as *mut u8).add(EX_THIS_TYPE_INFO_OFFSET) as *mut u32) = call_info;
    *((call as *mut u8).add(EX_THIS_NUM_ARGS_OFFSET) as *mut u32) = num_args;
}

/// HT_IS_PACKED(ht) (zend_hash.h:63-64):
/// (HT_FLAGS(ht) & HASH_FLAG_PACKED) != 0, flags at
/// HashTable.u.flags (HASH_TABLE_U_FLAGS_OFFSET).
unsafe fn helpa_ht_is_packed(ht: *const HashTable) -> bool {
    *((ht as *const u8).add(HASH_TABLE_U_FLAGS_OFFSET) as *const u32) & HASH_FLAG_PACKED != 0
}

// ============================================================
// undef_result_after_exception (23-30, static)
// ============================================================

pub unsafe fn undef_result_after_exception() {
    let opline = helpa_eg_read_ptr(EG_OPLINE_BEFORE_EXCEPTION_OFFSET) as *const zend_op;
    debug_assert!(helpa_eg_exception());
    if !opline.is_null() && (*opline).result_type & (IS_VAR | IS_TMP_VAR) != 0 {
        let execute_data = helpa_eg_current_execute_data();
        helpa_zval_undef(helpa_ex_var(execute_data, (*opline).result.var));
    }
}

// ============================================================
// _zend_jit_init_func_run_time_cache (32-40, static)
// ============================================================

pub unsafe fn _zend_jit_init_func_run_time_cache(
    op_array: *mut zend_op_array,
) -> *mut zend_function {
    let cache_size = *((op_array as *const u8).add(OP_ARRAY_CACHE_SIZE_OFFSET) as *const i32);
    let run_time_cache = helpa_zend_arena_alloc(helpa_cg_arena_ptr(), cache_size as usize)
        as *mut *mut c_void;
    ::core::ptr::write_bytes(run_time_cache as *mut u8, 0, cache_size as usize);
    helpa_map_ptr_set_run_time_cache(op_array, run_time_cache);
    op_array as *mut zend_function
}

// ============================================================
// zend_jit_init_func_run_time_cache_helper (43-53)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_init_func_run_time_cache_helper(
    op_array: *mut zend_op_array,
) -> *mut zend_op_array {
    if helpa_run_time_cache(op_array).is_null() {
        let cache_size =
            *((op_array as *const u8).add(OP_ARRAY_CACHE_SIZE_OFFSET) as *const i32);
        let run_time_cache = helpa_zend_arena_alloc(helpa_cg_arena_ptr(), cache_size as usize)
            as *mut *mut c_void;
        ::core::ptr::write_bytes(run_time_cache as *mut u8, 0, cache_size as usize);
        helpa_map_ptr_set_run_time_cache(op_array, run_time_cache);
    }
    op_array
}

// ============================================================
// zend_jit_find_func_helper (56-70)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_find_func_helper(
    name: *mut zend_string,
    cache_slot: *mut *mut c_void,
) -> *mut zend_function {
    let func = zend_hash_find_known_hash(
        helpa_eg_read_ptr(EG_FUNCTION_TABLE_OFFSET) as *const HashTable,
        name,
    );
    if func.is_null() {
        return ::core::ptr::null_mut();
    }
    let mut fbc = helpa_z_ptr_p(func) as *mut zend_function;
    if func_type(fbc) == ZEND_USER_FUNCTION
        && helpa_run_time_cache(fbc as *const zend_op_array).is_null()
    {
        fbc = _zend_jit_init_func_run_time_cache(fbc as *mut zend_op_array);
    }
    *cache_slot = fbc as *mut c_void;
    fbc
}

// ============================================================
// zend_jit_jmp_frameless_helper (72-78)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_jmp_frameless_helper(
    func_name: *mut zval,
    cache_slot: *mut *mut c_void,
) -> u32 {
    let func = zend_hash_find_known_hash(
        helpa_eg_read_ptr(EG_FUNCTION_TABLE_OFFSET) as *const HashTable,
        helpa_z_ptr_p(func_name) as *const zend_string,
    );
    // zend_jmp_fl_result result = (func == NULL) + 1:
    // MISS=1, HIT=2 (zend_frameless_function.h:125-129).
    let result: u32 = (func.is_null() as u32) + 1;
    *cache_slot = result as usize as *mut c_void;
    result
}

// ============================================================
// zend_jit_find_ns_func_helper (80-97)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_find_ns_func_helper(
    func_name: *mut zval,
    cache_slot: *mut *mut c_void,
) -> *mut zend_function {
    let mut func = zend_hash_find_known_hash(
        helpa_eg_read_ptr(EG_FUNCTION_TABLE_OFFSET) as *const HashTable,
        helpa_z_ptr_p(func_name.add(1)) as *const zend_string,
    );
    if func.is_null() {
        func = zend_hash_find_known_hash(
            helpa_eg_read_ptr(EG_FUNCTION_TABLE_OFFSET) as *const HashTable,
            helpa_z_ptr_p(func_name.add(2)) as *const zend_string,
        );
        if func.is_null() {
            return ::core::ptr::null_mut();
        }
    }
    let mut fbc = helpa_z_ptr_p(func) as *mut zend_function;
    if func_type(fbc) == ZEND_USER_FUNCTION
        && helpa_run_time_cache(fbc as *const zend_op_array).is_null()
    {
        fbc = _zend_jit_init_func_run_time_cache(fbc as *mut zend_op_array);
    }
    *cache_slot = fbc as *mut c_void;
    fbc
}

// ============================================================
// zend_jit_invalid_method_call (99-116)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_invalid_method_call(mut object: *mut zval) {
    let execute_data = helpa_eg_current_execute_data();
    let opline = helpa_ex_opline(execute_data);
    let function_name = helpa_rt_constant(opline, (*opline).op2);

    if helpa_z_type_p(object) == IS_UNDEF && (*opline).op1_type == IS_CV {
        // EX(func)->op_array.vars[EX_VAR_TO_NUM(
        // opline->op1.var)]
        let func = helpa_ex_read_ptr(execute_data, EX_FUNC_OFFSET) as *const u8;
        let vars = *(func.add(OP_ARRAY_VARS_OFFSET) as *const *const *mut zend_string);
        let cv = *vars.add(helpa_ex_var_to_num((*opline).op1.var) as usize);

        zend_error_unchecked(
            E_WARNING,
            b"Undefined variable $%S\0".as_ptr() as *const c_char,
            cv,
        );
        if helpa_eg_exception() {
            return;
        }
        object = (&raw mut executor_globals as *mut u8).add(EG_UNINITIALIZED_ZVAL_OFFSET)
            as *mut zval;
    }
    zend_throw_error(
        ::core::ptr::null_mut(),
        b"Call to a member function %s() on %s\0".as_ptr() as *const c_char,
        helpa_z_strval_p(function_name),
        zend_zval_value_name(object),
    );
}

// ============================================================
// zend_jit_invalid_method_call_tmp (118-125)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_invalid_method_call_tmp(object: *mut zval) {
    let execute_data = helpa_eg_current_execute_data();
    let opline = helpa_ex_opline(execute_data);

    zend_jit_invalid_method_call(object);
    helpa_zval_ptr_dtor_nogc(helpa_ex_var(execute_data, (*opline).op1.var));
}

// ============================================================
// zend_jit_unref_helper (127-139)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_unref_helper(zv: *mut zval) {
    debug_assert!(helpa_z_type_p(zv) == IS_REFERENCE);
    let ref_ = helpa_z_ptr_p(zv) as *mut zend_reference;
    helpa_zval_copy_value(
        zv,
        (ref_ as *const u8).add(ZEND_REFERENCE_VAL_OFFSET) as *const zval,
    );
    if helpa_gc_delref(ref_ as *mut c_void) == 0 {
        // efree_size(ref, sizeof(zend_reference))
        _efree_32(ref_ as *mut c_void);
    } else {
        helpa_z_try_addref_p(zv);
    }
}

// ============================================================
// zend_jit_find_method_helper (141-169)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_find_method_helper(
    obj: *mut zend_object,
    function_name: *mut zval,
    obj_ptr: *mut *mut zend_object,
) -> *mut zend_function {
    let execute_data = helpa_eg_current_execute_data();
    let opline = helpa_ex_opline(execute_data);
    let called_scope =
        *((obj as *const u8).add(OBJECT_CE_OFFSET) as *const *mut zend_class_entry);

    // obj->handlers->get_method(obj_ptr,
    // Z_STR_P(function_name), function_name + 1)
    // (zend_object_get_method_t,
    // zend_object_handlers.h:156).
    let handlers = *((obj as *const u8).add(OBJ_HANDLERS_OFFSET) as *const *const u8);
    let get_method: unsafe extern "C" fn(
        *mut *mut zend_object,
        *mut zend_string,
        *const zval,
    ) -> *mut zend_function = ::core::mem::transmute(
        *(handlers.add(HANDLERS_GET_METHOD_OFFSET) as *const *const c_void),
    );
    let fbc = get_method(
        obj_ptr,
        helpa_z_ptr_p(function_name) as *mut zend_string,
        function_name.add(1),
    );
    if fbc.is_null() {
        if !helpa_eg_exception() {
            zend_undefined_method(
                called_scope,
                helpa_z_ptr_p(function_name) as *const zend_string,
            );
        }
        return ::core::ptr::null_mut();
    }

    if func_type(fbc) == ZEND_USER_FUNCTION
        && helpa_run_time_cache(fbc as *const zend_op_array).is_null()
    {
        zend_init_func_run_time_cache(fbc as *mut zend_op_array);
    }

    if obj != *obj_ptr {
        return fbc;
    }

    if func_fn_flags(fbc) & (ZEND_ACC_CALL_VIA_TRAMPOLINE | ZEND_ACC_NEVER_CACHE) == 0 {
        helpa_cache_polymorphic_ptr(
            execute_data,
            (*opline).result.num,
            called_scope as *mut c_void,
            fbc as *mut c_void,
        );
    }

    fbc
}

// ============================================================
// zend_jit_find_method_tmp_helper (171-187)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_find_method_tmp_helper(
    obj: *mut zend_object,
    function_name: *mut zval,
    obj_ptr: *mut *mut zend_object,
) -> *mut zend_function {
    let fbc = zend_jit_find_method_helper(obj, function_name, obj_ptr);
    if fbc.is_null() {
        if helpa_gc_delref(obj as *mut c_void) == 0 {
            zend_objects_store_del(obj as *mut c_void);
        }
    } else if obj != *obj_ptr {
        helpa_gc_addref(*obj_ptr as *mut c_void);
        if helpa_gc_delref(obj as *mut c_void) == 0 {
            zend_objects_store_del(obj as *mut c_void);
        }
    }
    fbc
}

// ============================================================
// zend_jit_find_class_helper (190-207)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_find_class_helper(
    execute_data: *mut zend_execute_data,
) -> *mut zend_class_entry {
    let opline = helpa_ex_opline(execute_data);
    let ce: *mut zend_class_entry;

    if (*opline).op1_type == IS_CONST {
        // no function found. try a static method in class
        ce = helpa_cached_ptr(execute_data, (*opline).result.num) as *mut zend_class_entry;
        if ce.is_null() {
            // Note: upstream does not store the fetched
            // ce back into the cache slot here; kept.
            return zend_fetch_class_by_name(
                helpa_z_ptr_p(helpa_rt_constant(opline, (*opline).op1)) as *mut zend_string,
                helpa_z_ptr_p(helpa_rt_constant(opline, (*opline).op1).add(1))
                    as *mut zend_string,
                ZEND_FETCH_CLASS_DEFAULT | ZEND_FETCH_CLASS_EXCEPTION,
            );
        }
        return ce;
    } else if (*opline).op1_type == IS_UNUSED {
        ce = zend_fetch_class(::core::ptr::null_mut(), (*opline).op1.num);
    } else {
        ce = helpa_z_ptr_p(helpa_ex_var(execute_data, (*opline).op1.var))
            as *mut zend_class_entry;
    }
    ce
}

// ============================================================
// zend_jit_find_static_method_helper (207-260)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_find_static_method_helper(
    execute_data: *mut zend_execute_data,
    ce: *mut zend_class_entry,
) -> *mut zend_function {
    let opline = helpa_ex_opline(execute_data);
    let mut fbc: *mut zend_function;

    debug_assert!((*opline).op2_type == IS_CONST);

    if (*opline).op1_type == IS_CONST
        && {
            fbc = helpa_cached_ptr(
                execute_data,
                (*opline).result.num.wrapping_add(8), // + sizeof(void*)
            ) as *mut zend_function;
            !fbc.is_null()
        }
    {
        // nothing to do
    } else if (*opline).op1_type != IS_CONST
        && helpa_cached_ptr(execute_data, (*opline).result.num) as *mut zend_class_entry == ce
    {
        fbc = helpa_cached_ptr(
            execute_data,
            (*opline).result.num.wrapping_add(8),
        ) as *mut zend_function;
    } else if (*opline).op2_type != IS_UNUSED {
        let function_name = helpa_rt_constant(opline, (*opline).op2);

        debug_assert!(helpa_z_type_p(function_name) == IS_STRING);
        let get_static_method = *((ce as *const u8).add(CE_GET_STATIC_METHOD_OFFSET)
            as *const Option<
                unsafe extern "C" fn(
                    *mut zend_class_entry,
                    *mut zend_string,
                ) -> *mut zend_function,
            >);
        if let Some(get_static_method) = get_static_method {
            fbc = get_static_method(
                ce,
                helpa_z_ptr_p(function_name) as *mut zend_string,
            );
        } else {
            fbc = zend_std_get_static_method(
                ce,
                helpa_z_ptr_p(function_name) as *mut zend_string,
                helpa_rt_constant(opline, (*opline).op2).add(1),
            );
        }
        if fbc.is_null() {
            if !helpa_eg_exception() {
                zend_undefined_method(
                    ce,
                    helpa_z_ptr_p(function_name) as *const zend_string,
                );
            }
            return ::core::ptr::null_mut();
        }
        // fbc->common.scope->ce_flags: scope via
        // func_scope (FUNC_SCOPE_OFFSET), ce_flags at
        // CE_CE_FLAGS_OFFSET. Upstream dereferences
        // scope unconditionally here; kept.
        let scope = func_scope(fbc);
        let scope_ce_flags =
            *((scope as *const u8).add(CE_CE_FLAGS_OFFSET) as *const u32);
        if func_fn_flags(fbc) & (ZEND_ACC_CALL_VIA_TRAMPOLINE | ZEND_ACC_NEVER_CACHE) == 0
            && scope_ce_flags & ZEND_ACC_TRAIT == 0
        {
            helpa_cache_polymorphic_ptr(
                execute_data,
                (*opline).result.num,
                ce as *mut c_void,
                fbc as *mut c_void,
            );
        }
        if func_type(fbc) == ZEND_USER_FUNCTION
            && helpa_run_time_cache(fbc as *const zend_op_array).is_null()
        {
            zend_init_func_run_time_cache(fbc as *mut zend_op_array);
        }
    } else {
        let constructor = *((ce as *const u8).add(CE_CONSTRUCTOR_OFFSET)
            as *const *mut zend_function);
        if constructor.is_null() {
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Cannot call constructor\0".as_ptr() as *const c_char,
            );
            return ::core::ptr::null_mut();
        }
        // Z_TYPE(EX(This)) == IS_OBJECT &&
        // Z_OBJ(EX(This))->ce !=
        // ce->constructor->common.scope &&
        // (ce->constructor->common.fn_flags &
        // ZEND_ACC_PRIVATE). Evaluation order and
        // short-circuit as upstream: EX(This) is the
        // zval at EX_THIS_OFFSET.
        let this_zv = (execute_data as *mut u8).add(EX_THIS_OFFSET) as *mut zval;
        if helpa_z_type_p(this_zv) == IS_OBJECT
            && *((helpa_z_ptr_p(this_zv) as *const u8).add(OBJECT_CE_OFFSET)
                as *const *mut zend_class_entry)
                != func_scope(constructor)
            && func_fn_flags(constructor) & ZEND_ACC_PRIVATE != 0
        {
            let ce_name = *((ce as *const u8).add(CE_NAME_OFFSET) as *const *mut zend_string);
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Cannot call private %s::__construct()\0".as_ptr() as *const c_char,
                helpa_zstr_val(ce_name),
            );
            return ::core::ptr::null_mut();
        }
        fbc = constructor;
        if func_type(fbc) == ZEND_USER_FUNCTION
            && helpa_run_time_cache(fbc as *const zend_op_array).is_null()
        {
            zend_init_func_run_time_cache(fbc as *mut zend_op_array);
        }
    }

    fbc
}

// ============================================================
// zend_jit_push_this_method_call_frame (262-273)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_push_this_method_call_frame(
    scope: *mut zend_class_entry,
    fbc: *mut zend_function,
    num_args: u32,
) -> *mut zend_execute_data {
    let execute_data = helpa_eg_current_execute_data();

    // Z_TYPE(EX(This)) != IS_OBJECT ||
    // !instanceof_function(Z_OBJCE(EX(This)), scope)
    let this_zv = (execute_data as *mut u8).add(EX_THIS_OFFSET) as *mut zval;
    if helpa_z_type_p(this_zv) != IS_OBJECT
        || !helpa_instanceof_function(
            *((helpa_z_ptr_p(this_zv) as *const u8).add(OBJECT_CE_OFFSET)
                as *const *const zend_class_entry),
            scope,
        )
    {
        zend_non_static_method_call(fbc);
        return ::core::ptr::null_mut();
    }

    // scope = (zend_class_entry*)Z_OBJ(EX(This));
    // the object pointer rides in the scope slot.
    let scope = helpa_z_ptr_p(this_zv) as *mut zend_class_entry;
    helpa_zend_vm_stack_push_call_frame(
        ZEND_CALL_NESTED_FUNCTION | ZEND_CALL_HAS_THIS,
        fbc,
        num_args,
        scope as *mut c_void,
    )
}

// ============================================================
// zend_jit_push_static_method_call_frame (275-280)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_push_static_method_call_frame(
    obj: *mut zend_object,
    fbc: *mut zend_function,
    num_args: u32,
) -> *mut zend_execute_data {
    let scope = *((obj as *const u8).add(OBJECT_CE_OFFSET) as *const *mut zend_class_entry);

    helpa_zend_vm_stack_push_call_frame(
        ZEND_CALL_NESTED_FUNCTION,
        fbc,
        num_args,
        scope as *mut c_void,
    )
}

// ============================================================
// zend_jit_push_static_method_call_frame_tmp (282-294)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_push_static_method_call_frame_tmp(
    obj: *mut zend_object,
    fbc: *mut zend_function,
    num_args: u32,
) -> *mut zend_execute_data {
    let scope = *((obj as *const u8).add(OBJECT_CE_OFFSET) as *const *mut zend_class_entry);

    if helpa_gc_delref(obj as *mut c_void) == 0 {
        zend_objects_store_del(obj as *mut c_void);
        if helpa_eg_exception() {
            return ::core::ptr::null_mut();
        }
    }

    helpa_zend_vm_stack_push_call_frame(
        ZEND_CALL_NESTED_FUNCTION,
        fbc,
        num_args,
        scope as *mut c_void,
    )
}

// ============================================================
// zend_jit_extend_stack_helper (296-302)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_extend_stack_helper(
    used_stack: u32,
    fbc: *mut zend_function,
) -> *mut zend_execute_data {
    let call = zend_vm_stack_extend(used_stack as usize) as *mut zend_execute_data;
    *((call as *mut u8).add(EX_FUNC_OFFSET) as *mut *mut zend_function) = fbc;
    // ZEND_CALL_INFO(call) = This.u1.type_info
    *((call as *mut u8).add(EX_THIS_TYPE_INFO_OFFSET) as *mut u32) =
        ZEND_CALL_NESTED_FUNCTION | ZEND_CALL_ALLOCATED;
    call
}

// ============================================================
// zend_jit_int_extend_stack_helper (304-309)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_int_extend_stack_helper(
    used_stack: u32,
) -> *mut zend_execute_data {
    let call = zend_vm_stack_extend(used_stack as usize) as *mut zend_execute_data;
    *((call as *mut u8).add(EX_THIS_TYPE_INFO_OFFSET) as *mut u32) =
        ZEND_CALL_NESTED_FUNCTION | ZEND_CALL_ALLOCATED;
    call
}

// ---- the numeric-string pre-check shared by
// ---- symtable_find / symtable_lookup_rw /
// ---- symtable_lookup_w (311-457): upstream
// ---- duplicates the do-while(0) in each; the
// ---- observable behavior of sharing it is
// ---- identical. Returns Some(idx) when
// ---- _zend_handle_numeric_str_ex accepts the
// ---- string, None to fall through to the
// ---- string-key lookup. str->val is at +24,
// ---- str->len at +16 (measured). *tmp reads the
// ---- first byte even for an empty string (the
// ---- NUL terminator), as upstream.

unsafe fn helpa_symtable_numeric_idx(str_: *mut zend_string) -> Option<zend_ulong> {
    let val = (str_ as *const u8).add(24) as *const c_char;
    let len = *((str_ as *const u8).add(16) as *const usize);
    let mut tmp = val;
    // do { ... } while (0) with breaks:
    let numeric = 'check: {
        if *tmp > b'9' as c_char {
            break 'check false;
        } else if *tmp < b'0' as c_char {
            if *tmp != b'-' as c_char {
                break 'check false;
            }
            tmp = tmp.add(1);
            if *tmp > b'9' as c_char || *tmp < b'0' as c_char {
                break 'check false;
            }
        }
        true
    };
    if numeric {
        let mut idx: zend_ulong = 0;
        if _zend_handle_numeric_str_ex(val, len, &mut idx) {
            return Some(idx);
        }
    }
    None
}

// ============================================================
// zend_jit_symtable_find (311-334)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_symtable_find(
    ht: *mut HashTable,
    str_: *mut zend_string,
) -> *mut zval {
    if let Some(idx) = helpa_symtable_numeric_idx(str_) {
        return zend_hash_index_find(ht, idx);
    }
    zend_hash_find(ht, str_)
}

// ============================================================
// zend_jit_hash_index_lookup_rw_no_packed (336-347)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_hash_index_lookup_rw_no_packed(
    ht: *mut HashTable,
    idx: zend_long,
) -> *mut zval {
    let mut retval: *mut zval = ::core::ptr::null_mut();

    if !helpa_ht_is_packed(ht) {
        retval = _zend_hash_index_find(ht, idx as zend_ulong);
    }
    if retval.is_null() {
        retval = zend_undefined_offset_write(ht, idx);
    }
    retval
}

// ============================================================
// zend_jit_hash_index_lookup_rw (349-357)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_hash_index_lookup_rw(
    ht: *mut HashTable,
    idx: zend_long,
) -> *mut zval {
    let mut retval = zend_hash_index_find(ht, idx as zend_ulong);

    if retval.is_null() {
        retval = zend_undefined_offset_write(ht, idx);
    }
    retval
}

// ============================================================
// zend_jit_hash_lookup_rw (359-367)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_hash_lookup_rw(
    ht: *mut HashTable,
    str_: *mut zend_string,
) -> *mut zval {
    let mut retval = zend_hash_find_known_hash(ht, str_);
    if retval.is_null() {
        // Key may be released while throwing the
        // undefined index warning.
        retval = zend_undefined_index_write(ht, str_);
    }
    retval
}

// ============================================================
// zend_jit_symtable_lookup_rw (369-402)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_symtable_lookup_rw(
    ht: *mut HashTable,
    str_: *mut zend_string,
) -> *mut zval {
    if let Some(idx) = helpa_symtable_numeric_idx(str_) {
        let mut retval = zend_hash_index_find(ht, idx);
        if retval.is_null() {
            retval = zend_undefined_offset_write(ht, idx as zend_long);
        }
        return retval;
    }

    let mut retval = zend_hash_find(ht, str_);
    if retval.is_null() {
        // Key may be released while throwing the
        // undefined index warning.
        retval = zend_undefined_index_write(ht, str_);
    }
    retval
}

// ============================================================
// zend_jit_symtable_lookup_w (404-427)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_symtable_lookup_w(
    ht: *mut HashTable,
    str_: *mut zend_string,
) -> *mut zval {
    if let Some(idx) = helpa_symtable_numeric_idx(str_) {
        return zend_hash_index_lookup(ht, idx);
    }
    zend_hash_lookup(ht, str_)
}

// ============================================================
// zend_jit_undefined_op_helper (429-436)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_undefined_op_helper(var: u32) -> c_int {
    let execute_data = helpa_eg_current_execute_data();
    // EX(func)->op_array.vars[EX_VAR_TO_NUM(var)]
    let func = helpa_ex_read_ptr(execute_data, EX_FUNC_OFFSET) as *const u8;
    let vars = *(func.add(OP_ARRAY_VARS_OFFSET) as *const *const *mut zend_string);
    let cv = *vars.add(helpa_ex_var_to_num(var) as usize);

    zend_error_unchecked(
        E_WARNING,
        b"Undefined variable $%S\0".as_ptr() as *const c_char,
        cv,
    );
    (helpa_eg_read_ptr(EG_EXCEPTION_OFFSET).is_null()) as c_int
}

// ============================================================
// zend_jit_undefined_op_helper_write (438-456)
// ============================================================

#[no_mangle]
pub unsafe extern "C" fn zend_jit_undefined_op_helper_write(
    ht: *mut HashTable,
    var: u32,
) -> c_int {
    let execute_data = helpa_eg_current_execute_data();
    let func = helpa_ex_read_ptr(execute_data, EX_FUNC_OFFSET) as *const u8;
    let vars = *(func.add(OP_ARRAY_VARS_OFFSET) as *const *const *mut zend_string);
    let cv = *vars.add(helpa_ex_var_to_num(var) as usize);

    // The array may be destroyed while throwing the
    // notice. Temporarily increase the refcount to
    // detect this situation.
    if helpa_gc_flags(ht as *const c_void) & IS_ARRAY_IMMUTABLE == 0 {
        helpa_gc_addref(ht as *mut c_void);
    }
    zend_error_unchecked(
        E_WARNING,
        b"Undefined variable $%S\0".as_ptr() as *const c_char,
        cv,
    );
    if helpa_gc_flags(ht as *const c_void) & IS_ARRAY_IMMUTABLE == 0
        && helpa_gc_delref(ht as *mut c_void) != 1
    {
        if helpa_gc_refcount(ht as *const c_void) == 0 {
            zend_array_destroy(ht);
        }
        return 0;
    }
    (helpa_eg_read_ptr(EG_EXCEPTION_OFFSET).is_null()) as c_int
}

// ===== part B: zend_jit_helpers.c:458-1165 =====
//
// zend_jit_fetch_dim_r_helper,
// zend_jit_fetch_dim_is_helper,
// zend_jit_fetch_dim_isset_helper,
// zend_jit_fetch_dim_rw_helper,
// zend_jit_fetch_dim_w_helper.
// (Line numbers are the function starts in the
// php-src checkout; the range ends at the
// "type is one of the BP_VAR_* constants" comment
// before zend_check_string_offset.)
//
// Build shape (measured, see partB-notes.txt):
// x86_64, non-ZTS, ZEND_VM_KIND=HYBRID (4),
// HAVE_GCC_GLOBAL_REGS=1. There is no conditional
// compilation inside 458-1165 itself; the shape
// matters for the ABI: ZEND_FASTCALL is empty on
// x86_64 (zend_portability.h:326-333, fastcall only
// on __i386__), so the five helpers are plain SysV
// extern "C" functions taking exactly the arguments
// written upstream:
//   fetch_dim_r_helper(ht, dim, result) -> void
//   fetch_dim_is_helper(ht, dim, result) -> void
//   fetch_dim_isset_helper(ht, dim) -> int
//   fetch_dim_rw_helper(ht, dim) -> zval*
//   fetch_dim_w_helper(ht, dim) -> zval*
// execute_data/opline are NOT arguments and NOT
// read from r14/r15 here: upstream reads
// EG(current_execute_data) and EX(opline) off it,
// and the landed IR call sites
// (ext_opcache_jit_zend_jit_ir.rs
// zend_jit_fetch_dimension_address_inner, the
// other-types branch) call with exactly 3/3/2/2/2
// register arguments after jit_set_ex_opline,
// matching this. No naked trampoline is needed or
// wanted for this range (contrast the vm_helpers
// module, whose helpers take no arguments at all
// under GCC global registers). zend_array is a
// typedef of HashTable upstream (zend_types.h:408).
//
// Same-module callees defined by other parts of
// zend_jit_helpers.c (called unqualified; the
// integrator must keep these exact signatures):
//   undef_result_after_exception()
//     (helpers.c:23, static, void)
//   zend_jit_undefined_op_helper(var: u32) -> c_int
//     (helpers.c:429; return value ignored here)
//   zend_jit_undefined_op_helper_write(
//     ht: *mut HashTable, var: u32) -> c_int
//     (helpers.c:438)





// ---- new constants (measured 2026-12-25 against the
// ---- php-src headers with a gcc value/offsetof
// ---- probe; HELPB_ prefix avoids collisions with
// ---- sibling parts defining the same upstream
// ---- names in this module)

// E_DEPRECATED (zend_errors.h:37): (1<<13).
pub const HELPB_E_DEPRECATED: c_int = 1 << 13;
// ZEND_STR_ARRAY (zend_string.h known-strings list,
// measured value 45).
pub const HELPB_ZEND_STR_ARRAY: usize = 45;
// GC_IMMUTABLE (zend_types.h:830): (1<<6), a GC flag
// bit (GC_FLAGS space, GC_FLAGS_SHIFT == 0).
pub const HELPB_GC_IMMUTABLE: u32 = 1 << 6;
// IS_ARRAY_IMMUTABLE (zend_types.h:868) == GC_IMMUTABLE.
pub const HELPB_IS_ARRAY_IMMUTABLE: u32 = HELPB_GC_IMMUTABLE;
// GC_FLAGS_MASK (zend_types.h:782).
pub const HELPB_GC_FLAGS_MASK: u32 = 0x0000_03f0;
// offsetof(zend_reference, val) (measured).
pub const HELPB_REF_VAL_OFFSET: usize = 8;
// offsetof(zend_resource, handle) (measured).
pub const HELPB_RES_HANDLE_OFFSET: usize = 8;



// ---- raw field access at measured offsets ----

/// EG(field) pointer read off executor_globals.
unsafe fn helpb_eg_ptr(offset: usize) -> *mut c_void {
    *((&raw const executor_globals as *const u8).add(offset) as *const *mut c_void)
}

/// EG(current_execute_data).
unsafe fn helpb_eg_current_execute_data() -> *mut zend_execute_data {
    helpb_eg_ptr(EG_CURRENT_EXECUTE_DATA_OFFSET) as *mut zend_execute_data
}

/// EG(exception) != NULL test.
unsafe fn helpb_eg_exception() -> bool {
    !helpb_eg_ptr(EG_EXCEPTION_OFFSET).is_null()
}

/// EX(opline) read (execute_data->opline@0).
unsafe fn helpb_ex_opline(execute_data: *mut zend_execute_data) -> *const zend_op {
    *((execute_data as *const u8).add(EX_OPLINE_OFFSET) as *const *const zend_op)
}

/// EX_VAR(n) (zend_compile.h:735): (zval*)((char*)ex + n),
/// n is the byte offset in opline->result.var etc.
unsafe fn helpb_ex_var(execute_data: *mut zend_execute_data, n: u32) -> *mut zval {
    (execute_data as *mut u8).offset(n as i32 as isize) as *mut zval
}

/// Z_REFVAL_P(zv) (zend_types.h:1077): &Z_REF_P(zv)->val,
/// zend_reference.val@8.
unsafe fn helpb_z_refval_p(zv: *mut zval) -> *mut zval {
    ((*zv).value.ptr as *mut u8).add(HELPB_REF_VAL_OFFSET) as *mut zval
}

/// Z_STR_P(zv) (zend_types.h:1040).
unsafe fn helpb_z_str_p(zv: *mut zval) -> *mut zend_string {
    (*zv).value.ptr as *mut zend_string
}

/// Z_DVAL_P(zv) (zend_types.h:1037).
unsafe fn helpb_z_dval_p(zv: *mut zval) -> f64 {
    (*zv).value.dval
}

/// Z_RES_HANDLE_P(zv) (zend_types.h:1065):
/// Z_RES_P(zv)->handle, zend_resource.handle@8.
unsafe fn helpb_z_res_handle_p(zv: *mut zval) -> zend_long {
    *(((*zv).value.ptr as *const u8).add(HELPB_RES_HANDLE_OFFSET) as *const zend_long)
}

/// ZVAL_UNDEF(z) / ZVAL_NULL(z): Z_TYPE_INFO_P(z) = type
/// (zend_types.h:1099-1106). The value word is left
/// untouched, exactly as upstream.
unsafe fn helpb_zval_set_type_info(z: *mut zval, type_info: u32) {
    (*z).u1.type_info = type_info;
}

// ---- static-inline expansions (no upstream symbol) ----

/// GC_FLAGS(p) (zend_types.h:801):
/// zval_gc_flags(GC_TYPE_INFO(p)) ==
/// (type_info >> GC_FLAGS_SHIFT) &
/// (GC_FLAGS_MASK >> GC_FLAGS_SHIFT), shift 0;
/// GC_TYPE_INFO is gc.u.type_info at offset 4.
unsafe fn helpb_gc_flags(p: *const c_void) -> u32 {
    let type_info = *((p as *const u8).add(4) as *const u32);
    type_info & HELPB_GC_FLAGS_MASK
}

/// GC_ADDREF(p) = zend_gc_addref (zend_types.h:
/// 1382-1385): ++refcount, return the new value.
/// ZEND_RC_MOD_CHECK is a no-op in this build.
unsafe fn helpb_gc_addref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    *refcount += 1;
    *refcount
}

/// GC_DELREF(p) = zend_gc_delref (zend_types.h:
/// 1401-1405): --refcount, return the new value.
unsafe fn helpb_gc_delref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    debug_assert!(*refcount > 0);
    *refcount -= 1;
    *refcount
}

/// GC_TRY_ADDREF(p) = zend_gc_try_addref
/// (zend_types.h:1387-1392): addref unless immutable.
unsafe fn helpb_gc_try_addref(p: *mut c_void) {
    let type_info = *((p as *const u8).add(4) as *const u32);
    if type_info & HELPB_GC_IMMUTABLE == 0 {
        helpb_gc_addref(p);
    }
}

/// GC_REFCOUNT(p) = zend_gc_refcount
/// (zend_types.h:1373-1375).
unsafe fn helpb_gc_refcount(p: *const c_void) -> u32 {
    *(p as *const u32)
}

/// ZVAL_COPY_VALUE(z, v) (zend_types.h:1457-1463,
/// SIZEOF_SIZE_T == 8 arm): value word + type_info,
/// u2 untouched.
unsafe fn helpb_zval_copy_value(z: *mut zval, v: *mut zval) {
    (*z).value.ptr = (*v).value.ptr;
    (*z).u1.type_info = (*v).u1.type_info;
}

/// ZVAL_COPY_DEREF(z, v) (zend_types.h:1552-1570).
/// Z_OPT_REFCOUNTED_P is type_info & Z_TYPE_FLAGS_MASK
/// (0xff00) != 0; Z_OPT_ISREF_P is the low byte ==
/// IS_REFERENCE; Z_ADDREF_P is GC_ADDREF of the
/// counted pointer. Note IS_INDIRECT elements are
/// copied as-is, exactly as upstream.
unsafe fn helpb_zval_copy_deref(z: *mut zval, mut v: *mut zval) {
    if (*v).u1.type_info & 0xff00 != 0 {
        if z_type_p(v) == IS_REFERENCE {
            v = helpb_z_refval_p(v);
            if (*v).u1.type_info & 0xff00 != 0 {
                helpb_gc_addref((*v).value.ptr);
            }
        } else {
            helpb_gc_addref((*v).value.ptr);
        }
    }
    helpb_zval_copy_value(z, v);
}

/// zval_ptr_dtor_nogc (zend_variables.h:33-38).
/// Z_REFCOUNTED_P is type_flags != 0
/// (zend_types.h:972, the #if 1 form).
unsafe fn helpb_zval_ptr_dtor_nogc(zval_ptr: *mut zval) {
    if (*zval_ptr).u1.v.type_flags != 0 && helpb_gc_delref((*zval_ptr).value.ptr) == 0 {
        rc_dtor_func((*zval_ptr).value.ptr);
    }
}

/// ZEND_HANDLE_NUMERIC(key, idx) (zend_hash.h:
/// 453-457) over _zend_handle_numeric_str
/// (zend_hash.h:433-451): first-byte gate, then
/// _zend_handle_numeric_str_ex. The empty string
/// reads its NUL terminator as *tmp, as in C.
unsafe fn helpb_zend_handle_numeric(key: *mut zend_string, idx: *mut zend_ulong) -> bool {
    let val = (key as *const u8).add(ZEND_STRING_VAL_OFFSET) as *const c_char;
    let len = *((key as *const u8).add(ZEND_STRING_LEN_OFFSET) as *const usize);
    let mut tmp = val;
    if *tmp > b'9' as c_char {
        return false;
    } else if *tmp < b'0' as c_char {
        if *tmp != b'-' as c_char {
            return false;
        }
        tmp = tmp.add(1);
        if *tmp > b'9' as c_char || *tmp < b'0' as c_char {
            return false;
        }
    }
    _zend_handle_numeric_str_ex(val, len, idx)
}

/// HT_IS_PACKED(ht) (zend_hash.h:63-64):
/// (ht->u.flags & HASH_FLAG_PACKED) != 0, u.flags@8.
unsafe fn helpb_ht_is_packed(ht: *const HashTable) -> bool {
    *((ht as *const u8).add(HASH_TABLE_U_FLAGS_OFFSET) as *const u32) & HASH_FLAG_PACKED != 0
}

/// ZEND_HASH_INDEX_FIND(ht, h, retval, not_found)
/// (zend_hash.h:213-228) as an Option: None is the
/// goto not_found arm. Packed arm reads
/// ht->arPacked[h] (arPacked@16) when h < nNumUsed
/// (nNumUsed@24) and the slot is not IS_UNDEF;
/// otherwise _zend_hash_index_find.
unsafe fn helpb_zend_hash_index_find(ht: *mut HashTable, h: zend_ulong) -> Option<*mut zval> {
    if helpb_ht_is_packed(ht) {
        let n_num_used =
            *((ht as *const u8).add(HASH_TABLE_N_NUM_USED_OFFSET) as *const u32) as zend_ulong;
        if h < n_num_used {
            let ar_packed = *((ht as *const u8).add(HASH_TABLE_AR_PACKED_OFFSET)
                as *const *mut zval);
            let retval = ar_packed.add(h as usize);
            if z_type_p(retval) == IS_UNDEF {
                return None;
            }
            return Some(retval);
        }
        None
    } else {
        let retval = _zend_hash_index_find(ht, h);
        if retval.is_null() {
            None
        } else {
            Some(retval)
        }
    }
}

/// ZEND_HASH_INDEX_LOOKUP(ht, h, retval)
/// (zend_hash.h:239-252): packed hit breaks out with
/// the slot; every other shape falls through to
/// zend_hash_index_lookup.
unsafe fn helpb_zend_hash_index_lookup(ht: *mut HashTable, h: zend_ulong) -> *mut zval {
    if helpb_ht_is_packed(ht) {
        let n_num_used =
            *((ht as *const u8).add(HASH_TABLE_N_NUM_USED_OFFSET) as *const u32) as zend_ulong;
        if h < n_num_used {
            let ar_packed = *((ht as *const u8).add(HASH_TABLE_AR_PACKED_OFFSET)
                as *const *mut zval);
            let retval = ar_packed.add(h as usize);
            if z_type_p(retval) != IS_UNDEF {
                return retval;
            }
        }
    }
    zend_hash_index_lookup(ht, h)
}

/// zend_dval_to_lval_safe (zend_operators.h:165-173)
/// over zend_dval_to_lval (128-137) and
/// zend_is_long_compatible (160-163).
/// ZEND_DOUBLE_FITS_LONG for SIZEOF_ZEND_LONG == 8
/// (zend_operators.h:115): !(d >= (double)
/// ZEND_LONG_MAX || d < (double)ZEND_LONG_MIN); the
/// casts round the same way in Rust ((double)
/// INT64_MAX is 2^63). zend_finite is isfinite
/// (zend_portability.h:502). The (zend_long)d cast is
/// only reached for finite in-range d, where Rust's
/// truncating `as` agrees with C.
unsafe fn helpb_zend_dval_to_lval_safe(d: f64) -> zend_long {
    // zend_dval_to_lval
    let l: zend_long = if !d.is_finite() {
        zend_oob_double_to_long_error(d);
        0
    } else if d >= zend_long::MAX as f64 || d < zend_long::MIN as f64 {
        zend_oob_double_to_long_error(d);
        zend_dval_to_lval_slow(d)
    } else {
        d as zend_long
    };
    if l as f64 != d && !(d >= zend_long::MAX as f64 || d < zend_long::MIN as f64) {
        zend_incompatible_double_to_long_error(d);
    }
    l
}

// The repeated UNDEF/DOUBLE/RESOURCE guard shape in
// the _r/_is helpers: after the warning-producing
// call, if the temporary addref was the last
// reference the array is destroyed and the result
// slot is set from EG(exception); returns true when
// the caller must return immediately. Spelled out
// per function below instead of factored, to keep
// each upstream body auditable line by line; only
// the result-slot write is shared.
unsafe fn helpb_undef_or_null_result(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
) {
    if (*opline).result_type & (IS_VAR | IS_TMP_VAR) != 0 {
        if helpb_eg_exception() {
            helpb_zval_set_type_info(
                helpb_ex_var(execute_data, (*opline).result.var),
                IS_UNDEF as u32,
            );
        } else {
            helpb_zval_set_type_info(
                helpb_ex_var(execute_data, (*opline).result.var),
                IS_NULL as u32,
            );
        }
    }
}

unsafe fn helpb_undef_result_if_exception(
    execute_data: *mut zend_execute_data,
    opline: *const zend_op,
) {
    if (*opline).result_type & (IS_VAR | IS_TMP_VAR) != 0 {
        helpb_zval_set_type_info(
            helpb_ex_var(execute_data, (*opline).result.var),
            IS_UNDEF as u32,
        );
    }
}

#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_r_helper(
    ht: *mut HashTable,
    mut dim: *mut zval,
    result: *mut zval,
) {
    let mut hval: zend_ulong = 0;
    let mut offset_key: *mut zend_string = core::ptr::null_mut();
    let retval: *mut zval;
    let execute_data: *mut zend_execute_data;
    let opline: *const zend_op;
    // goto targets: num_index / str_index / the
    // IS_NULL fallthrough body.
    #[derive(PartialEq)]
    enum Goto {
        Num,
        Str,
        Null,
    }
    let goto: Goto;

    if z_type_p(dim) == IS_REFERENCE {
        dim = helpb_z_refval_p(dim);
    }

    match z_type_p(dim) {
        IS_LONG => {
            hval = z_lval_p(dim) as zend_ulong;
            goto = Goto::Num;
        }
        IS_STRING => {
            offset_key = helpb_z_str_p(dim);
            goto = Goto::Str;
        }
        IS_UNDEF => {
            // The array may be destroyed while throwing
            // the notice. Temporarily increase the
            // refcount to detect this situation.
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_jit_undefined_op_helper(
                (*helpb_ex_opline(helpb_eg_current_execute_data())).op2.var,
            );
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) == 0
            {
                zend_array_destroy(ht);
                helpb_undef_or_null_result(execute_data, opline);
                return;
            }
            if helpb_eg_exception() {
                helpb_undef_result_if_exception(execute_data, opline);
                return;
            }
            // ZEND_FALLTHROUGH to IS_NULL.
            goto = Goto::Null;
        }
        IS_NULL => {
            goto = Goto::Null;
        }
        IS_DOUBLE => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            hval = helpb_zend_dval_to_lval_safe(helpb_z_dval_p(dim)) as zend_ulong;
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) == 0
            {
                zend_array_destroy(ht);
                helpb_undef_or_null_result(execute_data, opline);
                return;
            }
            if helpb_eg_exception() {
                helpb_undef_result_if_exception(execute_data, opline);
                return;
            }
            goto = Goto::Num;
        }
        IS_RESOURCE => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_use_resource_as_offset(dim);
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) == 0
            {
                zend_array_destroy(ht);
                helpb_undef_or_null_result(execute_data, opline);
                return;
            }
            if helpb_eg_exception() {
                helpb_undef_result_if_exception(execute_data, opline);
                return;
            }
            hval = helpb_z_res_handle_p(dim) as zend_ulong;
            goto = Goto::Num;
        }
        IS_FALSE => {
            hval = 0;
            goto = Goto::Num;
        }
        IS_TRUE => {
            hval = 1;
            goto = Goto::Num;
        }
        _ => {
            zend_illegal_container_offset(
                *zend_known_strings.add(HELPB_ZEND_STR_ARRAY),
                dim,
                BP_VAR_R as c_int,
            );
            undef_result_after_exception();
            return;
        }
    }

    if goto == Goto::Null {
        // IS_NULL body (also the IS_UNDEF fallthrough).
        retval = zend_hash_find(ht, zend_empty_string);
        if retval.is_null() {
            helpb_zval_set_type_info(result, IS_NULL as u32);
        } else {
            helpb_zval_copy_deref(result, retval);
        }
        zend_error(
            HELPB_E_DEPRECATED,
            c"Using null as an array offset is deprecated, use an empty string instead"
                .as_ptr(),
        );
        if retval.is_null() {
            zend_error(E_WARNING, c"Undefined array key \"\"".as_ptr());
        }
        return;
    }

    // str_index:
    if goto == Goto::Str && !helpb_zend_handle_numeric(offset_key, &raw mut hval) {
        retval = zend_hash_find(ht, offset_key);
        if retval.is_null() {
            zend_error(
                E_WARNING,
                c"Undefined array key \"%s\"".as_ptr(),
                (offset_key as *const u8).add(ZEND_STRING_VAL_OFFSET) as *const c_char,
            );
            helpb_zval_set_type_info(result, IS_NULL as u32);
            return;
        }
        helpb_zval_copy_deref(result, retval);
        return;
    }

    // num_index:
    match helpb_zend_hash_index_find(ht, hval) {
        Some(retval) => {
            helpb_zval_copy_deref(result, retval);
        }
        None => {
            // num_undef: "Undefined array key " ZEND_LONG_FMT
            // ("%ld"); hval is zend_ulong upstream and is
            // passed in the same register, reinterpreted
            // by printf as zend_long.
            zend_error(
                E_WARNING,
                c"Undefined array key %ld".as_ptr(),
                hval as zend_long,
            );
            helpb_zval_set_type_info(result, IS_NULL as u32);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_is_helper(
    ht: *mut HashTable,
    mut dim: *mut zval,
    result: *mut zval,
) {
    let mut hval: zend_ulong = 0;
    let mut offset_key: *mut zend_string = core::ptr::null_mut();
    let retval: *mut zval;
    let execute_data: *mut zend_execute_data;
    let opline: *const zend_op;
    #[derive(PartialEq)]
    enum Goto {
        Num,
        Str,
        Null,
    }
    let goto: Goto;

    if z_type_p(dim) == IS_REFERENCE {
        dim = helpb_z_refval_p(dim);
    }

    match z_type_p(dim) {
        IS_LONG => {
            hval = z_lval_p(dim) as zend_ulong;
            goto = Goto::Num;
        }
        IS_STRING => {
            offset_key = helpb_z_str_p(dim);
            goto = Goto::Str;
        }
        IS_UNDEF => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_jit_undefined_op_helper(
                (*helpb_ex_opline(helpb_eg_current_execute_data())).op2.var,
            );
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) == 0
            {
                zend_array_destroy(ht);
                helpb_undef_or_null_result(execute_data, opline);
                return;
            }
            if helpb_eg_exception() {
                helpb_undef_result_if_exception(execute_data, opline);
                return;
            }
            goto = Goto::Null;
        }
        IS_NULL => {
            goto = Goto::Null;
        }
        IS_DOUBLE => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            hval = helpb_zend_dval_to_lval_safe(helpb_z_dval_p(dim)) as zend_ulong;
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) == 0
            {
                zend_array_destroy(ht);
                helpb_undef_or_null_result(execute_data, opline);
                return;
            }
            if helpb_eg_exception() {
                helpb_undef_result_if_exception(execute_data, opline);
                return;
            }
            goto = Goto::Num;
        }
        IS_RESOURCE => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_use_resource_as_offset(dim);
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) == 0
            {
                zend_array_destroy(ht);
                helpb_undef_or_null_result(execute_data, opline);
                return;
            }
            if helpb_eg_exception() {
                helpb_undef_result_if_exception(execute_data, opline);
                return;
            }
            hval = helpb_z_res_handle_p(dim) as zend_ulong;
            goto = Goto::Num;
        }
        IS_FALSE => {
            hval = 0;
            goto = Goto::Num;
        }
        IS_TRUE => {
            hval = 1;
            goto = Goto::Num;
        }
        _ => {
            zend_illegal_container_offset(
                *zend_known_strings.add(HELPB_ZEND_STR_ARRAY),
                dim,
                if (*helpb_ex_opline(helpb_eg_current_execute_data())).opcode
                    == ZEND_ISSET_ISEMPTY_DIM_OBJ
                {
                    BP_VAR_IS as c_int
                } else {
                    BP_VAR_RW as c_int
                },
            );
            undef_result_after_exception();
            return;
        }
    }

    if goto == Goto::Null {
        retval = zend_hash_find(ht, zend_empty_string);
        if retval.is_null() {
            helpb_zval_set_type_info(result, IS_NULL as u32);
        } else {
            helpb_zval_copy_deref(result, retval);
        }
        zend_error(
            HELPB_E_DEPRECATED,
            c"Using null as an array offset is deprecated, use an empty string instead"
                .as_ptr(),
        );
        return;
    }

    // str_index:
    if goto == Goto::Str && !helpb_zend_handle_numeric(offset_key, &raw mut hval) {
        retval = zend_hash_find(ht, offset_key);
        if retval.is_null() {
            helpb_zval_set_type_info(result, IS_NULL as u32);
            return;
        }
        helpb_zval_copy_deref(result, retval);
        return;
    }

    // num_index: / num_undef:
    match helpb_zend_hash_index_find(ht, hval) {
        Some(retval) => {
            helpb_zval_copy_deref(result, retval);
        }
        None => {
            helpb_zval_set_type_info(result, IS_NULL as u32);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_isset_helper(
    ht: *mut HashTable,
    mut dim: *mut zval,
) -> c_int {
    let mut hval: zend_ulong = 0;
    let mut offset_key: *mut zend_string = core::ptr::null_mut();
    let mut retval: *mut zval;
    #[derive(PartialEq)]
    enum Goto {
        Num,
        Str,
        Null,
    }
    let goto: Goto;

    if z_type_p(dim) == IS_REFERENCE {
        dim = helpb_z_refval_p(dim);
    }

    match z_type_p(dim) {
        IS_LONG => {
            hval = z_lval_p(dim) as zend_ulong;
            goto = Goto::Num;
        }
        IS_STRING => {
            offset_key = helpb_z_str_p(dim);
            goto = Goto::Str;
        }
        IS_UNDEF => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            zend_jit_undefined_op_helper(
                (*helpb_ex_opline(helpb_eg_current_execute_data())).op2.var,
            );
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) == 0
            {
                zend_array_destroy(ht);
                return 0;
            }
            if helpb_eg_exception() {
                return 0;
            }
            goto = Goto::Null;
        }
        IS_NULL => {
            goto = Goto::Null;
        }
        IS_DOUBLE => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            hval = helpb_zend_dval_to_lval_safe(helpb_z_dval_p(dim)) as zend_ulong;
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) == 0
            {
                zend_array_destroy(ht);
                return 0;
            }
            if helpb_eg_exception() {
                return 0;
            }
            goto = Goto::Num;
        }
        IS_RESOURCE => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            zend_use_resource_as_offset(dim);
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) == 0
            {
                zend_array_destroy(ht);
                return 0;
            }
            if helpb_eg_exception() {
                return 0;
            }
            hval = helpb_z_res_handle_p(dim) as zend_ulong;
            goto = Goto::Num;
        }
        IS_FALSE => {
            hval = 0;
            goto = Goto::Num;
        }
        IS_TRUE => {
            hval = 1;
            goto = Goto::Num;
        }
        _ => {
            zend_illegal_container_offset(
                *zend_known_strings.add(HELPB_ZEND_STR_ARRAY),
                dim,
                BP_VAR_IS as c_int,
            );
            return 0;
        }
    }

    if goto == Goto::Null {
        let mut result: c_int = 0;
        retval = zend_hash_find(ht, zend_empty_string);
        if !retval.is_null() {
            // No reference deref here upstream: an
            // IS_REFERENCE element counts as set even
            // when it references NULL.
            result = (z_type_p(retval) > IS_NULL) as c_int;
        }
        zend_error(
            HELPB_E_DEPRECATED,
            c"Using null as an array offset is deprecated, use an empty string instead"
                .as_ptr(),
        );
        return result;
    }

    // str_index:
    if goto == Goto::Str && !helpb_zend_handle_numeric(offset_key, &raw mut hval) {
        retval = zend_hash_find(ht, offset_key);
        if retval.is_null() {
            return 0;
        }
        if z_type_p(retval) == IS_REFERENCE {
            retval = helpb_z_refval_p(retval);
        }
        return (z_type_p(retval) > IS_NULL) as c_int;
    }

    // num_index: / num_undef:
    match helpb_zend_hash_index_find(ht, hval) {
        Some(found) => {
            retval = found;
            if z_type_p(retval) == IS_REFERENCE {
                retval = helpb_z_refval_p(retval);
            }
            (z_type_p(retval) > IS_NULL) as c_int
        }
        None => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_rw_helper(
    ht: *mut HashTable,
    mut dim: *mut zval,
) -> *mut zval {
    let mut hval: zend_ulong = 0;
    let mut offset_key: *mut zend_string = core::ptr::null_mut();
    let mut retval: *mut zval;
    let mut execute_data: *mut zend_execute_data;
    let mut opline: *const zend_op;
    #[derive(PartialEq)]
    enum Goto {
        Num,
        Str,
        Null,
    }
    let mut goto: Goto;

    if z_type_p(dim) == IS_REFERENCE {
        dim = helpb_z_refval_p(dim);
    }

    match z_type_p(dim) {
        IS_LONG => {
            hval = z_lval_p(dim) as zend_ulong;
            goto = Goto::Num;
        }
        IS_STRING => {
            offset_key = helpb_z_str_p(dim);
            goto = Goto::Str;
        }
        IS_UNDEF => {
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            if (*opline).opcode == ZEND_HANDLE_EXCEPTION {
                opline = helpb_eg_ptr(EG_OPLINE_BEFORE_EXCEPTION_OFFSET) as *const zend_op;
            }
            if !opline.is_null()
                && zend_jit_undefined_op_helper_write(ht, (*opline).op2.var) == 0
            {
                helpb_undef_or_null_result(execute_data, opline);
                return core::ptr::null_mut();
            }
            // ZEND_FALLTHROUGH to IS_NULL. Note opline
            // may be NULL here (HANDLE_EXCEPTION with no
            // opline_before_exception); the IS_NULL body
            // re-reads EX(opline) before using it.
            goto = Goto::Null;
        }
        IS_NULL => {
            goto = Goto::Null;
        }
        IS_DOUBLE => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            hval = helpb_zend_dval_to_lval_safe(helpb_z_dval_p(dim)) as zend_ulong;
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) != 1
            {
                if helpb_gc_refcount(ht as *const c_void) == 0 {
                    zend_array_destroy(ht);
                }
                helpb_undef_or_null_result(execute_data, opline);
                return core::ptr::null_mut();
            }
            if helpb_eg_exception() {
                helpb_undef_result_if_exception(execute_data, opline);
                return core::ptr::null_mut();
            }
            goto = Goto::Num;
        }
        IS_RESOURCE => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_use_resource_as_offset(dim);
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) != 1
            {
                if helpb_gc_refcount(ht as *const c_void) == 0 {
                    zend_array_destroy(ht);
                }
                helpb_undef_or_null_result(execute_data, opline);
                return core::ptr::null_mut();
            }
            if helpb_eg_exception() {
                helpb_undef_result_if_exception(execute_data, opline);
                return core::ptr::null_mut();
            }
            hval = helpb_z_res_handle_p(dim) as zend_ulong;
            goto = Goto::Num;
        }
        IS_FALSE => {
            hval = 0;
            goto = Goto::Num;
        }
        IS_TRUE => {
            hval = 1;
            goto = Goto::Num;
        }
        _ => {
            zend_illegal_container_offset(
                *zend_known_strings.add(HELPB_ZEND_STR_ARRAY),
                dim,
                BP_VAR_RW as c_int,
            );
            undef_result_after_exception();
            return core::ptr::null_mut();
        }
    }

    if goto == Goto::Null {
        // The array may be destroyed while throwing the
        // notice. Temporarily increase the refcount to
        // detect this situation.
        helpb_gc_try_addref(ht as *mut c_void);
        execute_data = helpb_eg_current_execute_data();
        opline = helpb_ex_opline(execute_data);
        zend_error(
            HELPB_E_DEPRECATED,
            c"Using null as an array offset is deprecated, use an empty string instead"
                .as_ptr(),
        );
        if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
            && helpb_gc_delref(ht as *mut c_void) != 1
        {
            if helpb_gc_refcount(ht as *const c_void) == 0 {
                zend_array_destroy(ht);
            }
            helpb_undef_or_null_result(execute_data, opline);
            return core::ptr::null_mut();
        }
        if helpb_eg_exception() {
            helpb_undef_result_if_exception(execute_data, opline);
            return core::ptr::null_mut();
        }
        offset_key = zend_empty_string;
        goto = Goto::Str;
    }

    // str_index:
    if goto == Goto::Str && !helpb_zend_handle_numeric(offset_key, &raw mut hval) {
        retval = zend_hash_find(ht, offset_key);
        if retval.is_null() {
            // Key may be released while throwing the
            // undefined index warning.
            retval = zend_undefined_index_write(ht, offset_key);
        }
        return retval;
    }

    // num_index: / num_undef:
    match helpb_zend_hash_index_find(ht, hval) {
        Some(retval) => retval,
        None => zend_undefined_offset_write(ht, hval as zend_long),
    }
}

#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_w_helper(
    ht: *mut HashTable,
    mut dim: *mut zval,
) -> *mut zval {
    let mut hval: zend_ulong = 0;
    let mut offset_key: *mut zend_string = core::ptr::null_mut();
    let mut execute_data: *mut zend_execute_data;
    let mut opline: *const zend_op;
    #[derive(PartialEq)]
    enum Goto {
        Num,
        Str,
        Null,
    }
    let mut goto: Goto;

    if z_type_p(dim) == IS_REFERENCE {
        dim = helpb_z_refval_p(dim);
    }

    match z_type_p(dim) {
        IS_LONG => {
            hval = z_lval_p(dim) as zend_ulong;
            goto = Goto::Num;
        }
        IS_STRING => {
            offset_key = helpb_z_str_p(dim);
            goto = Goto::Str;
        }
        IS_UNDEF => {
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            // No HANDLE_EXCEPTION arm and no opline NULL
            // check here, unlike the _rw helper.
            if zend_jit_undefined_op_helper_write(ht, (*opline).op2.var) == 0 {
                helpb_undef_or_null_result(execute_data, opline);
                return core::ptr::null_mut();
            }
            goto = Goto::Null;
        }
        IS_NULL => {
            goto = Goto::Null;
        }
        IS_DOUBLE => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            hval = helpb_zend_dval_to_lval_safe(helpb_z_dval_p(dim)) as zend_ulong;
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) != 1
            {
                if helpb_gc_refcount(ht as *const c_void) == 0 {
                    zend_array_destroy(ht);
                }
                helpb_undef_or_null_result(execute_data, opline);
                return core::ptr::null_mut();
            }
            if helpb_eg_exception() {
                helpb_undef_result_if_exception(execute_data, opline);
                return core::ptr::null_mut();
            }
            goto = Goto::Num;
        }
        IS_RESOURCE => {
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0 {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_use_resource_as_offset(dim);
            if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
                && helpb_gc_delref(ht as *mut c_void) != 1
            {
                if helpb_gc_refcount(ht as *const c_void) == 0 {
                    zend_array_destroy(ht);
                }
                helpb_undef_or_null_result(execute_data, opline);
                return core::ptr::null_mut();
            }
            if helpb_eg_exception() {
                helpb_undef_result_if_exception(execute_data, opline);
                return core::ptr::null_mut();
            }
            hval = helpb_z_res_handle_p(dim) as zend_ulong;
            goto = Goto::Num;
        }
        IS_FALSE => {
            hval = 0;
            goto = Goto::Num;
        }
        IS_TRUE => {
            hval = 1;
            goto = Goto::Num;
        }
        _ => {
            // BP_VAR_R here, not BP_VAR_W (upstream).
            zend_illegal_container_offset(
                *zend_known_strings.add(HELPB_ZEND_STR_ARRAY),
                dim,
                BP_VAR_R as c_int,
            );
            undef_result_after_exception();
            return core::ptr::null_mut();
        }
    }

    if goto == Goto::Null {
        helpb_gc_try_addref(ht as *mut c_void);
        execute_data = helpb_eg_current_execute_data();
        opline = helpb_ex_opline(execute_data);
        zend_error(
            HELPB_E_DEPRECATED,
            c"Using null as an array offset is deprecated, use an empty string instead"
                .as_ptr(),
        );
        if helpb_gc_flags(ht as *const c_void) & HELPB_IS_ARRAY_IMMUTABLE == 0
            && helpb_gc_delref(ht as *mut c_void) != 1
        {
            if helpb_gc_refcount(ht as *const c_void) == 0 {
                zend_array_destroy(ht);
            }
            helpb_undef_or_null_result(execute_data, opline);
            if (*opline).opcode == ZEND_ASSIGN_DIM
                && (*opline.add(1)).op1_type & (IS_VAR | IS_TMP_VAR) != 0
            {
                helpb_zval_ptr_dtor_nogc(helpb_ex_var(
                    execute_data,
                    (*opline.add(1)).op1.var,
                ));
            }
            return core::ptr::null_mut();
        }
        if helpb_eg_exception() {
            helpb_undef_result_if_exception(execute_data, opline);
            return core::ptr::null_mut();
        }
        offset_key = zend_empty_string;
        goto = Goto::Str;
    }

    // str_index:
    if goto == Goto::Str && !helpb_zend_handle_numeric(offset_key, &raw mut hval) {
        return zend_hash_lookup(ht, offset_key);
    }

    // num_index: ZEND_HASH_INDEX_LOOKUP
    helpb_zend_hash_index_lookup(ht, hval)
}

// ===== part C: zend_jit_helpers.c:1166-1644 =====
//
// zend_check_string_offset, zend_jit_fetch_dim_str_offset
// (always_inline), zend_jit_fetch_dim_str_offset_r_helper,
// zend_jit_fetch_dim_str_r_helper,
// zend_jit_fetch_dim_str_is_helper,
// zend_jit_fetch_dim_obj_r_helper,
// zend_jit_fetch_dim_obj_is_helper,
// zend_assign_to_string_offset,
// zend_jit_fetch_dim_obj_helper (always_inline),
// zend_jit_fetch_dim_obj_w_helper,
// zend_jit_fetch_dim_obj_rw_helper.
// (The commented-out fetch_dim_obj_unset_helper at
// 1640-1644 is a comment upstream; not translated.)
//
// Build shape (measured, see partC-notes.txt):
// x86_64, non-ZTS, ZEND_VM_KIND=HYBRID,
// HAVE_GCC_GLOBAL_REGS=1. There is no conditional
// compilation inside 1166-1644 itself; the shape
// matters for the ABI: ZEND_FASTCALL is empty on
// x86_64 (zend_portability.h:326-333, fastcall only
// on __i386__), so the seven exported helpers are
// plain SysV extern "C" functions taking exactly the
// arguments written upstream. execute_data/opline
// are NOT arguments and NOT read from r14/r15 here:
// upstream reads EG(current_execute_data)->opline,
// and the landed IR call sites (ir.rs fetch_dim_read
// / fetch_dim) call with 2 or 3 register arguments
// after jit_set_ex_opline, matching this. No naked
// trampoline is needed or wanted for this range.
//
// Same-module callees defined by other parts of
// zend_jit_helpers.c (called unqualified; the
// integrator must keep these exact signatures):
//   zend_jit_undefined_op_helper(var: u32) -> c_int
//     (helpers.c:429, return value ignored here)
//   zend_jit_fetch_dim_w_helper(ht: *mut HashTable,
//     dim: *mut zval) -> *mut zval (helpers.c:1017)
//   zend_jit_fetch_dim_rw_helper(ht: *mut HashTable,
//     dim: *mut zval) -> *mut zval (helpers.c:862)
// zend_check_string_offset / zend_assign_to_string_
// offset are static upstream but called from later
// helpers.c ranges in this same module, so they are
// pub (not #[no_mangle]) here. The two always_inline
// functions are likewise pub plain Rust fns.





// ---- new constants (measured 2026-12-25 against the
// ---- php-src headers with a gcc offsetof/value
// ---- probe; HELPC_ prefix avoids collisions with
// ---- sibling parts defining the same upstream
// ---- names in this module)

// E_NOTICE (zend_errors.h:26): (1<<3).
pub const HELPC_E_NOTICE: c_int = 1 << 3;
// IS_INTERNED_STRING_EX (zend_types.h:850) == IS_STRING.
pub const HELPC_IS_INTERNED_STRING_EX: u32 = IS_STRING as u32;
// IS_STR_VALID_UTF8 (zend_types.h:865): (1<<9), a GC
// flag bit (GC_FLAGS space, shift 0).
pub const HELPC_IS_STR_VALID_UTF8: u32 = 1 << 9;
// ZEND_STR_STRING (zend_string.h known-strings list,
// measured value 29).
pub const HELPC_ZEND_STR_STRING: usize = 29;
// offsetof(zend_string, h) / len / val (measured;
// val also ZEND_STRING_VAL_OFFSET in the IR module).
pub const HELPC_ZSTR_H_OFFSET: usize = 8;
pub const HELPC_ZSTR_LEN_OFFSET: usize = 16;
pub const HELPC_ZSTR_VAL_OFFSET: usize = 24;
// offsetof(zend_object, ce) / handlers (measured).
pub const HELPC_OBJ_CE_OFFSET: usize = 16;
pub const HELPC_OBJ_HANDLERS_OFFSET: usize = 24;
// offsetof(zend_object_handlers, read_dimension)
// (measured; sizeof handlers 208).
pub const HELPC_HANDLERS_READ_DIMENSION_OFFSET: usize = 56;
// offsetof(zend_class_entry, name) (measured).
pub const HELPC_CE_NAME_OFFSET: usize = 8;
// offsetof(zend_reference, val) / sizeof(zend_reference)
// (measured).
pub const HELPC_REF_VAL_OFFSET: usize = 8;
pub const HELPC_SIZEOF_ZEND_REFERENCE: usize = 32;
// GC_FLAGS_MASK (zend_types.h:782).
pub const HELPC_GC_FLAGS_MASK: u32 = 0x0000_03f0;
// GC_STRING (zend_types.h): IS_STRING |
// (GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT), GC_NOT_
// COLLECTABLE=(1<<4), shift 0.
pub const HELPC_GC_STRING: u32 = IS_STRING as u32 | (1 << 4);



// ---- raw field access at measured offsets ----

/// EG(current_execute_data): executor_globals + 512.
unsafe fn helpc_eg_current_execute_data() -> *mut c_void {
    *((&raw const executor_globals as *const u8).add(EG_CURRENT_EXECUTE_DATA_OFFSET)
        as *const *mut c_void)
}

/// EG(current_execute_data)->opline (opline@0 in
/// zend_execute_data, measured).
unsafe fn helpc_eg_opline() -> *const zend_op {
    *(helpc_eg_current_execute_data() as *const *const zend_op)
}

/// EG(exception): executor_globals + 960.
unsafe fn helpc_eg_exception() -> *mut c_void {
    *((&raw const executor_globals as *const u8).add(EG_EXCEPTION_OFFSET)
        as *const *mut c_void)
}

/// &EG(uninitialized_zval): executor_globals + 0.
unsafe fn helpc_eg_uninitialized_zval() -> *mut zval {
    (&raw mut executor_globals as *mut u8).add(EG_UNINITIALIZED_ZVAL_OFFSET) as *mut zval
}

/// GC_REFCOUNT(p): refcount@0 of the GC header.
unsafe fn helpc_gc_refcount(p: *const c_void) -> u32 {
    *(p as *const u32)
}

/// GC_ADDREF(p) (zend_types.h:742, zend_gc_addref):
/// ++refcount, return the new value.
unsafe fn helpc_gc_addref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    *refcount += 1;
    *refcount
}

/// GC_DELREF(p) (zend_types.h:743, zend_gc_delref):
/// --refcount, return the new value. Upstream
/// asserts refcount > 0 (debug only).
unsafe fn helpc_gc_delref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    debug_assert!(*refcount > 0);
    *refcount -= 1;
    *refcount
}

/// GC_TRY_DELREF(p): delref unless GC_IMMUTABLE
/// (== IS_STR_INTERNED bit, 1<<6).
unsafe fn helpc_gc_try_delref(p: *mut c_void) {
    let type_info = *((p as *const u8).add(4) as *const u32);
    if type_info & (1 << 6) == 0 {
        helpc_gc_delref(p);
    }
}

/// GC_FLAGS(p) (zend_types.h:801): type_info@4 masked
/// with GC_FLAGS_MASK (shift 0).
unsafe fn helpc_gc_flags(p: *const c_void) -> u32 {
    *((p as *const u8).add(4) as *const u32) & HELPC_GC_FLAGS_MASK
}

/// ZSTR_LEN(s) / ZSTR_VAL(s) / ZSTR_H(s).
unsafe fn helpc_zstr_len(s: *const zend_string) -> usize {
    *((s as *const u8).add(HELPC_ZSTR_LEN_OFFSET) as *const usize)
}
unsafe fn helpc_zstr_val(s: *const zend_string) -> *const c_char {
    (s as *const u8).add(HELPC_ZSTR_VAL_OFFSET) as *const c_char
}
unsafe fn helpc_zstr_val_mut(s: *mut zend_string) -> *mut c_char {
    (s as *mut u8).add(HELPC_ZSTR_VAL_OFFSET) as *mut c_char
}
unsafe fn helpc_zstr_h(s: *const zend_string) -> zend_ulong {
    *((s as *const u8).add(HELPC_ZSTR_H_OFFSET) as *const zend_ulong)
}
unsafe fn helpc_zstr_set_h(s: *mut zend_string, h: zend_ulong) {
    *((s as *mut u8).add(HELPC_ZSTR_H_OFFSET) as *mut zend_ulong) = h;
}

/// Z_TYPE_FLAGS_P(z): u1.v.type_flags (byte at +9).
unsafe fn helpc_z_type_flags_p(z: *const zval) -> u8 {
    (*z).u1.v.type_flags
}

/// Z_REFCOUNTED_P(z): the #if 1 form,
/// Z_TYPE_FLAGS(z) != 0 (zend_types.h:965-972).
unsafe fn helpc_z_refcounted_p(z: *const zval) -> bool {
    helpc_z_type_flags_p(z) != 0
}

/// Z_REFCOUNT_P(z): zval_refcount_p, the counted
/// pointer's refcount.
unsafe fn helpc_z_refcount_p(z: *const zval) -> u32 {
    helpc_gc_refcount((*z).value.ptr)
}

/// ZVAL_UNDEF(z) / ZVAL_NULL(z): type_info = type,
/// value word untouched (zend_types.h:1099-1106).
unsafe fn helpc_zval_set_type_info(z: *mut zval, type_info: u32) {
    (*z).u1.type_info = type_info;
}

/// ZVAL_NEW_STR(z, s) / ZVAL_ARR(z, a) /
/// ZVAL_INDIRECT(z, v) / ZVAL_INTERNED_STR(z, s):
/// value.ptr + type_info stores.
unsafe fn helpc_zval_set_ptr_type(z: *mut zval, ptr: *mut c_void, type_info: u32) {
    (*z).value.ptr = ptr;
    (*z).u1.type_info = type_info;
}

/// ZVAL_CHAR(z, c) (zend_API.h:1037-1041):
/// ZVAL_INTERNED_STR(z, ZSTR_CHAR((zend_uchar)c)).
unsafe fn helpc_zval_char(z: *mut zval, c: u8) {
    let s = zend_one_char_string[c as usize];
    helpc_zval_set_ptr_type(z, s as *mut c_void, HELPC_IS_INTERNED_STRING_EX);
}

/// ZVAL_COPY_VALUE(z, v) (SIZEOF_SIZE_T==8 form):
/// value word + type_info, not u2.
unsafe fn helpc_zval_copy_value(z: *mut zval, v: *const zval) {
    (*z).value.ptr = (*v).value.ptr;
    (*z).u1.type_info = (*v).u1.type_info;
}

/// ZVAL_COPY(z, v) (zend_types.h:1468-1480): copy
/// value, then GC_ADDREF if the copied type_info is
/// refcounted (type_flags byte != 0).
unsafe fn helpc_zval_copy(z: *mut zval, v: *const zval) {
    let gc = (*v).value.ptr;
    let t = (*v).u1.type_info;
    (*z).value.ptr = gc;
    (*z).u1.type_info = t;
    if (t >> 8) as u8 != 0 {
        helpc_gc_addref(gc);
    }
}

/// ZVAL_COPY_DEREF(z, v) (zend_types.h:1552-1570).
unsafe fn helpc_zval_copy_deref(z: *mut zval, v: *const zval) {
    let mut v = v;
    if helpc_z_refcounted_p(v) {
        if z_type_p(v) == IS_REFERENCE {
            v = helpc_z_refval_p(v);
            if helpc_z_refcounted_p(v) {
                helpc_gc_addref((*v).value.ptr);
            }
        } else {
            helpc_gc_addref((*v).value.ptr);
        }
    }
    helpc_zval_copy_value(z, v);
}

/// Z_REFVAL_P(z): &Z_REF_P(z)->val (val@8).
unsafe fn helpc_z_refval_p(z: *const zval) -> *mut zval {
    ((*z).value.ptr as *mut u8).add(HELPC_REF_VAL_OFFSET) as *mut zval
}

/// ZVAL_UNREF(z) (zend_types.h:1543-1550): copy the
/// reference's val over z, efree_size(ref, 32).
/// efree_size with a constant size is the sized
/// deallocator; _efree is the same free in this
/// build (cf. vm_helpers part A).
unsafe fn helpc_zval_unref(z: *mut zval) {
    debug_assert!(z_type_p(z) == IS_REFERENCE);
    let ref_ = (*z).value.ptr;
    helpc_zval_copy_value(z, helpc_z_refval_p(z));
    _efree(ref_);
}

/// zend_unwrap_reference(op) (zend_operators.h:
/// 1015-1022), static inline.
unsafe fn helpc_zend_unwrap_reference(op: *mut zval) {
    if helpc_z_refcount_p(op) == 1 {
        helpc_zval_unref(op);
    } else {
        // Z_DELREF_P(op)
        helpc_gc_delref((*op).value.ptr);
        let refval = helpc_z_refval_p(op);
        helpc_zval_copy(op, refval);
    }
}

/// is_numeric_string_ex (zend_operators.h:176-183),
/// static inline: a first byte > '9' short-circuits
/// to 0 without calling _is_numeric_string_ex. The
/// empty-string case reads str[0] (the NUL), exactly
/// as upstream.
unsafe fn helpc_is_numeric_string_ex(
    str_: *const c_char,
    length: usize,
    lval: *mut zend_long,
    dval: *mut f64,
    allow_errors: bool,
    oflow_info: *mut c_int,
    trailing_data: *mut bool,
) -> u8 {
    if *str_ as u8 > b'9' {
        return 0;
    }
    _is_numeric_string_ex(
        str_,
        length,
        lval,
        dval,
        allow_errors,
        oflow_info,
        trailing_data,
    )
}

/// zend_dval_to_lval_silent (zend_operators.h:
/// 138-147), static inline. SIZEOF_ZEND_LONG==8 form
/// of ZEND_DOUBLE_FITS_LONG: !(d >= (double)
/// ZEND_LONG_MAX || d < (double)ZEND_LONG_MIN); note
/// (double)ZEND_LONG_MAX rounds to 2^63. zend_finite
/// is isfinite.
unsafe fn helpc_zend_dval_to_lval_silent(d: f64) -> zend_long {
    if !d.is_finite() {
        return 0;
    }
    if d >= 9223372036854775807i64 as f64 || d < (-9223372036854775807i64 - 1) as f64 {
        return zend_dval_to_lval_slow(d);
    }
    d as zend_long
}

/// zend_string_forget_hash_val (zend_string.h:
/// 136-140), static inline.
unsafe fn helpc_zend_string_forget_hash_val(s: *mut zend_string) {
    helpc_zstr_set_h(s, 0);
    // GC_DEL_FLAGS(s, IS_STR_VALID_UTF8)
    let type_info = (s as *mut u8).add(4) as *mut u32;
    *type_info &= !HELPC_IS_STR_VALID_UTF8;
}

/// zend_string_alloc(len, persistent=false)
/// (zend_string.h:183-195 via falloc): _emalloc of
/// ZEND_MM_ALIGNED_SIZE(24 + len + 1), refcount 1,
/// GC_TYPE_INFO = GC_STRING, h = 0, len = len.
unsafe fn helpc_zend_string_alloc(len: usize) -> *mut zend_string {
    let size = (HELPC_ZSTR_VAL_OFFSET + len + 1 + 7) & !7usize;
    let ret = _emalloc(size) as *mut zend_string;
    *(ret as *mut u32) = 1;
    *((ret as *mut u8).add(4) as *mut u32) = HELPC_GC_STRING;
    helpc_zstr_set_h(ret, 0);
    *((ret as *mut u8).add(HELPC_ZSTR_LEN_OFFSET) as *mut usize) = len;
    ret
}

/// zend_string_init(str, len, persistent=false)
/// (zend_string.h:206-213), static inline.
unsafe fn helpc_zend_string_init(str_: *const c_char, len: usize) -> *mut zend_string {
    let ret = helpc_zend_string_alloc(len);
    core::ptr::copy_nonoverlapping(
        str_ as *const u8,
        helpc_zstr_val_mut(ret) as *mut u8,
        len,
    );
    *helpc_zstr_val_mut(ret).add(len) = 0;
    ret
}

/// zend_string_extend(s, len, persistent=false)
/// (zend_string.h:308-335 via fextend), static
/// inline. The refcount==1 non-interned arm
/// reallocs in place via safe_erealloc(s, 1, len,
/// ZEND_MM_ALIGNED_SIZE(_ZSTR_STRUCT_SIZE(0)) = 24);
/// otherwise allocates, copies ZSTR_LEN(s)+1 bytes
/// and delrefs the old string (without freeing it
/// even at 0, exactly as upstream).
unsafe fn helpc_zend_string_extend(s: *mut zend_string, len: usize) -> *mut zend_string {
    debug_assert!(len >= helpc_zstr_len(s));
    if helpc_gc_flags(s as *const c_void) & IS_STR_INTERNED == 0 {
        if helpc_gc_refcount(s as *const c_void) == 1 {
            let ret = _safe_erealloc(s as *mut c_void, 1, len, HELPC_ZSTR_VAL_OFFSET)
                as *mut zend_string;
            *((ret as *mut u8).add(HELPC_ZSTR_LEN_OFFSET) as *mut usize) = len;
            helpc_zend_string_forget_hash_val(ret);
            return ret;
        }
    }
    let ret = helpc_zend_string_alloc(len);
    core::ptr::copy_nonoverlapping(
        helpc_zstr_val(s) as *const u8,
        helpc_zstr_val_mut(ret) as *mut u8,
        helpc_zstr_len(s) + 1,
    );
    if helpc_gc_flags(s as *const c_void) & IS_STR_INTERNED == 0 {
        helpc_gc_delref(s as *mut c_void);
    }
    ret
}

/// zend_string_efree(s) (zend_string.h:407-413),
/// static inline: efree(s) (asserts debug-only).
unsafe fn helpc_zend_string_efree(s: *mut zend_string) {
    debug_assert!(helpc_gc_flags(s as *const c_void) & IS_STR_INTERNED == 0);
    debug_assert!(helpc_gc_refcount(s as *const c_void) <= 1);
    _efree(s as *mut c_void);
}

/// zend_string_release_ex(s, persistent=false)
/// (zend_string.h:424-437), static inline.
unsafe fn helpc_zend_string_release_ex(s: *mut zend_string, persistent: bool) {
    if helpc_gc_flags(s as *const c_void) & IS_STR_INTERNED == 0 {
        if helpc_gc_delref(s as *mut c_void) == 0 {
            if persistent {
                
                free(s as *mut c_void);
            } else {
                _efree(s as *mut c_void);
            }
        }
    }
}

/// SEPARATE_ARRAY(zv) (zend_types.h:1580-1591).
unsafe fn helpc_separate_array(zv: *mut zval) {
    let arr = (*zv).value.ptr as *mut HashTable;
    if helpc_gc_refcount(arr as *const c_void) > 1 {
        let dup = zend_array_dup(arr);
        helpc_zval_set_ptr_type(zv, dup as *mut c_void, IS_ARRAY_EX);
        helpc_gc_try_delref(arr as *mut c_void);
    }
}

/// obj->handlers->read_dimension (handlers@24,
/// read_dimension@56, both measured).
type HelpcReadDimension = unsafe extern "C" fn(
    obj: *mut c_void,
    dim: *mut zval,
    type_: c_int,
    result: *mut zval,
) -> *mut zval;
unsafe fn helpc_read_dimension(
    obj: *mut c_void,
    dim: *mut zval,
    type_: c_int,
    result: *mut zval,
) -> *mut zval {
    let handlers = *((obj as *const u8).add(HELPC_OBJ_HANDLERS_OFFSET)
        as *const *const u8);
    let func = *(handlers.add(HELPC_HANDLERS_READ_DIMENSION_OFFSET)
        as *const HelpcReadDimension);
    func(obj, dim, type_, result)
}

// ---- zend_jit_helpers.c:1166-1210 ----

/// static zend_never_inline zend_long
/// zend_check_string_offset(zval *dim, int type)
#[inline(never)]
pub unsafe fn zend_check_string_offset(mut dim: *mut zval, type_: c_int) -> zend_long {
    let mut offset: zend_long = 0;
    // try_again:
    loop {
        match z_type_p(dim) {
            IS_LONG => {
                return (*dim).value.lval;
            }
            IS_STRING => {
                let mut trailing_data = false;
                /* For BC reasons we allow errors so
                   that we can warn on leading numeric
                   string */
                let str_ = (*dim).value.ptr as *const zend_string;
                if IS_LONG
                    == helpc_is_numeric_string_ex(
                        helpc_zstr_val(str_),
                        helpc_zstr_len(str_),
                        &mut offset,
                        core::ptr::null_mut(),
                        /* allow errors */ true,
                        core::ptr::null_mut(),
                        &mut trailing_data,
                    )
                {
                    if trailing_data
                        && (*helpc_eg_opline()).opcode != ZEND_FETCH_DIM_UNSET
                    {
                        zend_error(
                            E_WARNING,
                            b"Illegal string offset \"%s\"\0".as_ptr() as *const c_char,
                            helpc_zstr_val(str_),
                        );
                    }
                    return offset;
                }
                zend_illegal_container_offset(
                    *zend_known_strings.add(HELPC_ZEND_STR_STRING),
                    dim,
                    BP_VAR_R as c_int,
                );
                return 0;
            }
            IS_DOUBLE => {
                /* Suppress potential double warning */
                zend_error(
                    E_WARNING,
                    b"String offset cast occurred\0".as_ptr() as *const c_char,
                );
                return helpc_zend_dval_to_lval_silent((*dim).value.dval);
            }
            IS_UNDEF => {
                zend_jit_undefined_op_helper((*helpc_eg_opline()).op2.var);
                // ZEND_FALLTHROUGH
                zend_error(
                    E_WARNING,
                    b"String offset cast occurred\0".as_ptr() as *const c_char,
                );
                break;
            }
            IS_NULL | IS_FALSE | IS_TRUE => {
                zend_error(
                    E_WARNING,
                    b"String offset cast occurred\0".as_ptr() as *const c_char,
                );
                break;
            }
            IS_REFERENCE => {
                dim = helpc_z_refval_p(dim);
                continue; // goto try_again
            }
            _ => {
                zend_illegal_container_offset(
                    *zend_known_strings.add(HELPC_ZEND_STR_STRING),
                    dim,
                    type_,
                );
                return 0;
            }
        }
    }
    zval_get_long_func(dim, /* is_strict */ false)
}

// ---- zend_jit_helpers.c:1212-1232 ----

/// static zend_always_inline zend_string*
/// zend_jit_fetch_dim_str_offset(zend_string *str,
/// zend_long offset)
#[inline(always)]
pub unsafe fn zend_jit_fetch_dim_str_offset(
    str_: *mut zend_string,
    offset: zend_long,
) -> *mut zend_string {
    if (offset as zend_ulong) >= (helpc_zstr_len(str_) as zend_ulong) {
        if offset < 0 {
            /* Handle negative offset */
            let real_offset = helpc_zstr_len(str_) as zend_long + offset;
            if real_offset >= 0 {
                return zend_one_char_string
                    [*helpc_zstr_val(str_).add(real_offset as usize) as u8 as usize];
            }
        }
        // "Uninitialized string offset " ZEND_LONG_FMT,
        // ZEND_LONG_FMT is "%ld" on this build.
        zend_error(
            E_WARNING,
            b"Uninitialized string offset %ld\0".as_ptr() as *const c_char,
            offset,
        );
        zend_empty_string
    } else {
        zend_one_char_string[*helpc_zstr_val(str_).add(offset as usize) as u8 as usize]
    }
}

/// static zend_string* ZEND_FASTCALL
/// zend_jit_fetch_dim_str_offset_r_helper(
/// zend_string *str, zend_long offset)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_str_offset_r_helper(
    str_: *mut zend_string,
    offset: zend_long,
) -> *mut zend_string {
    zend_jit_fetch_dim_str_offset(str_, offset)
}

// ---- zend_jit_helpers.c:1234-1257 ----

/// static zend_string* ZEND_FASTCALL
/// zend_jit_fetch_dim_str_r_helper(zend_string *str,
/// zval *dim)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_str_r_helper(
    str_: *mut zend_string,
    dim: *mut zval,
) -> *mut zend_string {
    let offset: zend_long;
    if z_type_p(dim) != IS_LONG {
        if helpc_gc_flags(str_ as *const c_void) & IS_STR_INTERNED == 0 {
            helpc_gc_addref(str_ as *mut c_void);
        }
        offset = zend_check_string_offset(dim, BP_VAR_R as c_int);
        if helpc_gc_flags(str_ as *const c_void) & IS_STR_INTERNED == 0
            && helpc_gc_delref(str_ as *mut c_void) == 0
        {
            let ret = zend_jit_fetch_dim_str_offset(str_, offset);
            helpc_zend_string_efree(str_);
            return ret;
        }
    } else {
        offset = (*dim).value.lval;
    }
    if !helpc_eg_exception().is_null() {
        return zend_empty_string;
    }
    zend_jit_fetch_dim_str_offset(str_, offset)
}

// ---- zend_jit_helpers.c:1259-1338 ----

/// static void ZEND_FASTCALL
/// zend_jit_fetch_dim_str_is_helper(zend_string *str,
/// zval *dim, zval *result)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_str_is_helper(
    str_: *mut zend_string,
    mut dim: *mut zval,
    result: *mut zval,
) {
    let mut offset: zend_long = 0;
    // try_string_offset:
    'try_string_offset: loop {
        if z_type_p(dim) != IS_LONG {
            match z_type_p(dim) {
                /* case IS_LONG: */
                IS_STRING => {
                    let mut trailing_data = false;
                    /* Allow errors to warn on
                       leading-numeric strings, like
                       the VM */
                    let dim_str = (*dim).value.ptr as *const zend_string;
                    if IS_LONG
                        != helpc_is_numeric_string_ex(
                            helpc_zstr_val(dim_str),
                            helpc_zstr_len(dim_str),
                            &mut offset,
                            core::ptr::null_mut(),
                            /* allow errors */ true,
                            core::ptr::null_mut(),
                            &mut trailing_data,
                        )
                    {
                        helpc_zval_set_type_info(result, IS_NULL as u32);
                        return;
                    }
                    if trailing_data {
                        if helpc_gc_flags(str_ as *const c_void) & IS_STR_INTERNED == 0 {
                            helpc_gc_addref(str_ as *mut c_void);
                        }
                        zend_error(
                            E_WARNING,
                            b"Illegal string offset \"%s\"\0".as_ptr()
                                as *const c_char,
                            helpc_zstr_val(dim_str),
                        );
                        if helpc_gc_flags(str_ as *const c_void) & IS_STR_INTERNED == 0
                            && helpc_gc_delref(str_ as *mut c_void) == 0
                        {
                            helpc_zend_string_efree(str_);
                            helpc_zval_set_type_info(result, IS_NULL as u32);
                            return;
                        }
                    }
                    break 'try_string_offset; // goto out
                }
                IS_DOUBLE => {
                    offset = helpc_zend_dval_to_lval_silent((*dim).value.dval);
                    break 'try_string_offset; // goto out
                }
                IS_UNDEF => {
                    /* The string may be destroyed while
                       throwing the notice */
                    if helpc_gc_flags(str_ as *const c_void) & IS_STR_INTERNED == 0 {
                        helpc_gc_addref(str_ as *mut c_void);
                    }
                    zend_jit_undefined_op_helper((*helpc_eg_opline()).op2.var);
                    if helpc_gc_flags(str_ as *const c_void) & IS_STR_INTERNED == 0
                        && helpc_gc_delref(str_ as *mut c_void) == 0
                    {
                        helpc_zend_string_efree(str_);
                        helpc_zval_set_type_info(result, IS_NULL as u32);
                        return;
                    }
                    // ZEND_FALLTHROUGH to the break below
                    offset = zval_get_long_func(dim, /* is_strict */ false);
                    break 'try_string_offset;
                }
                IS_NULL | IS_FALSE | IS_TRUE => {
                    offset = zval_get_long_func(dim, /* is_strict */ false);
                    break 'try_string_offset;
                }
                IS_REFERENCE => {
                    dim = helpc_z_refval_p(dim);
                    continue 'try_string_offset; // goto try_string_offset
                }
                _ => {
                    zend_illegal_container_offset(
                        *zend_known_strings.add(HELPC_ZEND_STR_STRING),
                        dim,
                        if (*helpc_eg_opline()).opcode
                            == ZEND_ISSET_ISEMPTY_DIM_OBJ
                        {
                            BP_VAR_IS as c_int
                        } else {
                            BP_VAR_RW as c_int
                        },
                    );
                    helpc_zval_set_type_info(result, IS_NULL as u32);
                    return;
                }
            }
        } else {
            offset = (*dim).value.lval;
        }
        break 'try_string_offset;
    }
    // out:
    if (offset as zend_ulong) >= (helpc_zstr_len(str_) as zend_ulong) {
        if offset < 0 {
            /* Handle negative offset */
            let real_offset = helpc_zstr_len(str_) as zend_long + offset;
            if real_offset >= 0 {
                helpc_zval_char(
                    result,
                    *helpc_zstr_val(str_).add(real_offset as usize) as u8,
                );
                return;
            }
        }
        helpc_zval_set_type_info(result, IS_NULL as u32);
    } else {
        helpc_zval_char(result, *helpc_zstr_val(str_).add(offset as usize) as u8);
    }
}

// ---- zend_jit_helpers.c:1340-1392 ----

/// static void ZEND_FASTCALL
/// zend_jit_fetch_dim_obj_r_helper(zval *container,
/// zval *dim, zval *result)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_obj_r_helper(
    container: *mut zval,
    mut dim: *mut zval,
    result: *mut zval,
) {
    let obj = (*container).value.ptr;
    helpc_gc_addref(obj);
    if z_type_p(dim) == IS_UNDEF {
        zend_jit_undefined_op_helper((*helpc_eg_opline()).op2.var);
        dim = helpc_eg_uninitialized_zval();
    }
    let retval = helpc_read_dimension(obj, dim, BP_VAR_R as c_int, result);
    if !retval.is_null() {
        if result != retval {
            helpc_zval_copy_deref(result, retval);
        } else if z_type_p(retval) == IS_REFERENCE {
            helpc_zend_unwrap_reference(retval);
        }
    } else {
        helpc_zval_set_type_info(result, IS_NULL as u32);
    }
    if helpc_gc_delref(obj) == 0 {
        zend_objects_store_del(obj);
    }
}

/// static void ZEND_FASTCALL
/// zend_jit_fetch_dim_obj_is_helper(zval *container,
/// zval *dim, zval *result)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_obj_is_helper(
    container: *mut zval,
    mut dim: *mut zval,
    result: *mut zval,
) {
    let obj = (*container).value.ptr;
    helpc_gc_addref(obj);
    if z_type_p(dim) == IS_UNDEF {
        zend_jit_undefined_op_helper((*helpc_eg_opline()).op2.var);
        dim = helpc_eg_uninitialized_zval();
    }
    let retval = helpc_read_dimension(obj, dim, BP_VAR_IS as c_int, result);
    if !retval.is_null() {
        if result != retval {
            helpc_zval_copy_deref(result, retval);
        } else if z_type_p(retval) == IS_REFERENCE {
            // Upstream passes result here (the r
            // helper passes retval; they are equal in
            // this arm, kept as written).
            helpc_zend_unwrap_reference(result);
        }
    } else {
        helpc_zval_set_type_info(result, IS_NULL as u32);
    }
    if helpc_gc_delref(obj) == 0 {
        zend_objects_store_del(obj);
    }
}

// ---- zend_jit_helpers.c:1394-1532 ----

/// static zend_never_inline void
/// zend_assign_to_string_offset(zval *str, zval *dim,
/// zval *value, zval *result)
#[inline(never)]
pub unsafe fn zend_assign_to_string_offset(
    str_: *mut zval,
    dim: *mut zval,
    mut value: *mut zval,
    result: *mut zval,
) {
    let c: u8;
    let string_len: usize;
    let mut offset: zend_long;
    let mut s: *mut zend_string;

    /* separate string */
    if helpc_z_refcounted_p(str_) && helpc_z_refcount_p(str_) == 1 {
        s = (*str_).value.ptr as *mut zend_string;
    } else {
        let old = (*str_).value.ptr as *const zend_string;
        s = helpc_zend_string_init(helpc_zstr_val(old), helpc_zstr_len(old));
        helpc_zstr_set_h(s, helpc_zstr_h(old));
        if helpc_z_refcounted_p(str_) {
            helpc_gc_delref(old as *mut c_void);
        }
        helpc_zval_set_ptr_type(str_, s as *mut c_void, IS_STRING_EX);
    }

    if z_type_p(dim) != IS_LONG {
        /* The string may be destroyed while throwing
           the notice. Temporarily increase the
           refcount to detect this situation. */
        helpc_gc_addref(s as *mut c_void);
        offset = zend_check_string_offset(dim, BP_VAR_W as c_int);
        if helpc_gc_delref(s as *mut c_void) == 0 {
            helpc_zend_string_efree(s);
            if !result.is_null() {
                helpc_zval_set_type_info(result, IS_NULL as u32);
            }
            return;
        }
        if !helpc_eg_exception().is_null() {
            if !result.is_null() {
                helpc_zval_set_type_info(result, IS_UNDEF as u32);
            }
            return;
        }
    } else {
        offset = (*dim).value.lval;
    }
    if offset < -(helpc_zstr_len(s) as zend_long) {
        /* Error on negative offset */
        zend_error(
            E_WARNING,
            b"Illegal string offset %ld\0".as_ptr() as *const c_char,
            offset,
        );
        if !result.is_null() {
            helpc_zval_set_type_info(result, IS_NULL as u32);
        }
        return;
    }

    if z_type_p(value) != IS_STRING {
        /* The string may be destroyed while throwing
           the notice. Temporarily increase the
           refcount to detect this situation. */
        helpc_gc_addref(s as *mut c_void);

        if z_type_p(value) == IS_UNDEF {
            let op_data = helpc_eg_opline().add(1);
            debug_assert!(
                (*op_data).opcode == ZEND_OP_DATA && (*op_data).op1_type == IS_CV
            );
            zend_jit_undefined_op_helper((*op_data).op1.var);
            value = helpc_eg_uninitialized_zval();
        }

        /* Convert to string, just the time to pick the
           1st byte */
        let tmp = zval_try_get_string_func(value);

        if helpc_gc_delref(s as *mut c_void) == 0 {
            helpc_zend_string_efree(s);
            if !tmp.is_null() {
                helpc_zend_string_release_ex(tmp, false);
            }
            if !result.is_null() {
                helpc_zval_set_type_info(result, IS_NULL as u32);
            }
            return;
        }
        if tmp.is_null() {
            if !result.is_null() {
                helpc_zval_set_type_info(result, IS_UNDEF as u32);
            }
            return;
        }

        string_len = helpc_zstr_len(tmp);
        // ZSTR_VAL(tmp)[0] even when string_len == 0:
        // reads the NUL terminator, as upstream.
        c = *helpc_zstr_val(tmp) as u8;
        zend_string_release(tmp);
    } else {
        let value_str = (*value).value.ptr as *const zend_string;
        string_len = helpc_zstr_len(value_str);
        c = *helpc_zstr_val(value_str) as u8;
    }

    if string_len != 1 {
        if string_len == 0 {
            /* Error on empty input string */
            zend_throw_error(
                core::ptr::null_mut(),
                b"Cannot assign an empty string to a string offset\0".as_ptr()
                    as *const c_char,
            );
            if !result.is_null() {
                helpc_zval_set_type_info(result, IS_NULL as u32);
            }
            return;
        }

        /* The string may be destroyed while throwing
           the notice. Temporarily increase the
           refcount to detect this situation. */
        helpc_gc_addref(s as *mut c_void);
        zend_error(
            E_WARNING,
            b"Only the first byte will be assigned to the string offset\0".as_ptr()
                as *const c_char,
        );
        if helpc_gc_delref(s as *mut c_void) == 0 {
            helpc_zend_string_efree(s);
            if !result.is_null() {
                helpc_zval_set_type_info(result, IS_NULL as u32);
            }
            return;
        }
        /* Illegal offset assignment */
        if !helpc_eg_exception().is_null() {
            if !result.is_null() {
                helpc_zval_set_type_info(result, IS_UNDEF as u32);
            }
            return;
        }
    }

    if offset < 0 {
        /* Handle negative offset */
        offset += helpc_zstr_len(s) as zend_long;
    }

    if (offset as usize) >= helpc_zstr_len(s) {
        /* Extend string if needed */
        let old_len = helpc_zstr_len(s) as zend_long;
        s = helpc_zend_string_extend(s, offset as usize + 1);
        helpc_zval_set_ptr_type(str_, s as *mut c_void, IS_STRING_EX);
        // memset(Z_STRVAL_P(str) + old_len, ' ',
        // offset - old_len)
        core::ptr::write_bytes(
            helpc_zstr_val_mut(s).add(old_len as usize) as *mut u8,
            b' ',
            (offset - old_len) as usize,
        );
        *helpc_zstr_val_mut(s).add(offset as usize + 1) = 0;
    } else {
        helpc_zend_string_forget_hash_val((*str_).value.ptr as *mut zend_string);
    }

    *helpc_zstr_val_mut((*str_).value.ptr as *mut zend_string).add(offset as usize) =
        c as c_char;

    if !result.is_null() {
        /* Return the new character */
        helpc_zval_char(result, c);
    }
}

// ---- zend_jit_helpers.c:1534-1638 ----

/// static zend_always_inline void ZEND_FASTCALL
/// zend_jit_fetch_dim_obj_helper(zval *object_ptr,
/// zval *dim, zval *result, int type)
#[inline(always)]
pub unsafe fn zend_jit_fetch_dim_obj_helper(
    object_ptr: *mut zval,
    mut dim: *mut zval,
    result: *mut zval,
    type_: c_int,
) {
    if z_type_p(object_ptr) == IS_OBJECT {
        let obj = (*object_ptr).value.ptr;
        helpc_gc_addref(obj);
        if !dim.is_null() && z_type_p(dim) == IS_UNDEF {
            let opline = helpc_eg_opline();
            zend_jit_undefined_op_helper((*opline).op2.var);
            dim = helpc_eg_uninitialized_zval();
        }
        let mut retval = helpc_read_dimension(obj, dim, type_, result);
        if retval == helpc_eg_uninitialized_zval() {
            let ce = *((obj as *const u8).add(HELPC_OBJ_CE_OFFSET)
                as *const *const u8);
            helpc_zval_set_type_info(result, IS_NULL as u32);
            let name =
                *((ce.add(HELPC_CE_NAME_OFFSET)) as *const *const zend_string);
            zend_error(
                HELPC_E_NOTICE,
                b"Indirect modification of overloaded element of %s has no effect\0"
                    .as_ptr() as *const c_char,
                helpc_zstr_val(name),
            );
        } else if !retval.is_null() && z_type_p(retval) != IS_UNDEF {
            if z_type_p(retval) != IS_REFERENCE {
                if result != retval {
                    helpc_zval_copy(result, retval);
                    retval = result;
                }
                if z_type_p(retval) != IS_OBJECT {
                    let ce = *((obj as *const u8).add(HELPC_OBJ_CE_OFFSET)
                        as *const *const u8);
                    let name = *((ce.add(HELPC_CE_NAME_OFFSET))
                        as *const *const zend_string);
                    zend_error(
                        HELPC_E_NOTICE,
                        b"Indirect modification of overloaded element of %s has no effect\0"
                            .as_ptr() as *const c_char,
                        helpc_zstr_val(name),
                    );
                }
            } else if helpc_z_refcount_p(retval) == 1 {
                helpc_zval_unref(retval);
            }
            if result != retval {
                helpc_zval_set_ptr_type(
                    result,
                    retval as *mut c_void,
                    IS_INDIRECT as u32,
                );
            }
        } else {
            // ZEND_ASSERT(EG(exception) &&
            // "read_dimension() returned NULL
            // without exception")
            debug_assert!(!helpc_eg_exception().is_null());
            helpc_zval_set_type_info(result, IS_UNDEF as u32);
        }
        if helpc_gc_delref(obj) == 0 {
            zend_objects_store_del(obj);
        }
    } else if z_type_p(object_ptr) == IS_STRING {
        if dim.is_null() {
            zend_throw_error(
                core::ptr::null_mut(),
                b"[] operator not supported for strings\0".as_ptr() as *const c_char,
            );
        } else {
            if z_type_p(dim) != IS_LONG {
                zend_check_string_offset(dim, BP_VAR_RW as c_int);
            }
            zend_wrong_string_offset_error();
        }
        helpc_zval_set_type_info(result, IS_UNDEF as u32);
    } else if z_type_p(object_ptr) == IS_FALSE {
        let mut arr = _zend_new_array_0();
        helpc_zval_set_ptr_type(object_ptr, arr as *mut c_void, IS_ARRAY_EX);
        helpc_gc_addref(arr as *mut c_void);
        zend_false_to_array_deprecated();
        if helpc_gc_delref(arr as *mut c_void) == 0 {
            zend_array_destroy(arr);
            helpc_zval_set_type_info(result, IS_NULL as u32);
            return;
        }
        helpc_separate_array(object_ptr);
        arr = (*object_ptr).value.ptr as *mut HashTable;
        let var: *mut zval;
        if !dim.is_null() {
            if type_ == BP_VAR_W as c_int {
                var = zend_jit_fetch_dim_w_helper(arr, dim);
            } else {
                debug_assert!(type_ == BP_VAR_RW as c_int);
                var = zend_jit_fetch_dim_rw_helper(arr, dim);
            }
        } else {
            var = zend_hash_next_index_insert_new(arr, helpc_eg_uninitialized_zval());
        }
        if !var.is_null() {
            helpc_zval_set_ptr_type(result, var as *mut c_void, IS_INDIRECT as u32);
        } else {
            helpc_zval_set_type_info(result, IS_UNDEF as u32);
        }
    } else {
        if type_ == BP_VAR_UNSET as c_int {
            zend_throw_error(
                core::ptr::null_mut(),
                b"Cannot unset offset in a non-array variable\0".as_ptr()
                    as *const c_char,
            );
            helpc_zval_set_type_info(result, IS_UNDEF as u32);
        } else {
            zend_throw_error(
                core::ptr::null_mut(),
                b"Cannot use a scalar value as an array\0".as_ptr() as *const c_char,
            );
            helpc_zval_set_type_info(result, IS_UNDEF as u32);
        }
    }
}

/// static void ZEND_FASTCALL
/// zend_jit_fetch_dim_obj_w_helper(zval *object_ptr,
/// zval *dim, zval *result)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_obj_w_helper(
    object_ptr: *mut zval,
    dim: *mut zval,
    result: *mut zval,
) {
    zend_jit_fetch_dim_obj_helper(object_ptr, dim, result, BP_VAR_W as c_int)
}

/// static void ZEND_FASTCALL
/// zend_jit_fetch_dim_obj_rw_helper(zval *object_ptr,
/// zval *dim, zval *result)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_dim_obj_rw_helper(
    object_ptr: *mut zval,
    dim: *mut zval,
    result: *mut zval,
) {
    zend_jit_fetch_dim_obj_helper(object_ptr, dim, result, BP_VAR_RW as c_int)
}
