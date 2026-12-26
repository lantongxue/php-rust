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
//! Round 603 appends helpers.c 1645-3498
//! (assign_dim/concat/isset/fetch_global/verify
//! slow/fetch_obj slow+dynamic families,
//! typed-ref and typed-prop assign/inc/dec,
//! invalid array/property helpers, array_free/
//! dup/add_arrays, assign_obj(_op), inc/dec obj
//! helpers, uninit_static_prop, free_trampoline,
//! exception_in_interrupt_handler, rope_end),
//! replacing the remaining 70 jit_deferred_abort!
//! stubs in the IR module; zend_jit_helpers.c is
//! then fully translated. JIT still degraded.

#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use ::core::ffi::{c_char, c_int, c_void};

use crate::ext_opcache_jit_zend_jit_ir::{
    executor_globals, func_fn_flags, func_scope, func_type, CG_ARENA_OFFSET, CG_MAP_PTR_BASE_OFFSET, CE_CE_FLAGS_OFFSET, CE_CONSTRUCTOR_OFFSET, CE_NAME_OFFSET, EG_CURRENT_EXECUTE_DATA_OFFSET, EG_EXCEPTION_OFFSET, EG_FUNCTION_TABLE_OFFSET, EG_OPLINE_BEFORE_EXCEPTION_OFFSET, EG_UNINITIALIZED_ZVAL_OFFSET, EG_VM_STACK_END_OFFSET, EG_VM_STACK_TOP_OFFSET, E_WARNING, EX_FUNC_OFFSET, EX_OPLINE_OFFSET, EX_RUN_TIME_CACHE_OFFSET, EX_THIS_NUM_ARGS_OFFSET, EX_THIS_OFFSET, EX_THIS_TYPE_INFO_OFFSET, HASH_FLAG_PACKED, HASH_TABLE_U_FLAGS_OFFSET, IS_CONST, IS_CV, IS_OBJECT, IS_REFERENCE, IS_STRING, IS_TMP_VAR, IS_UNDEF, IS_UNUSED, IS_VAR, OBJECT_CE_OFFSET, OP_ARRAY_CACHE_SIZE_OFFSET, OP_ARRAY_LAST_VAR_OFFSET, OP_ARRAY_NUM_ARGS_OFFSET, OP_ARRAY_RUN_TIME_CACHE_OFFSET, OP_ARRAY_T_OFFSET, OP_ARRAY_VARS_OFFSET, ZEND_ACC_CALL_VIA_TRAMPOLINE, ZEND_ACC_TRAIT, ZEND_CALL_ALLOCATED, ZEND_CALL_FRAME_SLOT, ZEND_CALL_HAS_THIS, ZEND_CALL_NESTED_FUNCTION, ZEND_REFERENCE_VAL_OFFSET, ZEND_USER_FUNCTION, HashTable, zend_class_entry, zend_execute_data, zend_function, zend_long, zend_op, zend_op_array, zend_string, zend_ulong, znode_op, zval, z_lval_p, z_type_p, BP_VAR_IS, BP_VAR_R, BP_VAR_RW, HASH_TABLE_AR_PACKED_OFFSET, HASH_TABLE_N_NUM_USED_OFFSET, IS_DOUBLE, IS_FALSE, IS_LONG, IS_NULL, IS_RESOURCE, IS_TRUE, ZEND_ASSIGN_DIM, ZEND_HANDLE_EXCEPTION, ZEND_ISSET_ISEMPTY_DIM_OBJ, ZEND_STRING_LEN_OFFSET, ZEND_STRING_VAL_OFFSET, zend_string_release, BP_VAR_UNSET, BP_VAR_W, IS_ARRAY_EX, IS_INDIRECT, IS_STRING_EX, IS_STR_INTERNED, ZEND_FETCH_DIM_UNSET, ZEND_OP_DATA, binary_op_type, zend_property_info, zend_type, IS_REFERENCE_EX, MAY_BE_ARRAY, MAY_BE_DOUBLE, ZEND_ACC_PPP_SET_MASK, ZEND_ACC_READONLY, ZEND_ASSIGN, ZEND_FETCH_DIM_WRITE, ZEND_FETCH_OBJ_FLAGS, ZEND_FETCH_REF, FUNC_FUNCTION_NAME_OFFSET, GC_INFO_MASK, GC_NOT_COLLECTABLE, SUCCESS, ZEND_ADD_ARRAY_ELEMENT, ZEND_ADD_ARRAY_UNPACK, ZEND_LONG_MAX, ZEND_LONG_MIN, ZEND_ROPE_ADD, ZEND_ROPE_INIT, zend_arg_info, EG_SYMBOL_TABLE_OFFSET, HASH_TABLE_AR_DATA_OFFSET, BUCKET_KEY_OFFSET, BUCKET_H_OFFSET, SIZEOF_BUCKET, _ZEND_TYPE_MASK,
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
/// if Z_REFCOUNTED_P (php_zend_type_core::value_is_nonzero(type_flags), the #if 1
/// form at zend_types.h:968) then Z_ADDREF_P, which
/// is GC_ADDREF(Z_COUNTED_P(pz)).
unsafe fn helpa_z_try_addref_p(pz: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*pz).u1.v.type_flags) {
        helpa_gc_addref(helpa_z_ptr_p(pz));
    }
}

