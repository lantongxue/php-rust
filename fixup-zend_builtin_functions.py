#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_builtin_functions.c (round 5, module 19).

1. Standard preamble drop; 7 distinct extern types -> opaque structs
   (1 decl each).
2. Atomic intrinsic: `zend_atomic_load_acquire_32` uses nightly-only
   `::core::intrinsics::atomic_load_acquire`; replaced with stable
   `AtomicU32::from_ptr(...).load(Ordering::Acquire)` (same fix as
   rounds 3/4/5).
3. FAILED FUNCTION, HAND-WRITTEN: `zif_method_exists`
   (ZEND_FUNCTION(method_exists), Zend/zend_builtin_functions.c:972)
   failed to translate: "name not declared: 'zend_ce_closure'" (same
   c2rust importer quirk as zend_inheritance.c's
   `zend_is_class_subtype_of_type`). The fixup appends a faithful
   manual translation (~70 lines), following this TU's own idioms
   (zend_parse_parameters "zS", RETURN_BOOL as a type_info store,
   `zend_free_trampoline` macro inlined from
   Zend/zend_object_handlers.h:345, `zend_string_equals_literal_ci`
   inlined as length + zend_binary_strcasecmp). `zend_ce_closure` is
   declared extern in the appended code; gen-shim stubs it NULL until
   zend_closures.c lands (the fake-Closure __invoke branches then
   never fire, correct while Closure is unregistered).
4. No asm / f128 / alloca sites in this TU (verified: 0 matches).
5. (Round 7) Make the builtin `ext_functions` table `pub`: the e2e
   harness registers it directly with `zend_register_functions`
   (mirroring `zend_register_module_ex` for the Core module, without
   calling `zm_startup_core` -> `zend_register_default_classes`,
   still a gen-shim stub). This is what makes `strlen()` / `strcmp()`
   etc. callable from PHP scripts — they are Zend builtins, NOT in
   the standard `ext_functions` table (ext/standard/basic_functions.c).

2,351-line TU; it unblocks the throw-and-catch e2e test
(`zend_fetch_debug_backtrace`, called by Exception::__construct to
build the trace) and lands the whole core function table
(`zif_*` + `zend_register_functions` machinery) for full zend_startup.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, opaque_types, load, save

MODULE = "zend_builtin_functions"

text = load(MODULE)
text = drop_preamble(text)

text = opaque_types(text, [
    "_zend_encoding",
    "_zend_fiber",
    "_zend_fiber_context",
    "_zend_mm_heap",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_unserialize_data",
])

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "alloca" not in text
print("no asm/f128/alloca sites (as expected)")

# Atomic intrinsic fix (same as rounds 3/4/5).
n = text.count("return ::core::intrinsics::atomic_load_acquire(ptr);")
assert n == 1, f"expected 1 atomic_load_acquire site, found {n}"
text = text.replace(
    "return ::core::intrinsics::atomic_load_acquire(ptr);",
    "    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.\n"
    "    return ::std::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)\n"
    "        .load(::std::sync::atomic::Ordering::Acquire);",
)
print("replaced atomic_load_acquire intrinsic with stable AtomicU32 load")

