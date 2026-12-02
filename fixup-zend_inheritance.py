#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_inheritance.c (round 5, module 17).

1. Standard preamble drop.
2. 7 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_ini_entry, _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_encoding, _zend_ini_parser_param,
   _zend_fiber_stack. Pointer-only uses; real definitions live in
   untranslated TUs (zend_ini.c, zend_var.c, zend_multibyte.c) or in
   zend_fibers.rs (_zend_fiber_stack, real there). Identical opaque
   placeholders already exist in earlier modules.
3. Atomic intrinsic: `zend_atomic_load_acquire_32` uses
   `::core::intrinsics::atomic_load_acquire` (nightly-only). Replaced
   with the stable `AtomicU32::from_ptr(...).load(Ordering::Acquire)`
   form, exactly as rounds 3/4/5 did (zend.rs / zend_API.rs /
   zend_constants.rs).
4. alloca: 1 site — the stack branch's `as_mut_ptr()` is `*mut u8`
   while the heap branch returns `_emalloc(...)` (`*mut c_void`) —
   E0308. Cast the stack branch to `*mut c_void`, exactly as rounds
   1/3/4/5 did.
5. FAILED FUNCTION, HAND-WRITTEN: `zend_is_class_subtype_of_type`
   (Zend/zend_inheritance.c:474, static) failed to translate:
   "name not declared: 'zend_ce_closure'" — even though
   `zend_ce_closure` IS declared in Zend/zend_closures.h:36 and the
   TU includes it (line 26); a c2rust importer quirk. c2rust dropped
   the function entirely (E0425 at its call site). The fixup appends
   a FAITHFUL MANUAL TRANSLATION (Zend/zend_inheritance.c:474-595),
   following the idioms of the neighboring translated
   `zend_is_intersection_subtype_of_type`. It turned out to be on the
   critical path after all: registering Exception calls it via the
   `getPrevious(): ?Throwable` covariant check, so a stub was not
   enough. `zend_ce_closure` is declared extern in the appended code;
   gen-shim stubs it NULL until zend_closures.c lands (the Closure
   branch then never fires, correct while Closure is unregistered).
   `zend_string_equals_ci` (a header macro) is inlined as equal
   lengths + `zend_binary_strcasecmp == 0`.

4,051-line TU; it unblocks `zend_register_interfaces()` /
`zend_register_default_exception()` (`zend_do_implement_interface`,
`zend_do_inheritance`) and hence the `zend_startup` sequence item.
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_inheritance"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_ini_parser_param",
    "_zend_fiber_stack",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
print("no asm/f128 sites (as expected)")

n = text.count("return ::core::intrinsics::atomic_load_acquire(ptr);")
assert n == 1, f"expected 1 atomic_load_acquire site, found {n}"
text = text.replace(
    "return ::core::intrinsics::atomic_load_acquire(ptr);",
    "    // Stable equivalent of the atomic_load_acquire intrinsic\n"
    "    // (nightly-only); AtomicU32::from_ptr is stable since 1.83.\n"
    "    return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)\n"
    "        .load(::core::sync::atomic::Ordering::Acquire);",
)
print("replaced atomic_load_acquire intrinsic with stable AtomicU32 load")

n = text.count("alloca_allocations.last_mut().unwrap().as_mut_ptr()")
assert n == 1, f"expected 1 alloca site, found {n}"
text = text.replace(
    "alloca_allocations.last_mut().unwrap().as_mut_ptr()",
    "alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
)
print("cast 1 alloca branch to *mut c_void")

assert "core::intrinsics" not in text
print("no remaining intrinsics / uncast alloca sites")

# 5. E0054 (x2): c2rust emitted `(... as c_int | is_abstract as c_int)
#    as bool` for a C `bool` OR-assignment — Rust cannot cast i32 to
#    bool. Compare with zero instead (the values are 0/1).
for var in ["is_abstract", "is_abstract_0"]:
    old = (
        f"| {var} as ::core::ffi::c_int)\n"
        "                            as bool;"
    )
    n = text.count(old)
    assert n == 1, f"expected 1 E0054 site for {var}, found {n}"
    text = text.replace(
        old,
        f"| {var} as ::core::ffi::c_int) != 0;",
    )
    print(f"fixed E0054 bool cast for {var}")