/// zval_ptr_dtor_nogc (zend_variables.h:33-38).
unsafe fn helpa_zval_ptr_dtor_nogc(zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags) && helpa_gc_delref(helpa_z_ptr_p(zval_ptr)) == 0 {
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
    if php_zend_type_core::ptr_is_present(opline.is_null()) && (*opline).result_type & (IS_VAR | IS_TMP_VAR) != 0 {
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
    if php_zend_type_core::ptr_is_absent(func.is_null()) {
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
    let result: u32 = (php_zend_type_core::ptr_is_absent(func.is_null()) as u32) + 1;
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
    if php_zend_type_core::ptr_is_absent(func.is_null()) {
        func = zend_hash_find_known_hash(
            helpa_eg_read_ptr(EG_FUNCTION_TABLE_OFFSET) as *const HashTable,
            helpa_z_ptr_p(func_name.add(2)) as *const zend_string,
        );
        if php_zend_type_core::ptr_is_absent(func.is_null()) {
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
    if php_zend_type_core::ptr_is_absent(fbc.is_null()) {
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
    if php_zend_type_core::ptr_is_absent(fbc.is_null()) {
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
        if php_zend_type_core::ptr_is_absent(ce.is_null()) {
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
            php_zend_type_core::ptr_is_present(fbc.is_null())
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
        if php_zend_type_core::ptr_is_absent(fbc.is_null()) {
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
            && php_zend_type_core::flags_are_clear(scope_ce_flags, ZEND_ACC_TRAIT)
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
        if php_zend_type_core::ptr_is_absent(constructor.is_null()) {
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
            && php_zend_type_core::flags_any_set(func_fn_flags(constructor), ZEND_ACC_PRIVATE)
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
    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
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

    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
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
    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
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
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
            retval = zend_undefined_offset_write(ht, idx as zend_long);
        }
        return retval;
    }

    let mut retval = zend_hash_find(ht, str_);
    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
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
    if php_zend_type_core::flags_are_clear(helpa_gc_flags(ht as *const c_void), IS_ARRAY_IMMUTABLE) {
        helpa_gc_addref(ht as *mut c_void);
    }
    zend_error_unchecked(
        E_WARNING,
        b"Undefined variable $%S\0".as_ptr() as *const c_char,
        cv,
    );
    if php_zend_type_core::flags_are_clear(helpa_gc_flags(ht as *const c_void), IS_ARRAY_IMMUTABLE)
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
// bit (GC_FLAGS space, php_zend_type_core::value_is_zero(GC_FLAGS_SHIFT)).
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
    if php_zend_type_core::flags_are_clear(type_info, HELPB_GC_IMMUTABLE) {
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
    if php_zend_type_core::TypeInfo::new((*v).u1.type_info).type_flags() != 0 {
        if z_type_p(v) == IS_REFERENCE {
            v = helpb_z_refval_p(v);
            if php_zend_type_core::TypeInfo::new((*v).u1.type_info).type_flags() != 0 {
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
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags) && helpb_gc_delref((*zval_ptr).value.ptr) == 0 {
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
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_jit_undefined_op_helper(
                (*helpb_ex_opline(helpb_eg_current_execute_data())).op2.var,
            );
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            hval = helpb_zend_dval_to_lval_safe(helpb_z_dval_p(dim)) as zend_ulong;
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_use_resource_as_offset(dim);
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
            helpb_zval_set_type_info(result, IS_NULL as u32);
        } else {
            helpb_zval_copy_deref(result, retval);
        }
        zend_error(
            HELPB_E_DEPRECATED,
            c"Using null as an array offset is deprecated, use an empty string instead"
                .as_ptr(),
        );
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
            zend_error(E_WARNING, c"Undefined array key \"\"".as_ptr());
        }
        return;
    }

    // str_index:
    if goto == Goto::Str && !helpb_zend_handle_numeric(offset_key, &raw mut hval) {
        retval = zend_hash_find(ht, offset_key);
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_jit_undefined_op_helper(
                (*helpb_ex_opline(helpb_eg_current_execute_data())).op2.var,
            );
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            hval = helpb_zend_dval_to_lval_safe(helpb_z_dval_p(dim)) as zend_ulong;
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_use_resource_as_offset(dim);
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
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
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            zend_jit_undefined_op_helper(
                (*helpb_ex_opline(helpb_eg_current_execute_data())).op2.var,
            );
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            hval = helpb_zend_dval_to_lval_safe(helpb_z_dval_p(dim)) as zend_ulong;
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            zend_use_resource_as_offset(dim);
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
        if php_zend_type_core::ptr_is_present(retval.is_null()) {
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
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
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
            if php_zend_type_core::ptr_is_present(opline.is_null())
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            hval = helpb_zend_dval_to_lval_safe(helpb_z_dval_p(dim)) as zend_ulong;
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_use_resource_as_offset(dim);
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
        if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
        if php_zend_type_core::ptr_is_absent(retval.is_null()) {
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            hval = helpb_zend_dval_to_lval_safe(helpb_z_dval_p(dim)) as zend_ulong;
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE) {
                helpb_gc_addref(ht as *mut c_void);
            }
            execute_data = helpb_eg_current_execute_data();
            opline = helpb_ex_opline(execute_data);
            zend_use_resource_as_offset(dim);
            if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
        if php_zend_type_core::flags_are_clear(helpb_gc_flags(ht as *const c_void), HELPB_IS_ARRAY_IMMUTABLE)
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
/// asserts php_zend_type_core::value_is_positive(refcount) (debug only).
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
/// refcounted (type_flags php_zend_type_core::value_is_nonzero(byte)).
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
    if php_zend_type_core::flags_are_clear(helpc_gc_flags(s as *const c_void), IS_STR_INTERNED) {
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
    if php_zend_type_core::flags_are_clear(helpc_gc_flags(s as *const c_void), IS_STR_INTERNED) {
        helpc_gc_delref(s as *mut c_void);
    }
    ret
}

/// zend_string_efree(s) (zend_string.h:407-413),
/// static inline: efree(s) (asserts debug-only).
unsafe fn helpc_zend_string_efree(s: *mut zend_string) {
    debug_assert!(php_zend_type_core::flags_are_clear(helpc_gc_flags(s as *const c_void), IS_STR_INTERNED));
    debug_assert!(helpc_gc_refcount(s as *const c_void) <= 1);
    _efree(s as *mut c_void);
}

/// zend_string_release_ex(s, persistent=false)
/// (zend_string.h:424-437), static inline.
unsafe fn helpc_zend_string_release_ex(s: *mut zend_string, persistent: bool) {
    if php_zend_type_core::flags_are_clear(helpc_gc_flags(s as *const c_void), IS_STR_INTERNED) {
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
        if php_zend_type_core::value_is_negative(offset) {
            /* Handle negative offset */
            let real_offset = helpc_zstr_len(str_) as zend_long + offset;
            if php_zend_type_core::value_is_nonnegative(real_offset) {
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
        if php_zend_type_core::flags_are_clear(helpc_gc_flags(str_ as *const c_void), IS_STR_INTERNED) {
            helpc_gc_addref(str_ as *mut c_void);
        }
        offset = zend_check_string_offset(dim, BP_VAR_R as c_int);
        if php_zend_type_core::flags_are_clear(helpc_gc_flags(str_ as *const c_void), IS_STR_INTERNED)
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
                        if php_zend_type_core::flags_are_clear(helpc_gc_flags(str_ as *const c_void), IS_STR_INTERNED) {
                            helpc_gc_addref(str_ as *mut c_void);
                        }
                        zend_error(
                            E_WARNING,
                            b"Illegal string offset \"%s\"\0".as_ptr()
                                as *const c_char,
                            helpc_zstr_val(dim_str),
                        );
                        if php_zend_type_core::flags_are_clear(helpc_gc_flags(str_ as *const c_void), IS_STR_INTERNED)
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
                    if php_zend_type_core::flags_are_clear(helpc_gc_flags(str_ as *const c_void), IS_STR_INTERNED) {
                        helpc_gc_addref(str_ as *mut c_void);
                    }
                    zend_jit_undefined_op_helper((*helpc_eg_opline()).op2.var);
                    if php_zend_type_core::flags_are_clear(helpc_gc_flags(str_ as *const c_void), IS_STR_INTERNED)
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
        if php_zend_type_core::value_is_negative(offset) {
            /* Handle negative offset */
            let real_offset = helpc_zstr_len(str_) as zend_long + offset;
            if php_zend_type_core::value_is_nonnegative(real_offset) {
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
    if php_zend_type_core::ptr_is_present(retval.is_null()) {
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
    if php_zend_type_core::ptr_is_present(retval.is_null()) {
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
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                helpc_zval_set_type_info(result, IS_NULL as u32);
            }
            return;
        }
        if !helpc_eg_exception().is_null() {
            if php_zend_type_core::ptr_is_present(result.is_null()) {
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
        if php_zend_type_core::ptr_is_present(result.is_null()) {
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
            if php_zend_type_core::ptr_is_present(tmp.is_null()) {
                helpc_zend_string_release_ex(tmp, false);
            }
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                helpc_zval_set_type_info(result, IS_NULL as u32);
            }
            return;
        }
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                helpc_zval_set_type_info(result, IS_UNDEF as u32);
            }
            return;
        }

        string_len = helpc_zstr_len(tmp);
        // ZSTR_VAL(tmp)[0] even when php_zend_type_core::value_is_zero(string_len):
        // reads the NUL terminator, as upstream.
        c = *helpc_zstr_val(tmp) as u8;
        zend_string_release(tmp);
    } else {
        let value_str = (*value).value.ptr as *const zend_string;
        string_len = helpc_zstr_len(value_str);
        c = *helpc_zstr_val(value_str) as u8;
    }

    if php_zend_type_core::value_is_not_one(string_len) {
        if php_zend_type_core::value_is_zero(string_len) {
            /* Error on empty input string */
            zend_throw_error(
                core::ptr::null_mut(),
                b"Cannot assign an empty string to a string offset\0".as_ptr()
                    as *const c_char,
            );
            if php_zend_type_core::ptr_is_present(result.is_null()) {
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
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                helpc_zval_set_type_info(result, IS_NULL as u32);
            }
            return;
        }
        /* Illegal offset assignment */
        if !helpc_eg_exception().is_null() {
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                helpc_zval_set_type_info(result, IS_UNDEF as u32);
            }
            return;
        }
    }

    if php_zend_type_core::value_is_negative(offset) {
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

    if php_zend_type_core::ptr_is_present(result.is_null()) {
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
        if php_zend_type_core::ptr_is_present(dim.is_null()) && z_type_p(dim) == IS_UNDEF {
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
        } else if php_zend_type_core::ptr_is_present(retval.is_null()) && z_type_p(retval) != IS_UNDEF {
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
        if php_zend_type_core::ptr_is_absent(dim.is_null()) {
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
        if php_zend_type_core::ptr_is_present(dim.is_null()) {
            if type_ == BP_VAR_W as c_int {
                var = zend_jit_fetch_dim_w_helper(arr, dim);
            } else {
                debug_assert!(type_ == BP_VAR_RW as c_int);
                var = zend_jit_fetch_dim_rw_helper(arr, dim);
            }
        } else {
            var = zend_hash_next_index_insert_new(arr, helpc_eg_uninitialized_zval());
        }
        if php_zend_type_core::ptr_is_present(var.is_null()) {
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

// ===== part A (R603): zend_jit_helpers.c:1645-2256 =====
//
// zend_jit_assign_dim_fetch_w_helper,
// zend_jit_assign_dim_helper,
// zend_jit_assign_dim_op_helper,
// zend_jit_fast_assign_concat_helper,
// zend_jit_fast_concat_helper,
// zend_jit_fast_concat_tmp_helper,
// zend_jit_isset_dim_helper, zend_jit_free_call_frame,
// zend_jit_fetch_global_helper, zend_jit_verify_arg_slow,
// zend_jit_verify_return_slow, zend_jit_fetch_obj_r_slow,
// zend_jit_fetch_obj_r_dynamic, zend_jit_fetch_obj_is_slow,
// zend_jit_fetch_obj_is_dynamic, zend_jit_fetch_obj_r_slow_ex,
// zend_jit_fetch_obj_r_dynamic_ex,
// zend_jit_fetch_obj_is_slow_ex,
// zend_jit_fetch_obj_is_dynamic_ex (19 exported helpers).
//
// Spliced after the R602 parts (helpers.c:1-1644) in
// src/ext_opcache_jit_zend_jit_helpers.rs; this fragment
// assumes that module's header/imports and its merged
// extern block, plus the import additions listed in
// partA-notes.txt. Build shape: x86_64, non-ZTS,
// ZEND_VM_KIND=HYBRID, HAVE_GCC_GLOBAL_REGS=1,
// ZEND_DEBUG=0 (measured, see partA-notes.txt). There is
// no conditional compilation inside 1645-2256 itself.
//
// ABI: ZEND_FASTCALL is empty on x86_64
// (zend_portability.h, fastcall only on __i386__/MSVC),
// so every helper is a plain SysV extern "C" function
// with exactly its C signature; none takes
// execute_data/opline from the r14/r15 GCC global
// registers. The ones needing the current frame read
// EG(current_execute_data) and EX(opline) from memory,
// exactly as upstream. The landed IR call sites agree
// (arg counts checked in partA-notes.txt); no naked
// trampoline is needed. Each exported helper is
// #[no_mangle] with the upstream name, replacing the
// jit_deferred_abort! stub of the same name in the IR
// module (18 stubs; zend_jit_fetch_obj_is_slow_ex has
// neither a stub nor an IR call site yet).
//
// Same-module callees defined by the R602 parts (called
// unqualified; exact signatures already in the module):
//   zend_jit_fetch_dim_w_helper(ht: *mut HashTable,
//     dim: *mut zval) -> *mut zval (helpers.c:1017)
//   zend_jit_fetch_dim_rw_helper(ht: *mut HashTable,
//     dim: *mut zval) -> *mut zval (helpers.c:862)
//   zend_jit_undefined_op_helper(var: u32) -> c_int
//     (helpers.c:429; return ignored here)
//   zend_jit_undefined_op_helper_write(
//     ht: *mut HashTable, var: u32) -> c_int
//     (helpers.c:438)
//   zend_assign_to_string_offset(str_: *mut zval,
//     dim: *mut zval, value: *mut zval, result: *mut zval)
//     (helpers.c:1445, static upstream, pub here)
//   zend_check_string_offset(dim: *mut zval,
//     type_: c_int) -> zend_long (helpers.c:1168, static
//     upstream, pub here; return ignored here)
// Existing module externs reused: zend_throw_error,
// zend_false_to_array_deprecated, zend_array_destroy,
// zend_objects_store_del, zend_hash_next_index_insert_new,
// _zend_new_array_0, zend_array_dup, _emalloc, _efree,
// _efree_32, zend_hash_find_known_hash,
// zend_wrong_string_offset_error, zval_get_long_func,
// _is_numeric_string_ex, rc_dtor_func. Existing module
// types reused: zend_object, zend_reference (R602 part A
// opaque views).
//
// Import additions the integrator must add to the
// module header (all already pub in
// crate::ext_opcache_jit_zend_jit_ir; values/signatures
// and php-src basis in partA-notes.txt):
//   binary_op_type, zend_arg_info, zend_type,
//   _ZEND_TYPE_MASK, EG_SYMBOL_TABLE_OFFSET,
//   HASH_TABLE_AR_DATA_OFFSET, SIZEOF_BUCKET,
//   BUCKET_H_OFFSET, BUCKET_KEY_OFFSET,
//   ZEND_FETCH_OBJ_FLAGS, IS_REFERENCE_EX, SUCCESS.
// Everything else used below is already imported by the
// R602 header (executor_globals, EG_CURRENT_EXECUTE_DATA_
// OFFSET, EG_EXCEPTION_OFFSET, EG_OPLINE_BEFORE_EXCEPTION_
// OFFSET, EG_UNINITIALIZED_ZVAL_OFFSET, EG_VM_STACK_TOP_
// OFFSET, EG_VM_STACK_END_OFFSET, EX_FUNC_OFFSET,
// EX_OPLINE_OFFSET, EX_RUN_TIME_CACHE_OFFSET,
// EX_THIS_TYPE_INFO_OFFSET, HASH_TABLE_N_NUM_USED_OFFSET,
// IS_UNDEF, IS_NULL, IS_FALSE, IS_LONG, IS_STRING,
// IS_OBJECT, IS_REFERENCE, IS_INDIRECT, IS_CV,
// IS_STRING_EX, IS_ARRAY_EX, IS_STR_INTERNED, BP_VAR_R,
// BP_VAR_RW, BP_VAR_IS, ZEND_OP_DATA, ZEND_CALL_ALLOCATED,
// ZEND_STRING_LEN_OFFSET, ZEND_STRING_VAL_OFFSET,
// ZEND_REFERENCE_VAL_OFFSET, HashTable, zend_execute_data,
// zend_function, zend_long, zend_op, zend_op_array,
// zend_string, zend_ulong, znode_op, zval).






// ---- new constants (measured 2026-12-25 against the
// ---- php-src headers with a gcc offsetof/value probe;
// ---- HELP603A_ prefix avoids collisions with sibling
// ---- parts defining the same upstream names) ----

// offsetof(zend_object_handlers, read_property /
// read_dimension / write_dimension / has_dimension)
// (measured; sizeof handlers 208, zend_object_handlers.h
// struct order read_property, write_property,
// read_dimension, write_dimension, get_property_ptr_ptr,
// has_property, unset_property, has_dimension).
pub const HELP603A_HANDLERS_READ_PROPERTY_OFFSET: usize = 40;
pub const HELP603A_HANDLERS_READ_DIMENSION_OFFSET: usize = 56;
pub const HELP603A_HANDLERS_WRITE_DIMENSION_OFFSET: usize = 64;
pub const HELP603A_HANDLERS_HAS_DIMENSION_OFFSET: usize = 96;
// offsetof(zend_object, handlers / properties)
// (measured; ce is OBJECT_CE_OFFSET=16 in the IR module,
// zend_types.h:589-597).
pub const HELP603A_OBJ_HANDLERS_OFFSET: usize = 24;
pub const HELP603A_OBJ_PROPERTIES_OFFSET: usize = 32;
// offsetof(zend_executor_globals, vm_stack) (measured;
// the R602 part A copy is EG_VM_STACK_OFFSET in this
// module, zend_globals.h executor_globals layout).
pub const HELP603A_EG_VM_STACK_OFFSET: usize = 496;
// offsetof(zend_arg_info, type) (measured;
// zend_compile.h:498-502 name/type/default_value, so
// &arg_info->type is arg_info + 8 and its type_mask is
// at arg_info + 16).
pub const HELP603A_ARG_INFO_TYPE_OFFSET: usize = 8;
// offsetof(zend_type, type_mask) (measured;
// zend_types.h:131-138 ptr/type_mask).
pub const HELP603A_ZEND_TYPE_TYPE_MASK_OFFSET: usize = 8;
// offsetof(zend_reference, sources) (measured;
// zend_types.h zend_reference gc/val/sources, val is
// ZEND_REFERENCE_VAL_OFFSET=8, sizeof 32).
pub const HELP603A_REF_SOURCES_OFFSET: usize = 24;
pub const HELP603A_SIZEOF_ZEND_REFERENCE: usize = 32;
// GC_STRING (zend_types.h:833): IS_STRING |
// (GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT), shift 0,
// GC_NOT_COLLECTABLE=(1<<4).
pub const HELP603A_GC_STRING: u32 = IS_STRING as u32 | (1 << 4);
// GC_REFERENCE (zend_types.h:834): IS_REFERENCE |
// (GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT).
pub const HELP603A_GC_REFERENCE: u32 = IS_REFERENCE as u32 | (1 << 4);
// IS_STR_VALID_UTF8 (zend_types.h:865): (1<<9), a GC
// flag bit; ZSTR_COPYABLE_CONCAT_PROPERTIES is exactly
// this (zend_string.h:84).
pub const HELP603A_IS_STR_VALID_UTF8: u32 = 1 << 9;
// GC_FLAGS_MASK (zend_types.h:782).
pub const HELP603A_GC_FLAGS_MASK: u32 = 0x0000_03f0;
// ZSTR_MAX_LEN (zend_string.h:106-109):
// SIZE_MAX - ZSTR_MAX_OVERHEAD, where the overhead is
// ZEND_MM_ALIGNED_SIZE(_ZSTR_HEADER_SIZE + 1) =
// aligned(24 + 1) = 32 (measured).
pub const HELP603A_ZSTR_MAX_LEN: usize = usize::MAX - 32;
// ZEND_DYNAMIC_PROPERTY_OFFSET (zend_object_handlers.h:35):
// ((uintptr_t)(intptr_t)(-1)); as a stored cache word it
// is all-ones, as an intptr_t prop_offset it is -1.
pub const HELP603A_ZEND_DYNAMIC_PROPERTY_OFFSET: usize = usize::MAX;
// struct _zend_vm_stack (zend_execute.h:290-294):
// top@0, end@8, prev@16, sizeof 24 (measured).
// ZEND_VM_STACK_HEADER_SLOTS (zend_execute.h:300-304) =
// (24 + 16 - 1) / 16 = 2 zvals.
pub const HELP603A_VM_STACK_TOP_OFFSET: usize = 0;
pub const HELP603A_VM_STACK_END_OFFSET: usize = 8;
pub const HELP603A_VM_STACK_PREV_OFFSET: usize = 16;
pub const HELP603A_VM_STACK_HEADER_SLOTS: usize = 2;

// ---- new externs (real Zend symbols; integrator
// ---- merges into the module extern block and dedupes
// ---- against sibling parts, e.g. zval_ptr_dtor) ----

extern "C" {
    // _erealloc (zend_alloc.h:88); perealloc(ptr, size, 0)
    // is erealloc(ptr, size) (zend_alloc.h:217) and
    // erealloc is _erealloc with file/line args that are
    // empty in this build (zend_alloc.h:175).
    fn _erealloc(ptr: *mut c_void, size: usize) -> *mut c_void;
    // zend_hash_add_new (zend_hash.h:135).
    fn zend_hash_add_new(
        ht: *mut HashTable,
        key: *mut zend_string,
        p_data: *mut zval,
    ) -> *mut zval;
    // zend_string_equal_val (zend_string.h:443-446): on
    // __GNUC__ x86_64 this is a real exported function,
    // not the static-inline fallback at 449-452.
    fn zend_string_equal_val(s1: *const zend_string, s2: *const zend_string) -> bool;
    // zval_ptr_dtor (zend_variables.h:80).
    fn zval_ptr_dtor(zval_ptr: *mut zval);
    // zend_check_user_type_slow (zend_execute.h:111-112).
    fn zend_check_user_type_slow(
        type_: *const zend_type,
        arg: *mut zval,
        ref_: *const zend_reference,
        is_return_type: bool,
    ) -> bool;
    // zend_verify_arg_error (zend_execute.h:104-105).
    fn zend_verify_arg_error(
        zf: *const zend_function,
        arg_info: *const zend_arg_info,
        arg_num: u32,
        value: *const zval,
    );
    // zend_verify_return_error (zend_execute.h:106-107).
    fn zend_verify_return_error(zf: *const zend_function, value: *const zval);
}

// ---- raw field access at measured offsets ----
// (help603a_ prefix so nothing collides with a sibling
// part's helper of the same shape in this module.)

/// EG(field) pointer read off executor_globals.
unsafe fn help603a_eg_ptr(offset: usize) -> *mut c_void {
    *((&raw const executor_globals as *const u8).add(offset) as *const *mut c_void)
}

/// EG(current_execute_data).
unsafe fn help603a_eg_current_execute_data() -> *mut zend_execute_data {
    help603a_eg_ptr(EG_CURRENT_EXECUTE_DATA_OFFSET) as *mut zend_execute_data
}

/// EG(exception) != NULL.
unsafe fn help603a_eg_exception() -> bool {
    !help603a_eg_ptr(EG_EXCEPTION_OFFSET).is_null()
}

/// &EG(uninitialized_zval).
unsafe fn help603a_eg_uninitialized_zval() -> *mut zval {
    (&raw mut executor_globals as *mut u8).add(EG_UNINITIALIZED_ZVAL_OFFSET)
        as *mut zval
}

/// &EG(symbol_table) (symbol_table is an embedded
/// HashTable, not a pointer).
unsafe fn help603a_eg_symbol_table() -> *mut HashTable {
    (&raw mut executor_globals as *mut u8).add(EG_SYMBOL_TABLE_OFFSET) as *mut HashTable
}

/// EX(opline) read.
unsafe fn help603a_ex_opline(execute_data: *mut zend_execute_data) -> *const zend_op {
    *((execute_data as *const u8).add(EX_OPLINE_OFFSET) as *const *const zend_op)
}

/// EX_VAR(n) (zend_compile.h:735): (zval*)((char*)ex
/// + n); n is a byte offset into the frame.
unsafe fn help603a_ex_var(execute_data: *mut zend_execute_data, n: u32) -> *mut zval {
    (execute_data as *mut u8).add(n as usize) as *mut zval
}

/// RT_CONSTANT(opline, node) (zend_compile.h:820,
/// non-abs form): (zval*)((char*)opline +
/// (int32_t)node.constant).
unsafe fn help603a_rt_constant(opline: *const zend_op, node: znode_op) -> *mut zval {
    (opline as *const u8).offset(node.constant as i32 as isize) as *mut zval
}

/// CACHE_ADDR(num) (zend_execute.h:524-525):
/// (void**)((char*)EX(run_time_cache) + num); num is a
/// byte offset. EX(run_time_cache) is re-read here, at
/// the point upstream evaluates the macro.
unsafe fn help603a_cache_addr(
    execute_data: *mut zend_execute_data,
    num: u32,
) -> *mut *mut c_void {
    let rtc = *((execute_data as *const u8).add(EX_RUN_TIME_CACHE_OFFSET)
        as *const *mut u8);
    rtc.add(num as usize) as *mut *mut c_void
}

/// Z_TYPE_P(zv) (zend_types.h:682,693).
unsafe fn help603a_z_type_p(zv: *const zval) -> u8 {
    (*zv).u1.v.type_
}

/// Z_PTR_P(zv) and friends (Z_OBJ_P / Z_STR_P / Z_ARR_P
/// / Z_REF_P / Z_INDIRECT_P are all the value word cast,
/// zend_types.h:1026-1094).
unsafe fn help603a_z_ptr_p(zv: *const zval) -> *mut c_void {
    (*zv).value.ptr
}

/// Z_REFCOUNTED_P(z): the #if 1 form, type_flags != 0
/// (zend_types.h:965-972).
unsafe fn help603a_z_refcounted_p(zv: *const zval) -> bool {
    php_zend_type_core::value_is_nonzero((*zv).u1.v.type_flags)
}

/// Z_ISREF_P(zv): Z_TYPE_P(zv) == IS_REFERENCE
/// (zend_types.h:1008).
unsafe fn help603a_z_isref_p(zv: *const zval) -> bool {
    help603a_z_type_p(zv) == IS_REFERENCE
}

/// Z_REFVAL_P(zv): &Z_REF_P(zv)->val (val@8).
unsafe fn help603a_z_refval_p(zv: *const zval) -> *mut zval {
    (help603a_z_ptr_p(zv) as *mut u8).add(ZEND_REFERENCE_VAL_OFFSET) as *mut zval
}

/// ZVAL_DEREF(z) (zend_types.h:1518-1522): the local
/// pointer is replaced by the reference's val; the
/// reference itself is not touched.
unsafe fn help603a_zval_deref(zv: *mut zval) -> *mut zval {
    if help603a_z_isref_p(zv) {
        help603a_z_refval_p(zv)
    } else {
        zv
    }
}

/// ZSTR_LEN(s) / ZSTR_VAL(s) / ZSTR_H(s)
/// (zend_string.h:70-72; len@16, val@24, h@8 measured).
unsafe fn help603a_zstr_len(s: *const zend_string) -> usize {
    *((s as *const u8).add(ZEND_STRING_LEN_OFFSET) as *const usize)
}
unsafe fn help603a_zstr_val(s: *const zend_string) -> *const c_char {
    (s as *const u8).add(ZEND_STRING_VAL_OFFSET) as *const c_char
}
unsafe fn help603a_zstr_val_mut(s: *mut zend_string) -> *mut c_char {
    (s as *mut u8).add(ZEND_STRING_VAL_OFFSET) as *mut c_char
}
unsafe fn help603a_zstr_h(s: *const zend_string) -> zend_ulong {
    *((s as *const u8).add(8) as *const zend_ulong)
}

/// Z_STRLEN_P(zv) / Z_STRVAL_P(zv): through Z_STR_P(zv).
unsafe fn help603a_z_strlen_p(zv: *const zval) -> usize {
    help603a_zstr_len(help603a_z_ptr_p(zv) as *const zend_string)
}
unsafe fn help603a_z_strval_p(zv: *const zval) -> *const c_char {
    help603a_zstr_val(help603a_z_ptr_p(zv) as *const zend_string)
}

/// GC_ADDREF(p) / GC_DELREF(p) / GC_REFCOUNT(p)
/// (zend_types.h:740-743,1373-1405): refcount is the
/// first u32 of the gc header. Wrapping arithmetic
/// mirrors the C uint32_t; the debug_assert mirrors
/// the upstream debug-only assert in GC_DELREF.
unsafe fn help603a_gc_addref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    *refcount = (*refcount).wrapping_add(1);
    *refcount
}
unsafe fn help603a_gc_delref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    debug_assert!(*refcount > 0);
    *refcount = (*refcount).wrapping_sub(1);
    *refcount
}
unsafe fn help603a_gc_refcount(p: *const c_void) -> u32 {
    *(p as *const u32)
}

/// GC_FLAGS(p) (zend_types.h:801): type_info@4 masked
/// with GC_FLAGS_MASK (php_zend_type_core::value_is_zero(GC_FLAGS_SHIFT)).
unsafe fn help603a_gc_flags(p: *const c_void) -> u32 {
    *((p as *const u8).add(4) as *const u32) & HELP603A_GC_FLAGS_MASK
}

/// GC_ADD_FLAGS(p, flags) (zend_types.h:804-806):
/// GC_TYPE_INFO(p) |= flags << GC_FLAGS_SHIFT (shift 0).
unsafe fn help603a_gc_add_flags(p: *mut c_void, flags: u32) {
    let type_info = (p as *mut u8).add(4) as *mut u32;
    *type_info |= flags;
}

/// ZVAL_UNDEF(z) / ZVAL_NULL(z): type_info = type, the
/// value word is left untouched (zend_types.h:1099-1106
/// and the ZVAL_NULL form beside it).
unsafe fn help603a_zval_set_type_info(z: *mut zval, type_info: u32) {
    (*z).u1.type_info = type_info;
}

/// ZVAL_NEW_STR(z, s) / ZVAL_ARR(z, a): value.ptr +
/// type_info stores (zend_types.h:1149-1175).
unsafe fn help603a_zval_set_ptr_type(z: *mut zval, ptr: *mut c_void, type_info: u32) {
    (*z).value.ptr = ptr;
    (*z).u1.type_info = type_info;
}

/// ZVAL_COPY_VALUE(z, v) (zend_types.h:1459-1470,
/// SIZEOF_SIZE_T==8 form): value word + type_info; u2
/// is not copied. Both words are loaded before either
/// store, as upstream.
unsafe fn help603a_zval_copy_value(z: *mut zval, v: *const zval) {
    let gc = (*v).value.ptr;
    let t = (*v).u1.type_info;
    (*z).value.ptr = gc;
    (*z).u1.type_info = t;
}

/// ZVAL_COPY(z, v) (zend_types.h:1468-1480): copy
/// value, then GC_ADDREF if the copied type_info is
/// refcounted (type_flags php_zend_type_core::value_is_nonzero(byte)).
unsafe fn help603a_zval_copy(z: *mut zval, v: *const zval) {
    let gc = (*v).value.ptr;
    let t = (*v).u1.type_info;
    (*z).value.ptr = gc;
    (*z).u1.type_info = t;
    if (t >> 8) as u8 != 0 {
        help603a_gc_addref(gc);
    }
}

/// ZVAL_COPY_DEREF(z, v) (zend_types.h:1552-1570).
unsafe fn help603a_zval_copy_deref(z: *mut zval, v: *const zval) {
    let mut v = v;
    if help603a_z_refcounted_p(v) {
        if help603a_z_isref_p(v) {
            v = help603a_z_refval_p(v);
            if help603a_z_refcounted_p(v) {
                help603a_gc_addref(help603a_z_ptr_p(v));
            }
        } else {
            help603a_gc_addref(help603a_z_ptr_p(v));
        }
    }
    help603a_zval_copy_value(z, v);
}

/// zval_ptr_dtor_nogc (zend_variables.h:33-38).
unsafe fn help603a_zval_ptr_dtor_nogc(zval_ptr: *mut zval) {
    if help603a_z_refcounted_p(zval_ptr)
        && help603a_gc_delref(help603a_z_ptr_p(zval_ptr)) == 0
    {
        rc_dtor_func(help603a_z_ptr_p(zval_ptr));
    }
}

/// SEPARATE_ARRAY(zv) (zend_types.h:1580-1591):
/// GC_TRY_DELREF is delref unless GC_IMMUTABLE
/// (IS_STR_INTERNED bit, 1<<6) is set in GC_FLAGS.
unsafe fn help603a_separate_array(zv: *mut zval) {
    let arr = help603a_z_ptr_p(zv) as *mut HashTable;
    if help603a_gc_refcount(arr as *const c_void) > 1 {
        let dup = zend_array_dup(arr);
        help603a_zval_set_ptr_type(zv, dup as *mut c_void, IS_ARRAY_EX);
        if php_zend_type_core::flags_are_clear(help603a_gc_flags(arr as *const c_void), IS_STR_INTERNED) {
            help603a_gc_delref(arr as *mut c_void);
        }
    }
}

/// zend_string_forget_hash_val (zend_string.h:136-140),
/// static inline: h = 0, clear IS_STR_VALID_UTF8.
unsafe fn help603a_zend_string_forget_hash_val(s: *mut zend_string) {
    *((s as *mut u8).add(8) as *mut zend_ulong) = 0;
    let type_info = (s as *mut u8).add(4) as *mut u32;
    *type_info &= !HELP603A_IS_STR_VALID_UTF8;
}

/// zend_string_alloc(len, persistent=false)
/// (zend_string.h:166-184 via zend_string_falloc):
/// _emalloc of ZEND_MM_ALIGNED_SIZE(_ZSTR_STRUCT_SIZE
/// (len)) = aligned(24 + len + 1), refcount 1,
/// GC_TYPE_INFO = GC_STRING, h = 0, len = len. The
/// aligned size wraps exactly as the C size_t
/// arithmetic does; callers check overflow first.
unsafe fn help603a_zend_string_alloc(len: usize) -> *mut zend_string {
    let size = (ZEND_STRING_VAL_OFFSET
        .wrapping_add(len)
        .wrapping_add(1)
        .wrapping_add(7))
        & !7usize;
    let ret = _emalloc(size) as *mut zend_string;
    *(ret as *mut u32) = 1;
    *((ret as *mut u8).add(4) as *mut u32) = HELP603A_GC_STRING;
    *((ret as *mut u8).add(8) as *mut zend_ulong) = 0;
    *((ret as *mut u8).add(ZEND_STRING_LEN_OFFSET) as *mut usize) = len;
    ret
}

/// zend_string_equal_content (zend_string.h:455-458),
/// static inline: lengths equal first (short-circuit),
/// then the exported zend_string_equal_val.
unsafe fn help603a_zend_string_equal_content(
    s1: *const zend_string,
    s2: *const zend_string,
) -> bool {
    help603a_zstr_len(s1) == help603a_zstr_len(s2) && zend_string_equal_val(s1, s2)
}

/// zend_unwrap_reference(op) (zend_operators.h:1015-1022),
/// static inline. ZVAL_UNREF (zend_types.h:1543-1550)
/// copies the reference's val over op and frees the
/// reference with efree_size(ref, sizeof(zend_reference)
/// = 32), which is _efree_32 in this build (R602 part A
/// precedent); the shared arm is Z_DELREF_P(op) then
/// ZVAL_COPY(op, Z_REFVAL_P(op)) -- note the copy reads
/// the refval after the delref, exactly as upstream.
unsafe fn help603a_zend_unwrap_reference(op: *mut zval) {
    if help603a_gc_refcount(help603a_z_ptr_p(op)) == 1 {
        debug_assert!(help603a_z_isref_p(op));
        let ref_ = help603a_z_ptr_p(op);
        help603a_zval_copy_value(op, help603a_z_refval_p(op));
        _efree_32(ref_);
    } else {
        help603a_gc_delref(help603a_z_ptr_p(op));
        let refval = help603a_z_refval_p(op);
        help603a_zval_copy(op, refval);
    }
}

/// is_numeric_string(str, length, NULL, NULL, false)
/// (zend_operators.h:176-188), static inline chain: a
/// first byte > '9' short-circuits to 0 without calling
/// _is_numeric_string_ex. The comparison is on C char,
/// which is signed on x86_64 gcc, so bytes >= 0x80 do
/// NOT short-circuit; the empty-string case reads
/// str[0] (the NUL), exactly as upstream.
unsafe fn help603a_is_numeric_string(str_: *const c_char, length: usize) -> u8 {
    if *str_ > b'9' as c_char {
        return 0;
    }
    _is_numeric_string_ex(
        str_,
        length,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
        false,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
    )
}

/// zval_get_long_ex(op, is_strict=true)
/// (zend_operators.h:335-337), static inline.
unsafe fn help603a_zval_get_long_ex_strict(op: *const zval) -> zend_long {
    if help603a_z_type_p(op) == IS_LONG {
        (*op).value.lval
    } else {
        zval_get_long_func(op, true)
    }
}

/// HashTable arData / nNumUsed reads (arData@16,
/// nNumUsed@24, both measured; zend_types.h:409-439).
unsafe fn help603a_ht_ar_data(ht: *const HashTable) -> *mut u8 {
    *((ht as *const u8).add(HASH_TABLE_AR_DATA_OFFSET) as *const *mut u8)
}
unsafe fn help603a_ht_n_num_used(ht: *const HashTable) -> u32 {
    *((ht as *const u8).add(HASH_TABLE_N_NUM_USED_OFFSET) as *const u32)
}

/// The cached-Bucket key test shared verbatim by
/// fetch_global and the fetch_obj_*_dynamic helpers:
/// p->key == name || (p->h == ZSTR_H(name) &&
/// p->key != NULL && zend_string_equal_content(p->key,
/// name)), with upstream short-circuit order (Bucket
/// val@0, h@16, key@24, sizeof 32, measured).
unsafe fn help603a_bucket_key_matches(p: *const u8, name: *const zend_string) -> bool {
    let key = *((p).add(BUCKET_KEY_OFFSET) as *const *mut zend_string);
    if key as *const zend_string == name {
        return true;
    }
    let h = *((p).add(BUCKET_H_OFFSET) as *const zend_ulong);
    h == help603a_zstr_h(name)
        && php_zend_type_core::ptr_is_present(key.is_null())
        && help603a_zend_string_equal_content(key, name)
}

// Object handler call shapes (zend_object_handlers.h:
// 84-126 typedefs; handlers@24 in zend_object).
type Help603aReadProperty = unsafe extern "C" fn(
    obj: *mut zend_object,
    member: *mut zend_string,
    type_: c_int,
    cache_slot: *mut *mut c_void,
    rv: *mut zval,
) -> *mut zval;
type Help603aReadDimension = unsafe extern "C" fn(
    obj: *mut zend_object,
    offset: *mut zval,
    type_: c_int,
    rv: *mut zval,
) -> *mut zval;
type Help603aWriteDimension =
    unsafe extern "C" fn(obj: *mut zend_object, offset: *mut zval, value: *mut zval);
type Help603aHasDimension =
    unsafe extern "C" fn(
        obj: *mut zend_object,
        member: *mut zval,
        check_empty: c_int,
    ) -> c_int;

unsafe fn help603a_handlers(obj: *const zend_object) -> *const u8 {
    *((obj as *const u8).add(HELP603A_OBJ_HANDLERS_OFFSET) as *const *const u8)
}

/// obj->handlers->read_property(obj, name, type,
/// cache_slot, rv).
unsafe fn help603a_read_property(
    obj: *mut zend_object,
    name: *mut zend_string,
    type_: c_int,
    cache_slot: *mut *mut c_void,
    rv: *mut zval,
) -> *mut zval {
    let func = *(help603a_handlers(obj).add(HELP603A_HANDLERS_READ_PROPERTY_OFFSET)
        as *const Help603aReadProperty);
    func(obj, name, type_, cache_slot, rv)
}

/// obj->handlers->read_dimension(obj, dim, type, rv).
unsafe fn help603a_read_dimension(
    obj: *mut zend_object,
    dim: *mut zval,
    type_: c_int,
    rv: *mut zval,
) -> *mut zval {
    let func = *(help603a_handlers(obj).add(HELP603A_HANDLERS_READ_DIMENSION_OFFSET)
        as *const Help603aReadDimension);
    func(obj, dim, type_, rv)
}

/// obj->handlers->write_dimension(obj, dim, value).
unsafe fn help603a_write_dimension(
    obj: *mut zend_object,
    dim: *mut zval,
    value: *mut zval,
) {
    let func = *(help603a_handlers(obj).add(HELP603A_HANDLERS_WRITE_DIMENSION_OFFSET)
        as *const Help603aWriteDimension);
    func(obj, dim, value)
}

/// obj->handlers->has_dimension(obj, offset, check_empty).
unsafe fn help603a_has_dimension(
    obj: *mut zend_object,
    offset: *mut zval,
    check_empty: c_int,
) -> c_int {
    let func = *(help603a_handlers(obj).add(HELP603A_HANDLERS_HAS_DIMENSION_OFFSET)
        as *const Help603aHasDimension);
    func(obj, offset, check_empty)
}

/// zobj->properties (properties@32, measured), re-read
/// at each use exactly where upstream dereferences it.
unsafe fn help603a_obj_properties(zobj: *const zend_object) -> *mut HashTable {
    *((zobj as *const u8).add(HELP603A_OBJ_PROPERTIES_OFFSET) as *const *mut HashTable)
}

// ============================================================
// zend_jit_assign_dim_fetch_w_helper (1645-1657)
// ============================================================

/// static zval* ZEND_FASTCALL
/// zend_jit_assign_dim_fetch_w_helper(zend_array *ht,
/// zval *dim)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_dim_fetch_w_helper(
    ht: *mut HashTable,
    dim: *mut zval,
) -> *mut zval {
    let retval = zend_jit_fetch_dim_w_helper(ht, dim);

    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
        let execute_data = help603a_eg_current_execute_data();
        // Throwing replaces EX(opline) with
        // HANDLE_EXCEPTION, so the opline that carries
        // the OP_DATA is EG(opline_before_exception)
        // when an exception is pending.
        let opline = if help603a_eg_exception() {
            help603a_eg_ptr(EG_OPLINE_BEFORE_EXCEPTION_OFFSET) as *const zend_op
        } else {
            help603a_ex_opline(execute_data)
        };

        help603a_zval_ptr_dtor_nogc(help603a_ex_var(
            execute_data,
            (*opline.add(1)).op1.var,
        ));
    }
    retval
}

// ============================================================
// zend_jit_assign_dim_helper (1659-1755)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_assign_dim_helper(zval *object_ptr,
/// zval *dim, zval *value, zval *result)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_dim_helper(
    object_ptr: *mut zval,
    mut dim: *mut zval,
    mut value: *mut zval,
    result: *mut zval,
) {
    if help603a_z_type_p(object_ptr) == IS_OBJECT {
        let obj = help603a_z_ptr_p(object_ptr) as *mut zend_object;

        help603a_gc_addref(obj as *mut c_void);
        if php_zend_type_core::ptr_is_present(dim.is_null()) && help603a_z_type_p(dim) == IS_UNDEF {
            let opline = help603a_ex_opline(help603a_eg_current_execute_data());
            zend_jit_undefined_op_helper((*opline).op2.var);
            dim = help603a_eg_uninitialized_zval();
        }

        if help603a_z_type_p(value) == IS_UNDEF {
            let op_data =
                help603a_ex_opline(help603a_eg_current_execute_data()).add(1);
            debug_assert!(
                (*op_data).opcode == ZEND_OP_DATA && (*op_data).op1_type == IS_CV
            );
            zend_jit_undefined_op_helper((*op_data).op1.var);
            value = help603a_eg_uninitialized_zval();
        } else {
            value = help603a_zval_deref(value);
        }

        help603a_write_dimension(obj, dim, value);
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            if !help603a_eg_exception() {
                help603a_zval_copy(result, value);
            } else {
                help603a_zval_set_type_info(result, IS_UNDEF as u32);
            }
        }
        if help603a_gc_delref(obj as *mut c_void) == 0 {
            zend_objects_store_del(obj as *mut c_void);
        }
        return;
    } else if help603a_z_type_p(object_ptr) == IS_STRING && php_zend_type_core::ptr_is_present(dim.is_null()) {
        zend_assign_to_string_offset(object_ptr, dim, value, result);
        return;
    }

    if help603a_z_type_p(object_ptr) == IS_STRING {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"[] operator not supported for strings\0".as_ptr() as *const c_char,
        );
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            help603a_zval_set_type_info(result, IS_UNDEF as u32);
        }
    } else if help603a_z_type_p(object_ptr) == IS_FALSE {
        // zend_new_array(0) is _zend_new_array_0() in
        // this build (zend_hash.h:347-354, non-debug
        // constant-size form).
        let mut arr = _zend_new_array_0();
        help603a_zval_set_ptr_type(object_ptr, arr as *mut c_void, IS_ARRAY_EX);
        help603a_gc_addref(arr as *mut c_void);
        zend_false_to_array_deprecated();
        if help603a_gc_delref(arr as *mut c_void) == 0 {
            zend_array_destroy(arr);
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                help603a_zval_set_type_info(result, IS_NULL as u32);
            }
            return;
        }
        help603a_separate_array(object_ptr);
        arr = help603a_z_ptr_p(object_ptr) as *mut HashTable;
        let var = if php_zend_type_core::ptr_is_present(dim.is_null()) {
            zend_jit_fetch_dim_w_helper(arr, dim)
        } else {
            zend_hash_next_index_insert_new(arr, help603a_eg_uninitialized_zval())
        };
        if php_zend_type_core::ptr_is_absent(var.is_null()) {
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                help603a_zval_set_type_info(result, IS_UNDEF as u32);
            }
            return;
        }

        if help603a_z_type_p(value) == IS_UNDEF {
            // EX(opline) no longer points to ASSIGN_DIM
            // after a throw; the VM skips the warning too.
            if !help603a_eg_exception() {
                let op_data =
                    help603a_ex_opline(help603a_eg_current_execute_data()).add(1);
                debug_assert!(
                    (*op_data).opcode == ZEND_OP_DATA
                        && (*op_data).op1_type == IS_CV
                );
                if zend_jit_undefined_op_helper_write(arr, (*op_data).op1.var) == 0
                {
                    if php_zend_type_core::ptr_is_present(result.is_null()) {
                        if help603a_eg_exception() {
                            help603a_zval_set_type_info(result, IS_UNDEF as u32);
                        } else {
                            help603a_zval_set_type_info(result, IS_NULL as u32);
                        }
                    }
                    return;
                }
            }
            value = help603a_eg_uninitialized_zval();
        }

        help603a_zval_copy_deref(var, value);
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            help603a_zval_copy(result, var);
        }
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot use a scalar value as an array\0".as_ptr() as *const c_char,
        );
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            help603a_zval_set_type_info(result, IS_UNDEF as u32);
        }
    }
}

// ============================================================
// zend_jit_assign_dim_op_helper (1757-1821)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_assign_dim_op_helper(zval *container,
/// zval *dim, zval *value, binary_op_type binary_op)
/// binary_op is called unconditionally on the paths
/// that reach it; a NULL binary_op is a null call
/// upstream (UB), here it panics on unwrap instead of
/// segfaulting -- callers always pass a real operator.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_dim_op_helper(
    container: *mut zval,
    mut dim: *mut zval,
    value: *mut zval,
    binary_op: binary_op_type,
) {
    if help603a_z_type_p(container) == IS_OBJECT {
        let obj = help603a_z_ptr_p(container) as *mut zend_object;
        // zval rv, res; -- uninitialized stack slots
        // upstream; only their addresses are passed out
        // and (for res) dtor'd, never read as Rust values.
        let mut rv = ::core::mem::MaybeUninit::<zval>::uninit();
        let mut res = ::core::mem::MaybeUninit::<zval>::uninit();

        help603a_gc_addref(obj as *mut c_void);
        if php_zend_type_core::ptr_is_present(dim.is_null()) && help603a_z_type_p(dim) == IS_UNDEF {
            let opline = help603a_ex_opline(help603a_eg_current_execute_data());
            zend_jit_undefined_op_helper((*opline).op2.var);
            dim = help603a_eg_uninitialized_zval();
        }

        let z = help603a_read_dimension(
            obj,
            dim,
            BP_VAR_R as c_int,
            rv.as_mut_ptr(),
        );
        if php_zend_type_core::ptr_is_present(z.is_null()) {
            let operand = if help603a_z_isref_p(z) {
                help603a_z_refval_p(z)
            } else {
                z
            };
            if binary_op.unwrap()(res.as_mut_ptr(), operand, value) == SUCCESS {
                help603a_write_dimension(obj, dim, res.as_mut_ptr());
            }
            if z == rv.as_mut_ptr() {
                zval_ptr_dtor(rv.as_mut_ptr());
            }
            // Dtor'd even when binary_op failed, exactly
            // as upstream (res then holds whatever the
            // operator left in it).
            zval_ptr_dtor(res.as_mut_ptr());
        } else {
            // Exception is thrown in this case. Note:
            // upstream delrefs without the store_del
            // check on this path; kept verbatim.
            help603a_gc_delref(obj as *mut c_void);
            return;
        }
        if help603a_gc_delref(obj as *mut c_void) == 0 {
            zend_objects_store_del(obj as *mut c_void);
            //???   if (retval) {
            //???       ZVAL_NULL(retval);
            //???   }
            // (commented out upstream; no retval here)
        }
    } else if help603a_z_type_p(container) == IS_STRING {
        if php_zend_type_core::ptr_is_absent(dim.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"[] operator not supported for strings\0".as_ptr()
                    as *const c_char,
            );
        } else {
            if help603a_z_type_p(dim) != IS_LONG {
                zend_check_string_offset(dim, BP_VAR_RW as c_int);
            }
            zend_wrong_string_offset_error();
        }
    } else if help603a_z_type_p(container) == IS_FALSE {
        let mut arr = _zend_new_array_0();
        help603a_zval_set_ptr_type(container, arr as *mut c_void, IS_ARRAY_EX);
        help603a_gc_addref(arr as *mut c_void);
        zend_false_to_array_deprecated();
        if help603a_gc_delref(arr as *mut c_void) == 0 {
            zend_array_destroy(arr);
            return;
        }
        help603a_separate_array(container);
        arr = help603a_z_ptr_p(container) as *mut HashTable;
        let var = if php_zend_type_core::ptr_is_present(dim.is_null()) {
            zend_jit_fetch_dim_rw_helper(arr, dim)
        } else {
            zend_hash_next_index_insert_new(arr, help603a_eg_uninitialized_zval())
        };
        if php_zend_type_core::ptr_is_present(var.is_null()) {
            binary_op.unwrap()(var, var, value);
        }
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot use a scalar value as an array\0".as_ptr() as *const c_char,
        );
    }
}

// ============================================================
// zend_jit_fast_assign_concat_helper (1823-1857)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_fast_assign_concat_helper(zval *op1,
/// zval *op2)
/// Length/flag reads happen before the overflow check,
/// and result_len wraps as C size_t does; the check
/// itself is op1_len > ZSTR_MAX_LEN - op2_len with
/// wrapping subtraction, exactly as written upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fast_assign_concat_helper(
    op1: *mut zval,
    op2: *mut zval,
) {
    let op1_len = help603a_z_strlen_p(op1);
    let op2_len = help603a_z_strlen_p(op2);
    let result_len = op1_len.wrapping_add(op2_len);
    let result_str: *mut zend_string;
    // ZSTR_GET_COPYABLE_CONCAT_PROPERTIES_BOTH
    // (zend_string.h:86): GC_FLAGS(s1) & GC_FLAGS(s2) &
    // IS_STR_VALID_UTF8.
    let flags = help603a_gc_flags(help603a_z_ptr_p(op1))
        & help603a_gc_flags(help603a_z_ptr_p(op2))
        & HELP603A_IS_STR_VALID_UTF8;

    if op1_len > HELP603A_ZSTR_MAX_LEN.wrapping_sub(op2_len) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"String size overflow\0".as_ptr() as *const c_char,
        );
        return;
    }

    // do { ... } while(0) upstream; the break arm is
    // the realloc-in-place path.
    'alloc: {
        if help603a_z_refcounted_p(op1) {
            if help603a_gc_refcount(help603a_z_ptr_p(op1)) == 1 {
                // perealloc(Z_STR_P(op1),
                // ZEND_MM_ALIGNED_SIZE(_ZSTR_STRUCT_SIZE
                // (result_len)), 0)
                let size = (ZEND_STRING_VAL_OFFSET
                    .wrapping_add(result_len)
                    .wrapping_add(1)
                    .wrapping_add(7))
                    & !7usize;
                result_str =
                    _erealloc(help603a_z_ptr_p(op1), size) as *mut zend_string;
                *((result_str as *mut u8).add(ZEND_STRING_LEN_OFFSET)
                    as *mut usize) = result_len;
                help603a_zend_string_forget_hash_val(result_str);
                if help603a_z_ptr_p(op1) == help603a_z_ptr_p(op2) {
                    help603a_zval_set_ptr_type(
                        op2,
                        result_str as *mut c_void,
                        IS_STRING_EX,
                    );
                }
                break 'alloc;
            }
            help603a_gc_delref(help603a_z_ptr_p(op1));
        }
        result_str = help603a_zend_string_alloc(result_len);
        ::core::ptr::copy_nonoverlapping(
            help603a_z_strval_p(op1) as *const u8,
            help603a_zstr_val_mut(result_str) as *mut u8,
            op1_len,
        );
    }

    help603a_gc_add_flags(result_str as *mut c_void, flags);
    help603a_zval_set_ptr_type(op1, result_str as *mut c_void, IS_STRING_EX);
    // Z_STRVAL_P(op2) is read after ZVAL_NEW_STR(op1):
    // when op1 and op2 alias the same zval this reads
    // the new string, exactly as upstream.
    ::core::ptr::copy_nonoverlapping(
        help603a_z_strval_p(op2) as *const u8,
        (help603a_zstr_val_mut(result_str) as *mut u8).add(op1_len),
        op2_len,
    );
    *help603a_zstr_val_mut(result_str).add(result_len) = 0;
}

