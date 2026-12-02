#!/usr/bin/env python3
"""Round 14 (rest): fixups for the small Zend/main TUs landed after reflection.

Modules: main_ticks, main_content_types, main_open_temporary_file,
zend_property_hooks, main_variables, main_rfc1867 (+ zend_default_classes,
zend_gdb, zend_vm_opcodes need no fixup: 0 extern types, 0 bitfields;
zend_gdb's one asm! site is a bare empty asm, valid Rust).

Step 1 (per module): replace the c2rust extern-type decls
(`pub type _xxx;` inside the extern block) with module-level
zero-sized structs. Each type is asserted pointer-only: every
occurrence must be the decl, a `*mut`/`*const` pointer, a
`pub type ALIAS = NAME;` alias, or a null::<NAME>() use.
Re-runnable.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
MODULES = [
    "main_ticks",
    "main_content_types",
    "main_open_temporary_file",
    "zend_property_hooks",
    "main_variables",
    "main_rfc1867",
]


def fix_module(name):
    src = ROOT / "src" / f"{name}.rs"
    text = src.read_text()
    # find extern-type decls: `    pub type _xxx;` inside the extern block
    # (real aliases are `pub type _xxx = ...;` — those have `=` and are kept)
    decls = re.findall(r"^    pub type (_[A-Za-z0-9_]+);$", text, re.M)
    if not decls:
        print(f"{name}: no extern-type decls")
        return
    for t in decls:
        # every occurrence must be pointer-only (decl, *mut/*const,
        # alias, null::<T>())
        for m in re.finditer(rf"\b{re.escape(t)}\b", text):
            line_start = text.rfind("\n", 0, m.start()) + 1
            line_end = text.find("\n", m.end())
            line = text[line_start:line_end]
            ok = (
                line.strip() == f"pub type {t};"
                or f"*mut {t}" in line
                or f"*const {t}" in line
                or re.search(rf"pub type \w+ = {re.escape(t)};", line)
                or f"null_mut::<{t}>()" in line
                or f"null::<{t}>()" in line
                or f"pub struct {t} " in line
            )
            assert ok, f"{name}: non-pointer use of {t}: {line.strip()}"
        text = text.replace(f"    pub type {t};\n", "")
    # insert module-level structs after the feature line
    marker = None
    for line in text.splitlines(keepends=True):
        if line.startswith("#![feature("):
            marker = line
            break
    assert marker, f"{name}: no #![feature] line"
    structs = "".join(
        f"#[repr(C)]\npub struct {t} {{ _private: [u8; 0] }}\n" for t in decls
    )
    if f"pub struct {decls[0]} " not in text:
        text = text.replace(marker, marker + structs, 1)
    src.write_text(text)
    print(f"{name}: replaced {len(decls)} extern types ({', '.join(decls)})")


BITFIELD_MODULES = ["main_content_types", "main_variables", "main_rfc1867"]


def step2_bitfields():
    """Replace the c2rust-bitfields derive on `_php_stream` with the
    hand-written accessors (same as fixup-ext_spl.py step 3, copied
    from main_streams.rs round 7). The impl text is taken verbatim
    from the already-fixed src/ext_spl_directory.rs."""
    spl = (ROOT / "src" / "ext_spl_directory.rs").read_text()
    m = re.search(
        r"// Hand-written bitfield accessors.*?\nimpl _php_stream \{.*?\n\}\n",
        spl,
        re.S,
    )
    assert m, "impl _php_stream block not found in ext_spl_directory.rs"
    impl_text = m.group(0)
    for name in BITFIELD_MODULES:
        src = ROOT / "src" / f"{name}.rs"
        text = src.read_text()
        if "impl _php_stream {" in text:
            print(f"{name}: bitfield accessors already present")
            continue
        old = (
            "#[derive(Copy, Clone, BitfieldStruct)]\n"
            "#[repr(C)]\npub struct _php_stream {"
        )
        assert text.count(old) == 1, f"{name}: _php_stream derive not found"
        text = text.replace(
            old,
            "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct _php_stream {",
            1,
        )
        text, n = re.subn(r" *#\[bitfield\(.*?\)\]\n", "", text, flags=re.S)
        assert n == 8, f"{name}: expected 8 #[bitfield] attrs, got {n}"
        assert "BitfieldStruct" not in text and "#[bitfield" not in text
        tail = "    pub enclosing_stream: *mut _php_stream,\n}\n"
        assert text.count(tail) == 1, f"{name}: _php_stream tail not found"
        text = text.replace(tail, tail + impl_text, 1)
        assert text.count("impl _php_stream {") == 1
        src.write_text(text)
        print(f"{name}: replaced _php_stream bitfield derive with accessors")


def step3_aloca_casts():
    """Fix E0308 alloca sites (else-branch *mut u8 vs *mut c_void)."""
    for name in MODULES + [
        "zend_default_classes",
        "zend_gdb",
        "zend_vm_opcodes",
    ]:
        src = ROOT / "src" / f"{name}.rs"
        if not src.exists():
            continue
        text = src.read_text()
        text = text.replace(
            ".as_mut_ptr() as *mut ::core::ffi::c_void as *mut ::core::ffi::c_void",
            ".as_mut_ptr() as *mut ::core::ffi::c_void",
        )
        pat = re.compile(
            r"(\.last_mut\(\)\.unwrap\(\)\.as_mut_ptr\(\))(?! as \*mut ::core::ffi::c_void)"
        )
        found = pat.findall(text)
        if found:
            text = pat.sub(r"\1 as *mut ::core::ffi::c_void", text)
            src.write_text(text)
            print(f"{name}: fixed {len(found)} alloca casts")
    print("step 3: alloca casts done")


def main():
    for m in MODULES:
        fix_module(m)
    step2_bitfields()
    step3_aloca_casts()
    print("fixup-round14-rest.py: done")


if __name__ == "__main__":
    main()