# 6. Hand-written `zend_is_class_subtype_of_type` (see header, item 5):
#    c2rust dropped it entirely (E0425 at its call site), so the fixup
#    appends a faithful manual translation of Zend/zend_inheritance.c:474-595,
#    following the idioms of the neighboring translated
#    `zend_is_intersection_subtype_of_type` (ZEND_TYPE_FOREACH as a
#    _cur/_end loop, ZEND_TYPE_HAS_NAME as a NAME_BIT test).
#    `zend_ce_closure` is declared extern here; until zend_closures.c
#    lands, gen-shim provides a zeroed (NULL) static for it — the
#    Closure branch then never fires, which is correct while the
#    Closure class is not registered.
handwritten = '''
// Hand-written (round 5): `zend_is_class_subtype_of_type` failed to
// translate in c2rust ("name not declared: 'zend_ce_closure'").
// Faithful manual translation of Zend/zend_inheritance.c:474-595.
// `zend_ce_closure` is extern here; gen-shim stubs it NULL until
// zend_closures.c lands (then it resolves to the real class entry).
extern "C" {
    static mut zend_ce_closure: *mut zend_class_entry;
}

unsafe extern "C" fn zend_is_class_subtype_of_type(
    mut fe_scope: *mut zend_class_entry,
    mut fe_class_name: *mut zend_string,
    mut proto_scope: *mut zend_class_entry,
    proto_type: zend_type,
) -> inheritance_status {
    let mut fe_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut have_unresolved: bool = false;

    /* If the parent has 'object' as a return type, any class satisfies the co-variant check */
    if proto_type.type_mask & MAY_BE_OBJECT as uint32_t != 0 {
        if fe_ce.is_null() {
            fe_ce = lookup_class(fe_scope, fe_class_name);
        }
        if fe_ce.is_null() {
            have_unresolved = true;
        } else {
            track_class_dependency(fe_ce, fe_class_name);
            return INHERITANCE_SUCCESS;
        }
    }

    /* If the parent has 'callable' as a return type, then Closure satisfies the co-variant check */
    if proto_type.type_mask & MAY_BE_CALLABLE as uint32_t != 0 {
        if fe_ce.is_null() {
            fe_ce = lookup_class(fe_scope, fe_class_name);
        }
        if fe_ce.is_null() {
            have_unresolved = true;
        } else if fe_ce == zend_ce_closure {
            track_class_dependency(fe_ce, fe_class_name);
            return INHERITANCE_SUCCESS;
        }
    }

    /* If the parent has 'static' as a return type, then final classes could replace it with self */
    if proto_type.type_mask & MAY_BE_STATIC as uint32_t != 0
        && (*fe_scope).ce_flags & ZEND_ACC_FINAL as uint32_t != 0
    {
        if fe_ce.is_null() {
            fe_ce = lookup_class(fe_scope, fe_class_name);
        }
        if fe_ce.is_null() {
            have_unresolved = true;
        } else if fe_ce == fe_scope {
            track_class_dependency(fe_ce, fe_class_name);
            return INHERITANCE_SUCCESS;
        }
    }

    let is_intersection: bool =
        proto_type.type_mask & _ZEND_TYPE_INTERSECTION_BIT as uint32_t != 0 as uint32_t;
    let mut _cur: *const zend_type = ::core::ptr::null::<zend_type>();
    let mut _end: *const zend_type = ::core::ptr::null::<zend_type>();
    if proto_type.type_mask & _ZEND_TYPE_LIST_BIT as uint32_t != 0 as uint32_t {
        let mut _list: *mut zend_type_list = proto_type.ptr as *mut zend_type_list;
        _cur = &raw mut (*_list).types as *mut zend_type;
        _end = _cur.offset((*_list).num_types as isize);
    } else {
        _cur = &raw const proto_type;
        _end = _cur.offset(1 as ::core::ffi::c_int as isize);
    }
    while _cur < _end {
        let single_type: *const zend_type = _cur;
        _cur = _cur.offset(1);
        if (*single_type).type_mask & _ZEND_TYPE_INTERSECTION_BIT as uint32_t != 0 as uint32_t {
            let subtype_status: inheritance_status = zend_is_class_subtype_of_type(
                fe_scope,
                fe_class_name,
                proto_scope,
                *single_type,
            );
            match subtype_status {
                INHERITANCE_ERROR => {
                    if is_intersection {
                        return INHERITANCE_ERROR;
                    }
                    continue;
                }
                INHERITANCE_UNRESOLVED => {
                    have_unresolved = true;
                    continue;
                }
                INHERITANCE_SUCCESS => {
                    if !is_intersection {
                        return INHERITANCE_SUCCESS;
                    }
                    continue;
                }
                _ => continue,
            }
        }

        let mut proto_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
        let mut proto_class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
        if (*single_type).type_mask & _ZEND_TYPE_NAME_BIT as uint32_t != 0 as uint32_t {
            proto_class_name =
                resolve_class_name(proto_scope, (*single_type).ptr as *mut zend_string);
            // zend_string_equals_ci(fe_class_name, proto_class_name),
            // inlined (the macro: equal lengths + zend_binary_strcasecmp == 0).
            if (*fe_class_name).len == (*proto_class_name).len
                && zend_binary_strcasecmp(
                    &raw const (*fe_class_name).val as *const ::core::ffi::c_char,
                    (*fe_class_name).len,
                    &raw const (*proto_class_name).val as *const ::core::ffi::c_char,
                    (*proto_class_name).len,
                ) == 0
            {
                if !is_intersection {
                    return INHERITANCE_SUCCESS;
                }
                continue;
            }

            if fe_ce.is_null() {
                fe_ce = lookup_class(fe_scope, fe_class_name);
            }
            proto_ce = lookup_class(proto_scope, proto_class_name);
        } else {
            /* standard type */
            continue;
        }

        if fe_ce.is_null() || proto_ce.is_null() {
            have_unresolved = true;
            continue;
        }
        if unlinked_instanceof(fe_ce, proto_ce) {
            track_class_dependency(fe_ce, fe_class_name);
            track_class_dependency(proto_ce, proto_class_name);
            if !is_intersection {
                return INHERITANCE_SUCCESS;
            }
        } else if is_intersection {
            return INHERITANCE_ERROR;
        }
    }

    if have_unresolved {
        return INHERITANCE_UNRESOLVED;
    }
    return if is_intersection {
        INHERITANCE_SUCCESS
    } else {
        INHERITANCE_ERROR
    };
}
'''
text += handwritten
assert "fn zend_is_class_subtype_of_type(" in text
print("appended hand-written zend_is_class_subtype_of_type")

print("NOTE: zend_is_class_subtype_of_type is hand-written (see header)")

save(MODULE, text)