// ============================================================
// zend_jit_fast_concat_helper (1859-1880)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_fast_concat_helper(zval *result, zval *op1,
/// zval *op2)
/// On overflow upstream returns without touching
/// result; kept.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fast_concat_helper(
    result: *mut zval,
    op1: *mut zval,
    op2: *mut zval,
) {
    let op1_len = help603a_z_strlen_p(op1);
    let op2_len = help603a_z_strlen_p(op2);
    let result_len = op1_len.wrapping_add(op2_len);
    let flags = help603a_gc_flags(help603a_z_ptr_p(op1))
        & help603a_gc_flags(help603a_z_ptr_p(op2))
        & HELP603A_IS_STR_VALID_UTF8;

    if op1_len > HELP603A_ZSTR_MAX_LEN.wrapping_sub(op2_len) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"String size overflow\0".as_ptr() as *const c_char,
        );
        return;
    }

    let result_str = help603a_zend_string_alloc(result_len);
    help603a_gc_add_flags(result_str as *mut c_void, flags);
    ::core::ptr::copy_nonoverlapping(
        help603a_z_strval_p(op1) as *const u8,
        help603a_zstr_val_mut(result_str) as *mut u8,
        op1_len,
    );

    help603a_zval_set_ptr_type(result, result_str as *mut c_void, IS_STRING_EX);

    ::core::ptr::copy_nonoverlapping(
        help603a_z_strval_p(op2) as *const u8,
        (help603a_zstr_val_mut(result_str) as *mut u8).add(op1_len),
        op2_len,
    );
    *help603a_zstr_val_mut(result_str).add(result_len) = 0;
}

// ============================================================
// zend_jit_fast_concat_tmp_helper (1882-1916)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_fast_concat_tmp_helper(zval *result,
/// zval *op1, zval *op2)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fast_concat_tmp_helper(
    result: *mut zval,
    op1: *mut zval,
    op2: *mut zval,
) {
    let op1_str = help603a_z_ptr_p(op1) as *mut zend_string;
    let op1_len = help603a_zstr_len(op1_str);
    let op2_len = help603a_z_strlen_p(op2);
    let result_len = op1_len.wrapping_add(op2_len);
    let result_str: *mut zend_string;
    let flags = help603a_gc_flags(help603a_z_ptr_p(op1))
        & help603a_gc_flags(help603a_z_ptr_p(op2))
        & HELP603A_IS_STR_VALID_UTF8;

    if op1_len > HELP603A_ZSTR_MAX_LEN.wrapping_sub(op2_len) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"String size overflow\0".as_ptr() as *const c_char,
        );
        return;
    }

    'alloc: {
        // !ZSTR_IS_INTERNED(op1_str)
        if php_zend_type_core::flags_are_clear(help603a_gc_flags(op1_str as *const c_void), IS_STR_INTERNED) {
            if help603a_gc_refcount(op1_str as *const c_void) == 1 {
                // Z_STR_P(op1) = result_str =
                // perealloc(op1_str, aligned struct
                // size, 0); only the value word of op1
                // is stored, its type_info is untouched.
                let size = (ZEND_STRING_VAL_OFFSET
                    .wrapping_add(result_len)
                    .wrapping_add(1)
                    .wrapping_add(7))
                    & !7usize;
                result_str =
                    _erealloc(op1_str as *mut c_void, size) as *mut zend_string;
                (*op1).value.ptr = result_str as *mut c_void;
                *((result_str as *mut u8).add(ZEND_STRING_LEN_OFFSET)
                    as *mut usize) = result_len;
                help603a_zend_string_forget_hash_val(result_str);
                break 'alloc;
            }
            help603a_gc_delref(op1_str as *mut c_void);
        }
        result_str = help603a_zend_string_alloc(result_len);
        ::core::ptr::copy_nonoverlapping(
            help603a_zstr_val(op1_str) as *const u8,
            help603a_zstr_val_mut(result_str) as *mut u8,
            op1_len,
        );
    }

    help603a_gc_add_flags(result_str as *mut c_void, flags);
    help603a_zval_set_ptr_type(result, result_str as *mut c_void, IS_STRING_EX);

    ::core::ptr::copy_nonoverlapping(
        help603a_z_strval_p(op2) as *const u8,
        (help603a_zstr_val_mut(result_str) as *mut u8).add(op1_len),
        op2_len,
    );
    *help603a_zstr_val_mut(result_str).add(result_len) = 0;
}

// ============================================================
// zend_jit_isset_dim_helper (1918-1950)
// ============================================================

/// static int ZEND_FASTCALL
/// zend_jit_isset_dim_helper(zval *container,
/// zval *offset)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_isset_dim_helper(
    container: *mut zval,
    mut offset: *mut zval,
) -> c_int {
    if help603a_z_type_p(offset) == IS_UNDEF {
        zend_jit_undefined_op_helper(
            (*help603a_ex_opline(help603a_eg_current_execute_data()))
                .op2
                .var,
        );
        offset = help603a_eg_uninitialized_zval();
    }

    if help603a_z_type_p(container) == IS_OBJECT {
        return help603a_has_dimension(
            help603a_z_ptr_p(container) as *mut zend_object,
            offset,
            0,
        );
    } else if help603a_z_type_p(container) == IS_STRING {
        // string offsets
        let mut lval: zend_long;
        if help603a_z_type_p(offset) == IS_LONG {
            lval = (*offset).value.lval;
        } else {
            offset = help603a_zval_deref(offset);
            if help603a_z_type_p(offset) < IS_STRING
                || (help603a_z_type_p(offset) == IS_STRING
                    && IS_LONG
                        == help603a_is_numeric_string(
                            help603a_z_strval_p(offset),
                            help603a_z_strlen_p(offset),
                        ))
            {
                lval = help603a_zval_get_long_ex_strict(offset);
            } else {
                return 0;
            }
        }
        // isset_str_offset:
        if php_zend_type_core::value_is_negative(lval) {
            // Handle negative offset. The C addition is
            // zend_long + (zend_long)strlen; wrapping
            // mirrors it (overflow would be UB upstream
            // and needs a >9 exabyte string).
            lval = lval.wrapping_add(help603a_z_strlen_p(container) as zend_long);
        }
        if php_zend_type_core::value_is_nonnegative(lval) && (lval as usize) < help603a_z_strlen_p(container) {
            return 1;
        }
    }
    0
}

// ============================================================
// zend_jit_free_call_frame (1952-1955)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_free_call_frame(zend_execute_data *call)
/// Body is zend_vm_stack_free_call_frame(call)
/// (zend_execute.h:431-434), static inline, over
/// zend_vm_stack_free_call_frame_ex(call_info, call)
/// (zend_execute.h:411-429). ZEND_CALL_INFO(call) is
/// call->This.u1.type_info (zend_compile.h:666-667).
/// ZEND_ASSERT_VM_STACK_GLOBAL is empty in this build
/// (ZEND_DEBUG=0, zend_execute.h:316-323) and is not
/// reproduced; the call == ZEND_VM_STACK_ELEMENTS
/// assert becomes debug_assert!.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_free_call_frame(call: *mut zend_execute_data) {
    let call_info =
        *((call as *const u8).add(EX_THIS_TYPE_INFO_OFFSET) as *const u32);

    if php_zend_type_core::flags_any_set(call_info, ZEND_CALL_ALLOCATED) {
        let p = help603a_eg_ptr(HELP603A_EG_VM_STACK_OFFSET) as *mut u8;
        let prev = *((p).add(HELP603A_VM_STACK_PREV_OFFSET) as *const *mut u8);

        debug_assert!(
            call as *mut u8
                == p.add(HELP603A_VM_STACK_HEADER_SLOTS * 16)
        );
        // EG(vm_stack_top) = prev->top;
        // EG(vm_stack_end) = prev->end; EG(vm_stack) = prev;
        *((&raw mut executor_globals as *mut u8).add(EG_VM_STACK_TOP_OFFSET)
            as *mut *mut c_void) =
            *((prev).add(HELP603A_VM_STACK_TOP_OFFSET) as *const *mut c_void);
        *((&raw mut executor_globals as *mut u8).add(EG_VM_STACK_END_OFFSET)
            as *mut *mut c_void) =
            *((prev).add(HELP603A_VM_STACK_END_OFFSET) as *const *mut c_void);
        *((&raw mut executor_globals as *mut u8).add(HELP603A_EG_VM_STACK_OFFSET)
            as *mut *mut c_void) = prev as *mut c_void;
        // efree(p)
        _efree(p as *mut c_void);
    } else {
        // EG(vm_stack_top) = (zval*)call;
        *((&raw mut executor_globals as *mut u8).add(EG_VM_STACK_TOP_OFFSET)
            as *mut *mut c_void) = call as *mut c_void;
    }
}

// ============================================================
// zend_jit_fetch_global_helper (1957-2007)
// ============================================================

/// static zend_reference* ZEND_FASTCALL
/// zend_jit_fetch_global_helper(zend_string *varname,
/// void **cache_slot)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_global_helper(
    varname: *mut zend_string,
    cache_slot: *mut *mut c_void,
) -> *mut zend_reference {
    let mut value: *mut zval;
    // We store "hash slot index" + 1 (NULL is a mark of
    // uninitialized cache slot). CACHED_PTR_EX(cache_slot)
    // is cache_slot[0] (zend_execute.h:545-546); the - 1
    // wraps for a NULL slot, exactly as upstream, and
    // the huge idx then fails the bounds test below.
    let mut idx = (*cache_slot as usize).wrapping_sub(1);
    let mut check_indirect = false;

    if idx
        < (help603a_ht_n_num_used(help603a_eg_symbol_table()) as usize)
            .wrapping_mul(SIZEOF_BUCKET)
    {
        let p = help603a_ht_ar_data(help603a_eg_symbol_table()).add(idx);

        if help603a_bucket_key_matches(p, varname) {
            value = p as *mut zval; // value = &p->val;
            check_indirect = true;
        } else {
            value = ::core::ptr::null_mut();
        }
    } else {
        value = ::core::ptr::null_mut();
    }

    if !check_indirect {
        value = zend_hash_find_known_hash(help603a_eg_symbol_table(), varname);
        if php_zend_type_core::ptr_is_absent(value.is_null()) {
            value = zend_hash_add_new(
                help603a_eg_symbol_table(),
                varname,
                help603a_eg_uninitialized_zval(),
            );
            idx = (value as usize)
                .wrapping_sub(help603a_ht_ar_data(help603a_eg_symbol_table()) as usize);
            // Store "hash slot index" + 1 (NULL is a mark
            // of uninitialized cache slot).
            // CACHE_PTR_EX(cache_slot, (void*)(idx + 1))
            *cache_slot = idx.wrapping_add(1) as *mut c_void;
            // Note: the just-added path does NOT run the
            // check_indirect block upstream (the goto
            // target sits in the else arm); kept.
        } else {
            idx = (value as usize)
                .wrapping_sub(help603a_ht_ar_data(help603a_eg_symbol_table()) as usize);
            *cache_slot = idx.wrapping_add(1) as *mut c_void;
            check_indirect = true;
        }
    }

    if check_indirect {
        // GLOBAL variable may be an INDIRECT pointer to CV
        if help603a_z_type_p(value) == IS_INDIRECT {
            value = help603a_z_ptr_p(value) as *mut zval;
            if help603a_z_type_p(value) == IS_UNDEF {
                help603a_zval_set_type_info(value, IS_NULL as u32);
            }
        }
    }

    let ref_: *mut zend_reference;
    if !help603a_z_isref_p(value) {
        // ZVAL_MAKE_REF_EX(value, 2)
        // (zend_types.h:1260-1272): emalloc a
        // zend_reference, refcount 2, GC_REFERENCE,
        // copy value into ref->val, sources.ptr = NULL,
        // then point value at it as IS_REFERENCE_EX.
        let new_ref = _emalloc(HELP603A_SIZEOF_ZEND_REFERENCE)
            as *mut zend_reference;
        *(new_ref as *mut u32) = 2;
        *((new_ref as *mut u8).add(4) as *mut u32) = HELP603A_GC_REFERENCE;
        help603a_zval_copy_value(
            (new_ref as *mut u8).add(ZEND_REFERENCE_VAL_OFFSET) as *mut zval,
            value,
        );
        *((new_ref as *mut u8).add(HELP603A_REF_SOURCES_OFFSET)
            as *mut *mut c_void) = ::core::ptr::null_mut();
        help603a_zval_set_ptr_type(
            value,
            new_ref as *mut c_void,
            IS_REFERENCE_EX,
        );
        ref_ = new_ref;
    } else {
        ref_ = help603a_z_ptr_p(value) as *mut zend_reference;
        help603a_gc_addref(ref_ as *mut c_void);
    }

    ref_
}

// ============================================================
// zend_jit_verify_arg_slow (2009-2020)
// ============================================================

/// static bool ZEND_FASTCALL
/// zend_jit_verify_arg_slow(zval *arg,
/// zend_arg_info *arg_info)
/// execute_data/opline are read from memory before the
/// check; EX(func) is re-read after it, exactly as
/// upstream (the check may run user code).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_verify_arg_slow(
    arg: *mut zval,
    arg_info: *mut zend_arg_info,
) -> bool {
    let execute_data = help603a_eg_current_execute_data();
    let opline = help603a_ex_opline(execute_data);
    let ret = zend_check_user_type_slow(
        (arg_info as *const u8).add(HELP603A_ARG_INFO_TYPE_OFFSET)
            as *const zend_type,
        arg,
        // ref
        ::core::ptr::null(),
        // is_return_type
        false,
    );
    if !ret {
        let func = *((execute_data as *const u8).add(EX_FUNC_OFFSET)
            as *const *const zend_function);
        zend_verify_arg_error(func, arg_info, (*opline).op1.num, arg);
        return false;
    }
    ret
}

// ============================================================
// zend_jit_verify_return_slow (2022-2034)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_verify_return_slow(zval *arg,
/// const zend_op_array *op_array,
/// zend_arg_info *arg_info)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_verify_return_slow(
    arg: *mut zval,
    op_array: *const zend_op_array,
    arg_info: *mut zend_arg_info,
) {
    if help603a_z_type_p(arg) == IS_NULL {
        // ZEND_ASSERT(ZEND_TYPE_IS_SET(arg_info->type))
        // (zend_types.h:166-167): type_mask & _ZEND_TYPE_
        // MASK != 0. With the assert off (release), an
        // unset type falls through to the check below.
        let type_mask = *((arg_info as *const u8)
            .add(HELP603A_ARG_INFO_TYPE_OFFSET)
            .add(HELP603A_ZEND_TYPE_TYPE_MASK_OFFSET)
            as *const u32);
        debug_assert!(type_mask & _ZEND_TYPE_MASK != 0);
        // ZEND_TYPE_CONTAINS_CODE(arg_info->type, IS_NULL)
        // (zend_types.h:287-288).
        if type_mask & (1u32 << IS_NULL) != 0 {
            return;
        }
    }
    if !zend_check_user_type_slow(
        (arg_info as *const u8).add(HELP603A_ARG_INFO_TYPE_OFFSET)
            as *const zend_type,
        arg,
        // ref
        ::core::ptr::null(),
        // is_return_type
        true,
    ) {
        zend_verify_return_error(op_array as *const zend_function, arg);
    }
}

// ============================================================
// zend_jit_fetch_obj_r_slow (2036-2051)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_fetch_obj_r_slow(zend_object *zobj)
/// name/result/cache_slot come from EX(opline) in
/// memory: name is Z_STR_P(RT_CONSTANT(opline, op2)),
/// result is EX_VAR(result.var), cache_slot is
/// CACHE_ADDR(extended_value & ~ZEND_FETCH_OBJ_FLAGS).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_obj_r_slow(zobj: *mut zend_object) {
    let execute_data = help603a_eg_current_execute_data();
    let opline = help603a_ex_opline(execute_data);
    let name = help603a_z_ptr_p(help603a_rt_constant(opline, (*opline).op2))
        as *mut zend_string;
    let result = help603a_ex_var(execute_data, (*opline).result.var);
    let cache_slot = help603a_cache_addr(
        execute_data,
        (*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS,
    );

    let retval =
        help603a_read_property(zobj, name, BP_VAR_R as c_int, cache_slot, result);
    if retval != result {
        help603a_zval_copy_deref(result, retval);
    } else if help603a_z_isref_p(retval) {
        help603a_zend_unwrap_reference(retval);
    }
}