# Hand-written zif_method_exists (see header, item 3).
handwritten = '''
// Hand-written (round 5): `zif_method_exists` failed to translate in
// c2rust ("name not declared: 'zend_ce_closure'"). Faithful manual
// translation of ZEND_FUNCTION(method_exists),
// Zend/zend_builtin_functions.c:972-1042. `zend_ce_closure` is extern
// here; gen-shim stubs it NULL until zend_closures.c lands.
extern "C" {
    // Resolves to the real zend_ce_closure since round 6 landed
    // zend_closures.c (was a NULL gen-shim stub in round 5).
    static mut zend_ce_closure: *mut zend_class_entry;
}

#[no_mangle]
pub unsafe extern "C" fn zif_method_exists(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut klass: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut method_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut func: *mut zend_function = ::core::ptr::null_mut::<zend_function>();

    /* We do not use Z_PARAM_OBJ_OR_STR here to be able to exclude int, float, and bool which are bogus class names */
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zS\\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut klass,
        &raw mut method_name,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }

    if zval_get_type(klass) as ::core::ffi::c_int == IS_OBJECT {
        ce = (*(*klass).value.obj).ce;
    } else if zval_get_type(klass) as ::core::ffi::c_int == IS_STRING {
        ce = zend_lookup_class((*klass).value.str_0 as *mut zend_string);
        if ce.is_null() {
            (*return_value).u1.type_info = IS_FALSE as uint32_t;
            return;
        }
    } else {
        zend_argument_type_error(
            1 as uint32_t,
            b"must be of type object|string, %s given\\0" as *const u8
                as *const ::core::ffi::c_char,
            zend_zval_value_name(klass),
        );
        return;
    }

    lcname = zend_string_tolower(method_name);
    func = zend_hash_find_ptr(&raw mut (*ce).function_table, lcname) as *mut zend_function;
    zend_string_release_ex(lcname, false);

    if !func.is_null() {
        /* Exclude shadow properties when checking a method on a specific class. Include
         * them when checking an object, as method_exists() generally ignores visibility. */
        let exists = zval_get_type(klass) as ::core::ffi::c_int == IS_OBJECT
            || (*func).common.fn_flags & ZEND_ACC_PRIVATE as uint32_t == 0
            || (*func).common.scope == ce;
        (*return_value).u1.type_info = if exists {
            IS_TRUE as uint32_t
        } else {
            IS_FALSE as uint32_t
        };
        return;
    }

    if zval_get_type(klass) as ::core::ffi::c_int == IS_OBJECT {
        let mut obj: *mut zend_object = (*klass).value.obj as *mut zend_object;
        func = (*(*(*klass).value.obj).handlers)
            .get_method
            .expect("non-null function pointer")(
            &raw mut obj,
            method_name,
            ::core::ptr::null(),
        );
        if !func.is_null() {
            if (*func).common.fn_flags & ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t != 0 {
                /* Returns true for the fake Closure's __invoke */
                // zend_string_equals_literal_ci(method_name, "__invoke"),
                // inlined (the macro: equal lengths + zend_binary_strcasecmp == 0).
                let is_invoke = (*method_name).len == 10 as size_t
                    && zend_binary_strcasecmp(
                        &raw const (*method_name).val as *const ::core::ffi::c_char,
                        (*method_name).len,
                        b"__invoke\\0" as *const u8 as *const ::core::ffi::c_char,
                        10 as size_t,
                    ) == 0;
                (*return_value).u1.type_info = if (*func).common.scope == zend_ce_closure && is_invoke
                {
                    IS_TRUE as uint32_t
                } else {
                    IS_FALSE as uint32_t
                };

                // zend_free_trampoline(func), inlined from
                // Zend/zend_object_handlers.h:345.
                if func == &raw mut executor_globals.trampoline {
                    executor_globals.trampoline.common.attributes =
                        ::core::ptr::null_mut::<HashTable>();
                    executor_globals.trampoline.common.function_name =
                        ::core::ptr::null_mut::<zend_string>();
                } else {
                    _efree(func as *mut ::core::ffi::c_void);
                }
                return;
            }
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
    } else {
        /* Returns true for fake Closure::__invoke */
        let is_invoke = (*method_name).len == 10 as size_t
            && zend_binary_strcasecmp(
                &raw const (*method_name).val as *const ::core::ffi::c_char,
                (*method_name).len,
                b"__invoke\\0" as *const u8 as *const ::core::ffi::c_char,
                10 as size_t,
            ) == 0;
        if ce == zend_ce_closure && is_invoke {
            (*return_value).u1.type_info = IS_TRUE as uint32_t;
            return;
        }
    }
    (*return_value).u1.type_info = IS_FALSE as uint32_t;
}
'''
text += handwritten
assert "fn zif_method_exists(" in text
print("appended hand-written zif_method_exists")

# 5. (Round 7) Publish the builtin ext_functions table.
old_table = "static mut ext_functions: [zend_function_entry; 63]"
assert text.count(old_table) == 1, f"expected 1 ext_functions table, found {text.count(old_table)}"
text = text.replace(
    old_table,
    "pub static mut ext_functions: [zend_function_entry; 63]",
    1,
)
print("made ext_functions pub")

# 6. (Round 9) Publish `register_class_stdClass` so the harness can
# call it and assign the result to `zend_standard_class_def` (the
# assignment lives in `zm_startup_core`, not in the registrar
# itself): `zend_standard_class_def` (Zend/zend.c) is set by
# `zm_startup_core` -> `register_class_stdClass()`, and anything
# that builds a plain object reads it — `object_init` /
# `object_finit` (Zend/zend_API.c:1954/1960), `(object)` casts,
# `json_decode()` in object mode. The harness never called
# `zm_startup_core` (it would also run `zend_register_default_classes`,
# still a gen-shim stub — the harness calls the 9 registrars
# individually instead), so stdClass was never registered and the
# first object-mode json_decode segfaulted in `zend_objects_fnew`
# (NULL ce + 0x20). Same pattern as the date/json registrars.
old_std = "unsafe extern \"C\" fn register_class_stdClass() -> *mut zend_class_entry {"
assert text.count(old_std) == 1, f"expected 1 register_class_stdClass, found {text.count(old_std)}"
text = text.replace(old_std, "pub " + old_std, 1)
print("made register_class_stdClass pub")

print("NOTE: zif_method_exists is hand-written (see header)")

save(MODULE, text)
