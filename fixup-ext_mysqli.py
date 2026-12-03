#!/usr/bin/env python3
"""Round 20: fixups for ext/mysqli (9 TUs, ~4,937 C lines).

Transpiles were clean: 0 failed functions in any log, 0 asm/f128,
0 real alloca sites. Steps (all modules):
  1. Standard preamble drop (fixup_common.drop_preamble).
  2. Strip c2rust-bitfields (the _php_stream bitfield struct, same as
     the round-15 opcache fixup). Verified by grep: no bitfield
     accessor (is_persistent()/eof()/...) is called in any TU.
  3. Extern types -> empty repr(C) structs (opcache precedent).
  4. mysqli_exception only: route the variadic
     php_mysqli_throw_sql_exception through the hand-written
     crate::valist::VaListImpl (same pattern as round-15
     zend_accelerator_debug + ext_standard_info.rs: std's VaList
     has no as_va_list on stable).
  5. mysqli only: make `ext_functions` + `ini_entries` pub (the
     harness registers the function table + ini table directly,
     opcache/date precedent) and strip the REGISTER_INI_ENTRIES
     call out of zm_startup_mysqli (the harness registers the
     ini table Once in INI_INIT; re-registering per request
     would fail the duplicate hash add — same reason
     fixup-ext_standard_password.py strips its constants call).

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
    "ext_mysqli_mysqli": "mysqli.rs",
    "ext_mysqli_mysqli_api": "mysqli_api.rs",
    "ext_mysqli_mysqli_driver": "mysqli_driver.rs",
    "ext_mysqli_mysqli_exception": "mysqli_exception.rs",
    "ext_mysqli_mysqli_nonapi": "mysqli_nonapi.rs",
    "ext_mysqli_mysqli_prop": "mysqli_prop.rs",
    "ext_mysqli_mysqli_report": "mysqli_report.rs",
    "ext_mysqli_mysqli_result_iterator": "mysqli_result_iterator.rs",
    "ext_mysqli_mysqli_warning": "mysqli_warning.rs",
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


def fix_exception_valist(text):
    # php_mysqli_throw_sql_exception takes C variadic args and formats
    # them via zend_vspprintf; c2rust emitted std VaListImpl + args.clone()
    # + arg.as_va_list() — std has no as_va_list (E0599). Route through
    # the hand-written VaListImpl like ext_standard_info.rs does.
    assert "::core::ffi::VaListImpl" in text
    text = text.replace("::core::ffi::VaListImpl", "VaListImpl")
    old = "    arg = args.clone();"
    assert old in text, "VaList clone site not found"
    text = text.replace(old, "    arg = VaListImpl::from_va_list(args.clone());")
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
    print("  fixed exception VaList via crate VaListImpl")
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
    if module == "ext_mysqli_mysqli_exception":
        text = fix_exception_valist(text)
    if module == "ext_mysqli_mysqli":
        # Harness registers the function table + ini table directly.
        assert "static mut ext_functions:" in text
        text = text.replace("static mut ext_functions:", "pub static mut ext_functions:", 1)
        assert "static mut ini_entries:" in text
        text = text.replace("static mut ini_entries:", "pub static mut ini_entries:", 1)
        # The GINIT sets real defaults (max_links/max_persistent=-1,
        # allow_persistent=1, report_mode=STRICT|ERROR) — zero-init
        # differs, so the harness calls it Once (pcre precedent).
        old = "unsafe extern \"C\" fn zm_globals_ctor_mysqli("
        assert old in text, "zm_globals_ctor_mysqli not found"
        text = text.replace(old, "pub " + old, 1)
        print("  made zm_globals_ctor_mysqli pub")
        # Strip REGISTER_INI_ENTRIES() from zm_startup_mysqli: the
        # harness registers the ini table Once in INI_INIT.
        old = (
            "    zend_register_ini_entries_ex(\n"
            "        &raw const ini_entries as *const zend_ini_entry_def,\n"
            "        module_number,\n"
            "        type_0,\n"
            "    );\n"
        )
        assert old in text, "ini registration call not found in zm_startup_mysqli"
        text = text.replace(old, "", 1)
        print("  made ext_functions/ini_entries pub; stripped ini registration from MINIT")
    dst = os.path.join(ROOT, "crates", "ext", "src", module + ".rs")
    with open(dst, "w") as f:
        f.write(text)
    print(f"  -> crates/ext/src/{module}.rs ({len(text.splitlines())} lines)")
print("done")