// ============================================================
// zend_jit_fetch_obj_r_dynamic (2053-2090)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_fetch_obj_r_dynamic(zend_object *zobj,
/// intptr_t prop_offset)
/// prop_offset encoding (zend_object_handlers.h:35-80):
/// -1 (ZEND_DYNAMIC_PROPERTY_OFFSET) is unknown dynamic,
/// 1..15 is a hooked property, other negative values
/// encode a Bucket byte offset as -(offset + 2).
/// zobj->properties is re-read at each dereference,
/// exactly where upstream writes it.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_obj_r_dynamic(
    zobj: *mut zend_object,
    prop_offset: isize,
) {
    // zobj->properties && !IS_HOOKED_PROPERTY_OFFSET
    if !help603a_obj_properties(zobj).is_null()
        && !(php_zend_type_core::value_is_positive(prop_offset) && prop_offset < 16)
    {
        let execute_data = help603a_eg_current_execute_data();
        let opline = help603a_ex_opline(execute_data);
        let name = help603a_z_ptr_p(help603a_rt_constant(opline, (*opline).op2))
            as *mut zend_string;
        let result = help603a_ex_var(execute_data, (*opline).result.var);
        let cache_slot = help603a_cache_addr(
            execute_data,
            (*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS,
        );

        // !IS_UNKNOWN_DYNAMIC_PROPERTY_OFFSET(prop_offset)
        if prop_offset != -1 {
            // ZEND_DECODE_DYN_PROP_OFFSET(prop_offset):
            // (uintptr_t)(-(intptr_t)(offset) - 2); the C
            // idx is intptr_t but compared against the
            // size_t bound, so the comparison is unsigned.
            let idx = prop_offset.wrapping_neg().wrapping_sub(2) as usize;

            if idx
                < (help603a_ht_n_num_used(help603a_obj_properties(zobj))
                    as usize)
                    .wrapping_mul(SIZEOF_BUCKET)
            {
                let p = help603a_ht_ar_data(help603a_obj_properties(zobj))
                    .add(idx);

                if help603a_bucket_key_matches(p, name) {
                    help603a_zval_copy_deref(result, p as *mut zval);
                    return;
                }
            }
            // CACHE_PTR_EX(cache_slot + 1,
            // (void*)ZEND_DYNAMIC_PROPERTY_OFFSET)
            *cache_slot.add(1) =
                HELP603A_ZEND_DYNAMIC_PROPERTY_OFFSET as *mut c_void;
        }

        let retval =
            zend_hash_find_known_hash(help603a_obj_properties(zobj), name);

        if php_zend_type_core::ptr_is_present(retval.is_null()) {
            let idx = (retval as usize).wrapping_sub(
                help603a_ht_ar_data(help603a_obj_properties(zobj)) as usize,
            );
            // CACHE_PTR_EX(cache_slot + 1, (void*)
            // ZEND_ENCODE_DYN_PROP_OFFSET(idx)):
            // (uintptr_t)(-((intptr_t)(idx) + 2)).
            *cache_slot.add(1) = 0usize
                .wrapping_sub(idx)
                .wrapping_sub(2) as *mut c_void;
            help603a_zval_copy_deref(result, retval);
            return;
        }
    }
    zend_jit_fetch_obj_r_slow(zobj);
}

// ============================================================
// zend_jit_fetch_obj_is_slow (2092-2107)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_fetch_obj_is_slow(zend_object *zobj)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_obj_is_slow(zobj: *mut zend_object) {
    let execute_data = help603a_eg_current_execute_data();
    let opline = help603a_ex_opline(execute_data);
    let name = help603a_z_ptr_p(help603a_rt_constant(opline, (*opline).op2))
        as *mut zend_string;
    let result = help603a_ex_var(execute_data, (*opline).result.var);
    let cache_slot = help603a_cache_addr(
        execute_data,
        (*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS,
    );

    let retval =
        help603a_read_property(zobj, name, BP_VAR_IS as c_int, cache_slot, result);
    if retval != result {
        help603a_zval_copy_deref(result, retval);
    } else if help603a_z_isref_p(retval) {
        help603a_zend_unwrap_reference(retval);
    }
}

// ============================================================
// zend_jit_fetch_obj_is_dynamic (2109-2146)
// ============================================================

/// static void ZEND_FASTCALL
/// zend_jit_fetch_obj_is_dynamic(zend_object *zobj,
/// intptr_t prop_offset)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_obj_is_dynamic(
    zobj: *mut zend_object,
    prop_offset: isize,
) {
    if !help603a_obj_properties(zobj).is_null()
        && !(php_zend_type_core::value_is_positive(prop_offset) && prop_offset < 16)
    {
        let execute_data = help603a_eg_current_execute_data();
        let opline = help603a_ex_opline(execute_data);
        let name = help603a_z_ptr_p(help603a_rt_constant(opline, (*opline).op2))
            as *mut zend_string;
        let result = help603a_ex_var(execute_data, (*opline).result.var);
        let cache_slot = help603a_cache_addr(
            execute_data,
            (*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS,
        );

        if prop_offset != -1 {
            let idx = prop_offset.wrapping_neg().wrapping_sub(2) as usize;

            if idx
                < (help603a_ht_n_num_used(help603a_obj_properties(zobj))
                    as usize)
                    .wrapping_mul(SIZEOF_BUCKET)
            {
                let p = help603a_ht_ar_data(help603a_obj_properties(zobj))
                    .add(idx);

                if help603a_bucket_key_matches(p, name) {
                    help603a_zval_copy_deref(result, p as *mut zval);
                    return;
                }
            }
            *cache_slot.add(1) =
                HELP603A_ZEND_DYNAMIC_PROPERTY_OFFSET as *mut c_void;
        }

        let retval =
            zend_hash_find_known_hash(help603a_obj_properties(zobj), name);

        if php_zend_type_core::ptr_is_present(retval.is_null()) {
            let idx = (retval as usize).wrapping_sub(
                help603a_ht_ar_data(help603a_obj_properties(zobj)) as usize,
            );
            *cache_slot.add(1) = 0usize
                .wrapping_sub(idx)
                .wrapping_sub(2) as *mut c_void;
            help603a_zval_copy_deref(result, retval);
            return;
        }
    }
    zend_jit_fetch_obj_is_slow(zobj);
}

// ============================================================
// zend_jit_fetch_obj_r_slow_ex (2148-2167)
// ============================================================

/// static zval* ZEND_FASTCALL
/// zend_jit_fetch_obj_r_slow_ex(zend_object *zobj)
/// Unlike the non-_ex form, a reference retval that is
/// not result is returned as its refval (no copy, no
/// addref); the trailing assert then demands the
/// returned zval is not refcounted, which only holds
/// for the caller's known-property shapes -- with the
/// assert off a refcounted inner value is returned
/// as-is, exactly as upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_obj_r_slow_ex(
    zobj: *mut zend_object,
) -> *mut zval {
    let execute_data = help603a_eg_current_execute_data();
    let opline = help603a_ex_opline(execute_data);
    let name = help603a_z_ptr_p(help603a_rt_constant(opline, (*opline).op2))
        as *mut zend_string;
    let result = help603a_ex_var(execute_data, (*opline).result.var);
    let cache_slot = help603a_cache_addr(
        execute_data,
        (*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS,
    );

    let mut retval =
        help603a_read_property(zobj, name, BP_VAR_R as c_int, cache_slot, result);
    if help603a_z_isref_p(retval) {
        if retval == result {
            help603a_zend_unwrap_reference(retval);
        } else {
            retval = help603a_z_refval_p(retval);
        }
        debug_assert!(!help603a_z_refcounted_p(retval));
    }
    retval
}

// ============================================================
// zend_jit_fetch_obj_r_dynamic_ex (2169-2203)
// ============================================================

/// static zval* ZEND_FASTCALL
/// zend_jit_fetch_obj_r_dynamic_ex(zend_object *zobj,
/// intptr_t prop_offset)
/// Bucket/hash hits return the stored zval pointer
/// directly (no copy, no deref, no addref), unlike
/// the non-_ex form.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_obj_r_dynamic_ex(
    zobj: *mut zend_object,
    prop_offset: isize,
) -> *mut zval {
    if !help603a_obj_properties(zobj).is_null()
        && !(php_zend_type_core::value_is_positive(prop_offset) && prop_offset < 16)
    {
        let execute_data = help603a_eg_current_execute_data();
        let opline = help603a_ex_opline(execute_data);
        let name = help603a_z_ptr_p(help603a_rt_constant(opline, (*opline).op2))
            as *mut zend_string;
        let cache_slot = help603a_cache_addr(
            execute_data,
            (*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS,
        );

        if prop_offset != -1 {
            let idx = prop_offset.wrapping_neg().wrapping_sub(2) as usize;

            if idx
                < (help603a_ht_n_num_used(help603a_obj_properties(zobj))
                    as usize)
                    .wrapping_mul(SIZEOF_BUCKET)
            {
                let p = help603a_ht_ar_data(help603a_obj_properties(zobj))
                    .add(idx);

                if help603a_bucket_key_matches(p, name) {
                    return p as *mut zval;
                }
            }
            *cache_slot.add(1) =
                HELP603A_ZEND_DYNAMIC_PROPERTY_OFFSET as *mut c_void;
        }

        let retval =
            zend_hash_find_known_hash(help603a_obj_properties(zobj), name);

        if php_zend_type_core::ptr_is_present(retval.is_null()) {
            let idx = (retval as usize).wrapping_sub(
                help603a_ht_ar_data(help603a_obj_properties(zobj)) as usize,
            );
            *cache_slot.add(1) = 0usize
                .wrapping_sub(idx)
                .wrapping_sub(2) as *mut c_void;
            return retval;
        }
    }
    zend_jit_fetch_obj_r_slow_ex(zobj)
}

// ============================================================
// zend_jit_fetch_obj_is_slow_ex (2205-2219)
// ============================================================

/// static zval* ZEND_FASTCALL
/// zend_jit_fetch_obj_is_slow_ex(zend_object *zobj)
/// A reference retval that is not result is returned
/// untouched (still a reference), unlike
/// zend_jit_fetch_obj_r_slow_ex.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_obj_is_slow_ex(
    zobj: *mut zend_object,
) -> *mut zval {
    let execute_data = help603a_eg_current_execute_data();
    let opline = help603a_ex_opline(execute_data);
    let name = help603a_z_ptr_p(help603a_rt_constant(opline, (*opline).op2))
        as *mut zend_string;
    let result = help603a_ex_var(execute_data, (*opline).result.var);
    let cache_slot = help603a_cache_addr(
        execute_data,
        (*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS,
    );

    let retval =
        help603a_read_property(zobj, name, BP_VAR_IS as c_int, cache_slot, result);
    if retval == result && help603a_z_isref_p(retval) {
        help603a_zend_unwrap_reference(retval);
    }
    retval
}

// ============================================================
// zend_jit_fetch_obj_is_dynamic_ex (2221-2256)
// ============================================================

/// static zval* ZEND_FASTCALL
/// zend_jit_fetch_obj_is_dynamic_ex(zend_object *zobj,
/// intptr_t prop_offset)
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_obj_is_dynamic_ex(
    zobj: *mut zend_object,
    prop_offset: isize,
) -> *mut zval {
    if !help603a_obj_properties(zobj).is_null()
        && !(php_zend_type_core::value_is_positive(prop_offset) && prop_offset < 16)
    {
        let execute_data = help603a_eg_current_execute_data();
        let opline = help603a_ex_opline(execute_data);
        let name = help603a_z_ptr_p(help603a_rt_constant(opline, (*opline).op2))
            as *mut zend_string;
        let cache_slot = help603a_cache_addr(
            execute_data,
            (*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS,
        );

        if prop_offset != -1 {
            let idx = prop_offset.wrapping_neg().wrapping_sub(2) as usize;

            if idx
                < (help603a_ht_n_num_used(help603a_obj_properties(zobj))
                    as usize)
                    .wrapping_mul(SIZEOF_BUCKET)
            {
                let p = help603a_ht_ar_data(help603a_obj_properties(zobj))
                    .add(idx);

                if help603a_bucket_key_matches(p, name) {
                    return p as *mut zval;
                }
            }
            *cache_slot.add(1) =
                HELP603A_ZEND_DYNAMIC_PROPERTY_OFFSET as *mut c_void;
        }

        let retval =
            zend_hash_find_known_hash(help603a_obj_properties(zobj), name);

        if php_zend_type_core::ptr_is_present(retval.is_null()) {
            let idx = (retval as usize).wrapping_sub(
                help603a_ht_ar_data(help603a_obj_properties(zobj)) as usize,
            );
            *cache_slot.add(1) = 0usize
                .wrapping_sub(idx)
                .wrapping_sub(2) as *mut c_void;
            return retval;
        }
    }
    zend_jit_fetch_obj_is_slow_ex(zobj)
}

// ===== part B (r603): zend_jit_helpers.c:2257-2898 =====
//
// promotes_to_array / check_type_array_assignable
// (always_inline), the auto-init / uninit-by-ref
// throwers, zend_handle_fetch_obj_flags,
// zend_jit_fetch_obj_w_slow,
// zend_jit_check_array_promotion,
// zend_jit_create_typed_ref,
// zend_jit_extract_helper,
// zend_jit_vm_stack_free_args_helper, the
// assign_*_to_typed_ref and assign_*_to_typed_ref2
// families (over the always_inline
// zend_jit_assign_to_typed_ref{,2}_helper),
// zend_jit_get_prop_not_accepting_double, the
// inc/dec typed-ref error throwers,
// pre/post inc/dec typed_ref,
// assign_op_to_typed_ref{,_tmp},
// only_vars_by_reference, invalid_array_use/access,
// nan_coerced_to_type_warning, the
// invalid_property_* family,
// prepare_assign_dim_ref, pre_inc/pre_dec,
// _zend_hash_iterators_remove, array_free,
// zval_array_dup, add_arrays_helper,
// assign_obj_helper, verify_readonly_and_avis
// (always_inline) and assign_to_typed_prop.
// (Range ends at the closing brace of
// zend_jit_assign_to_typed_prop, line 2898; the
// next function starts at 2900.)
//
// Build shape (measured 2026-12-25, see
// partB-notes.txt): x86_64, non-ZTS,
// ZEND_VM_KIND=HYBRID, HAVE_GCC_GLOBAL_REGS=1,
// ZEND_DEBUG=0. No conditional compilation inside
// 2257-2898 itself; the shape matters for the ABI:
// ZEND_FASTCALL is empty on x86_64
// (zend_portability.h:326-333, fastcall only on
// __i386__), so every FASTCALL helper below is a
// plain SysV extern "C" function taking exactly
// the arguments written upstream.
// execute_data/opline are NOT arguments and NOT
// read from r14/r15 here: upstream reads
// EG(current_execute_data) and EX(opline) from
// memory, matching the landed IR call sites (the
// builders take these helpers' addresses as IR
// constants after jit_set_ex_opline). No naked
// trampoline is needed or wanted for this range.
//
// Visibility: every helper whose address the IR
// module takes (it holds a jit_deferred_abort!
// stub of the same name) is #[no_mangle] pub
// unsafe extern "C" with the upstream name; the
// integrator deletes those stubs. The
// always_inline functions (promotes_to_array,
// check_type_array_assignable,
// zend_jit_assign_to_typed_ref_helper,
// zend_jit_assign_to_typed_ref2_helper,
// verify_readonly_and_avis) and the purely
// internal statics with no IR call site
// (zend_throw_auto_init_in_prop_error,
// zend_throw_access_uninit_prop_by_ref_error,
// zend_jit_get_prop_not_accepting_double,
// zend_jit_throw_inc_ref_error,
// zend_jit_throw_dec_ref_error,
// _zend_hash_iterators_remove) are plain pub
// unsafe Rust fns under their upstream names, so
// sibling parts in this module can call them
// unqualified. zend_handle_fetch_obj_flags is
// #[no_mangle] despite being static upstream:
// the IR module calls it directly
// (IR_CALL_5 IR_BOOL) and holds a stub for it.
//
// Same-module callees defined by earlier parts of
// zend_jit_helpers.c (called unqualified; the
// integrator must keep these exact signatures):
//   zend_jit_undefined_op_helper(var: u32) -> c_int
//     (helpers.c:429; return value ignored here)
// Same-module types/constants already defined by
// the landed chunk (used unqualified):
//   zend_object, zend_reference (opaque views),
//   OBJ_HANDLERS_OFFSET (24),
//   SIZEOF_ZEND_REFERENCE (32).





// ---- new constants (measured 2026-12-25 against
// ---- the php-src headers with a gcc value/offsetof
// ---- probe; HELP603B_ prefix avoids collisions
// ---- with sibling parts defining the same
// ---- upstream names in this module; the notes
// ---- list these as candidates to hoist into the
// ---- IR module under their upstream names)

// E_NOTICE (zend_errors.h:26): (1<<3). (HELPC_E_NOTICE
// already exists in this module with the same value;
// this copy keeps the fragment self-describing and
// the integrator dedupes.)
pub const HELP603B_E_NOTICE: c_int = 1 << 3;
// _IS_ERROR (zend_types.h:659): 15, the ZVAL_ERROR
// type_info.
pub const HELP603B_IS_ERROR: u32 = 15;
// _IS_BOOL (zend_types.h:662): 18, the cast-type
// argument to zend_nan_coerced_to_type_warning.
pub const HELP603B_IS_BOOL: u8 = 18;
// IS_PROP_REINITABLE (zend_types.h:1622): (1<<1), a
// Z_PROP_FLAG_P (zval.u2) bit.
pub const HELP603B_IS_PROP_REINITABLE: u32 = 1 << 1;
// HASH_FLAG_UNINITIALIZED (zend_hash.h:46): (1<<3).
pub const HELP603B_HASH_FLAG_UNINITIALIZED: u32 = 1 << 3;
// GC_INFO_MASK (zend_types.h:783): 0xfffffc00, the
// GC_REMOVE_FROM_BUFFER / GC_MAY_LEAK mask.
pub const HELP603B_GC_INFO_MASK: u32 = 0xffff_fc00;
// GC_NOT_COLLECTABLE (zend_types.h:825): (1<<4), in
// GC_FLAGS space (php_zend_type_core::value_is_zero(GC_FLAGS_SHIFT)).
pub const HELP603B_GC_NOT_COLLECTABLE: u32 = 1 << 4;
// GC_REFERENCE (zend_types.h:834): IS_REFERENCE |
// (GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT) = 26, the
// GC_TYPE_INFO ZVAL_NEW_REF stores.
pub const HELP603B_GC_REFERENCE: u32 = IS_REFERENCE as u32 | HELP603B_GC_NOT_COLLECTABLE;
// _ZEND_TYPE_MASK (zend_types.h:146): (1<<25)-1, the
// ZEND_TYPE_IS_SET mask; _ZEND_TYPE_NULLABLE_BIT
// (zend_types.h:164): 0x2, ZEND_TYPE_ALLOW_NULL.
pub const HELP603B_ZEND_TYPE_MASK: u32 = (1 << 25) - 1;
pub const HELP603B_ZEND_TYPE_NULLABLE_BIT: u32 = 0x2;
// ZEND_ACC_STRICT_TYPES (zend_compile.h:409):
// (1U<<31), the fn_flags bit
// ZEND_CALL_USES_STRICT_TYPES tests.
pub const HELP603B_ZEND_ACC_STRICT_TYPES: u32 = 1 << 31;
// offsetof(zend_property_info, name) (measured;
// offset@0/flags@4/ce@32/type@40 are fields of the
// IR module's zend_property_info view, name is in
// its padding).
pub const HELP603B_PROP_INFO_NAME_OFFSET: usize = 8;
// offsetof(zend_reference, sources) (measured;
// val is ZEND_REFERENCE_VAL_OFFSET=8 in the IR
// module, sizeof 32).
pub const HELP603B_REF_SOURCES_OFFSET: usize = 24;
// offsetof(zend_object_handlers, read_property /
// write_property / get_property_ptr_ptr) (measured;
// handlers itself is OBJ_HANDLERS_OFFSET=24 in
// this module, get_method@120 likewise).
pub const HELP603B_HANDLERS_READ_PROPERTY_OFFSET: usize = 40;
pub const HELP603B_HANDLERS_WRITE_PROPERTY_OFFSET: usize = 48;
pub const HELP603B_HANDLERS_GET_PROPERTY_PTR_PTR_OFFSET: usize = 72;
// offsetof(zend_executor_globals, ht_iterators_used
// / ht_iterators) (measured; current_execute_data
// @512, exception@960, uninitialized_zval@0 are IR
// module offsets).
pub const HELP603B_EG_HT_ITERATORS_USED_OFFSET: usize = 1108;
pub const HELP603B_EG_HT_ITERATORS_OFFSET: usize = 1112;
// offsetof(HashTable, nTableMask) (measured;
// u.flags is HASH_TABLE_U_FLAGS_OFFSET=8 and
// arData is HASH_TABLE_AR_PACKED_OFFSET=16 in the
// IR module). nIteratorsCount is the third byte of
// the u union on little-endian
// (zend_types.h:411-420), i.e. flags word + 2.
pub const HELP603B_HT_N_TABLE_MASK_OFFSET: usize = 12;
pub const HELP603B_HT_N_ITERATORS_COUNT_OFFSET: usize = HASH_TABLE_U_FLAGS_OFFSET + 2;
// sizeof(HashTable) (measured), the FREE_HASHTABLE
// efree_size size.
pub const HELP603B_SIZEOF_HASH_TABLE: usize = 56;

/// `HashTableIterator` view (zend_types.h:583-587):
/// ht@0, pos@8, next_copy@12, sizeof 16 (measured).
/// The IR module has no such view yet; the notes
/// list it as a candidate to hoist there.
#[repr(C)]
pub struct help603b_hash_table_iterator {
    pub ht: *mut HashTable,
    pub pos: u32,
    pub next_copy: u32,
}

extern "C" {
    // Real Zend symbols. Declarations already present
    // in this module from earlier parts (_emalloc,
    // _efree, _zend_new_array_0, zend_array_dup,
    // zend_error, zend_error_unchecked,
    // zend_false_to_array_deprecated, rc_dtor_func,
    // zend_throw_error, zend_zval_value_name) are NOT
    // repeated here; the integrator keeps one copy of
    // each. The ones below are new to this fragment.
    // zend_compile.h:1018 (zend_type by value).
    fn zend_type_to_string(type_: zend_type) -> *mut zend_string;
    // zend.h:396 (variadic).
    fn zend_type_error(format: *const c_char, ...);
    // zend_compile.h:978 (behind the always_inline
    // zend_get_unmangled_property_name, 977-982);
    // zend_result is c_int.
    fn zend_unmangle_property_name_ex(
        name: *const zend_string,
        class_name: *mut *const c_char,
        prop_name: *mut *const c_char,
        prop_len: *mut usize,
    ) -> c_int;
    // zend_execute.h:132 (behind
    // ZEND_REF_ADD_TYPE_SOURCE, 595-596).
    fn zend_ref_add_type_source(
        source_list: *mut c_void,
        prop: *mut zend_property_info,
    );
    // zend_execute.h:135-136 (the typed-ref tails of
    // the always_inline zend_assign_to_variable{,_ex}
    // expansions below). zend_refcounted** is spelled
    // *mut *mut c_void; there is no zend_refcounted
    // view in the IR module.
    fn zend_assign_to_typed_ref(
        variable_ptr: *mut zval,
        value: *mut zval,
        value_type: u8,
        strict: bool,
    ) -> *mut zval;
    fn zend_assign_to_typed_ref_ex(
        variable_ptr: *mut zval,
        value: *mut zval,
        value_type: u8,
        strict: bool,
        garbage_ptr: *mut *mut c_void,
    ) -> *mut zval;
    // zend_execute.h:75,110.
    fn zend_verify_ref_assignable_zval(
        ref_: *mut zend_reference,
        zv: *mut zval,
        strict: bool,
    ) -> bool;
    fn zend_verify_ref_array_assignable(ref_: *mut zend_reference) -> bool;
    // zend_execute.h:591.
    fn zend_verify_property_type(
        info: *const zend_property_info,
        property: *mut zval,
        strict: bool,
    ) -> bool;
    // zend_execute.h:90,100,101.
    fn zend_readonly_property_modification_error(info: *const zend_property_info);
    fn zend_asymmetric_property_has_set_access(
        prop_info: *const zend_property_info,
    ) -> bool;
    fn zend_asymmetric_visibility_property_modification_error(
        prop_info: *const zend_property_info,
        operation: *const c_char,
    );
    // zend_operators.h:69,314,315 (zend_result is
    // c_int). concat_function's address is compared
    // against the binary_op argument upstream.
    fn concat_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn increment_function(op1: *mut zval) -> c_int;
    fn decrement_function(op2: *mut zval) -> c_int;
    // zend_operators.h:122.
    fn zend_nan_coerced_to_type_warning(type_: u8);
    // zend_API.h:369 (zend_zval_value_name at :370 is
    // already declared in this module).
    fn zend_zval_type_name(arg: *const zval) -> *const c_char;
    // zend_variables.h:80,87. zval_add_ref is the
    // copy_ctor_func_t (zend_types.h:108) passed to
    // zend_hash_merge.
    fn zval_add_ref(p: *mut zval);
    // zend_hash.h:313. overwrite is bool upstream.
    fn zend_hash_merge(
        target: *mut HashTable,
        source: *const HashTable,
        p_copy_constructor: Option<unsafe extern "C" fn(*mut zval)>,
        overwrite: bool,
    );
    // zend_gc.h:49 (behind GC_REMOVE_FROM_BUFFER,
    // 77-83) and the gc_possible_root behind
    // gc_check_possible_root{,_no_ref} (88-110).
    fn gc_remove_from_buffer(ref_: *mut c_void);
    fn gc_possible_root(ref_: *mut c_void);
}

// ---- raw field access at measured offsets ----

/// EG(field) pointer read off executor_globals.
unsafe fn help603b_eg_ptr(offset: usize) -> *mut c_void {
    *((&raw const executor_globals as *const u8).add(offset) as *const *mut c_void)
}

/// EG(current_execute_data).
unsafe fn help603b_eg_current_execute_data() -> *mut zend_execute_data {
    help603b_eg_ptr(EG_CURRENT_EXECUTE_DATA_OFFSET) as *mut zend_execute_data
}

/// EG(exception) != NULL test.
unsafe fn help603b_eg_exception() -> bool {
    !help603b_eg_ptr(EG_EXCEPTION_OFFSET).is_null()
}

/// &EG(uninitialized_zval).
unsafe fn help603b_eg_uninitialized_zval() -> *mut zval {
    (&raw mut executor_globals as *mut u8).add(EG_UNINITIALIZED_ZVAL_OFFSET) as *mut zval
}

/// EX(opline) read (execute_data->opline@0).
unsafe fn help603b_ex_opline(execute_data: *mut zend_execute_data) -> *const zend_op {
    *((execute_data as *const u8).add(EX_OPLINE_OFFSET) as *const *const zend_op)
}

/// EX(func) read (execute_data->func@24).
unsafe fn help603b_ex_func(execute_data: *mut zend_execute_data) -> *mut zend_function {
    *((execute_data as *const u8).add(EX_FUNC_OFFSET) as *const *mut zend_function)
}

/// EX_VAR(n) (zend_compile.h:735): (zval*)((char*)ex
/// + n), n is the byte offset in opline->result.var
/// etc.
unsafe fn help603b_ex_var(execute_data: *mut zend_execute_data, n: u32) -> *mut zval {
    (execute_data as *mut u8).offset(n as i32 as isize) as *mut zval
}

/// EX_VAR_TO_NUM(n) (zend_compile.h:738):
/// (uint32_t)(n / sizeof(zval) - ZEND_CALL_FRAME_SLOT).
unsafe fn help603b_ex_var_to_num(n: u32) -> u32 {
    (n / 16).wrapping_sub(ZEND_CALL_FRAME_SLOT)
}

/// RT_CONSTANT(opline, node) (zend_compile.h:820,
/// non-abs form): (zval*)((char*)opline +
/// (int32_t)node.constant).
unsafe fn help603b_rt_constant(opline: *const zend_op) -> *mut zval {
    (opline as *const u8).offset((*opline).op2.constant as i32 as isize) as *mut zval
}

/// Z_REF_P(zv) / Z_REFVAL_P(zv) (zend_types.h:
/// 1076-1077): the value word, and &ref->val
/// (zend_reference.val@8).
unsafe fn help603b_z_ref_p(zv: *const zval) -> *mut zend_reference {
    (*zv).value.ptr as *mut zend_reference
}
unsafe fn help603b_z_refval_p(zv: *const zval) -> *mut zval {
    ((*zv).value.ptr as *mut u8).add(ZEND_REFERENCE_VAL_OFFSET) as *mut zval
}

/// &ref->val for a bare zend_reference*.
unsafe fn help603b_ref_val(ref_: *mut zend_reference) -> *mut zval {
    (ref_ as *mut u8).add(ZEND_REFERENCE_VAL_OFFSET) as *mut zval
}

/// &ref->sources (zend_reference.sources@24), the
/// zend_property_info_source_list word.
unsafe fn help603b_ref_sources(ref_: *mut zend_reference) -> *mut usize {
    (ref_ as *mut u8).add(HELP603B_REF_SOURCES_OFFSET) as *mut usize
}

/// Z_STR_P(zv) (zend_types.h:1040).
unsafe fn help603b_z_str_p(zv: *const zval) -> *mut zend_string {
    (*zv).value.ptr as *mut zend_string
}

/// ZSTR_VAL(str) (zend_string.val@24).
unsafe fn help603b_zstr_val(str_: *const zend_string) -> *const c_char {
    (str_ as *const u8).add(ZEND_STRING_VAL_OFFSET) as *const c_char
}

/// prop->name (zend_property_info.name@8).
unsafe fn help603b_prop_name(prop: *const zend_property_info) -> *mut zend_string {
    *((prop as *const u8).add(HELP603B_PROP_INFO_NAME_OFFSET) as *const *mut zend_string)
}

/// ZSTR_VAL(prop->ce->name): ce is a field of the IR
/// zend_property_info view, name@8 in the class
/// entry, val@24 in the string.
unsafe fn help603b_prop_ce_name_val(prop: *const zend_property_info) -> *const c_char {
    let ce = (*prop).ce;
    let name = *((ce as *const u8).add(CE_NAME_OFFSET) as *const *mut zend_string);
    help603b_zstr_val(name)
}

/// ZVAL_UNDEF / ZVAL_NULL / ZVAL_ERROR(z):
/// Z_TYPE_INFO_P(z) = type (zend_types.h:1099-1106,
/// 1315-1318). The value word is left untouched,
/// exactly as upstream.
unsafe fn help603b_zval_set_type_info(z: *mut zval, type_info: u32) {
    (*z).u1.type_info = type_info;
}

/// ZVAL_INDIRECT(z, v) (zend_types.h:1290-1294) /
/// ZVAL_ARR(z, a) (1169-1175) / ZVAL_REF(z, r)
/// (1233-1238): value.ptr + type_info stores.
unsafe fn help603b_zval_set_ptr_type(z: *mut zval, ptr: *mut c_void, type_info: u32) {
    (*z).value.ptr = ptr;
    (*z).u1.type_info = type_info;
}

/// ZVAL_LONG(z, l) (zend_types.h:1120-1125).
unsafe fn help603b_zval_long(z: *mut zval, l: zend_long) {
    (*z).value.lval = l;
    (*z).u1.type_info = IS_LONG as u32;
}

// ---- static-inline expansions (no upstream
// ---- symbol exists, so an extern would not link)

/// GC_ADDREF / GC_DELREF / GC_REFCOUNT(p)
/// (zend_types.h:740-743,1373-1405): refcount is
/// the first u32 of the gc header.
/// ZEND_RC_MOD_CHECK is a no-op in this build; the
/// GC_DELREF ZEND_ASSERT is kept as debug_assert!.
unsafe fn help603b_gc_addref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    *refcount += 1;
    *refcount
}
unsafe fn help603b_gc_delref(p: *mut c_void) -> u32 {
    let refcount = p as *mut u32;
    debug_assert!(*refcount > 0);
    *refcount -= 1;
    *refcount
}
unsafe fn help603b_gc_refcount(p: *const c_void) -> u32 {
    *(p as *const u32)
}

/// GC_TYPE_INFO(p) (zend_types.h:800): gc.u.type_info
/// at offset 4.
unsafe fn help603b_gc_type_info(p: *const c_void) -> u32 {
    *((p as *const u8).add(4) as *const u32)
}

/// Z_REFCOUNT_P(zv): the counted pointer's refcount.
unsafe fn help603b_z_refcount_p(zv: *const zval) -> u32 {
    help603b_gc_refcount((*zv).value.ptr)
}

/// ZVAL_COPY_VALUE(z, v) (zend_types.h:1457-1463,
/// SIZEOF_SIZE_T == 8 arm): value word + type_info;
/// u2 is not copied.
unsafe fn help603b_zval_copy_value(z: *mut zval, v: *const zval) {
    (*z).value.ptr = (*v).value.ptr;
    (*z).u1.type_info = (*v).u1.type_info;
}

/// ZVAL_COPY(z, v) (zend_types.h:1468-1480): copy
/// value, then GC_ADDREF if the copied type_info is
/// refcounted (type_flags php_zend_type_core::value_is_nonzero(byte), the #if 1 form
/// at zend_types.h:968-972).
unsafe fn help603b_zval_copy(z: *mut zval, v: *const zval) {
    let gc = (*v).value.ptr;
    let t = (*v).u1.type_info;
    (*z).value.ptr = gc;
    (*z).u1.type_info = t;
    if (t >> 8) as u8 != 0 {
        help603b_gc_addref(gc);
    }
}

/// ZVAL_COPY_DEREF(z, v) (zend_types.h:1552-1570).
/// Z_OPT_REFCOUNTED_P is type_info & 0xff00 != 0;
/// IS_INDIRECT elements are copied as-is, exactly
/// as upstream.
unsafe fn help603b_zval_copy_deref(z: *mut zval, mut v: *mut zval) {
    if php_zend_type_core::TypeInfo::new((*v).u1.type_info).type_flags() != 0 {
        if z_type_p(v) == IS_REFERENCE {
            v = help603b_z_refval_p(v);
            if php_zend_type_core::TypeInfo::new((*v).u1.type_info).type_flags() != 0 {
                help603b_gc_addref((*v).value.ptr);
            }
        } else {
            help603b_gc_addref((*v).value.ptr);
        }
    }
    help603b_zval_copy_value(z, v);
}

/// ZVAL_NEW_REF(z, r) (zend_types.h:1249-1260):
/// emalloc(sizeof(zend_reference)), refcount 1,
/// GC_TYPE_INFO = GC_REFERENCE, copy r's value into
/// ref->val, sources.ptr = NULL, then point z at
/// the reference. The copy happens before z is
/// overwritten, so z == r (the only shape in this
/// range) is safe, as upstream.
unsafe fn help603b_zval_new_ref(z: *mut zval, r: *const zval) {
    let ref_ = _emalloc(SIZEOF_ZEND_REFERENCE) as *mut zend_reference;
    *(ref_ as *mut u32) = 1;
    *((ref_ as *mut u8).add(4) as *mut u32) = HELP603B_GC_REFERENCE;
    help603b_zval_copy_value(help603b_ref_val(ref_), r);
    *help603b_ref_sources(ref_) = 0;
    help603b_zval_set_ptr_type(z, ref_ as *mut c_void, IS_REFERENCE_EX);
}

/// ZVAL_UNREF(z) (zend_types.h:1543-1550): copy the
/// reference's val over z, efree_size(ref, 32).
/// efree_size with a constant size is the sized
/// deallocator; _efree is the same free in this
/// build (module precedent, part C).
unsafe fn help603b_zval_unref(z: *mut zval) {
    debug_assert!(z_type_p(z) == IS_REFERENCE);
    let ref_ = (*z).value.ptr;
    help603b_zval_copy_value(z, help603b_z_refval_p(z));
    _efree(ref_);
}

/// zval_ptr_dtor_nogc (zend_variables.h:33-38).
unsafe fn help603b_zval_ptr_dtor_nogc(zval_ptr: *mut zval) {
    if php_zend_type_core::value_is_nonzero((*zval_ptr).u1.v.type_flags) && help603b_gc_delref((*zval_ptr).value.ptr) == 0 {
        rc_dtor_func((*zval_ptr).value.ptr);
    }
}

/// GC_MAY_LEAK(ref) (zend_gc.h:85-86):
/// (GC_TYPE_INFO(ref) & (GC_INFO_MASK |
/// (GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT))) == 0.
unsafe fn help603b_gc_may_leak(ref_: *const c_void) -> bool {
    help603b_gc_type_info(ref_) & (HELP603B_GC_INFO_MASK | HELP603B_GC_NOT_COLLECTABLE) == 0
}

/// gc_check_possible_root (zend_gc.h:88-101):
/// through a reference to its val's counted pointer
/// when collectable, then gc_possible_root iff
/// GC_MAY_LEAK. Z_COLLECTABLE_P is type_flags &
/// IS_TYPE_COLLECTABLE (1<<1) (zend_types.h:974).
unsafe fn help603b_gc_check_possible_root(mut ref_: *mut c_void) {
    if help603b_gc_type_info(ref_) == HELP603B_GC_REFERENCE {
        let zv = (ref_ as *mut u8).add(ZEND_REFERENCE_VAL_OFFSET) as *mut zval;
        if (*zv).u1.v.type_flags & (1 << 1) == 0 {
            return;
        }
        ref_ = (*zv).value.ptr;
    }
    if help603b_gc_may_leak(ref_) {
        gc_possible_root(ref_);
    }
}

/// gc_check_possible_root_no_ref (zend_gc.h:103-110).
unsafe fn help603b_gc_check_possible_root_no_ref(ref_: *mut c_void) {
    debug_assert!(help603b_gc_type_info(ref_) != HELP603B_GC_REFERENCE);
    if help603b_gc_may_leak(ref_) {
        gc_possible_root(ref_);
    }
}

/// GC_DTOR(p) (zend_types.h:749-758) /
/// GC_DTOR_NO_REF(p) (759-768).
unsafe fn help603b_gc_dtor(p: *mut c_void) {
    if help603b_gc_delref(p) == 0 {
        rc_dtor_func(p);
    } else {
        help603b_gc_check_possible_root(p);
    }
}
unsafe fn help603b_gc_dtor_no_ref(p: *mut c_void) {
    if help603b_gc_delref(p) == 0 {
        rc_dtor_func(p);
    } else {
        help603b_gc_check_possible_root_no_ref(p);
    }
}

/// zend_get_unmangled_property_name
/// (zend_compile.h:977-982), static inline over
/// zend_unmangle_property_name_ex with a NULL
/// prop_len; the zend_result is discarded, as
/// upstream.
unsafe fn help603b_get_unmangled_property_name(
    mangled_prop: *const zend_string,
) -> *const c_char {
    let mut class_name: *const c_char = ::core::ptr::null();
    let mut prop_name: *const c_char = ::core::ptr::null();
    zend_unmangle_property_name_ex(
        mangled_prop,
        &raw mut class_name,
        &raw mut prop_name,
        ::core::ptr::null_mut(),
    );
    prop_name
}

/// ZEND_CALL_USES_STRICT_TYPES(call)
/// (zend_compile.h:716-717):
/// (call->func->common.fn_flags &
/// ZEND_ACC_STRICT_TYPES) != 0. fn_flags@4 is read
/// through the IR module's func_fn_flags.
unsafe fn help603b_call_uses_strict_types(call: *mut zend_execute_data) -> bool {
    php_zend_type_core::flags_any_set(func_fn_flags(help603b_ex_func(call)), HELP603B_ZEND_ACC_STRICT_TYPES)
}

/// zend_copy_to_variable (zend_execute.h:138-163),
/// static inline. ZEND_CONST_COND(x, c) is x at
/// runtime here (value_type is a runtime argument
/// of the helpers in this range; upstream const-
/// propagates it per wrapper, same semantics).
/// Z_OPT_REFCOUNTED_P is type_info & 0xff00 != 0;
/// Z_ADDREF_P is GC_ADDREF of the counted pointer;
/// the efree_size(ref, sizeof(zend_reference)) is
/// _efree in this build (see help603b_zval_unref).
unsafe fn help603b_zend_copy_to_variable(
    variable_ptr: *mut zval,
    mut value: *mut zval,
    value_type: u8,
) {
    let mut ref_: *mut c_void = ::core::ptr::null_mut();
    if value_type & (IS_VAR | IS_CV) != 0 && z_type_p(value) == IS_REFERENCE {
        ref_ = (*value).value.ptr;
        value = help603b_z_refval_p(value);
    }
    help603b_zval_copy_value(variable_ptr, value);
    if value_type == IS_CONST {
        if php_zend_type_core::TypeInfo::new((*variable_ptr).u1.type_info).type_flags() != 0 {
            help603b_gc_addref((*variable_ptr).value.ptr);
        }
    } else if value_type & (IS_CONST | IS_CV) != 0 {
        if php_zend_type_core::TypeInfo::new((*variable_ptr).u1.type_info).type_flags() != 0 {
            help603b_gc_addref((*variable_ptr).value.ptr);
        }
    } else if value_type == IS_VAR && php_zend_type_core::ptr_is_present(ref_.is_null()) {
        if help603b_gc_delref(ref_) == 0 {
            _efree(ref_);
        } else if php_zend_type_core::TypeInfo::new((*variable_ptr).u1.type_info).type_flags() != 0 {
            help603b_gc_addref((*variable_ptr).value.ptr);
        }
    }
}

/// zend_assign_to_variable (zend_execute.h:165-190),
/// static inline. ZEND_REF_HAS_TYPE_SOURCES(ref) is
/// ref->sources.ptr != NULL (zend_execute.h:123-124).
unsafe fn help603b_zend_assign_to_variable(
    mut variable_ptr: *mut zval,
    value: *mut zval,
    value_type: u8,
    strict: bool,
) -> *mut zval {
    // do { if (Z_REFCOUNTED_P(variable_ptr)) { ... } }
    // while (0); the break arm falls to the copy below.
    if php_zend_type_core::value_is_nonzero((*variable_ptr).u1.v.type_flags) {
        let mut break_out = false;
        if z_type_p(variable_ptr) == IS_REFERENCE {
            if *help603b_ref_sources(help603b_z_ref_p(variable_ptr)) != 0 {
                return zend_assign_to_typed_ref(variable_ptr, value, value_type, strict);
            }
            variable_ptr = help603b_z_refval_p(variable_ptr);
            if php_zend_type_core::value_is_zero((*variable_ptr).u1.v.type_flags) {
                break_out = true;
            }
        }
        if !break_out {
            let garbage = (*variable_ptr).value.ptr;
            help603b_zend_copy_to_variable(variable_ptr, value, value_type);
            help603b_gc_dtor_no_ref(garbage);
            return variable_ptr;
        }
    }
    help603b_zend_copy_to_variable(variable_ptr, value, value_type);
    variable_ptr
}

/// zend_assign_to_variable_ex (zend_execute.h:
/// 192-212), static inline. Note the garbage is
/// only recorded, not dtored, on the non-typed-ref
/// path, and *garbage_ptr is left untouched when
/// variable_ptr is not refcounted (the callers in
/// this range pre-initialize it to NULL, as
/// upstream).
unsafe fn help603b_zend_assign_to_variable_ex(
    mut variable_ptr: *mut zval,
    value: *mut zval,
    value_type: u8,
    strict: bool,
    garbage_ptr: *mut *mut c_void,
) -> *mut zval {
    if php_zend_type_core::value_is_nonzero((*variable_ptr).u1.v.type_flags) {
        let mut break_out = false;
        if z_type_p(variable_ptr) == IS_REFERENCE {
            if *help603b_ref_sources(help603b_z_ref_p(variable_ptr)) != 0 {
                return zend_assign_to_typed_ref_ex(
                    variable_ptr,
                    value,
                    value_type,
                    strict,
                    garbage_ptr,
                );
            }
            variable_ptr = help603b_z_refval_p(variable_ptr);
            if php_zend_type_core::value_is_zero((*variable_ptr).u1.v.type_flags) {
                break_out = true;
            }
        }
        if !break_out {
            *garbage_ptr = (*variable_ptr).value.ptr;
        }
    }
    help603b_zend_copy_to_variable(variable_ptr, value, value_type);
    variable_ptr
}

/// zend_vm_stack_free_args (zend_execute.h:397-408),
/// static inline: dtor_nogc each of the
/// ZEND_CALL_NUM_ARGS(call) argument zvals starting
/// at ZEND_CALL_ARG(call, 1) =
/// (zval*)call + ZEND_CALL_FRAME_SLOT
/// (zend_compile.h:691-692,707-708; num_args is
/// This.u2.num_args@44).
unsafe fn help603b_zend_vm_stack_free_args(call: *mut zend_execute_data) {
    let mut num_args =
        *((call as *const u8).add(EX_THIS_NUM_ARGS_OFFSET) as *const u32);
    if php_zend_type_core::value_is_positive(num_args) {
        let mut p = (call as *mut zval).add(ZEND_CALL_FRAME_SLOT as usize);
        loop {
            help603b_zval_ptr_dtor_nogc(p);
            p = p.add(1);
            num_args -= 1;
            if php_zend_type_core::value_is_zero(num_args) {
                break;
            }
        }
    }
}

/// zobj->handlers->get_property_ptr_ptr /
/// read_property / write_property function-pointer
/// reads (handlers@24 in the object, slots at the
/// measured offsets above; typedefs at
/// zend_object_handlers.h:84,93,106).
unsafe fn help603b_handlers(zobj: *mut zend_object) -> *const u8 {
    *((zobj as *const u8).add(OBJ_HANDLERS_OFFSET) as *const *const u8)
}

// ---- zend_jit_helpers.c:2257-2426 ----

/// promotes_to_array (2257-2261), always_inline.
pub unsafe fn promotes_to_array(val: *mut zval) -> bool {
    z_type_p(val) <= IS_FALSE
        || (z_type_p(val) == IS_REFERENCE && z_type_p(help603b_z_refval_p(val)) <= IS_FALSE)
}

/// check_type_array_assignable (2262-2267),
/// always_inline. ZEND_TYPE_IS_SET is
/// (type_mask & _ZEND_TYPE_MASK) != 0
/// (zend_types.h:166-167); ZEND_TYPE_FULL_MASK is
/// type_mask itself (275-276). Upstream returns
/// the int literals 1/0-ish bool; same values.
pub unsafe fn check_type_array_assignable(type_: zend_type) -> bool {
    if php_zend_type_core::flags_are_clear(type_.type_mask, HELP603B_ZEND_TYPE_MASK) {
        return true;
    }
    php_zend_type_core::flags_any_set(type_.type_mask, MAY_BE_ARRAY)
}

/// zend_throw_auto_init_in_prop_error (2269-2278),
/// never_inline cold static. zend_string_release is
/// the IR module's expansion of the always_inline
/// at zend_string.h:415-422.
pub unsafe fn zend_throw_auto_init_in_prop_error(
    prop: *mut zend_property_info,
    type_: *const c_char,
) {
    let type_str = zend_type_to_string((*prop).type_);
    zend_type_error(
        c"Cannot auto-initialize an %s inside property %s::$%s of type %s".as_ptr(),
        type_,
        help603b_prop_ce_name_val(prop),
        help603b_get_unmangled_property_name(help603b_prop_name(prop)),
        help603b_zstr_val(type_str),
    );
    zend_string_release(type_str);
}

/// zend_throw_access_uninit_prop_by_ref_error
/// (2280-2286), never_inline cold static.
pub unsafe fn zend_throw_access_uninit_prop_by_ref_error(prop: *mut zend_property_info) {
    zend_throw_error(
        ::core::ptr::null_mut(),
        c"Cannot access uninitialized non-nullable property %s::$%s by reference".as_ptr(),
        help603b_prop_ce_name_val(prop),
        help603b_get_unmangled_property_name(help603b_prop_name(prop)),
    );
}

/// zend_handle_fetch_obj_flags (2288-2326),
/// never_inline static, #[no_mangle] because the
/// IR module calls it directly (see header). The
/// obj argument is unused upstream (only result /
/// ptr / prop_info / flags are read); kept for the
/// exact signature. EMPTY_SWITCH_DEFAULT_CASE is
/// default: ZEND_UNREACHABLE() (zend_portability.h:
/// 139), i.e. UB for any flags other than
/// ZEND_FETCH_REF (1) / ZEND_FETCH_DIM_WRITE (2) in
/// this ZEND_DEBUG=0 build; the Rust arm keeps the
/// behaviour defined (debug_assert + return true)
/// instead of invoking UB -- see partB-notes.txt.
#[no_mangle]
pub unsafe extern "C" fn zend_handle_fetch_obj_flags(
    result: *mut zval,
    ptr: *mut zval,
    _obj: *mut zend_object,
    prop_info: *mut zend_property_info,
    flags: u32,
) -> bool {
    match flags {
        ZEND_FETCH_DIM_WRITE => {
            if promotes_to_array(ptr) {
                if php_zend_type_core::ptr_is_absent(prop_info.is_null()) {
                    // break
                } else if !check_type_array_assignable((*prop_info).type_) {
                    zend_throw_auto_init_in_prop_error(prop_info, c"array".as_ptr());
                    if php_zend_type_core::ptr_is_present(result.is_null()) {
                        help603b_zval_set_type_info(result, HELP603B_IS_ERROR);
                    }
                    return false;
                }
            }
        }
        ZEND_FETCH_REF => {
            if z_type_p(ptr) != IS_REFERENCE {
                if php_zend_type_core::ptr_is_absent(prop_info.is_null()) {
                    // break
                } else {
                    if z_type_p(ptr) == IS_UNDEF {
                        // ZEND_TYPE_ALLOW_NULL:
                        // type_mask & 0x2 (zend_types.h:290-291).
                        if php_zend_type_core::flags_are_clear((*prop_info).type_.type_mask, HELP603B_ZEND_TYPE_NULLABLE_BIT) {
                            zend_throw_access_uninit_prop_by_ref_error(prop_info);
                            if php_zend_type_core::ptr_is_present(result.is_null()) {
                                help603b_zval_set_type_info(result, HELP603B_IS_ERROR);
                            }
                            return false;
                        }
                        help603b_zval_set_type_info(ptr, IS_NULL as u32);
                    }
                    if php_zend_type_core::flags_any_set((*prop_info).type_.type_mask, HELP603B_ZEND_TYPE_MASK) {
                        help603b_zval_new_ref(ptr, ptr);
                        // ZEND_REF_ADD_TYPE_SOURCE(
                        // Z_REF_P(ptr), prop_info)
                        zend_ref_add_type_source(
                            help603b_ref_sources(help603b_z_ref_p(ptr)) as *mut c_void,
                            prop_info,
                        );
                    }
                }
            }
        }
        _ => {
            debug_assert!(false, "EMPTY_SWITCH_DEFAULT_CASE: flags={flags}");
        }
    }
    true
}

/// zend_jit_fetch_obj_w_slow (2328-2377).
/// CACHE_ADDR(num) is (void**)((char*)
/// EX(run_time_cache) + num) (zend_execute.h:524-525)
/// with num = extended_value & ~ZEND_FETCH_OBJ_FLAGS;
/// CACHED_PTR_EX(slot) is slot[0] (545-546), here
/// cache_slot[2]. The ZEND_ASSERT(cache_slot) is an
/// assume in this build, kept as debug_assert!.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_fetch_obj_w_slow(zobj: *mut zend_object) {
    let execute_data = help603b_eg_current_execute_data();
    let opline = help603b_ex_opline(execute_data);
    let name = help603b_z_str_p(help603b_rt_constant(opline));
    let result = help603b_ex_var(execute_data, (*opline).result.var);
    let rtc = *((execute_data as *const u8).add(EX_RUN_TIME_CACHE_OFFSET)
        as *const *mut u8);
    let cache_slot = rtc.add(((*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS) as usize)
        as *mut *mut c_void;
    debug_assert!(php_zend_type_core::ptr_is_present(cache_slot.is_null()));

    let handlers = help603b_handlers(zobj);
    let get_property_ptr_ptr: unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        c_int,
        *mut *mut c_void,
    ) -> *mut zval = ::core::mem::transmute(
        *(handlers.add(HELP603B_HANDLERS_GET_PROPERTY_PTR_PTR_OFFSET)
            as *const *const c_void),
    );
    let mut retval = get_property_ptr_ptr(zobj, name, BP_VAR_W as c_int, cache_slot);
    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
        let read_property: unsafe extern "C" fn(
            *mut zend_object,
            *mut zend_string,
            c_int,
            *mut *mut c_void,
            *mut zval,
        ) -> *mut zval = ::core::mem::transmute(
            *(handlers.add(HELP603B_HANDLERS_READ_PROPERTY_OFFSET) as *const *const c_void),
        );
        retval = read_property(zobj, name, BP_VAR_W as c_int, cache_slot, result);
        if retval == result {
            if z_type_p(retval) == IS_REFERENCE && help603b_z_refcount_p(retval) == 1 {
                help603b_zval_unref(retval);
            }
            return;
        }
        if help603b_eg_exception() {
            help603b_zval_set_type_info(result, HELP603B_IS_ERROR);
            return;
        }
    } else if z_type_p(retval) == HELP603B_IS_ERROR as u8 {
        // Z_ISERROR_P: Z_TYPE_P == _IS_ERROR (15).
        help603b_zval_set_type_info(result, HELP603B_IS_ERROR);
        return;
    }

    help603b_zval_set_ptr_type(result, retval as *mut c_void, IS_INDIRECT as u32);

    // Support for typed properties
    let flags = (*opline).extended_value & ZEND_FETCH_OBJ_FLAGS;
    if php_zend_type_core::value_is_nonzero(flags) {
        let prop_info = *cache_slot.add(2) as *mut zend_property_info;
        if php_zend_type_core::ptr_is_present(prop_info.is_null())
            && !zend_handle_fetch_obj_flags(result, retval, zobj, prop_info, flags)
        {
            return;
        }
    }

    if z_type_p(retval) == IS_UNDEF {
        help603b_zval_set_type_info(retval, IS_NULL as u32);
    }
}

