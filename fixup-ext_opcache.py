#!/usr/bin/env python3
"""Round 15: fixups for ext/opcache (14 non-JIT TUs, ~14,769 C lines).

Transpiles were unusually clean: 0 failed functions, 0 asm/f128,
0 extern types, 0 real alloca sites ("alloca" hits are `allocate_size`).

Steps (all modules):
  1. Standard preamble drop (fixup_common.drop_preamble).
  2. Strip c2rust-bitfields: `#[derive(Copy, Clone, BitfieldStruct)]` ->
     `#[derive(Copy, Clone)]` and drop all `#[bitfield(...)]` attributes
     (incl. multi-line ones). Affects _php_stream (ZendAccelerator,
     zend_accelerator_module) and _zend_ssa_var_info / _zend_ssa_var
     (ZendAccelerator). Verified by grep: no bitfield accessor
     (is_persistent()/eof()/has_range()/no_val()/...) is called in
     either TU, so no hand-written accessor is needed — same as the
     round-12 html fixup. (The c2rust-bitfields crate is not a dep.)
  3. zend_accelerator_debug only: reuse round-4's hand-written SysV
     VaListImpl (zend_API.rs) — `use crate::zend_API::VaListImpl;`,
     `::core::ffi::VaListImpl` -> `VaListImpl`, and the vfprintf call
     in zend_accel_error_va_args goes through a local
     VaListImpl::from_va_list(args) (std VaList has no as_va_list).

Re-runnable: every step asserts its preconditions.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble

ROOT = "/home/hatch/workspace/php-c2rust"

# module -> transpile source file name (c2rust names output after the C file)
MODULES = {
    "ext_opcache_zend_accelerator_api": "zend_accelerator_api.rs",
    "ext_opcache_zend_accelerator_debug": "zend_accelerator_debug.rs",
    "ext_opcache_zend_accelerator_hash": "zend_accelerator_hash.rs",
    "ext_opcache_shared_alloc_shm": "shared_alloc_shm.rs",
    "ext_opcache_shared_alloc_posix": "shared_alloc_posix.rs",
    "ext_opcache_shared_alloc_mmap": "shared_alloc_mmap.rs",
    "ext_opcache_zend_accelerator_blacklist": "zend_accelerator_blacklist.rs",
    "ext_opcache_zend_accelerator_util_funcs": "zend_accelerator_util_funcs.rs",
    "ext_opcache_zend_persist_calc": "zend_persist_calc.rs",
    "ext_opcache_zend_shared_alloc": "zend_shared_alloc.rs",
    "ext_opcache_zend_accelerator_module": "zend_accelerator_module.rs",
    "ext_opcache_zend_persist": "zend_persist.rs",
    "ext_opcache_zend_file_cache": "zend_file_cache.rs",
    "ext_opcache_zend_accelerator": "ZendAccelerator.rs",
}


def strip_bitfields(text):
    n_derive = text.count("BitfieldStruct")
    text = text.replace(
        "#[derive(Copy, Clone, BitfieldStruct)]", "#[derive(Copy, Clone)]"
    )
    text, n_attr = re.subn(r"#\[bitfield\(.*?\)\]\n", "", text, flags=re.DOTALL)
    assert "BitfieldStruct" not in text, "BitfieldStruct derive left"
    assert "#[bitfield(" not in text, "bitfield attribute left"
    if n_derive or n_attr:
        print(f"  stripped bitfields: {n_derive} derives, {n_attr} attrs")
    return text


def fix_pcre2_link_names(text):
    """php_pcre2_* are thin renames of libpcre2-8 symbols (pcre2_*_8);
    ext_pcre.rs declares them with #[link_name]. The opcache blacklist
    module declares the same names without it, so the linker looks for
    a literal `php_pcre2_*` symbol. Add the link_name (same mapping as
    fixup-ext_pcre.py)."""
    def repl(m):
        indent, name = m.group(1), m.group(2)
        return f'{indent}#[link_name = "pcre2_{name}_8"]\n{indent}fn php_pcre2_{name}('
    return re.sub(r"(?m)^(    )fn php_pcre2_(\w+)\(", repl, text)


def fix_extern_types(text):
    """c2rust emits opaque forward declarations as `pub type X;` inside
    extern blocks, which is the unstable extern_types feature on stable
    Rust. Precedent (block_pass.rs, round 10): replace with an empty
    #[repr(C)] struct, equivalent for the pointer-only uses in this
    translation. If the module already defines the real struct, just
    drop the decl."""
    names = re.findall(r"^    pub type (\w+);$", text, re.M)
    if not names:
        return text, 0
    text = re.sub(r"^    pub type \w+;$", "", text, flags=re.M)
    appended = []
    for name in dict.fromkeys(names):
        if re.search(r"pub (struct|union) " + re.escape(name) + r"\b", text) or re.search(
            r"pub type " + re.escape(name) + r" =", text
        ):
            continue
        appended.append(name)
    if appended:
        defs = []
        for name in appended:
            defs.append(
                "// Opaque forward declaration (c2rust emitted this as an extern type,\n"
                "// which is unstable on stable Rust; an empty repr(C) struct is equivalent\n"
                "// for the pointer-only uses in this translation).\n"
                "#[repr(C)]\n"
                f"pub struct {name} {{\n"
                "    _private: [u8; 0],\n"
                "}\n"
            )
        text = text.rstrip("\n") + "\n\n" + "\n".join(defs)
    return text, len(names)


def fix_atomic_load(text):
    """::core::intrinsics::atomic_load_acquire is nightly-only; the
    stable equivalent is AtomicU32::from_ptr (stable since 1.83) —
    the same form already used in zend.rs (zend_atomic_load_acquire_32)."""
    old = "return ::core::intrinsics::atomic_load_acquire(ptr);"
    n = text.count(old)
    new = (
        "return ::core::sync::atomic::AtomicU32::from_ptr(ptr as *mut u32)\n"
        "        .load(::core::sync::atomic::Ordering::Acquire);"
    )
    return text.replace(old, new), n


def fix_m128i_u(text):
    """__m128i_u is not in std; earlier modules (ext_hash_xxhash.rs:9)
    define it as an alias for __m128i."""
    if "__m128i_u" in text and "pub type __m128i_u" not in text:
        # Use a lambda replacement: re.sub interprets backslash escapes
        # in a plain replacement string, which would corrupt the quotes.
        text = re.sub(
            r"(pub use ::core::arch::x86_64::\{[^}]*\};)",
            lambda m: m.group(1)
            + '\n#[cfg(target_arch = "x86_64")]\npub type __m128i_u = __m128i;',
            text,
            count=1,
        )
    return text


def fix_debug_valist(text):
    # zend_accel_error_va_args takes std ::core::ffi::VaList and calls
    # args.as_va_list() — std has no such method (E0599). Route through
    # the hand-written VaListImpl like ext_standard_info.rs does.
    assert "::core::ffi::VaListImpl" in text
    text = text.replace("::core::ffi::VaListImpl", "VaListImpl")
    old = "        vfprintf(fLog, format, args.as_va_list());"
    assert old in text, "vfprintf VaList call site not found"
    text = text.replace(
        old,
        "        let mut args_impl = VaListImpl::from_va_list(args);\n"
        "        vfprintf(fLog, format, args_impl.as_va_list());",
    )
    marker = "use crate::zend_API::VaListImpl;\n"
    if marker not in text:
        # insert after the first non-empty line (preamble already dropped)
        lines = text.split("\n")
        idx = 0
        while idx < len(lines) and lines[idx].strip() == "":
            idx += 1
        lines.insert(idx, marker.rstrip("\n"))
        text = "\n".join(lines)
    assert "use crate::zend_API::VaListImpl;" in text
    assert "::core::ffi::VaListImpl" not in text
    # Two more sites clone a std VaList into a VaListImpl
    # (zend_accel_error_va_args siblings); from_va_list is the same route.
    text = text.replace("args.clone()", "VaListImpl::from_va_list(args)")
    print("  fixed debug VaList via crate VaListImpl")
    return text


for module, srcfile in MODULES.items():
    src = os.path.join(ROOT, "transpile", module, "src", srcfile)
    with open(src) as f:
        text = f.read()
    print(f"{module}: {len(text.splitlines())} lines in")
    text = drop_preamble(text)
    text = strip_bitfields(text)
    text, n_ext = fix_extern_types(text)
    if n_ext:
        print(f"  fixed {n_ext} extern types -> empty repr(C) structs")
    text = fix_pcre2_link_names(text)
    text, n_at = fix_atomic_load(text)
    if n_at:
        print(f"  fixed {n_at} atomic_load_acquire -> AtomicU32")
    if "__m128i_u" in text:
        text = fix_m128i_u(text)
    if module == "ext_opcache_zend_accelerator_module":
        # The harness registers the extension's function table and ini
        # table directly (round 15) — same as main_main.rs's ini_entries
        # (fixup-main_main.py, round 12).
        assert "static mut ext_functions:" in text
        text = text.replace("static mut ext_functions:", "pub static mut ext_functions:", 1)
        assert "static mut ini_entries:" in text
        text = text.replace("static mut ini_entries:", "pub static mut ini_entries:", 1)
    if module == "ext_opcache_zend_accelerator_debug":
        text = fix_debug_valist(text)
    dst = os.path.join(ROOT, "src", module + ".rs")
    with open(dst, "w") as f:
        f.write(text)
    print(f"  -> src/{module}.rs ({len(text.splitlines())} lines)")
print("done")


# ---------------------------------------------------------------------------
# Hand-written functions (round 15, second phase): c2rust failed on these
# 7 functions; each is appended to its module with a marker guard so the
# fixup stays re-runnable.
# ---------------------------------------------------------------------------

HANDWRITTEN = {
    "ext_opcache_zend_accelerator": (
        "accel_interned_strings_restore_state",
        r'''
// ---------------------------------------------------------------------------
// Hand-written (round 15): c2rust failed to translate these four
// functions ("Unimplemented builtin __c11_atomic_thread_fence").
// Faithful translations of ext/opcache/ZendAccelerator.c; the only
// deviation is ZEND_ATOMIC_FENCE_RELEASE()/ACQUIRE() ->
// ::core::sync::atomic::fence(Release/Acquire) — the same precedent
// as zend_alloc_ce_cache in zend.rs (round 9). ZEND_ASSERTs are
// no-ops in this build and are omitted.
// ---------------------------------------------------------------------------
pub const _ZSTR_HEADER_SIZE: ::core::ffi::c_ulong = 24 as ::core::ffi::c_ulong;

#[inline(always)]
unsafe extern "C" fn strtab_str_size(mut s: *mut zend_string) -> size_t {
    // STRTAB_STR_SIZE(s): ZEND_MM_ALIGNED_SIZE_EX(_ZSTR_STRUCT_SIZE(
    // ZSTR_LEN(s)) + sizeof(zend_string_table_pos_t),
    // ZEND_STRING_TABLE_POS_ALIGNMENT).
    let mut size: size_t = (_ZSTR_HEADER_SIZE as size_t)
        .wrapping_add((*s).len)
        .wrapping_add(1 as size_t)
        .wrapping_add(::core::mem::size_of::<zend_string_table_pos_t>() as size_t);
    size = size
        .wrapping_add(ZEND_STRING_TABLE_POS_ALIGNMENT as size_t - 1 as size_t)
        & !(ZEND_STRING_TABLE_POS_ALIGNMENT as size_t - 1 as size_t);
    return size;
}

#[inline(always)]
unsafe extern "C" fn strtab_hash_to_slot(mut h: zend_ulong) -> *mut zend_string_table_pos_t {
    // STRTAB_HASH_TO_SLOT(&ZCSG(interned_strings), h)
    (&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<zend_string_table>() as usize as isize)
        .offset((h & (*accel_shared_globals).interned_strings.nTableMask as zend_ulong) as isize)
        as *mut zend_string_table_pos_t
}

#[inline(always)]
unsafe extern "C" fn strtab_pos_to_str(mut pos: zend_string_table_pos_t) -> *mut zend_string {
    // STRTAB_POS_TO_STR(&ZCSG(interned_strings), pos)
    (&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
        .offset(
            (pos as uintptr_t).wrapping_mul(ZEND_STRING_TABLE_POS_ALIGNMENT as uintptr_t)
                as isize,
        ) as *mut zend_string
}

#[inline(always)]
unsafe extern "C" fn strtab_collision(mut s: *mut zend_string) -> *mut zend_string_table_pos_t {
    // STRTAB_COLLISION(s) (lvalue)
    (s as *mut ::core::ffi::c_char)
        .offset(-(::core::mem::size_of::<zend_string_table_pos_t>() as usize as isize))
        as *mut zend_string_table_pos_t
}

#[inline(always)]
unsafe extern "C" fn strtab_str_to_pos(mut s: *mut zend_string) -> zend_string_table_pos_t {
    // STRTAB_STR_TO_POS(&ZCSG(interned_strings), s)
    ((s as *mut ::core::ffi::c_char).offset_from(
        &raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char,
    ) as ::core::ffi::c_long
        / ZEND_STRING_TABLE_POS_ALIGNMENT as ::core::ffi::c_long)
        as zend_string_table_pos_t
}

unsafe extern "C" fn accel_interned_strings_restore_state() {
    let mut s: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut top: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut hash_slot: *mut zend_string_table_pos_t =
        ::core::ptr::null_mut::<zend_string_table_pos_t>();
    let mut n: zend_string_table_pos_t = 0 as zend_string_table_pos_t;
    // clear removed content
    memset(
        (*accel_shared_globals).interned_strings.saved_top as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ((*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char)
            .offset_from(
                (*accel_shared_globals).interned_strings.saved_top
                    as *mut ::core::ffi::c_char,
            ) as size_t,
    );
    // Reset "top"
    (*accel_shared_globals).interned_strings.top =
        (*accel_shared_globals).interned_strings.saved_top;
    // rehash
    let mut hash_area: *mut ::core::ffi::c_char =
        (&raw mut (*accel_shared_globals).interned_strings as *mut ::core::ffi::c_char)
            .offset(::core::mem::size_of::<zend_string_table>() as isize);
    memset(
        hash_area as *mut ::core::ffi::c_void,
        STRTAB_INVALID_POS,
        ((*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char)
            .offset_from(hash_area) as size_t,
    );
    s = (*accel_shared_globals).interned_strings.start;
    top = (*accel_shared_globals).interned_strings.top;
    n = 0 as zend_string_table_pos_t;
    if s < top {
        loop {
            if zstr_has_ce_cache(s as *const zend_string) {
                // Discard non-global CE_CACHE slots on reset.
                let mut idx: size_t = (zend_gc_refcount(&raw const (*s).gc) as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t);
                if idx >= (*accel_shared_globals).map_ptr_last {
                    (*s).gc.u.type_info &=
                        !((IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as uint32_t);
                    ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Release);
                    zend_gc_set_refcount(&raw mut (*s).gc, 2 as uint32_t);
                }
            }
            hash_slot = strtab_hash_to_slot((*s).h);
            *strtab_collision(s) = *hash_slot;
            *hash_slot = strtab_str_to_pos(s);
            s = (s as *mut ::core::ffi::c_char)
                .offset(strtab_str_size(s) as isize) as *mut zend_string;
            n = n.wrapping_add(1);
            if !(s < top) {
                break;
            }
        }
    }
    (*accel_shared_globals).interned_strings.nNumOfElements = n;
}

#[no_mangle]
pub unsafe extern "C" fn accel_new_interned_string(
    mut str: *mut zend_string,
) -> *mut zend_string {
    let mut h: zend_ulong = 0;
    let mut pos: zend_string_table_pos_t = 0;
    let mut hash_slot: *mut zend_string_table_pos_t =
        ::core::ptr::null_mut::<zend_string_table_pos_t>();
    let mut s: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut found: bool = false;
    if file_cache_only {
        return str;
    }
    if (str as *mut ::core::ffi::c_char)
        >= (*accel_shared_globals).interned_strings.start as *mut ::core::ffi::c_char
        && (str as *mut ::core::ffi::c_char)
            < (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char
    {
        // this is already an interned string
        return str;
    }
    h = zend_string_hash_val(str as *mut zend_string);
    // check for existing interned string
    hash_slot = strtab_hash_to_slot(h);
    pos = *hash_slot;
    if pos != STRTAB_INVALID_POS as zend_string_table_pos_t {
        loop {
            s = strtab_pos_to_str(pos);
            if (*s).h == h && zend_string_equal_content(s, str) {
                found = true;
                break;
            }
            pos = *strtab_collision(s);
            if !(pos != STRTAB_INVALID_POS as zend_string_table_pos_t) {
                break;
            }
        }
    }
    if !found {
        if (((*accel_shared_globals).interned_strings.end as *mut ::core::ffi::c_char)
            .offset_from(
                (*accel_shared_globals).interned_strings.top as *mut ::core::ffi::c_char,
            ) as size_t)
            < strtab_str_size(str)
        {
            // no memory, return the same non-interned string
            zend_accel_error(
                ACCEL_LOG_WARNING,
                b"Interned string buffer overflow\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return str;
        }
        // create new interned string in shared interned strings buffer
        (*accel_shared_globals).interned_strings.nNumOfElements =
            (*accel_shared_globals)
                .interned_strings
                .nNumOfElements
                .wrapping_add(1);
        s = (*accel_shared_globals).interned_strings.top;
        hash_slot = strtab_hash_to_slot(h);
        *strtab_collision(s) = *hash_slot;
        *hash_slot = strtab_str_to_pos(s);
        zend_gc_set_refcount(&raw mut (*s).gc, 2 as uint32_t);
        (*s).gc.u.type_info = (GC_STRING
            | ((IS_STR_INTERNED | IS_STR_PERMANENT) << GC_FLAGS_SHIFT)
            | (if zval_gc_flags((*str).gc.u.type_info) & IS_STR_VALID_UTF8 as uint32_t != 0 {
                IS_STR_VALID_UTF8
            } else {
                0 as ::core::ffi::c_int
            })) as uint32_t;
        (*s).h = h;
        (*s).len = (*str).len;
        memcpy(
            (*s).val.as_mut_ptr() as *mut ::core::ffi::c_void,
            (*str).val.as_ptr() as *const ::core::ffi::c_void,
            (*s).len.wrapping_add(1 as size_t),
        );
        (*accel_shared_globals).interned_strings.top = (s as *mut ::core::ffi::c_char)
            .offset(strtab_str_size(s) as isize)
            as *mut zend_string;
    }
    // finish: transfer CE_CACHE map ptr slot to new interned string.
    // Should only happen for permanent interned strings with a
    // permanent map_ptr slot.
    if zstr_has_ce_cache(str as *const zend_string)
        && !zstr_has_ce_cache(s as *const zend_string)
    {
        zend_gc_set_refcount(
            &raw mut (*s).gc,
            zend_gc_refcount(&raw const (*str).gc),
        );
        ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Release);
        (*s).gc.u.type_info |= ((IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as uint32_t);
    }
    zend_string_release(str as *mut zend_string);
    return s;
}

unsafe extern "C" fn zend_accel_inheritance_cache_get(
    mut ce: *mut zend_class_entry,
    mut parent: *mut zend_class_entry,
    mut traits_and_interfaces: *mut *mut zend_class_entry,
) -> *mut zend_class_entry {
    let mut i: uint32_t = 0;
    let mut needs_autoload: bool = false;
    let mut entry: *mut zend_inheritance_cache_entry = (*ce).inheritance_cache;
    if !entry.is_null() {
        ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Acquire);
    }
    while !entry.is_null() {
        entry = zend_accel_inheritance_cache_find(
            entry,
            ce,
            parent,
            traits_and_interfaces,
            &raw mut needs_autoload,
        );
        if !entry.is_null() {
            if !needs_autoload {
                zend_emit_recorded_errors_ex((*entry).num_warnings, (*entry).warnings);
                if (*accel_shared_globals).map_ptr_last > compiler_globals.map_ptr_last {
                    zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
                }
                ce = (*entry).ce;
                if zstr_has_ce_cache((*ce).name as *const zend_string) {
                    // ZSTR_SET_CE_CACHE_EX(ce->name, ce, 0), validated
                    // as in zend_types.h — the same pattern as the
                    // round-9 fix in zend_API.rs.
                    if (zend_gc_refcount(&raw mut (*(*ce).name).gc)
                        .wrapping_sub(1 as uint32_t) as usize)
                        .wrapping_div(
                            ::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize,
                        )
                        < compiler_globals.map_ptr_last
                    {
                        *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                            .offset(
                                zend_gc_refcount(&raw mut (*(*ce).name).gc) as isize,
                            )
                            as *mut *mut ::core::ffi::c_void
                            as *mut *mut zend_class_entry) = ce;
                    }
                }
                return ce;
            }
            i = 0 as uint32_t;
            while i < (*entry).dependencies_count {
                let mut dep_ce: *mut zend_class_entry = zend_lookup_class_ex(
                    (*(*entry).dependencies.offset(i as isize)).name,
                    ::core::ptr::null_mut::<zend_string>(),
                    0 as uint32_t,
                );
                if dep_ce.is_null() {
                    return ::core::ptr::null_mut::<zend_class_entry>();
                }
                i = i.wrapping_add(1);
            }
        }
    }
    return ::core::ptr::null_mut::<zend_class_entry>();
}

unsafe extern "C" fn zend_accel_inheritance_cache_add(
    mut ce: *mut zend_class_entry,
    mut proto: *mut zend_class_entry,
    mut parent: *mut zend_class_entry,
    mut traits_and_interfaces: *mut *mut zend_class_entry,
    mut dependencies: *mut HashTable,
) -> *mut zend_class_entry {
    let mut dummy: zend_persistent_script;
    let mut size: size_t = 0;
    let mut i: uint32_t = 0;
    let mut needs_autoload: bool = false;
    let mut new_ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut entry: *mut zend_inheritance_cache_entry =
        ::core::ptr::null_mut::<zend_inheritance_cache_entry>();
    if !accel_globals.accelerator_enabled
        || ((*accel_shared_globals).restart_in_progress && accel_restart_is_active() != 0)
    {
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    if !traits_and_interfaces.is_null() && !dependencies.is_null() {
        i = 0 as uint32_t;
        while i < (*proto).num_traits.wrapping_add((*proto).num_interfaces) {
            if !(*traits_and_interfaces.offset(i as isize)).is_null() {
                zend_hash_del(
                    dependencies,
                    (*(*traits_and_interfaces.offset(i as isize))).name,
                );
            }
            i = i.wrapping_add(1);
        }
    }
    // SHM_UNPROTECT()
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(false);
    }
    zend_shared_alloc_lock();
    entry = (*proto).inheritance_cache;
    while !entry.is_null() {
        entry = zend_accel_inheritance_cache_find(
            entry,
            proto,
            parent,
            traits_and_interfaces,
            &raw mut needs_autoload,
        );
        if !entry.is_null() {
            zend_shared_alloc_unlock();
            // SHM_PROTECT()
            if accel_globals.accel_directives.protect_memory {
                zend_accel_shared_protect(true);
            }
            if !needs_autoload {
                zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
                return (*entry).ce;
            } else {
                return ::core::ptr::null_mut::<zend_class_entry>();
            }
        }
    }
    zend_shared_alloc_init_xlat_table();
    dummy = unsafe { ::core::mem::zeroed() };
    dummy.size = ((::core::mem::size_of::<zend_inheritance_cache_entry>()
        .wrapping_sub(::core::mem::size_of::<*mut ::core::ffi::c_void>())
        .wrapping_add(
            (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize).wrapping_mul(
                (*proto)
                    .num_traits
                    .wrapping_add((*proto).num_interfaces) as usize,
            ),
        ))
    .wrapping_add(ZEND_MM_ALIGNMENT - 1 as size_t)
        & ZEND_MM_ALIGNMENT_MASK) as size_t;
    if !dependencies.is_null() {
        dummy.size = (dummy.size).wrapping_add(
            ((zend_hash_num_elements(dependencies) as usize)
                .wrapping_mul(::core::mem::size_of::<zend_class_dependency>() as usize))
            .wrapping_add(ZEND_MM_ALIGNMENT - 1 as size_t)
                & ZEND_MM_ALIGNMENT_MASK,
        );
    }
    accel_globals.current_persistent_script = &raw mut dummy;
    zend_persist_class_entry_calc(ce);
    zend_persist_warnings_calc(executor_globals.num_errors, executor_globals.errors);
    size = dummy.size;
    zend_shared_alloc_clear_xlat_table();
    accel_globals.mem = zend_shared_alloc(size);
    if accel_globals.mem.is_null() {
        zend_shared_alloc_destroy_xlat_table();
        zend_shared_alloc_unlock();
        // SHM_PROTECT()
        if accel_globals.accel_directives.protect_memory {
            zend_accel_shared_protect(true);
        }
        return ::core::ptr::null_mut::<zend_class_entry>();
    }
    zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
    zend_accel_pending_ce_cache_begin();
    memset(accel_globals.mem, 0 as ::core::ffi::c_int, size);
    entry = accel_globals.mem as *mut zend_inheritance_cache_entry;
    accel_globals.mem = (accel_globals.mem as *mut ::core::ffi::c_char)
        .offset(
            ((::core::mem::size_of::<zend_inheritance_cache_entry>()
                .wrapping_sub(::core::mem::size_of::<*mut ::core::ffi::c_void>())
                .wrapping_add(
                    (::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                        .wrapping_mul(
                            (*proto)
                                .num_traits
                                .wrapping_add((*proto).num_interfaces)
                                as usize,
                        ),
                ))
            .wrapping_add(ZEND_MM_ALIGNMENT - 1 as size_t)
                & ZEND_MM_ALIGNMENT_MASK) as isize,
        ) as *mut ::core::ffi::c_void;
    (*entry).parent = parent;
    i = 0 as uint32_t;
    while i < (*proto).num_traits.wrapping_add((*proto).num_interfaces) {
        *(*entry)
            .traits_and_interfaces
            .as_mut_ptr()
            .offset(i as isize) = *traits_and_interfaces.offset(i as isize);
        i = i.wrapping_add(1);
    }
    if !dependencies.is_null() && zend_hash_num_elements(dependencies) != 0 {
        i = 0 as uint32_t;
        (*entry).dependencies_count = zend_hash_num_elements(dependencies);
        (*entry).dependencies = accel_globals.mem as *mut zend_class_dependency;
        // ZEND_HASH_MAP_FOREACH_STR_KEY_PTR(dependencies, dep_name, dep_ce)
        let mut __ht: *const HashTable = dependencies;
        let mut _p: *mut Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset(0 as ::core::ffi::c_int as isize);
        let mut _end: *const Bucket = (*__ht)
            .c2rust_unnamed
            .arData
            .offset((*__ht).nNumUsed as isize);
        while _p != _end as *mut Bucket {
            let mut _z: *mut zval = &raw mut (*_p).val;
            if 0 as ::core::ffi::c_int != 0
                && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
            {
                _z = (*_z).value.zv as *mut zval;
            }
            if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int as ::core::ffi::c_long
                != 0)
            {
                (*(*entry).dependencies.offset(i as isize)).name = (*_p).key;
                (*(*entry).dependencies.offset(i as isize)).ce =
                    (*_p).val.value.ptr as *mut zend_class_entry;
                i = i.wrapping_add(1);
            }
            _p = _p.offset(1);
        }
        accel_globals.mem = (accel_globals.mem as *mut ::core::ffi::c_char)
            .offset(
                (zend_hash_num_elements(dependencies) as usize)
                    .wrapping_mul(::core::mem::size_of::<zend_class_dependency>() as usize)
                    as isize,
            ) as *mut ::core::ffi::c_void;
    }
    // HAVE_JIT: suspend JIT while persisting the class entry (GH-15657).
    let mut jit_on_old: bool = jit_globals.on;
    jit_globals.on = false;
    (*entry).ce = zend_persist_class_entry(ce);
    new_ce = (*entry).ce;
    zend_update_parent_ce(new_ce);
    jit_globals.on = jit_on_old;
    (*entry).num_warnings = executor_globals.num_errors;
    (*entry).warnings =
        zend_persist_warnings(executor_globals.num_errors, executor_globals.errors);
    (*entry).next = (*proto).inheritance_cache;
    (*accel_shared_globals).map_ptr_last = compiler_globals.map_ptr_last;
    ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Release);
    (*proto).inheritance_cache = entry;
    zend_accel_pending_ce_cache_commit();
    zend_shared_alloc_destroy_xlat_table();
    zend_shared_alloc_unlock();
    // SHM_PROTECT()
    if accel_globals.accel_directives.protect_memory {
        zend_accel_shared_protect(true);
    }
    // Consistency check
    if (entry as *mut ::core::ffi::c_char).offset(size as isize)
        != accel_globals.mem as *mut ::core::ffi::c_char
    {
        zend_accel_error(
            if (entry as *mut ::core::ffi::c_char).offset(size as isize)
                < accel_globals.mem as *mut ::core::ffi::c_char
            {
                ACCEL_LOG_ERROR
            } else {
                ACCEL_LOG_WARNING
            },
            b"Internal error: wrong class size calculation: %s start=0x%016zx, end=0x%016zx, real=0x%016zx\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*(*ce).name).val.as_ptr() as *const ::core::ffi::c_char,
            entry as size_t,
            (entry as *mut ::core::ffi::c_char).offset(size as isize) as size_t,
            accel_globals.mem as size_t,
        );
    }
    zend_map_ptr_extend((*accel_shared_globals).map_ptr_last);
    return new_ce;
}
''',
    ),
    "ext_opcache_zend_persist": (
        "zend_accel_pending_ce_cache_commit",
        r'''
// ---------------------------------------------------------------------------
// Hand-written (round 15): c2rust failed to translate this function
// ("Unimplemented builtin __c11_atomic_thread_fence"). Faithful
// translation of ext/opcache/zend_persist.c; the only deviation is
// ZEND_ATOMIC_FENCE_RELEASE() -> ::core::sync::atomic::fence(Release)
// (same precedent as zend_alloc_ce_cache in zend.rs, round 9).
// ZEND_ASSERTs are no-ops in this build and are omitted.
// ---------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn zend_accel_pending_ce_cache_commit() {
    // ZEND_HASH_FOREACH_NUM_KEY_VAL(ZCG(pending_ce_cache), h, zv):
    // the numeric key is the type_name pointer, the value's lval is
    // the map_ptr slot to publish.
    let mut __ht: *const HashTable = accel_globals.pending_ce_cache;
    let mut _p: *mut Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht)
        .c2rust_unnamed
        .arData
        .offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0
            && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT
        {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            let mut type_name: *mut zend_string = (*_p).h as *mut zend_string;
            zend_gc_set_refcount(&raw mut (*type_name).gc, (*_z).value.lval as uint32_t);
            ::core::sync::atomic::fence(::core::sync::atomic::Ordering::Release);
            (*type_name).gc.u.type_info |=
                ((IS_STR_CLASS_NAME_MAP_PTR << GC_FLAGS_SHIFT) as uint32_t);
        }
        _p = _p.offset(1);
    }
    zend_accel_pending_ce_cache_discard();
}
''',
    ),
    "ext_opcache_zend_accelerator_util_funcs": (
        "adler32_do16_loop",
        r'''
// ---------------------------------------------------------------------------
// Hand-written (round 15): c2rust failed to translate this function
// ("Unimplemented builtin __builtin_ia32_vec_ext_v8hi" — the SSE2
// path). Faithful translation of the C file's own #else scalar branch
// (ext/opcache/zend_accelerator_util_funcs.c), so the results are
// identical — the same deliberate-scalar-fallback precedent as the
// crc32_x86 PCLMUL batch functions (round 11).
// ---------------------------------------------------------------------------
#[inline(always)]
unsafe extern "C" fn adler32_do16_loop(
    mut buf: *mut ::core::ffi::c_uchar,
    mut end: *mut ::core::ffi::c_uchar,
    mut s1_out: *mut ::core::ffi::c_uint,
    mut s2_out: *mut ::core::ffi::c_uint,
) {
    let mut s1: ::core::ffi::c_uint = *s1_out;
    let mut s2: ::core::ffi::c_uint = *s2_out;
    loop {
        // ADLER32_SCALAR_DO16(buf): 16x { s1 += *buf; s2 += s1; buf++ }
        let mut i: ::core::ffi::c_int = 0;
        while i < 16 as ::core::ffi::c_int {
            s1 = s1.wrapping_add(*buf.offset(i as isize) as ::core::ffi::c_uint);
            s2 = s2.wrapping_add(s1);
            i = i.wrapping_add(1);
        }
        buf = buf.offset(16 as isize);
        if !(buf != end) {
            break;
        }
    }
    *s1_out = s1;
    *s2_out = s2;
}
''',
    ),
    "ext_opcache_zend_accelerator_module": (
        "zif_opcache_jit_blacklist",
        r'''
// ---------------------------------------------------------------------------
// Hand-written (round 15): c2rust dropped this function with
// "name not declared: 'zend_ce_closure'" — the same importer quirk
// as the 7 hand-written closure functions in zend_closures.rs
// (rounds 5/6) and the 6 in ext_reflection.rs (round 14). Faithful
// translation of ZEND_FUNCTION(opcache_jit_blacklist) in
// ext/opcache/zend_accelerator_module.c.
// ---------------------------------------------------------------------------
extern "C" {
    static mut zend_ce_closure: *mut zend_class_entry;
    static mut zend_func_info_rid: ::core::ffi::c_int;
}

// Head of Zend/Optimizer/zend_func_info.h's _zend_func_info
// (num: int, flags: uint32_t, ...); only the flags word is read,
// at offset 4. Used to mirror the early-return guard of
// zend_jit_blacklist_function (ext/opcache/jit/zend_jit_trace.c:7787).
#[repr(C)]
struct ZendFuncInfoHead {
    num: ::core::ffi::c_int,
    flags: uint32_t,
}

#[no_mangle]
pub unsafe extern "C" fn zif_opcache_jit_blacklist(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut closure: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut closure,
        zend_ce_closure,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    // HAVE_JIT is defined in this build (the JIT TUs are in the DB).
    let mut func: *const zend_function =
        zend_get_closure_method_def((*closure).value.obj as *mut zend_object);
    if (*func).common.type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION {
        // zend_jit_blacklist_function (zend_jit_trace.c:7787) returns
        // early when the op_array has no JIT trace extension or the
        // function is not on a hot trace; no function compiled by the
        // harness ever gets one (JIT never runs), so the call below
        // is only reached if that ever changes. ZEND_FUNC_INFO(op_array)
        // = op_array->reserved[zend_func_info_rid]; the trace
        // extension starts with the zend_func_info whose flags word
        // is at offset 4 (ZEND_FUNC_JIT_ON_HOT_TRACE = 1<<16,
        // Zend/Optimizer/zend_func_info.h:41).
        let mut jit_ext: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
        if zend_func_info_rid >= 0 as ::core::ffi::c_int {
            jit_ext = (*func).op_array.reserved[zend_func_info_rid as usize];
        }
        if !jit_ext.is_null()
            && (*(jit_ext as *const ZendFuncInfoHead)).flags & (1 as uint32_t) << 16 != 0
        {
            zend_jit_blacklist_function(&raw const (*func).op_array as *mut zend_op_array);
        }
    }
}
''',
    ),
}

for module, (marker, code) in HANDWRITTEN.items():
    dst = os.path.join(ROOT, "src", module + ".rs")
    with open(dst) as f:
        text = f.read()
    # Guard on the definition signature, not the bare name: the bare
    # name already appears in extern decls / call sites.
    if ("fn " + marker + "(") in text:
        print(f"{module}: hand-written code already present, skipping")
        continue
    with open(dst, "a") as f:
        f.write("\n" + code)
    print(f"{module}: appended hand-written code ({marker})")

