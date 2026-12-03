#!/usr/bin/env python3
"""Round 20: fixups for ext/pdo (5 TUs, ~5,584 C lines).

Transpiles were clean: 0 failed functions in any log, 0 asm/f128.
The "alloca" hits in pdo_sqlstate are string literals
("automatically allocated descriptor handle"), not real alloca.

Steps (all modules):
  1. Standard preamble drop (fixup_common.drop_preamble).
  2. Extern types -> empty repr(C) structs (opcache precedent).
  3. Bitfields: unlike opcache/mysqli, the PDO bitfield accessors
     ARE called (is_persistent()/in_txn()/executed()/
     supports_placeholders()/...), so the derive/attrs are
     stripped AND hand-written get/set accessors are generated
     for every field (same shape as the hand-written _php_stream
     impl in src/ext_standard_file.rs, round 12). The storage
     field keeps its c2rust name ([u8; 1] -> u8, [u8; 2] -> u16,
     little-endian, matching c2rust-bitfields layout).
  4. pdo only: make `ext_functions` pub (the harness registers
     the pdo_drivers function table directly, opcache precedent).
     `pdo_module_entry` is already pub. No ini entries in pdo,
     so no MINIT stripping.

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
    "ext_pdo_pdo": "pdo.rs",
    "ext_pdo_pdo_dbh": "pdo_dbh.rs",
    "ext_pdo_pdo_sql_parser": "pdo_sql_parser.rs",
    "ext_pdo_pdo_sqlstate": "pdo_sqlstate.rs",
    "ext_pdo_pdo_stmt": "pdo_stmt.rs",
}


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


# Bitfield attr: #[bitfield(name = "x", ty = "T", bits = "lo..=hi")]
# or multi-line #[bitfield(\n name = ...\n)]. Padding attrs
# (#[bitfield(padding)]) carry no field.
BITFIELD_RE = re.compile(
    r"#\[bitfield\(\s*name\s*=\s*\"(\w+)\",\s*ty\s*=\s*\"([^\"]+)\",\s*bits\s*=\s*\"(\d+)\.\.=(\d+)\"\s*\)\]",
    re.DOTALL,
)


def fix_bitfields(text):
    """Strip c2rust-bitfields derives/attrs and generate hand-written
    get/set accessors for every field, in the same shape as the
    hand-written _php_stream impl in src/ext_standard_file.rs
    (round 12). Storage is little-endian over the [u8; N] field:
    [u8; 1] -> u8, [u8; 2] -> u16 (the only sizes c2rust emits
    here). Returns (text, number of structs fixed)."""
    n_structs = 0
    # Find each BitfieldStruct derive; parse the struct body by brace
    # counting (struct bodies contain no nested braces).
    while True:
        m = re.search(
            r"#\[derive\(Copy, Clone, BitfieldStruct\)\]\n#\[repr\(C\)\]\npub struct (\w+) \{",
            text,
        )
        if not m:
            break
        name = m.group(1)
        body_start = m.end()  # just past the opening brace
        depth = 1
        i = body_start
        while i < len(text) and depth > 0:
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
            i += 1
        assert depth == 0, f"unbalanced braces in struct {name}"
        body = text[body_start:i - 1]
        # All bitfield attrs in this struct (multi-line form included).
        fields = BITFIELD_RE.findall(body)
        # The storage field is the `pub <name>: [u8; N]` decl that the
        # bitfield attrs precede (its decl may span two lines).
        storages = re.findall(r"pub (\w+):\s*\[u8; (\d+)\]", body)
        # Drop padding-only storages (c2rust_padding follows a
        # #[bitfield(padding)] attr, not a named field).
        assert fields, f"BitfieldStruct {name} has no named bitfields"
        assert storages, f"BitfieldStruct {name} has no [u8; N] storage"
        # The storage is the [u8; N] field whose name is the
        # underscore-joined field list (c2rust's naming); fall back to
        # the first storage if the join does not match.
        joined = "_".join(f[0] for f in fields)
        storage = None
        for sname, ssize in storages:
            if sname == joined:
                storage = (sname, int(ssize))
                break
        if storage is None:
            storage = (storages[0][0], int(storages[0][1]))
        sname, ssize = storage
        assert ssize in (1, 2), f"{name}: unexpected storage size {ssize}"
        bits_ty = {1: "u8", 2: "u16"}[ssize]
        # Build the impl block.
        lines = [f"impl {name} {{"]
        for fname, fty, lo_s, hi_s in fields:
            lo, hi = int(lo_s), int(hi_s)
            width = hi - lo + 1
            mask = (1 << width) - 1
            if fty == "bool":
                lines.append(f"    pub fn {fname}(&self) -> bool {{")
                lines.append(
                    f"        (({bits_ty}::from_le_bytes(self.{sname}) >> {lo}) & 1) != 0"
                )
                lines.append("    }")
            else:
                lines.append(f"    pub fn {fname}(&self) -> {fty} {{")
                lines.append(
                    f"        (({bits_ty}::from_le_bytes(self.{sname}) >> {lo}) & {mask}) as {fty}"
                )
                lines.append("    }")
            lines.append(f"    pub fn set_{fname}(&mut self, value: {fty}) {{")
            lines.append(
                f"        let mut bits = {bits_ty}::from_le_bytes(self.{sname});"
            )
            lines.append(
                f"        bits = (bits & !({mask} << {lo})) | ((value as {bits_ty} & {mask}) << {lo});"
            )
            lines.append(f"        self.{sname} = bits.to_le_bytes();")
            lines.append("    }")
        lines.append("}")
        impl_block = "\n".join(lines)
        # Rewrite: drop the derive, strip all bitfield attrs, append
        # the impl block after the struct's closing brace.
        struct_text = text[m.start():i]
        struct_text = struct_text.replace(
            "#[derive(Copy, Clone, BitfieldStruct)]", "#[derive(Copy, Clone)]", 1
        )
        struct_text, n_attr = re.subn(
            r"#\[bitfield\(.*?\)\]\n", "", struct_text, flags=re.DOTALL
        )
        assert "#[bitfield(" not in struct_text, f"bitfield attr left in {name}"
        n_expected = len(fields) + (1 if "#[bitfield(padding)]" in body else 0)
        assert n_attr == n_expected, (
            f"{name}: stripped {n_attr} attrs, expected {n_expected}"
        )
        text = text[:m.start()] + struct_text + "\n\n" + impl_block + text[i:]
        n_structs += 1
        print(f"  bitfields: {name} ({len(fields)} fields, storage {sname} [{ssize}])")
    assert "BitfieldStruct" not in text, "BitfieldStruct derive left"
    assert "#[bitfield(" not in text, "bitfield attribute left"
    return text, n_structs


def main():
    for module, srcfile in MODULES.items():
        src = os.path.join(ROOT, "transpile", module, "src", srcfile)
        with open(src) as f:
            text = f.read()
        print(f"{module}: {len(text.splitlines())} lines in")
        text = drop_preamble(text)
        text, n_ext = fix_extern_types(text)
        if n_ext:
            print(f"  fixed {n_ext} extern types -> empty repr(C) structs")
        text, n_bf = fix_bitfields(text)
        if n_bf:
            print(f"  fixed {n_bf} bitfield structs with hand-written accessors")
        if module == "ext_pdo_pdo":
            assert "static mut ext_functions:" in text
            text = text.replace("static mut ext_functions:", "pub static mut ext_functions:", 1)
            print("  made ext_functions pub")
        dst = os.path.join(ROOT, "crates", "ext", "src", module + ".rs")
        with open(dst, "w") as f:
            f.write(text)
        print(f"  -> crates/ext/src/{module}.rs ({len(text.splitlines())} lines)")
    print("done")


if __name__ == "__main__":
    main()