/// zend_jit_check_array_promotion (2379-2400). The
/// promotes test is spelled out upstream rather
/// than calling promotes_to_array; kept spelled
/// out. Note this one does not go through
/// zend_throw_auto_init_in_prop_error either: the
/// message is inlined with "array" baked in.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_check_array_promotion(
    val: *mut zval,
    prop: *mut zend_property_info,
) {
    let execute_data = help603b_eg_current_execute_data();
    let opline = help603b_ex_opline(execute_data);
    let result = help603b_ex_var(execute_data, (*opline).result.var);

    if (z_type_p(val) <= IS_FALSE
        || (z_type_p(val) == IS_REFERENCE && z_type_p(help603b_z_refval_p(val)) <= IS_FALSE))
        && php_zend_type_core::flags_any_set((*prop).type_.type_mask, HELP603B_ZEND_TYPE_MASK)
        && php_zend_type_core::flags_are_clear((*prop).type_.type_mask, MAY_BE_ARRAY)
    {
        let type_str = zend_type_to_string((*prop).type_);
        zend_type_error(
            c"Cannot auto-initialize an array inside property %s::$%s of type %s".as_ptr(),
            help603b_prop_ce_name_val(prop),
            help603b_get_unmangled_property_name(help603b_prop_name(prop)),
            help603b_zstr_val(type_str),
        );
        zend_string_release(type_str);
        help603b_zval_set_type_info(result, HELP603B_IS_ERROR);
    } else {
        help603b_zval_set_ptr_type(result, val as *mut c_void, IS_INDIRECT as u32);
    }
}

/// zend_jit_create_typed_ref (2402-2409).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_create_typed_ref(
    val: *mut zval,
    prop: *mut zend_property_info,
    result: *mut zval,
) {
    if z_type_p(val) != IS_REFERENCE {
        help603b_zval_new_ref(val, val);
        zend_ref_add_type_source(
            help603b_ref_sources(help603b_z_ref_p(val)) as *mut c_void,
            prop,
        );
    }
    help603b_zval_set_ptr_type(result, val as *mut c_void, IS_INDIRECT as u32);
}

/// zend_jit_extract_helper (2411-2421). garbage is
/// zend_refcounted* upstream, spelled *mut c_void
/// (no such view in the IR module); rc_dtor_func
/// takes it unconditionally, even when the result
/// was not IS_INDIRECT.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_extract_helper(garbage: *mut c_void) {
    let execute_data = help603b_eg_current_execute_data();
    let opline = help603b_ex_opline(execute_data);
    let zv = help603b_ex_var(execute_data, (*opline).result.var);

    if z_type_p(zv) == IS_INDIRECT {
        help603b_zval_copy(zv, (*zv).value.ptr as *mut zval);
    }
    rc_dtor_func(garbage);
}

/// zend_jit_vm_stack_free_args_helper (2423-2426):
/// zend_vm_stack_free_args(call), expanded above.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_vm_stack_free_args_helper(
    call: *mut zend_execute_data,
) {
    help603b_zend_vm_stack_free_args(call);
}

// ---- zend_jit_helpers.c:2428-2512: typed-ref
// ---- assignment families ----
//
// The stack zval locals (variable / tmp / z_copy)
// are zero-initialized here where upstream leaves
// them uninitialized; every path writes value +
// type_info before reading, and u2 is never read
// (ZVAL_COPY / ZVAL_COPY_VALUE do not copy it), so
// the zeroed u2 is unobservable. See notes.

