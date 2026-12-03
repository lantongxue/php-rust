#!/usr/bin/env python3
"""Round 20: fixups for ext/mysqlnd (22 TUs, ~17,277 C lines).

Transpiles were clean: 0 failed functions in any log, 0 real
alloca sites ("alloca" hits are `mysqlnd_allocator`), 0 f128.

Steps (all modules):
  1. Standard preamble drop (fixup_common.drop_preamble).
  2. Extern types -> empty repr(C) structs (opcache precedent).
  3. Strip c2rust-bitfields (the _php_stream bitfield struct, same
     as the round-15 opcache fixup). Verified by grep: no bitfield
     accessor (is_persistent()/eof()/...) is called in any of the
     22 TUs, so no hand-written accessor is needed.
  4. mysqlnd_debug only: route the variadic debug-print function
     through the hand-written crate::valist::VaListImpl (same
     pattern as round-15 zend_accelerator_debug +
     ext_standard_info.rs: std's VaList has no as_va_list).
  5. mysqlnd_statistics only: replace the x86-64 inline-asm body
     of zend_safe_address (Zend/zend_portability.h) with checked
     arithmetic — the exact precedent from src/zend_alloc.rs
     (round 9): res = nmemb * size + offset, overflow iff the
     product or the sum wraps. The asm uses c2rust_asm_casts,
     which is not a dependency.
  6. php_mysqlnd only: make `ini_entries` pub (the harness
     registers the ini table directly, opcache/date precedent)
     and strip the REGISTER_INI_ENTRIES call out of
     zm_startup_mysqlnd (the harness registers the ini table
     Once in INI_INIT). `mysqlnd_module_entry` is already pub;
     the module has no user function table.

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
    "ext_mysqlnd_mysqlnd_alloc": "mysqlnd_alloc.rs",
    "ext_mysqlnd_mysqlnd_auth": "mysqlnd_auth.rs",
    "ext_mysqlnd_mysqlnd_block_alloc": "mysqlnd_block_alloc.rs",
    "ext_mysqlnd_mysqlnd_charset": "mysqlnd_charset.rs",
    "ext_mysqlnd_mysqlnd_commands": "mysqlnd_commands.rs",
    "ext_mysqlnd_mysqlnd_connection": "mysqlnd_connection.rs",
    "ext_mysqlnd_mysqlnd_debug": "mysqlnd_debug.rs",
    "ext_mysqlnd_mysqlnd_driver": "mysqlnd_driver.rs",
    "ext_mysqlnd_mysqlnd_ext_plugin": "mysqlnd_ext_plugin.rs",
    "ext_mysqlnd_mysqlnd_loaddata": "mysqlnd_loaddata.rs",
    "ext_mysqlnd_mysqlnd_plugin": "mysqlnd_plugin.rs",
    "ext_mysqlnd_mysqlnd_protocol_frame_codec": "mysqlnd_protocol_frame_codec.rs",
    "ext_mysqlnd_mysqlnd_ps": "mysqlnd_ps.rs",
    "ext_mysqlnd_mysqlnd_ps_codec": "mysqlnd_ps_codec.rs",
    "ext_mysqlnd_mysqlnd_read_buffer": "mysqlnd_read_buffer.rs",
    "ext_mysqlnd_mysqlnd_result": "mysqlnd_result.rs",
    "ext_mysqlnd_mysqlnd_result_meta": "mysqlnd_result_meta.rs",
    "ext_mysqlnd_mysqlnd_reverse_api": "mysqlnd_reverse_api.rs",
    "ext_mysqlnd_mysqlnd_statistics": "mysqlnd_statistics.rs",
    "ext_mysqlnd_mysqlnd_vio": "mysqlnd_vio.rs",
    "ext_mysqlnd_mysqlnd_wireprotocol": "mysqlnd_wireprotocol.rs",
    "ext_mysqlnd_php_mysqlnd": "php_mysqlnd.rs",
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


def fix_extern_types(text):
    """c2rust emits opaque forward declarations as `pub type X;` inside
    extern blocks, which is the unstable extern_types feature on stable
    Rust. Precedent (block_pass.rs, round 10; fixup-ext_opcache.py,
    round 15): replace with an empty #[repr(C)] struct, equivalent
    for the pointer-only uses in this translation. If the module
    already defines the real struct, just drop the decl."""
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


def fix_debug_valist(text):
    # The variadic debug-print function formats via zend_vspprintf;
    # c2rust emitted std VaListImpl + args.clone() + args_0.as_va_list()
    # — std has no as_va_list (E0599). Route through the hand-written
    # VaListImpl like ext_standard_info.rs does.
    assert "::core::ffi::VaListImpl" in text
    text = text.replace("::core::ffi::VaListImpl", "VaListImpl")
    old = "    args_0 = args.clone();"
    assert old in text, "VaList clone site not found"
    text = text.replace(old, "    args_0 = VaListImpl::from_va_list(args.clone());")
    marker = "use crate::valist::VaListImpl;\n"
    if marker not in text:
        lines = text.split("\n")
        idx = 0
        while idx < len(lines) and lines[idx].strip() == "":
            idx += 1
        lines.insert(idx, marker.rstrip("\n"))
        text = "\n".join(lines)
    assert "use crate::valist::VaListImpl;" in text
    assert "::core::ffi::VaListImpl" not in text
    print("  fixed debug VaList via crate VaListImpl")
    return text


def fix_safe_address(text):
    # zend_safe_address (Zend/zend_portability.h) is translated with
    # its x86-64 inline asm (mulq/adc carry chain), which c2rust
    # renders as asm! + c2rust_asm_casts — not a dependency. Replace
    # the whole function with the checked-arithmetic version from
    # src/zend_alloc.rs (round 9): identical semantics (overflow
    # iff the product or the sum wraps).
    assert "asm!" in text, "expected asm! in zend_safe_address"
    assert "c2rust_asm_casts" in text
    pat = re.compile(
        r"#\[inline\(always\)\]\nunsafe extern \"C\" fn zend_safe_address\(\n"
        r"    mut nmemb: size_t,\n"
        r"    mut size: size_t,\n"
        r"    mut offset: size_t,\n"
        r"    mut overflow: \*mut bool,\n"
        r"\) -> size_t \{.*?    \*overflow = 0 as ::core::ffi::c_int != 0;\n    return res;\n\}",
        re.DOTALL,
    )
    m = pat.search(text)
    assert m, "zend_safe_address function not found"
    replacement = (
        "#[inline(always)]\n"
        "unsafe extern \"C\" fn zend_safe_address(\n"
        "    mut nmemb: size_t,\n"
        "    mut size: size_t,\n"
        "    mut offset: size_t,\n"
        "    mut overflow: *mut bool,\n"
        ") -> size_t {\n"
        "    // Faithful replacement for the x86-64 inline-asm version in\n"
        "    // Zend/zend_multiply.h (same precedent as src/zend_alloc.rs,\n"
        "    // round 9): res = nmemb * size + offset, with overflow\n"
        "    // detected by the mul/adc carry chain. Checked arithmetic gives\n"
        "    // exactly the same result (overflow iff the product or the sum wraps).\n"
        "    match nmemb.checked_mul(size).and_then(|r| r.checked_add(offset)) {\n"
        "        Some(res) => {\n"
        "            *overflow = false;\n"
        "            res\n"
        "        }\n"
        "        None => {\n"
        "            *overflow = true;\n"
        "            0\n"
        "        }\n"
        "    }\n"
        "}"
    )
    text = pat.sub(lambda _: replacement, text, count=1)
    # The AsmCastTrait import at the top of the file is only used by
    # the asm blocks.
    text = text.replace("use ::c2rust_asm_casts::AsmCastTrait;\n", "")
    assert "asm!" not in text, "asm! left after replacement"
    assert "c2rust_asm_casts" not in text, "c2rust_asm_casts left after replacement"
    print("  replaced zend_safe_address asm body with checked arithmetic")
    return text


def fix_tmp_complen(text):
    # mysqlnd_pfc_encode_pub: `*compress_buffer_len` is size_t
    # (usize) but tmp_complen is uLongf (u64) — c2rust emits a
    # direct assignment, which is a type error in Rust (E0308).
    # In C both are 64-bit, so the cast is a no-op.
    old = "    let mut tmp_complen: uLongf = *compress_buffer_len;"
    assert old in text, "tmp_complen site not found"
    text = text.replace(old, "    let mut tmp_complen: uLongf = *compress_buffer_len as uLongf;")
    print("  fixed tmp_complen usize -> uLongf cast")
    return text


def fix_alloca_branch(text):
    # php_mysqlnd_cached_sha2_result_write: c2rust's alloca
    # emulation returns *mut u8 from the Vec branch but *mut
    # c_void from the _emalloc branch — the if/else arms must
    # agree before the outer `as *mut zend_uchar` cast (E0308).
    old = "        alloca_allocations.last_mut().unwrap().as_mut_ptr()"
    assert old in text, "alloca branch site not found"
    text = text.replace(
        old,
        "        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ::core::ffi::c_void",
    )
    print("  fixed alloca branch pointer type")
    return text


def main():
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
        if module == "ext_mysqlnd_mysqlnd_debug":
            text = fix_debug_valist(text)
        if module == "ext_mysqlnd_mysqlnd_statistics":
            text = fix_safe_address(text)
        if module == "ext_mysqlnd_mysqlnd_protocol_frame_codec":
            text = fix_tmp_complen(text)
        if module == "ext_mysqlnd_mysqlnd_wireprotocol":
            text = fix_alloca_branch(text)
        if module == "ext_mysqlnd_php_mysqlnd":
            assert "static mut ini_entries:" in text
            text = text.replace("static mut ini_entries:", "pub static mut ini_entries:", 1)
            old = (
                "    zend_register_ini_entries_ex(\n"
                "        &raw const ini_entries as *const zend_ini_entry_def,\n"
                "        module_number,\n"
                "        type_0,\n"
                "    );\n"
            )
            assert old in text, "ini registration call not found in zm_startup_mysqlnd"
            text = text.replace(old, "", 1)
            # The MINIT (C static) + the GINIT (sets real defaults:
            # collect_statistics, net buffer sizes/timeout, mempool
            # size) are both called by the harness — make them pub.
            old = "unsafe extern \"C\" fn zm_startup_mysqlnd("
            assert old in text, "zm_startup_mysqlnd not found"
            text = text.replace(old, "pub " + old, 1)
            old = "unsafe extern \"C\" fn zm_globals_ctor_mysqlnd("
            assert old in text, "zm_globals_ctor_mysqlnd not found"
            text = text.replace(old, "pub " + old, 1)
            print("  made ini_entries pub; stripped ini registration from MINIT; made MINIT+GINIT pub")
        dst = os.path.join(ROOT, "crates", "ext", "src", module + ".rs")
        with open(dst, "w") as f:
            f.write(text)
        print(f"  -> crates/ext/src/{module}.rs ({len(text.splitlines())} lines)")
    print("done")


if __name__ == "__main__":
    main()