/// zend_jit_assign_to_typed_ref_helper (2428-2434),
/// always_inline.
pub unsafe fn zend_jit_assign_to_typed_ref_helper(
    ref_: *mut zend_reference,
    value: *mut zval,
    value_type: u8,
) -> *mut zval {
    let mut variable: zval = ::core::mem::zeroed();
    help603b_zval_set_ptr_type(
        &raw mut variable,
        ref_ as *mut c_void,
        IS_REFERENCE_EX,
    );
    help603b_zend_assign_to_variable(
        &raw mut variable,
        value,
        value_type,
        help603b_call_uses_strict_types(help603b_eg_current_execute_data()),
    )
}

/// zend_jit_assign_const_to_typed_ref (2436-2439).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_const_to_typed_ref(
    ref_: *mut zend_reference,
    value: *mut zval,
) -> *mut zval {
    zend_jit_assign_to_typed_ref_helper(ref_, value, IS_CONST)
}

/// zend_jit_assign_tmp_to_typed_ref (2441-2444).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_tmp_to_typed_ref(
    ref_: *mut zend_reference,
    value: *mut zval,
) -> *mut zval {
    zend_jit_assign_to_typed_ref_helper(ref_, value, IS_TMP_VAR)
}

/// zend_jit_assign_var_to_typed_ref (2446-2449).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_var_to_typed_ref(
    ref_: *mut zend_reference,
    value: *mut zval,
) -> *mut zval {
    zend_jit_assign_to_typed_ref_helper(ref_, value, IS_VAR)
}

/// The IS_UNDEF arm shared by the two assign_cv
/// wrappers (2453-2465 and 2499-2511), spelled out
/// in each below to keep the upstream bodies
/// auditable; only the var selection is shared.
/// The ZEND_ASSERT((opline+1)->opcode ==
/// ZEND_OP_DATA) is an assume in this build, kept
/// as debug_assert!.
unsafe fn help603b_assign_cv_undef_var(opline: *const zend_op) -> u32 {
    if (*opline).opcode == ZEND_ASSIGN {
        (*opline).op2.var
    } else {
        debug_assert!((*opline.add(1)).opcode == ZEND_OP_DATA);
        (*opline.add(1)).op1.var
    }
}

/// zend_jit_assign_cv_to_typed_ref (2451-2466).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_cv_to_typed_ref(
    ref_: *mut zend_reference,
    mut value: *mut zval,
) -> *mut zval {
    if z_type_p(value) == IS_UNDEF {
        let opline = help603b_ex_opline(help603b_eg_current_execute_data());
        let var = help603b_assign_cv_undef_var(opline);
        zend_jit_undefined_op_helper(var);
        value = help603b_eg_uninitialized_zval();
    }
    zend_jit_assign_to_typed_ref_helper(ref_, value, IS_CV)
}

/// zend_jit_assign_to_typed_ref2_helper
/// (2468-2480), always_inline. ZVAL_COPY(result,
/// ret) runs before the garbage GC_DTOR, as
/// upstream.
pub unsafe fn zend_jit_assign_to_typed_ref2_helper(
    ref_: *mut zend_reference,
    value: *mut zval,
    result: *mut zval,
    value_type: u8,
) -> *mut zval {
    let mut variable: zval = ::core::mem::zeroed();
    let mut garbage: *mut c_void = ::core::ptr::null_mut();
    help603b_zval_set_ptr_type(
        &raw mut variable,
        ref_ as *mut c_void,
        IS_REFERENCE_EX,
    );
    let ret = help603b_zend_assign_to_variable_ex(
        &raw mut variable,
        value,
        value_type,
        help603b_call_uses_strict_types(help603b_eg_current_execute_data()),
        &raw mut garbage,
    );
    help603b_zval_copy(result, ret);
    if php_zend_type_core::ptr_is_present(garbage.is_null()) {
        help603b_gc_dtor(garbage);
    }
    ret
}

/// zend_jit_assign_const_to_typed_ref2 (2482-2485).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_const_to_typed_ref2(
    ref_: *mut zend_reference,
    value: *mut zval,
    result: *mut zval,
) -> *mut zval {
    zend_jit_assign_to_typed_ref2_helper(ref_, value, result, IS_CONST)
}

/// zend_jit_assign_tmp_to_typed_ref2 (2487-2490).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_tmp_to_typed_ref2(
    ref_: *mut zend_reference,
    value: *mut zval,
    result: *mut zval,
) -> *mut zval {
    zend_jit_assign_to_typed_ref2_helper(ref_, value, result, IS_TMP_VAR)
}

/// zend_jit_assign_var_to_typed_ref2 (2492-2495).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_var_to_typed_ref2(
    ref_: *mut zend_reference,
    value: *mut zval,
    result: *mut zval,
) -> *mut zval {
    zend_jit_assign_to_typed_ref2_helper(ref_, value, result, IS_VAR)
}

/// zend_jit_assign_cv_to_typed_ref2 (2497-2512).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_cv_to_typed_ref2(
    ref_: *mut zend_reference,
    mut value: *mut zval,
    result: *mut zval,
) -> *mut zval {
    if z_type_p(value) == IS_UNDEF {
        let opline = help603b_ex_opline(help603b_eg_current_execute_data());
        let var = help603b_assign_cv_undef_var(opline);
        zend_jit_undefined_op_helper(var);
        value = help603b_eg_uninitialized_zval();
    }
    zend_jit_assign_to_typed_ref2_helper(ref_, value, result, IS_CV)
}

// ---- zend_jit_helpers.c:2514-2671: typed-ref
// ---- inc/dec and assign-op ----

/// zend_jit_get_prop_not_accepting_double
/// (2514-2523). ZEND_REF_FOREACH_TYPE_SOURCES
/// (zend_execute.h:601-620): sources.ptr NULL means
/// no sources; the low bit set means a
/// zend_property_info_list (num@0, num_allocated@8,
/// ptr[1]@16; zend_types.h:606-619) with the bit
/// masked off, otherwise the word is the single
/// zend_property_info*. The early return inside
/// the loop is upstream's.
pub unsafe fn zend_jit_get_prop_not_accepting_double(
    ref_: *mut zend_reference,
) -> *mut zend_property_info {
    let sources = *help603b_ref_sources(ref_);
    if php_zend_type_core::value_is_nonzero(sources) {
        if sources & 0x1 != 0 {
            let list = (sources & !0x1) as *const u8;
            let num = *(list as *const usize);
            let ptrs = list.add(16) as *const *mut zend_property_info;
            let mut i = 0usize;
            while i < num {
                let prop = *ptrs.add(i);
                if php_zend_type_core::flags_are_clear((*prop).type_.type_mask, MAY_BE_DOUBLE) {
                    return prop;
                }
                i += 1;
            }
        } else {
            let prop = sources as *mut zend_property_info;
            if php_zend_type_core::flags_are_clear((*prop).type_.type_mask, MAY_BE_DOUBLE) {
                return prop;
            }
        }
    }
    ::core::ptr::null_mut()
}

/// zend_jit_throw_inc_ref_error (2525-2535), cold
/// static. The ref argument is unused upstream;
/// kept for the exact signature.
pub unsafe fn zend_jit_throw_inc_ref_error(
    _ref: *mut zend_reference,
    error_prop: *mut zend_property_info,
) {
    let type_str = zend_type_to_string((*error_prop).type_);
    zend_type_error(
        c"Cannot increment a reference held by property %s::$%s of type %s past its maximal value"
            .as_ptr(),
        help603b_prop_ce_name_val(error_prop),
        help603b_get_unmangled_property_name(help603b_prop_name(error_prop)),
        help603b_zstr_val(type_str),
    );
    zend_string_release(type_str);
}

/// zend_jit_throw_dec_ref_error (2537-2547), cold
/// static. The ref argument is unused upstream.
pub unsafe fn zend_jit_throw_dec_ref_error(
    _ref: *mut zend_reference,
    error_prop: *mut zend_property_info,
) {
    let type_str = zend_type_to_string((*error_prop).type_);
    zend_type_error(
        c"Cannot decrement a reference held by property %s::$%s of type %s past its minimal value"
            .as_ptr(),
        help603b_prop_ce_name_val(error_prop),
        help603b_get_unmangled_property_name(help603b_prop_name(error_prop)),
        help603b_zstr_val(type_str),
    );
    zend_string_release(type_str);
}

/// zend_jit_pre_inc_typed_ref (2549-2573). ret may
/// be NULL. On the overflow-error arm tmp is
/// deliberately not dtored upstream (it holds the
/// pre-increment long copy); kept. The
/// increment_function zend_result is discarded, as
/// upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_pre_inc_typed_ref(
    ref_: *mut zend_reference,
    ret: *mut zval,
) {
    let var_ptr = help603b_ref_val(ref_);
    let mut tmp: zval = ::core::mem::zeroed();
    help603b_zval_copy(&raw mut tmp, var_ptr);
    increment_function(var_ptr);
    if z_type_p(var_ptr) == IS_DOUBLE && z_type_p(&raw const tmp) == IS_LONG {
        let error_prop = zend_jit_get_prop_not_accepting_double(ref_);
        if php_zend_type_core::ptr_is_present(error_prop.is_null()) {
            zend_jit_throw_inc_ref_error(ref_, error_prop);
            help603b_zval_long(var_ptr, zend_long::MAX);
        }
    } else if !zend_verify_ref_assignable_zval(
        ref_,
        var_ptr,
        help603b_call_uses_strict_types(help603b_eg_current_execute_data()),
    ) {
        zval_ptr_dtor(var_ptr);
        help603b_zval_copy_value(var_ptr, &raw const tmp);
    } else {
        zval_ptr_dtor(&raw mut tmp);
    }
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        help603b_zval_copy(ret, var_ptr);
    }
}

/// zend_jit_pre_dec_typed_ref (2575-2599). Same
/// shape as pre_inc with decrement / ZEND_LONG_MIN.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_pre_dec_typed_ref(
    ref_: *mut zend_reference,
    ret: *mut zval,
) {
    let var_ptr = help603b_ref_val(ref_);
    let mut tmp: zval = ::core::mem::zeroed();
    help603b_zval_copy(&raw mut tmp, var_ptr);
    decrement_function(var_ptr);
    if z_type_p(var_ptr) == IS_DOUBLE && z_type_p(&raw const tmp) == IS_LONG {
        let error_prop = zend_jit_get_prop_not_accepting_double(ref_);
        if php_zend_type_core::ptr_is_present(error_prop.is_null()) {
            zend_jit_throw_dec_ref_error(ref_, error_prop);
            help603b_zval_long(var_ptr, zend_long::MIN);
        }
    } else if !zend_verify_ref_assignable_zval(
        ref_,
        var_ptr,
        help603b_call_uses_strict_types(help603b_eg_current_execute_data()),
    ) {
        zval_ptr_dtor(var_ptr);
        help603b_zval_copy_value(var_ptr, &raw const tmp);
    } else {
        zval_ptr_dtor(&raw mut tmp);
    }
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        help603b_zval_copy(ret, var_ptr);
    }
}

/// zend_jit_post_inc_typed_ref (2601-2618). ret is
/// dereferenced unconditionally (unlike the pre
/// forms); a NULL ret is upstream UB, kept. There
/// is no tmp dtor arm: ret holds the old value.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_post_inc_typed_ref(
    ref_: *mut zend_reference,
    ret: *mut zval,
) {
    let var_ptr = help603b_ref_val(ref_);
    help603b_zval_copy(ret, var_ptr);
    increment_function(var_ptr);
    if z_type_p(var_ptr) == IS_DOUBLE && z_type_p(ret) == IS_LONG {
        let error_prop = zend_jit_get_prop_not_accepting_double(ref_);
        if php_zend_type_core::ptr_is_present(error_prop.is_null()) {
            zend_jit_throw_inc_ref_error(ref_, error_prop);
            help603b_zval_long(var_ptr, zend_long::MAX);
        }
    } else if !zend_verify_ref_assignable_zval(
        ref_,
        var_ptr,
        help603b_call_uses_strict_types(help603b_eg_current_execute_data()),
    ) {
        zval_ptr_dtor(var_ptr);
        help603b_zval_copy_value(var_ptr, ret);
    }
}

/// zend_jit_post_dec_typed_ref (2620-2637).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_post_dec_typed_ref(
    ref_: *mut zend_reference,
    ret: *mut zval,
) {
    let var_ptr = help603b_ref_val(ref_);
    help603b_zval_copy(ret, var_ptr);
    decrement_function(var_ptr);
    if z_type_p(var_ptr) == IS_DOUBLE && z_type_p(ret) == IS_LONG {
        let error_prop = zend_jit_get_prop_not_accepting_double(ref_);
        if php_zend_type_core::ptr_is_present(error_prop.is_null()) {
            zend_jit_throw_dec_ref_error(ref_, error_prop);
            help603b_zval_long(var_ptr, zend_long::MIN);
        }
    } else if !zend_verify_ref_assignable_zval(
        ref_,
        var_ptr,
        help603b_call_uses_strict_types(help603b_eg_current_execute_data()),
    ) {
        zval_ptr_dtor(var_ptr);
        help603b_zval_copy_value(var_ptr, ret);
    }
}

/// zend_jit_assign_op_to_typed_ref (2639-2657).
/// The binary_op == concat_function comparison is
/// a function-address comparison upstream; the
/// binary_op_type (IR module) is an Option<fn>, so
/// addresses are compared. Calling through a NULL
/// binary_op is upstream UB; unwrap_unchecked
/// keeps that shape (caller invariant). The
/// zend_result of the op is discarded, as upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_op_to_typed_ref(
    ref_: *mut zend_reference,
    val: *mut zval,
    binary_op: binary_op_type,
) {
    let mut z_copy: zval = ::core::mem::zeroed();
    // Make sure that in-place concatenation is used
    // if the LHS is a string.
    if binary_op.map(|f| f as usize) == Some(concat_function as *const () as usize)
        && z_type_p(help603b_ref_val(ref_)) == IS_STRING
    {
        concat_function(help603b_ref_val(ref_), help603b_ref_val(ref_), val);
        debug_assert!(
            z_type_p(help603b_ref_val(ref_)) == IS_STRING,
            "Concat should return string"
        );
        return;
    }
    binary_op.unwrap_unchecked()(&raw mut z_copy, help603b_ref_val(ref_), val);
    if zend_verify_ref_assignable_zval(
        ref_,
        &raw mut z_copy,
        help603b_call_uses_strict_types(help603b_eg_current_execute_data()),
    ) {
        zval_ptr_dtor(help603b_ref_val(ref_));
        help603b_zval_copy_value(help603b_ref_val(ref_), &raw const z_copy);
    } else {
        zval_ptr_dtor(&raw mut z_copy);
    }
}

/// zend_jit_assign_op_to_typed_ref_tmp (2659-2671).
/// No concat fast path here; val is dtored (nogc)
/// on every path, as upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_op_to_typed_ref_tmp(
    ref_: *mut zend_reference,
    val: *mut zval,
    binary_op: binary_op_type,
) {
    let mut z_copy: zval = ::core::mem::zeroed();
    binary_op.unwrap_unchecked()(&raw mut z_copy, help603b_ref_val(ref_), val);
    if zend_verify_ref_assignable_zval(
        ref_,
        &raw mut z_copy,
        help603b_call_uses_strict_types(help603b_eg_current_execute_data()),
    ) {
        zval_ptr_dtor(help603b_ref_val(ref_));
        help603b_zval_copy_value(help603b_ref_val(ref_), &raw const z_copy);
    } else {
        zval_ptr_dtor(&raw mut z_copy);
    }
    help603b_zval_ptr_dtor_nogc(val);
}

// ---- zend_jit_helpers.c:2673-2765: invalid-use
// ---- reporters and prepare_assign_dim_ref ----

/// zend_jit_only_vars_by_reference (2673-2677).
/// The new reference is created before the notice,
/// as upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_only_vars_by_reference(arg: *mut zval) {
    help603b_zval_new_ref(arg, arg);
    zend_error(
        HELP603B_E_NOTICE,
        c"Only variables should be passed by reference".as_ptr(),
    );
}

/// zend_jit_invalid_array_use (2679-2685).
/// Warning should not occur on null.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_invalid_array_use(container: *const zval) {
    if z_type_p(container) != IS_NULL {
        zend_error(
            E_WARNING,
            c"Cannot use %s as array".as_ptr(),
            zend_zval_type_name(container),
        );
    }
}

/// zend_jit_invalid_array_access (2687-2690).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_invalid_array_access(container: *mut zval) {
    zend_error(
        E_WARNING,
        c"Trying to access array offset on %s".as_ptr(),
        zend_zval_value_name(container),
    );
}

/// zend_jit_nan_coerced_to_type_warning
/// (2692-2695): zend_nan_coerced_to_type_warning(
/// _IS_BOOL).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_nan_coerced_to_type_warning() {
    zend_nan_coerced_to_type_warning(HELP603B_IS_BOOL);
}

/// zend_jit_invalid_property_read (2697-2700).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_invalid_property_read(
    container: *mut zval,
    property_name: *const c_char,
) {
    zend_error(
        E_WARNING,
        c"Attempt to read property \"%s\" on %s".as_ptr(),
        property_name,
        zend_zval_value_name(container),
    );
}

/// zend_jit_invalid_property_write (2702-2707).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_invalid_property_write(
    container: *mut zval,
    property_name: *const c_char,
) {
    zend_throw_error(
        ::core::ptr::null_mut(),
        c"Attempt to modify property \"%s\" on %s".as_ptr(),
        property_name,
        zend_zval_value_name(container),
    );
}

/// zend_jit_invalid_property_incdec (2709-2728).
/// EX(func)->op_array.vars is the vars pointer at
/// op_array+128 (OP_ARRAY_VARS_OFFSET in the IR
/// module; func and op_array share the address).
/// The throw happens before the op1 dtor, and the
/// result UNDEF write before the throw, as
/// upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_invalid_property_incdec(
    container: *mut zval,
    property_name: *const c_char,
) {
    let execute_data = help603b_eg_current_execute_data();
    let opline = help603b_ex_opline(execute_data);
    if z_type_p(container) == IS_UNDEF && (*opline).op1_type == IS_CV {
        let vars = *((help603b_ex_func(execute_data) as *const u8)
            .add(OP_ARRAY_VARS_OFFSET) as *const *mut *mut zend_string);
        let cv = *vars.add(help603b_ex_var_to_num((*opline).op1.var) as usize);
        zend_error_unchecked(E_WARNING, c"Undefined variable $%S".as_ptr(), cv);
    }
    if (*opline).result_type & (IS_VAR | IS_TMP_VAR) != 0 {
        help603b_zval_set_type_info(
            help603b_ex_var(execute_data, (*opline).result.var),
            IS_UNDEF as u32,
        );
    }
    zend_throw_error(
        ::core::ptr::null_mut(),
        c"Attempt to increment/decrement property \"%s\" on %s".as_ptr(),
        property_name,
        zend_zval_value_name(container),
    );
    if (*opline).op1_type == IS_VAR {
        help603b_zval_ptr_dtor_nogc(help603b_ex_var(execute_data, (*opline).op1.var));
    }
}

/// zend_jit_invalid_property_assign (2730-2735).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_invalid_property_assign(
    container: *mut zval,
    property_name: *const c_char,
) {
    zend_throw_error(
        ::core::ptr::null_mut(),
        c"Attempt to assign property \"%s\" on %s".as_ptr(),
        property_name,
        zend_zval_value_name(container),
    );
}

/// zend_jit_invalid_property_assign_op (2737-2745).
/// EG(current_execute_data) is re-read for the
/// undefined-op var, as upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_invalid_property_assign_op(
    container: *mut zval,
    property_name: *const c_char,
) {
    if z_type_p(container) == IS_UNDEF {
        let execute_data = help603b_eg_current_execute_data();
        zend_jit_undefined_op_helper((*help603b_ex_opline(execute_data)).op1.var);
    }
    zend_jit_invalid_property_assign(container, property_name);
}

/// zend_jit_prepare_assign_dim_ref (2747-2765).
/// zend_new_array(8) with the constant 8 <=
/// HT_MIN_SIZE (8) is _zend_new_array_0() in this
/// build (zend_hash.h:345-356, !ZEND_DEBUG &&
/// HAVE_BUILTIN_CONSTANT_P). The false arm installs
/// the array before the deprecation error and
/// returns NULL if that raised, leaving the array
/// in place, as upstream. ref is a zval* (not a
/// zend_reference*) upstream; Z_REF_P(ref) is its
/// value word.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_prepare_assign_dim_ref(ref_: *mut zval) -> *mut zval {
    let val = help603b_z_refval_p(ref_);
    if z_type_p(val) <= IS_FALSE {
        if *help603b_ref_sources(help603b_z_ref_p(ref_)) != 0
            && !zend_verify_ref_array_assignable(help603b_z_ref_p(ref_))
        {
            return ::core::ptr::null_mut();
        }
        if z_type_p(val) == IS_FALSE {
            help603b_zval_set_ptr_type(
                val,
                _zend_new_array_0() as *mut c_void,
                IS_ARRAY_EX,
            );
            zend_false_to_array_deprecated();
            if help603b_eg_exception() {
                return ::core::ptr::null_mut();
            }
        } else {
            help603b_zval_set_ptr_type(
                val,
                _zend_new_array_0() as *mut c_void,
                IS_ARRAY_EX,
            );
        }
    }
    val
}

// ---- zend_jit_helpers.c:2767-2898: pre_inc/dec,
// ---- array free/dup/merge, assign_obj, typed prop

/// zend_jit_pre_inc (2767-2771). ret is
/// dereferenced unconditionally; the
/// increment_function zend_result is discarded.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_pre_inc(var_ptr: *mut zval, ret: *mut zval) {
    increment_function(var_ptr);
    help603b_zval_copy(ret, var_ptr);
}

/// zend_jit_pre_dec (2773-2777).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_pre_dec(var_ptr: *mut zval, ret: *mut zval) {
    decrement_function(var_ptr);
    help603b_zval_copy(ret, var_ptr);
}

// HT_POISONED_PTR (2779): ((HashTable*)(intptr_t)-1).

/// _zend_hash_iterators_remove (2781-2792),
/// never_inline static. The end pointer is
/// EG(ht_iterators) + EG(ht_iterators_used)
/// (used, not count), and matching slots are
/// poisoned in place, as upstream.
pub unsafe fn _zend_hash_iterators_remove(ht: *mut HashTable) {
    let mut iter = help603b_eg_ptr(HELP603B_EG_HT_ITERATORS_OFFSET)
        as *mut help603b_hash_table_iterator;
    let used = *((&raw const executor_globals as *const u8)
        .add(HELP603B_EG_HT_ITERATORS_USED_OFFSET) as *const u32);
    let end = iter.add(used as usize);
    while iter != end {
        if (*iter).ht == ht {
            (*iter).ht = -1isize as *mut HashTable;
        }
        iter = iter.add(1);
    }
}

/// zend_jit_array_free (2794-2804).
/// GC_REMOVE_FROM_BUFFER(ht) (zend_gc.h:77-83):
/// gc_remove_from_buffer iff GC_TYPE_INFO(ht) &
/// GC_INFO_MASK. HT_HAS_ITERATORS is
/// u.v.nIteratorsCount != 0 (zend_hash.h:79-80).
/// HT_GET_DATA_ADDR(ht) is (char*)arData -
/// HT_HASH_SIZE(nTableMask), HT_HASH_SIZE(m) =
/// ((size_t)-(uint32_t)m) * sizeof(uint32_t)
/// (zend_types.h:578-580,489-490). FREE_HASHTABLE
/// is efree_size(ht, sizeof(HashTable))
/// (zend_alloc.h:284-285), _efree here.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_array_free(ht: *mut HashTable) {
    if php_zend_type_core::flags_any_set(help603b_gc_type_info(ht as *const c_void), HELP603B_GC_INFO_MASK) {
        gc_remove_from_buffer(ht as *mut c_void);
    }
    if *((ht as *const u8).add(HELP603B_HT_N_ITERATORS_COUNT_OFFSET)) != 0 {
        _zend_hash_iterators_remove(ht);
    }
    let flags = *((ht as *const u8).add(HASH_TABLE_U_FLAGS_OFFSET) as *const u32);
    if php_zend_type_core::flags_are_clear(flags, HELP603B_HASH_FLAG_UNINITIALIZED) {
        let ar_data = *((ht as *const u8).add(HASH_TABLE_AR_PACKED_OFFSET)
            as *const *mut u8);
        let n_table_mask =
            *((ht as *const u8).add(HELP603B_HT_N_TABLE_MASK_OFFSET) as *const i32);
        let hash_size = (n_table_mask as u32).wrapping_neg() as usize * 4;
        _efree(ar_data.sub(hash_size) as *mut c_void);
    }
    _efree(ht as *mut c_void);
}

/// zend_jit_zval_array_dup (2806-2815).
/// Z_TRY_DELREF_P(arr) (zend_types.h:1336-1342):
/// GC_DELREF of the counted pointer iff refcounted
/// (no dtor at zero -- the dup replaces it).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_zval_array_dup(arr: *mut zval) -> *mut HashTable {
    if php_zend_type_core::value_is_nonzero((*arr).u1.v.type_flags) {
        help603b_gc_delref((*arr).value.ptr);
    }
    let ht = zend_array_dup((*arr).value.ptr as *const HashTable);
    help603b_zval_set_ptr_type(arr, ht as *mut c_void, IS_ARRAY_EX);
    ht
}

/// zend_jit_add_arrays_helper (2817-2823).
/// zend_array is a typedef of HashTable
/// (zend_types.h:408); zend_hash_merge's overwrite
/// argument is the int literal 0 upstream, false
/// here.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_add_arrays_helper(
    op1: *mut HashTable,
    op2: *mut HashTable,
) -> *mut HashTable {
    let res = zend_array_dup(op1);
    zend_hash_merge(res, op2, Some(zval_add_ref), false);
    res
}

/// zend_jit_assign_obj_helper (2825-2839). The
/// ZEND_ASSERT(op_data->opcode == ZEND_OP_DATA &&
/// op_data->op1_type == IS_CV) is an assume in
/// this build, kept as debug_assert!. ZVAL_DEREF
/// (zend_types.h:1518-1523) reassigns the local
/// value pointer to the reference's val.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_obj_helper(
    zobj: *mut zend_object,
    name: *mut zend_string,
    mut value: *mut zval,
    cache_slot: *mut *mut c_void,
    result: *mut zval,
) {
    if z_type_p(value) == IS_UNDEF {
        let op_data = help603b_ex_opline(help603b_eg_current_execute_data()).add(1);
        debug_assert!((*op_data).opcode == ZEND_OP_DATA && (*op_data).op1_type == IS_CV);
        zend_jit_undefined_op_helper((*op_data).op1.var);
        value = help603b_eg_uninitialized_zval();
    }
    if z_type_p(value) == IS_REFERENCE {
        value = help603b_z_refval_p(value);
    }
    let handlers = help603b_handlers(zobj);
    let write_property: unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut zval,
        *mut *mut c_void,
    ) -> *mut zval = ::core::mem::transmute(
        *(handlers.add(HELP603B_HANDLERS_WRITE_PROPERTY_OFFSET) as *const *const c_void),
    );
    value = write_property(zobj, name, value, cache_slot);
    if php_zend_type_core::ptr_is_present(result.is_null()) && php_zend_type_core::ptr_is_present(value.is_null()) {
        help603b_zval_copy_deref(result, value);
    }
}

/// verify_readonly_and_avis (2841-2855),
/// always_inline. Z_PROP_FLAG_P(property_val) is
/// property_val->u2 (zend_types.h:1624).
pub unsafe fn verify_readonly_and_avis(
    property_val: *mut zval,
    info: *mut zend_property_info,
    indirect: bool,
) -> bool {
    if (*info).flags & (ZEND_ACC_READONLY | ZEND_ACC_PPP_SET_MASK) != 0 {
        if php_zend_type_core::flags_any_set((*info).flags, ZEND_ACC_READONLY)
            && php_zend_type_core::flags_are_clear((*property_val).u2, HELP603B_IS_PROP_REINITABLE)
        {
            zend_readonly_property_modification_error(info);
            return false;
        }
        if php_zend_type_core::flags_any_set((*info).flags, ZEND_ACC_PPP_SET_MASK)
            && !zend_asymmetric_property_has_set_access(info)
        {
            let operation = if indirect {
                c"indirectly modify".as_ptr()
            } else {
                c"modify".as_ptr()
            };
            zend_asymmetric_visibility_property_modification_error(info, operation);
            return false;
        }
    }
    true
}

/// zend_jit_assign_to_typed_prop (2857-2898).
/// EX_USES_STRICT_TYPES() uses the execute_data
/// captured at entry (zend_compile.h:719-720),
/// evaluated fresh at each use upstream; the func
/// cannot change in between, and it is re-read
/// here at the same points. The reinitable flag
/// is cleared only after the type check passes,
/// and ZVAL_COPY_DEREF(result, value) runs before
/// the garbage GC_DTOR, as upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_to_typed_prop(
    property_val: *mut zval,
    info: *mut zend_property_info,
    mut value: *mut zval,
    result: *mut zval,
) {
    let execute_data = help603b_eg_current_execute_data();
    let mut garbage: *mut c_void = ::core::ptr::null_mut();
    let mut tmp: zval = ::core::mem::zeroed();

    if z_type_p(value) == IS_UNDEF {
        let op_data = help603b_ex_opline(execute_data).add(1);
        debug_assert!((*op_data).opcode == ZEND_OP_DATA && (*op_data).op1_type == IS_CV);
        zend_jit_undefined_op_helper((*op_data).op1.var);
        value = help603b_eg_uninitialized_zval();
    }

    if !verify_readonly_and_avis(property_val, info, false) {
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            help603b_zval_set_type_info(result, IS_UNDEF as u32);
        }
        return;
    }

    if z_type_p(value) == IS_REFERENCE {
        value = help603b_z_refval_p(value);
    }
    help603b_zval_copy(&raw mut tmp, value);

    if !zend_verify_property_type(
        info,
        &raw mut tmp,
        help603b_call_uses_strict_types(execute_data),
    ) {
        zval_ptr_dtor(&raw mut tmp);
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            help603b_zval_set_type_info(result, IS_NULL as u32);
        }
        return;
    }

    (*property_val).u2 &= !HELP603B_IS_PROP_REINITABLE;

    value = help603b_zend_assign_to_variable_ex(
        property_val,
        &raw mut tmp,
        IS_TMP_VAR,
        help603b_call_uses_strict_types(execute_data),
        &raw mut garbage,
    );
    if php_zend_type_core::ptr_is_present(result.is_null()) {
        help603b_zval_copy_deref(result, value);
    }
    if php_zend_type_core::ptr_is_present(garbage.is_null()) {
        help603b_gc_dtor(garbage);
    }
}

// ===== part C: zend_jit_helpers.c:2899-3498 =====
//
// _zend_jit_assign_op_overloaded_property (2899,
// never_inline), zend_jit_assign_op_to_typed_prop
// (2926), zend_jit_assign_obj_op_helper (2953),
// _zend_jit_throw_inc_prop_error (2999, cold),
// _zend_jit_throw_dec_prop_error (3010, cold),
// zend_jit_inc_typed_prop (3021),
// zend_jit_dec_typed_prop (3053),
// zend_jit_pre_inc_typed_prop (3085),
// zend_jit_pre_dec_typed_prop (3092),
// zend_jit_post_inc_typed_prop (3099),
// zend_jit_post_dec_typed_prop (3133),
// zend_jit_pre_inc_obj_helper (3167),
// zend_jit_pre_dec_obj_helper (3240),
// zend_jit_post_inc_obj_helper (3313),
// zend_jit_post_dec_obj_helper (3377),
// zend_jit_uninit_static_prop (3441),
// zend_jit_free_trampoline_helper (3453),
// zend_jit_exception_in_interrupt_handler_helper
// (3460), zend_jit_rope_end (3477, to EOF 3498).
// The //??? commented-out RETURN_VALUE_USED blocks
// in 2899-2998 are comments upstream; not
// translated (see partC-notes.txt).
//
// Build shape (measured, see partC-notes.txt):
// x86_64, non-ZTS, ZEND_VM_KIND=HYBRID,
// HAVE_GCC_GLOBAL_REGS=1. No conditional
// compilation inside 2899-3498 itself; the shape
// matters for the ABI and for the
// fast_long_increment/decrement_function inline
// expansions (x86_64 asm-goto form, translated to
// the checked add/sub with the same overflow
// result). ZEND_FASTCALL is empty on x86_64
// (zend_portability.h:326-333), so the sixteen
// exported helpers are plain SysV extern "C"
// #[no_mangle] functions with exactly the upstream
// arguments, replacing the jit_deferred_abort!
// stubs of the same names in the IR module.
// execute_data/opline are NOT arguments and NOT
// read from r14/r15: the ones needing the current
// frame read EG(current_execute_data) / EX(opline)
// from memory, matching the landed IR call sites.
// No naked trampoline.
//
// The three upstream statics with no IR stub
// (_zend_jit_assign_op_overloaded_property,
// _zend_jit_throw_inc/dec_prop_error) are pub plain
// Rust fns (not #[no_mangle]), r602 part C
// precedent for statics.
//
// Same-module callees defined by the earlier r603
// parts of zend_jit_helpers.c (called unqualified;
// the integrator must keep these exact signatures,
// zend_reference is the module's part A view):
//   verify_readonly_and_avis(zval *,
//     *mut zend_property_info, bool) -> bool
//     (helpers.c:2841, always_inline upstream)
//   zend_jit_assign_op_to_typed_ref
//     (*mut zend_reference, *mut zval,
//      binary_op_type) (helpers.c:2639)
//   zend_jit_pre_inc_typed_ref /
//   zend_jit_pre_dec_typed_ref /
//   zend_jit_post_inc_typed_ref /
//   zend_jit_post_dec_typed_ref
//     (*mut zend_reference, *mut zval)
//     (helpers.c:2549/2575/2601/2620)
// Same-module helpers reused from the landed r602
// part C block: helpc_gc_addref / helpc_gc_delref /
// helpc_gc_flags, helpc_zval_copy /
// helpc_zval_copy_value / helpc_zval_copy_deref,
// helpc_z_refval_p, helpc_zstr_len / helpc_zstr_val
// / helpc_zstr_val_mut, helpc_zend_string_alloc,
// helpc_zend_string_release_ex. Externs reused from
// the module's existing extern blocks (not
// redeclared here): zend_throw_error (variadic),
// zend_objects_store_del, _efree.





// ---- new constants (measured 2026-12-25 against
// ---- the php-src headers with a gcc offsetof/value
// ---- probe; HELP603C_ prefix avoids collisions
// ---- with sibling parts defining the same
// ---- upstream names in this module; values and
// ---- header lines in partC-notes.txt)

// _IS_ERROR (zend_types.h, measured 15; the IR
// module has it as _IS_ERROR, imported shape kept
// local to avoid a second name for one value).
pub const HELP603C_IS_ERROR: u8 = 15;
// IS_PROP_REINITABLE (zend_types.h:1622), (1<<1),
// a Z_EXTRA (zval u2, offset 12) flag bit.
pub const HELP603C_IS_PROP_REINITABLE: u32 = 1 << 1;
// _ZEND_TYPE_MASK (zend_types.h:146),
// ((1u << 25) - 1); ZEND_TYPE_IS_SET(t) is
// (t.type_mask & _ZEND_TYPE_MASK) != 0
// (zend_types.h:166-167).
pub const HELP603C_ZEND_TYPE_MASK: u32 = (1 << 25) - 1;
// ZEND_ACC_STRICT_TYPES (zend_compile.h, measured
// 1u << 31); EX_USES_STRICT_TYPES() tests it in
// execute_data->func->common.fn_flags
// (zend_compile.h:716-720).
pub const HELP603C_ZEND_ACC_STRICT_TYPES: u32 = 1 << 31;
// IS_STR_VALID_UTF8 (zend_string.h:82 via
// ZSTR_COPYABLE_CONCAT_PROPERTIES; zend_types.h
// GC flag bit (1<<9), GC_FLAGS_SHIFT is 0).
pub const HELP603C_IS_STR_VALID_UTF8: u32 = 1 << 9;
// offsetof(zend_object, handlers) is
// OBJ_HANDLERS_OFFSET=24 in the module (part A);
// offsetof(zend_object_handlers, read_property /
// write_property / get_property_ptr_ptr)
// (measured; sizeof handlers 208,
// zend_object_handlers.h:214-218).
pub const HELP603C_HANDLERS_READ_PROPERTY_OFFSET: usize = 40;
pub const HELP603C_HANDLERS_WRITE_PROPERTY_OFFSET: usize = 48;
pub const HELP603C_HANDLERS_GET_PROPERTY_PTR_PTR_OFFSET: usize = 72;
// offsetof(zend_property_info, name / ce /
// type.type_mask) (measured; ce and type_ are
// fields of the IR zend_property_info view, name
// is inside its padding, so all three are read
// raw here for one shape).
pub const HELP603C_PROP_INFO_NAME_OFFSET: usize = 8;
pub const HELP603C_PROP_INFO_CE_OFFSET: usize = 32;
pub const HELP603C_PROP_INFO_TYPE_MASK_OFFSET: usize = 48;
// offsetof(zend_reference, sources) (measured;
// val is ZEND_REFERENCE_VAL_OFFSET=8 in the IR
// module). ZEND_REF_HAS_TYPE_SOURCES(ref) is
// ref->sources.ptr != NULL (zend_execute.h:123-124).
pub const HELP603C_REF_SOURCES_OFFSET: usize = 24;
// offsetof(zend_function, common.attributes)
// (measured; function_name is
// FUNC_FUNCTION_NAME_OFFSET=8 in the IR module,
// fn_flags read via func_fn_flags).
pub const HELP603C_FUNC_ATTRIBUTES_OFFSET: usize = 48;
// offsetof(zend_executor_globals, trampoline)
// (measured; sizeof EG 2008).
pub const HELP603C_EG_TRAMPOLINE_OFFSET: usize = 1384;

extern "C" {
    // Real Zend symbols (definitions in the crate).
    // zend_operators.h:69; address compared against
    // the binary_op argument and called through it.
    // zend_operators.h:314-315 (zend_result return,
    // ignored upstream).
    // zend_variables.h:80.
    // zend_execute.h:591.
    // zend_compile.h:1018; zend_type by value
    // (ptr@0, type_mask@8, sizeof 16).
    // zend.h:396 (variadic).
    // zend_compile.h:975; the symbol behind the
    // zend_get_unmangled_property_name static
    // inline (977-982), which passes NULL for
    // prop_len and returns prop_name.
    // zend_gc.h:48 (OBJ_RELEASE slow arm).
}

// ---- local macro expansions (help603c_ prefix) ----

/// EG(current_execute_data): executor_globals + 512.
unsafe fn help603c_eg_current_execute_data() -> *mut zend_execute_data {
    *((&raw const executor_globals as *const u8).add(EG_CURRENT_EXECUTE_DATA_OFFSET)
        as *const *mut zend_execute_data)
}

/// EG(exception) != NULL: executor_globals + 960.
unsafe fn help603c_eg_exception() -> bool {
    !(*((&raw const executor_globals as *const u8).add(EG_EXCEPTION_OFFSET)
        as *const *mut c_void))
        .is_null()
}

/// EX_USES_STRICT_TYPES() (zend_compile.h:716-720):
/// execute_data->func->common.fn_flags &
/// ZEND_ACC_STRICT_TYPES. func@24 in
/// zend_execute_data, fn_flags@4 in zend_function.
unsafe fn help603c_ex_uses_strict_types(execute_data: *mut zend_execute_data) -> bool {
    let func = *((execute_data as *const u8).add(EX_FUNC_OFFSET)
        as *const *const zend_function);
    php_zend_type_core::flags_any_set(func_fn_flags(func), HELP603C_ZEND_ACC_STRICT_TYPES)
}

/// ZVAL_UNDEF(z) / ZVAL_NULL(z) / ZVAL_LONG(z, l)
/// (zend_types.h:1099-1126): type_info store, plus
/// the lval store for LONG; value word otherwise
/// untouched, u2 untouched.
unsafe fn help603c_zval_undef(z: *mut zval) {
    (*z).u1.type_info = IS_UNDEF as u32;
}
unsafe fn help603c_zval_null(z: *mut zval) {
    (*z).u1.type_info = IS_NULL as u32;
}
unsafe fn help603c_zval_long(z: *mut zval, l: zend_long) {
    (*z).value.lval = l;
    (*z).u1.type_info = IS_LONG as u32;
}

/// ZVAL_DEREF(z) (zend_types.h:1518-1523): if
/// Z_ISREF_P(z), z = Z_REFVAL_P(z) (&ref->val,
/// val@8 in zend_reference). Returns the possibly
/// reassigned pointer, as the macro reassigns its
/// argument.
unsafe fn help603c_zval_deref(z: *mut zval) -> *mut zval {
    if z_type_p(z) == IS_REFERENCE {
        helpc_z_refval_p(z)
    } else {
        z
    }
}

/// Z_ISERROR_P(z) (zend_types.h:1017):
/// Z_TYPE_P(z) == _IS_ERROR.
unsafe fn help603c_z_iserror_p(z: *const zval) -> bool {
    z_type_p(z) == HELP603C_IS_ERROR
}

/// Z_PROP_FLAG_P(z) &= ~IS_PROP_REINITABLE
/// (zend_types.h:1622-1624): Z_EXTRA_P(z) is
/// z->u2.extra (offset 12).
unsafe fn help603c_clear_prop_reinitable(z: *mut zval) {
    (*z).u2 &= !HELP603C_IS_PROP_REINITABLE;
}

/// ZEND_TYPE_IS_SET(prop_info->type)
/// (zend_types.h:166-167) on the raw type_mask@48.
unsafe fn help603c_prop_type_is_set(prop_info: *const zend_property_info) -> bool {
    let type_mask = *((prop_info as *const u8)
        .add(HELP603C_PROP_INFO_TYPE_MASK_OFFSET) as *const u32);
    php_zend_type_core::flags_any_set(type_mask, HELP603C_ZEND_TYPE_MASK)
}

/// ZEND_TYPE_FULL_MASK(prop_info->type)
/// (zend_types.h:275-276): the type_mask itself.
unsafe fn help603c_prop_type_full_mask(prop_info: *const zend_property_info) -> u32 {
    *((prop_info as *const u8).add(HELP603C_PROP_INFO_TYPE_MASK_OFFSET) as *const u32)
}

/// ZEND_REF_HAS_TYPE_SOURCES(ref)
/// (zend_execute.h:123-124): ref->sources.ptr
/// (sources@24) != NULL.
unsafe fn help603c_ref_has_type_sources(ref_: *const zend_reference) -> bool {
    !(*((ref_ as *const u8).add(HELP603C_REF_SOURCES_OFFSET)
        as *const *mut c_void))
        .is_null()
}

/// CACHED_PTR_EX(cache_slot + 2)
/// (zend_execute.h:545-546): (cache_slot + 2)[0].
unsafe fn help603c_cached_prop_info(
    cache_slot: *mut *mut c_void,
) -> *mut zend_property_info {
    *cache_slot.add(2) as *mut zend_property_info
}

/// object->handlers->read_property
/// (zend_object_handlers.h:84,214):
/// zval *(*)(zend_object *, zend_string *, int,
/// void **, zval *). handlers@24 in zend_object,
/// read_property@40 in the handlers table.
unsafe fn help603c_read_property(
    object: *mut zend_object,
    name: *mut zend_string,
    type_: c_int,
    cache_slot: *mut *mut c_void,
    rv: *mut zval,
) -> *mut zval {
    let handlers = *((object as *const u8).add(OBJ_HANDLERS_OFFSET)
        as *const *const u8);
    let read_property: unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        c_int,
        *mut *mut c_void,
        *mut zval,
    ) -> *mut zval = ::core::mem::transmute(
        *(handlers.add(HELP603C_HANDLERS_READ_PROPERTY_OFFSET)
            as *const *const c_void),
    );
    read_property(object, name, type_, cache_slot, rv)
}

/// object->handlers->write_property
/// (zend_object_handlers.h:93,215):
/// zval *(*)(zend_object *, zend_string *, zval *,
/// void **); return value ignored upstream.
unsafe fn help603c_write_property(
    object: *mut zend_object,
    name: *mut zend_string,
    value: *mut zval,
    cache_slot: *mut *mut c_void,
) {
    let handlers = *((object as *const u8).add(OBJ_HANDLERS_OFFSET)
        as *const *const u8);
    let write_property: unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        *mut zval,
        *mut *mut c_void,
    ) -> *mut zval = ::core::mem::transmute(
        *(handlers.add(HELP603C_HANDLERS_WRITE_PROPERTY_OFFSET)
            as *const *const c_void),
    );
    write_property(object, name, value, cache_slot);
}

/// object->handlers->get_property_ptr_ptr
/// (zend_object_handlers.h:106,218):
/// zval *(*)(zend_object *, zend_string *, int,
/// void **).
unsafe fn help603c_get_property_ptr_ptr(
    object: *mut zend_object,
    name: *mut zend_string,
    type_: c_int,
    cache_slot: *mut *mut c_void,
) -> *mut zval {
    let handlers = *((object as *const u8).add(OBJ_HANDLERS_OFFSET)
        as *const *const u8);
    let get_property_ptr_ptr: unsafe extern "C" fn(
        *mut zend_object,
        *mut zend_string,
        c_int,
        *mut *mut c_void,
    ) -> *mut zval = ::core::mem::transmute(
        *(handlers.add(HELP603C_HANDLERS_GET_PROPERTY_PTR_PTR_OFFSET)
            as *const *const c_void),
    );
    get_property_ptr_ptr(object, name, type_, cache_slot)
}

/// OBJ_RELEASE(obj) (zend_objects_API.h:45,74-82):
/// zend_object_release: GC_DELREF(obj) == 0 ->
/// zend_objects_store_del(obj), else
/// GC_MAY_LEAK(obj) (zend_gc.h:84-86:
/// (GC_TYPE_INFO & (GC_INFO_MASK |
/// GC_NOT_COLLECTABLE)) == 0, GC_FLAGS_SHIFT 0)
/// -> gc_possible_root(obj).
unsafe fn help603c_obj_release(object: *mut zend_object) {
    if helpc_gc_delref(object as *mut c_void) == 0 {
        zend_objects_store_del(object as *mut c_void);
    } else {
        let type_info = *((object as *const u8).add(4) as *const u32);
        if type_info & (GC_INFO_MASK | GC_NOT_COLLECTABLE) == 0 {
            gc_possible_root(object as *mut c_void);
        }
    }
}

/// fast_long_increment_function
/// (zend_operators.h:553-575), x86_64 asm-goto
/// form: addq $1 to value.lval, on signed overflow
/// ZVAL_DOUBLE(op1, (double)ZEND_LONG_MAX + 1.0).
/// The non-overflow arm leaves type_info untouched.
/// Caller has checked Z_TYPE_P == IS_LONG.
unsafe fn help603c_fast_long_increment(op1: *mut zval) {
    match z_lval_p(op1).checked_add(1) {
        Some(v) => (*op1).value.lval = v,
        None => {
            (*op1).value.dval = ZEND_LONG_MAX as f64 + 1.0;
            (*op1).u1.type_info = IS_DOUBLE as u32;
        }
    }
}

/// fast_long_decrement_function
/// (zend_operators.h:632-654), x86_64 asm-goto
/// form: subq $1, on overflow
/// ZVAL_DOUBLE(op1, (double)ZEND_LONG_MIN - 1.0).
unsafe fn help603c_fast_long_decrement(op1: *mut zval) {
    match z_lval_p(op1).checked_sub(1) {
        Some(v) => (*op1).value.lval = v,
        None => {
            (*op1).value.dval = ZEND_LONG_MIN as f64 - 1.0;
            (*op1).u1.type_info = IS_DOUBLE as u32;
        }
    }
}

/// zend_get_unmangled_property_name(name)
/// (zend_compile.h:977-982), static inline:
/// zend_unmangle_property_name_ex(name, &class_name,
/// &prop_name, NULL), return prop_name. Upstream
/// leaves prop_name uninitialized if the unmangle
/// fails; zeroed here (see notes).
unsafe fn help603c_get_unmangled_property_name(
    name: *const zend_string,
) -> *const c_char {
    let mut class_name: *const c_char = ::core::ptr::null();
    let mut prop_name: *const c_char = ::core::ptr::null();
    zend_unmangle_property_name_ex(
        name,
        &mut class_name,
        &mut prop_name,
        ::core::ptr::null_mut(),
    );
    prop_name
}

/// ZSTR_VAL(prop->ce->name): ce@32 in
/// zend_property_info, name@8 in zend_class_entry
/// (CE_NAME_OFFSET), val@24 in zend_string.
unsafe fn help603c_prop_ce_name_val(
    prop: *const zend_property_info,
) -> *const c_char {
    let ce = *((prop as *const u8).add(HELP603C_PROP_INFO_CE_OFFSET)
        as *const *const u8);
    let name = *(ce.add(CE_NAME_OFFSET) as *const *const zend_string);
    helpc_zstr_val(name)
}

/// prop->name (name@8 in zend_property_info, inside
/// the IR view's padding).
unsafe fn help603c_prop_name(prop: *const zend_property_info) -> *const zend_string {
    *((prop as *const u8).add(HELP603C_PROP_INFO_NAME_OFFSET)
        as *const *const zend_string)
}

// ---- 2899-2998: assign-op on properties ----

/// _zend_jit_assign_op_overloaded_property
/// (zend_jit_helpers.c:2899-2924), never_inline
/// static upstream; pub plain fn here. The
/// //??? RETURN_VALUE_USED blocks are comments
/// upstream and stay untranslated: res is never
/// copied to a result slot.
pub unsafe fn _zend_jit_assign_op_overloaded_property(
    object: *mut zend_object,
    name: *mut zend_string,
    cache_slot: *mut *mut c_void,
    value: *mut zval,
    binary_op: binary_op_type,
) {
    let mut rv: zval = ::core::mem::zeroed();
    // Upstream res is uninitialized until binary_op
    // writes it; on binary_op FAILURE the
    // zval_ptr_dtor(&res) below destroys whatever
    // binary_op left there. Zeroed (IS_UNDEF) here
    // so an untouched res dtors as a no-op instead
    // of reading stack garbage (see notes).
    let mut res: zval = ::core::mem::zeroed();

    // GC_ADDREF(object)
    helpc_gc_addref(object as *mut c_void);
    let z = help603c_read_property(
        object,
        name,
        BP_VAR_R as c_int,
        cache_slot,
        &mut rv,
    );
    if help603c_eg_exception() {
        help603c_obj_release(object);
        return;
    }
    if binary_op.unwrap()(&mut res, z, value) == SUCCESS {
        help603c_write_property(object, name, &mut res, cache_slot);
    }
    if z == &mut rv as *mut zval {
        zval_ptr_dtor(z);
    }
    zval_ptr_dtor(&mut res);
    help603c_obj_release(object);
}

/// zend_jit_assign_op_to_typed_prop
/// (zend_jit_helpers.c:2926-2951).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_op_to_typed_prop(
    zptr: *mut zval,
    prop_info: *mut zend_property_info,
    value: *mut zval,
    binary_op: binary_op_type,
) {
    let execute_data = help603c_eg_current_execute_data();
    let mut z_copy: zval = ::core::mem::zeroed();

    if !verify_readonly_and_avis(zptr, prop_info, true) {
        return;
    }

    let zptr = help603c_zval_deref(zptr);
    // Make sure that in-place concatenation is used
    // if the LHS is a string. Function-pointer
    // identity against the concat_function symbol,
    // as upstream compares the pointers.
    if binary_op.map(|f| f as usize) == Some(concat_function as *const () as usize)
        && z_type_p(zptr) == IS_STRING
    {
        concat_function(zptr, zptr, value);
        debug_assert!(
            z_type_p(zptr) == IS_STRING,
            "Concat should return string"
        );
        return;
    }

    binary_op.unwrap()(&mut z_copy, zptr, value);
    if zend_verify_property_type(
        prop_info,
        &mut z_copy,
        help603c_ex_uses_strict_types(execute_data),
    ) {
        help603c_clear_prop_reinitable(zptr);
        zval_ptr_dtor(zptr);
        helpc_zval_copy_value(zptr, &z_copy);
    } else {
        zval_ptr_dtor(&mut z_copy);
    }
}

/// zend_jit_assign_obj_op_helper
/// (zend_jit_helpers.c:2953-2997). The //???
/// orig_zptr / OP2_TYPE / RETURN_VALUE_USED lines
/// are comments upstream: prop_info always comes
/// from CACHED_PTR_EX(cache_slot + 2) and no result
/// slot is written.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_assign_obj_op_helper(
    zobj: *mut zend_object,
    name: *mut zend_string,
    value: *mut zval,
    cache_slot: *mut *mut c_void,
    binary_op: binary_op_type,
) {
    let mut zptr = help603c_get_property_ptr_ptr(
        zobj,
        name,
        BP_VAR_RW as c_int,
        cache_slot,
    );
    if php_zend_type_core::ptr_is_present(zptr.is_null()) {
        if help603c_z_iserror_p(zptr) {
            // RETURN_VALUE_USED block is a comment
            // upstream; nothing happens.
        } else {
            // do { ... } while (0), break on the
            // typed-reference arm.
            'do_while: {
                if z_type_p(zptr) == IS_REFERENCE {
                    let ref_ = (*zptr).value.ptr as *mut zend_reference;
                    zptr = helpc_z_refval_p(zptr);
                    if help603c_ref_has_type_sources(ref_) {
                        zend_jit_assign_op_to_typed_ref(ref_, value, binary_op);
                        break 'do_while;
                    }
                }

                let prop_info = help603c_cached_prop_info(cache_slot);
                if php_zend_type_core::ptr_is_present(prop_info.is_null()) && help603c_prop_type_is_set(prop_info) {
                    // special case for typed properties
                    zend_jit_assign_op_to_typed_prop(
                        zptr, prop_info, value, binary_op,
                    );
                } else {
                    binary_op.unwrap()(zptr, zptr, value);
                }
            }
        }
    } else {
        _zend_jit_assign_op_overloaded_property(
            zobj, name, cache_slot, value, binary_op,
        );
    }
}

// ---- 2999-3166: typed-property inc/dec ----

/// _zend_jit_throw_inc_prop_error
/// (zend_jit_helpers.c:2999-3008), cold static
/// upstream; pub plain fn here.
pub unsafe fn _zend_jit_throw_inc_prop_error(
    prop: *mut zend_property_info,
) -> zend_long {
    let type_str = zend_type_to_string((*prop).type_);
    zend_type_error(
        b"Cannot increment property %s::$%s of type %s past its maximal value\0"
            .as_ptr() as *const c_char,
        help603c_prop_ce_name_val(prop),
        help603c_get_unmangled_property_name(help603c_prop_name(prop)),
        helpc_zstr_val(type_str),
    );
    zend_string_release(type_str);
    ZEND_LONG_MAX
}

/// _zend_jit_throw_dec_prop_error
/// (zend_jit_helpers.c:3010-3019), cold static
/// upstream; pub plain fn here.
pub unsafe fn _zend_jit_throw_dec_prop_error(
    prop: *mut zend_property_info,
) -> zend_long {
    let type_str = zend_type_to_string((*prop).type_);
    zend_type_error(
        b"Cannot decrement property %s::$%s of type %s past its minimal value\0"
            .as_ptr() as *const c_char,
        help603c_prop_ce_name_val(prop),
        help603c_get_unmangled_property_name(help603c_prop_name(prop)),
        helpc_zstr_val(type_str),
    );
    zend_string_release(type_str);
    ZEND_LONG_MIN
}

/// zend_jit_inc_typed_prop
/// (zend_jit_helpers.c:3021-3051). Note the
/// upstream order: verify_readonly_and_avis runs
/// on the undereferenced var_ptr, before
/// execute_data is read and before ZVAL_DEREF.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_inc_typed_prop(
    var_ptr: *mut zval,
    prop_info: *mut zend_property_info,
) {
    debug_assert!(z_type_p(var_ptr) != IS_UNDEF);

    if !verify_readonly_and_avis(var_ptr, prop_info, true) {
        return;
    }

    let execute_data = help603c_eg_current_execute_data();
    let mut tmp: zval = ::core::mem::zeroed();

    let var_ptr = help603c_zval_deref(var_ptr);
    helpc_zval_copy(&mut tmp, var_ptr);

    increment_function(var_ptr);

    if z_type_p(var_ptr) == IS_DOUBLE && z_type_p(&tmp) == IS_LONG {
        if php_zend_type_core::flags_are_clear(help603c_prop_type_full_mask(prop_info), MAY_BE_DOUBLE) {
            let val = _zend_jit_throw_inc_prop_error(prop_info);
            help603c_zval_long(var_ptr, val);
        } else {
            help603c_clear_prop_reinitable(var_ptr);
        }
    } else if !zend_verify_property_type(
        prop_info,
        var_ptr,
        help603c_ex_uses_strict_types(execute_data),
    ) {
        zval_ptr_dtor(var_ptr);
        helpc_zval_copy_value(var_ptr, &tmp);
    } else {
        help603c_clear_prop_reinitable(var_ptr);
        zval_ptr_dtor(&mut tmp);
    }
}

/// zend_jit_dec_typed_prop
/// (zend_jit_helpers.c:3053-3083).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_dec_typed_prop(
    var_ptr: *mut zval,
    prop_info: *mut zend_property_info,
) {
    debug_assert!(z_type_p(var_ptr) != IS_UNDEF);

    if !verify_readonly_and_avis(var_ptr, prop_info, true) {
        return;
    }

    let execute_data = help603c_eg_current_execute_data();
    let mut tmp: zval = ::core::mem::zeroed();

    let var_ptr = help603c_zval_deref(var_ptr);
    helpc_zval_copy(&mut tmp, var_ptr);

    decrement_function(var_ptr);

    if z_type_p(var_ptr) == IS_DOUBLE && z_type_p(&tmp) == IS_LONG {
        if php_zend_type_core::flags_are_clear(help603c_prop_type_full_mask(prop_info), MAY_BE_DOUBLE) {
            let val = _zend_jit_throw_dec_prop_error(prop_info);
            help603c_zval_long(var_ptr, val);
        } else {
            help603c_clear_prop_reinitable(var_ptr);
        }
    } else if !zend_verify_property_type(
        prop_info,
        var_ptr,
        help603c_ex_uses_strict_types(execute_data),
    ) {
        zval_ptr_dtor(var_ptr);
        helpc_zval_copy_value(var_ptr, &tmp);
    } else {
        help603c_clear_prop_reinitable(var_ptr);
        zval_ptr_dtor(&mut tmp);
    }
}

/// zend_jit_pre_inc_typed_prop
/// (zend_jit_helpers.c:3085-3090). result is
/// dereferenced unconditionally upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_pre_inc_typed_prop(
    var_ptr: *mut zval,
    prop_info: *mut zend_property_info,
    result: *mut zval,
) {
    let var_ptr = help603c_zval_deref(var_ptr);
    zend_jit_inc_typed_prop(var_ptr, prop_info);
    helpc_zval_copy(result, var_ptr);
}

/// zend_jit_pre_dec_typed_prop
/// (zend_jit_helpers.c:3092-3097).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_pre_dec_typed_prop(
    var_ptr: *mut zval,
    prop_info: *mut zend_property_info,
    result: *mut zval,
) {
    let var_ptr = help603c_zval_deref(var_ptr);
    zend_jit_dec_typed_prop(var_ptr, prop_info);
    helpc_zval_copy(result, var_ptr);
}

/// zend_jit_post_inc_typed_prop
/// (zend_jit_helpers.c:3099-3131). result is
/// NULL-checked only in the verify-failure arm;
/// the ZVAL_COPY below is unconditional upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_post_inc_typed_prop(
    var_ptr: *mut zval,
    prop_info: *mut zend_property_info,
    result: *mut zval,
) {
    debug_assert!(z_type_p(var_ptr) != IS_UNDEF);

    if !verify_readonly_and_avis(var_ptr, prop_info, true) {
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            help603c_zval_undef(result);
        }
        return;
    }

    let execute_data = help603c_eg_current_execute_data();

    let var_ptr = help603c_zval_deref(var_ptr);
    helpc_zval_copy(result, var_ptr);

    increment_function(var_ptr);

    if z_type_p(var_ptr) == IS_DOUBLE && z_type_p(result) == IS_LONG {
        if php_zend_type_core::flags_are_clear(help603c_prop_type_full_mask(prop_info), MAY_BE_DOUBLE) {
            let val = _zend_jit_throw_inc_prop_error(prop_info);
            help603c_zval_long(var_ptr, val);
        } else {
            help603c_clear_prop_reinitable(var_ptr);
        }
    } else if !zend_verify_property_type(
        prop_info,
        var_ptr,
        help603c_ex_uses_strict_types(execute_data),
    ) {
        zval_ptr_dtor(var_ptr);
        helpc_zval_copy_value(var_ptr, result);
        help603c_zval_undef(result);
    } else {
        help603c_clear_prop_reinitable(var_ptr);
    }
}

/// zend_jit_post_dec_typed_prop
/// (zend_jit_helpers.c:3133-3165).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_post_dec_typed_prop(
    var_ptr: *mut zval,
    prop_info: *mut zend_property_info,
    result: *mut zval,
) {
    debug_assert!(z_type_p(var_ptr) != IS_UNDEF);

    if !verify_readonly_and_avis(var_ptr, prop_info, true) {
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            help603c_zval_undef(result);
        }
        return;
    }

    let execute_data = help603c_eg_current_execute_data();

    let var_ptr = help603c_zval_deref(var_ptr);
    helpc_zval_copy(result, var_ptr);

    decrement_function(var_ptr);

    if z_type_p(var_ptr) == IS_DOUBLE && z_type_p(result) == IS_LONG {
        if php_zend_type_core::flags_are_clear(help603c_prop_type_full_mask(prop_info), MAY_BE_DOUBLE) {
            let val = _zend_jit_throw_dec_prop_error(prop_info);
            help603c_zval_long(var_ptr, val);
        } else {
            help603c_clear_prop_reinitable(var_ptr);
        }
    } else if !zend_verify_property_type(
        prop_info,
        var_ptr,
        help603c_ex_uses_strict_types(execute_data),
    ) {
        zval_ptr_dtor(var_ptr);
        helpc_zval_copy_value(var_ptr, result);
        help603c_zval_undef(result);
    } else {
        help603c_clear_prop_reinitable(var_ptr);
    }
}

// ---- 3167-3440: object inc/dec helpers ----

/// zend_jit_pre_inc_obj_helper
/// (zend_jit_helpers.c:3167-3238). result may be
/// NULL; every result write is guarded upstream.
/// The IS_LONG fast path does not deref and does
/// not clear IS_PROP_REINITABLE; the slow path
/// copies *prop (the dereferenced pointer, when a
/// reference was unwrapped) into result even after
/// the typed-ref break.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_pre_inc_obj_helper(
    zobj: *mut zend_object,
    name: *mut zend_string,
    cache_slot: *mut *mut c_void,
    result: *mut zval,
) {
    let mut prop = help603c_get_property_ptr_ptr(
        zobj,
        name,
        BP_VAR_RW as c_int,
        cache_slot,
    );
    if php_zend_type_core::ptr_is_present(prop.is_null()) {
        if help603c_z_iserror_p(prop) {
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                help603c_zval_null(result);
            }
        } else {
            let mut prop_info = help603c_cached_prop_info(cache_slot);
            if php_zend_type_core::ptr_is_present(prop_info.is_null()) && !help603c_prop_type_is_set(prop_info) {
                prop_info = ::core::ptr::null_mut();
            }

            if z_type_p(prop) == IS_LONG {
                help603c_fast_long_increment(prop);
                if z_type_p(prop) != IS_LONG
                    && php_zend_type_core::ptr_is_present(prop_info.is_null())
                    && php_zend_type_core::flags_are_clear(help603c_prop_type_full_mask(prop_info), MAY_BE_DOUBLE)
                {
                    let val = _zend_jit_throw_inc_prop_error(prop_info);
                    help603c_zval_long(prop, val);
                }
            } else {
                // do { ... } while (0)
                'do_while: {
                    if z_type_p(prop) == IS_REFERENCE {
                        let ref_ = (*prop).value.ptr as *mut zend_reference;
                        prop = helpc_z_refval_p(prop);
                        if help603c_ref_has_type_sources(ref_) {
                            zend_jit_pre_inc_typed_ref(ref_, result);
                            break 'do_while;
                        }
                    }

                    if php_zend_type_core::ptr_is_present(prop_info.is_null()) {
                        zend_jit_inc_typed_prop(prop, prop_info);
                    } else {
                        increment_function(prop);
                    }
                }
            }
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                helpc_zval_copy(result, prop);
            }
        }
    } else {
        let mut rv: zval = ::core::mem::zeroed();
        let mut z_copy: zval = ::core::mem::zeroed();

        helpc_gc_addref(zobj as *mut c_void);
        let z = help603c_read_property(
            zobj,
            name,
            BP_VAR_R as c_int,
            cache_slot,
            &mut rv,
        );
        if help603c_eg_exception() {
            help603c_obj_release(zobj);
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                help603c_zval_null(result);
            }
            return;
        }

        helpc_zval_copy_deref(&mut z_copy, z);
        increment_function(&mut z_copy);
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            helpc_zval_copy(result, &z_copy);
        }
        help603c_write_property(zobj, name, &mut z_copy, cache_slot);
        help603c_obj_release(zobj);
        zval_ptr_dtor(&mut z_copy);
        if z == &mut rv as *mut zval {
            zval_ptr_dtor(z);
        }
    }
}

/// zend_jit_pre_dec_obj_helper
/// (zend_jit_helpers.c:3240-3311).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_pre_dec_obj_helper(
    zobj: *mut zend_object,
    name: *mut zend_string,
    cache_slot: *mut *mut c_void,
    result: *mut zval,
) {
    let mut prop = help603c_get_property_ptr_ptr(
        zobj,
        name,
        BP_VAR_RW as c_int,
        cache_slot,
    );
    if php_zend_type_core::ptr_is_present(prop.is_null()) {
        if help603c_z_iserror_p(prop) {
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                help603c_zval_null(result);
            }
        } else {
            let mut prop_info = help603c_cached_prop_info(cache_slot);
            if php_zend_type_core::ptr_is_present(prop_info.is_null()) && !help603c_prop_type_is_set(prop_info) {
                prop_info = ::core::ptr::null_mut();
            }

            if z_type_p(prop) == IS_LONG {
                help603c_fast_long_decrement(prop);
                if z_type_p(prop) != IS_LONG
                    && php_zend_type_core::ptr_is_present(prop_info.is_null())
                    && php_zend_type_core::flags_are_clear(help603c_prop_type_full_mask(prop_info), MAY_BE_DOUBLE)
                {
                    let val = _zend_jit_throw_dec_prop_error(prop_info);
                    help603c_zval_long(prop, val);
                }
            } else {
                'do_while: {
                    if z_type_p(prop) == IS_REFERENCE {
                        let ref_ = (*prop).value.ptr as *mut zend_reference;
                        prop = helpc_z_refval_p(prop);
                        if help603c_ref_has_type_sources(ref_) {
                            zend_jit_pre_dec_typed_ref(ref_, result);
                            break 'do_while;
                        }
                    }

                    if php_zend_type_core::ptr_is_present(prop_info.is_null()) {
                        zend_jit_dec_typed_prop(prop, prop_info);
                    } else {
                        decrement_function(prop);
                    }
                }
            }
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                helpc_zval_copy(result, prop);
            }
        }
    } else {
        let mut rv: zval = ::core::mem::zeroed();
        let mut z_copy: zval = ::core::mem::zeroed();

        helpc_gc_addref(zobj as *mut c_void);
        let z = help603c_read_property(
            zobj,
            name,
            BP_VAR_R as c_int,
            cache_slot,
            &mut rv,
        );
        if help603c_eg_exception() {
            help603c_obj_release(zobj);
            if php_zend_type_core::ptr_is_present(result.is_null()) {
                help603c_zval_null(result);
            }
            return;
        }

        helpc_zval_copy_deref(&mut z_copy, z);
        decrement_function(&mut z_copy);
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            helpc_zval_copy(result, &z_copy);
        }
        help603c_write_property(zobj, name, &mut z_copy, cache_slot);
        help603c_obj_release(zobj);
        zval_ptr_dtor(&mut z_copy);
        if z == &mut rv as *mut zval {
            zval_ptr_dtor(z);
        }
    }
}

/// zend_jit_post_inc_obj_helper
/// (zend_jit_helpers.c:3313-3375). result is
/// dereferenced unconditionally upstream (unlike
/// the pre_ helpers); the typed-ref arm returns
/// early, skipping nothing else.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_post_inc_obj_helper(
    zobj: *mut zend_object,
    name: *mut zend_string,
    cache_slot: *mut *mut c_void,
    result: *mut zval,
) {
    let mut prop = help603c_get_property_ptr_ptr(
        zobj,
        name,
        BP_VAR_RW as c_int,
        cache_slot,
    );
    if php_zend_type_core::ptr_is_present(prop.is_null()) {
        if help603c_z_iserror_p(prop) {
            help603c_zval_null(result);
        } else {
            let mut prop_info = help603c_cached_prop_info(cache_slot);
            if php_zend_type_core::ptr_is_present(prop_info.is_null()) && !help603c_prop_type_is_set(prop_info) {
                prop_info = ::core::ptr::null_mut();
            }

            if z_type_p(prop) == IS_LONG {
                help603c_zval_long(result, z_lval_p(prop));
                help603c_fast_long_increment(prop);
                if z_type_p(prop) != IS_LONG
                    && php_zend_type_core::ptr_is_present(prop_info.is_null())
                    && php_zend_type_core::flags_are_clear(help603c_prop_type_full_mask(prop_info), MAY_BE_DOUBLE)
                {
                    let val = _zend_jit_throw_inc_prop_error(prop_info);
                    help603c_zval_long(prop, val);
                }
            } else {
                if z_type_p(prop) == IS_REFERENCE {
                    let ref_ = (*prop).value.ptr as *mut zend_reference;
                    prop = helpc_z_refval_p(prop);
                    if help603c_ref_has_type_sources(ref_) {
                        zend_jit_post_inc_typed_ref(ref_, result);
                        return;
                    }
                }

                if php_zend_type_core::ptr_is_present(prop_info.is_null()) {
                    zend_jit_post_inc_typed_prop(prop, prop_info, result);
                } else {
                    helpc_zval_copy(result, prop);
                    increment_function(prop);
                }
            }
        }
    } else {
        let mut rv: zval = ::core::mem::zeroed();
        let mut z_copy: zval = ::core::mem::zeroed();

        helpc_gc_addref(zobj as *mut c_void);
        let z = help603c_read_property(
            zobj,
            name,
            BP_VAR_R as c_int,
            cache_slot,
            &mut rv,
        );
        if help603c_eg_exception() {
            help603c_obj_release(zobj);
            help603c_zval_undef(result);
            return;
        }

        helpc_zval_copy_deref(&mut z_copy, z);
        helpc_zval_copy(result, &z_copy);
        increment_function(&mut z_copy);
        help603c_write_property(zobj, name, &mut z_copy, cache_slot);
        help603c_obj_release(zobj);
        zval_ptr_dtor(&mut z_copy);
        if z == &mut rv as *mut zval {
            zval_ptr_dtor(z);
        }
    }
}

/// zend_jit_post_dec_obj_helper
/// (zend_jit_helpers.c:3377-3439).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_post_dec_obj_helper(
    zobj: *mut zend_object,
    name: *mut zend_string,
    cache_slot: *mut *mut c_void,
    result: *mut zval,
) {
    let mut prop = help603c_get_property_ptr_ptr(
        zobj,
        name,
        BP_VAR_RW as c_int,
        cache_slot,
    );
    if php_zend_type_core::ptr_is_present(prop.is_null()) {
        if help603c_z_iserror_p(prop) {
            help603c_zval_null(result);
        } else {
            let mut prop_info = help603c_cached_prop_info(cache_slot);
            if php_zend_type_core::ptr_is_present(prop_info.is_null()) && !help603c_prop_type_is_set(prop_info) {
                prop_info = ::core::ptr::null_mut();
            }

            if z_type_p(prop) == IS_LONG {
                help603c_zval_long(result, z_lval_p(prop));
                help603c_fast_long_decrement(prop);
                if z_type_p(prop) != IS_LONG
                    && php_zend_type_core::ptr_is_present(prop_info.is_null())
                    && php_zend_type_core::flags_are_clear(help603c_prop_type_full_mask(prop_info), MAY_BE_DOUBLE)
                {
                    let val = _zend_jit_throw_dec_prop_error(prop_info);
                    help603c_zval_long(prop, val);
                }
            } else {
                if z_type_p(prop) == IS_REFERENCE {
                    let ref_ = (*prop).value.ptr as *mut zend_reference;
                    prop = helpc_z_refval_p(prop);
                    if help603c_ref_has_type_sources(ref_) {
                        zend_jit_post_dec_typed_ref(ref_, result);
                        return;
                    }
                }

                if php_zend_type_core::ptr_is_present(prop_info.is_null()) {
                    zend_jit_post_dec_typed_prop(prop, prop_info, result);
                } else {
                    helpc_zval_copy(result, prop);
                    decrement_function(prop);
                }
            }
        }
    } else {
        let mut rv: zval = ::core::mem::zeroed();
        let mut z_copy: zval = ::core::mem::zeroed();

        helpc_gc_addref(zobj as *mut c_void);
        let z = help603c_read_property(
            zobj,
            name,
            BP_VAR_R as c_int,
            cache_slot,
            &mut rv,
        );
        if help603c_eg_exception() {
            help603c_obj_release(zobj);
            help603c_zval_undef(result);
            return;
        }

        helpc_zval_copy_deref(&mut z_copy, z);
        helpc_zval_copy(result, &z_copy);
        decrement_function(&mut z_copy);
        help603c_write_property(zobj, name, &mut z_copy, cache_slot);
        help603c_obj_release(zobj);
        zval_ptr_dtor(&mut z_copy);
        if z == &mut rv as *mut zval {
            zval_ptr_dtor(z);
        }
    }
}

// ---- 3441-3498: file tail ----

/// zend_jit_uninit_static_prop
/// (zend_jit_helpers.c:3441-3451). No arguments:
/// execute_data/opline come from EG memory.
/// cache_slot is a byte offset into the run-time
/// cache (extended_value & ~ZEND_FETCH_OBJ_FLAGS);
/// CACHED_PTR(cache_slot + sizeof(void *) * 2) is
/// ((void **)((char *)EX(run_time_cache) +
/// cache_slot + 16))[0] (zend_execute.h:527-528).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_uninit_static_prop() {
    let execute_data = help603c_eg_current_execute_data();
    let opline = *((execute_data as *const u8).add(EX_OPLINE_OFFSET)
        as *const *const zend_op);
    let cache_slot = (*opline).extended_value & !ZEND_FETCH_OBJ_FLAGS;
    let run_time_cache = *((execute_data as *const u8).add(EX_RUN_TIME_CACHE_OFFSET)
        as *const *const u8);
    let property_info = *(run_time_cache
        .add(cache_slot as usize)
        .add(::core::mem::size_of::<*mut c_void>() * 2)
        as *const *const zend_property_info);

    zend_throw_error(
        ::core::ptr::null_mut(),
        b"Typed static property %s::$%s must not be accessed before initialization\0"
            .as_ptr() as *const c_char,
        help603c_prop_ce_name_val(property_info),
        help603c_get_unmangled_property_name(help603c_prop_name(property_info)),
    );
}

/// zend_jit_free_trampoline_helper
/// (zend_jit_helpers.c:3453-3458).
/// zend_free_trampoline(func)
/// (zend_object_handlers.h:345-353) is a macro:
/// func == &EG(trampoline) clears
/// common.attributes (@48) and common.function_name
/// (@8) in place, otherwise efree(func).
#[no_mangle]
pub unsafe extern "C" fn zend_jit_free_trampoline_helper(
    func: *mut zend_function,
) {
    debug_assert!(
        php_zend_type_core::flags_any_set(func_fn_flags(func), ZEND_ACC_CALL_VIA_TRAMPOLINE)
    );
    let function_name = *((func as *const u8).add(FUNC_FUNCTION_NAME_OFFSET)
        as *const *mut zend_string);
    helpc_zend_string_release_ex(function_name, false);
    let trampoline = (&raw mut executor_globals as *mut u8)
        .add(HELP603C_EG_TRAMPOLINE_OFFSET) as *mut zend_function;
    if func == trampoline {
        *((func as *mut u8).add(HELP603C_FUNC_ATTRIBUTES_OFFSET)
            as *mut *mut c_void) = ::core::ptr::null_mut();
        *((func as *mut u8).add(FUNC_FUNCTION_NAME_OFFSET)
            as *mut *mut zend_string) = ::core::ptr::null_mut();
    } else {
        _efree(func as *mut c_void);
    }
}

/// zend_jit_exception_in_interrupt_handler_helper
/// (zend_jit_helpers.c:3460-3475).
/// ZEND_CALL_VAR(call, n) is (zval *)((char *)call
/// + n) (zend_compile.h:701-702); n is
/// throw_op->result.var, a byte offset.
/// EG(current_execute_data) is re-read at the
/// store, as upstream.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_exception_in_interrupt_handler_helper() {
    if help603c_eg_exception() {
        // We have to UNDEF result, because
        // ZEND_HANDLE_EXCEPTION is going to free it
        let throw_op = *((&raw const executor_globals as *const u8)
            .add(EG_OPLINE_BEFORE_EXCEPTION_OFFSET)
            as *const *const zend_op);

        if php_zend_type_core::ptr_is_present(throw_op.is_null())
            && (*throw_op).result_type & (IS_TMP_VAR | IS_VAR) != 0
            && (*throw_op).opcode != ZEND_ADD_ARRAY_ELEMENT
            && (*throw_op).opcode != ZEND_ADD_ARRAY_UNPACK
            && (*throw_op).opcode != ZEND_ROPE_INIT
            && (*throw_op).opcode != ZEND_ROPE_ADD
        {
            let var = (help603c_eg_current_execute_data() as *mut u8)
                .add((*throw_op).result.var as usize) as *mut zval;
            help603c_zval_undef(var);
        }
    }
}

/// zend_jit_rope_end (zend_jit_helpers.c:
/// 3477-3498, EOF). The loops run i = 0..=count
/// inclusive, as upstream: rope holds count + 1
/// strings. zend_string_alloc(len, 0) is the
/// landed helpc_ expansion (persistent=false);
/// GC_ADD_FLAGS(ret, flags) is
/// GC_TYPE_INFO(ret) |= flags << GC_FLAGS_SHIFT
/// (zend_types.h:804-806, shift 0);
/// zend_mempcpy (zend_operators.h:305-312) is
/// memcpy + advance.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_rope_end(
    rope: *mut *mut zend_string,
    count: u32,
) -> *mut zend_string {
    let mut len: usize = 0;

    // ZSTR_COPYABLE_CONCAT_PROPERTIES ==
    // IS_STR_VALID_UTF8 (zend_string.h:82);
    // ZSTR_GET_COPYABLE_CONCAT_PROPERTIES(s) ==
    // GC_FLAGS(s) & that (zend_string.h:84).
    let mut flags: u32 = HELP603C_IS_STR_VALID_UTF8;
    let mut i: u32 = 0;
    while i <= count {
        flags &= helpc_gc_flags(*rope.add(i as usize) as *const c_void)
            & HELP603C_IS_STR_VALID_UTF8;
        len += helpc_zstr_len(*rope.add(i as usize));
        i += 1;
    }
    let ret = helpc_zend_string_alloc(len);
    *((ret as *mut u8).add(4) as *mut u32) |= flags;

    let mut target = helpc_zstr_val_mut(ret);
    let mut i: u32 = 0;
    while i <= count {
        let s = *rope.add(i as usize);
        let s_len = helpc_zstr_len(s);
        ::core::ptr::copy_nonoverlapping(
            helpc_zstr_val(s) as *const u8,
            target as *mut u8,
            s_len,
        );
        target = target.add(s_len);
        helpc_zend_string_release_ex(s, false);
        i += 1;
    }
    *target = 0;
    ret
}
