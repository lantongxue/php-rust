#!/usr/bin/env python3
"""Shared helpers for the round-3+ c2rust fixup scripts.

Every module needs:
1. Drop the `#![allow(...)]` / `#![feature(...)]` preamble (stable Rust).
2. Replace `pub type X;` extern-type decls with opaque `#[repr(C)]`
   structs (pointer-only uses).
"""
import os

ROOT = "/home/hatch/workspace/php-c2rust"


def load(module):
    with open(os.path.join(ROOT, "transpile", module, "src", module + ".rs")) as f:
        return f.read()


def drop_preamble(text):
    lines = text.split("\n")
    kept = []
    i = 0
    skipped = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("#!["):
            skipped += 1
            while not lines[i].rstrip().endswith(")]"):
                i += 1
            i += 1
            continue
        kept.append(line)
        i += 1
    print(f"dropped preamble attributes: {skipped}")
    return "\n".join(kept)


def opaque_types(text, names):
    opaque = []
    for name in names:
        decl = f"    pub type {name};\n"
        assert decl in text, f"extern type decl not found: {name}"
        text = text.replace(decl, "", 1)
        opaque.append(
            f"// Opaque forward declaration (c2rust emitted this as an extern type,\n"
            f"// which is unstable on stable Rust; an empty repr(C) struct is equivalent\n"
            f"// for the pointer-only uses in this translation).\n"
            f"#[repr(C)]\npub struct {name} {{\n    _private: [u8; 0],\n}}\n"
        )
    marker = 'extern "C" {'
    idx = text.index(marker)
    text = text[:idx] + "\n".join(opaque) + "\n" + text[idx:]
    print(f"replaced {len(names)} extern types with opaque structs")
    return text


def save(module, text):
    dst = os.path.join(ROOT, "src", module + ".rs")
    with open(dst, "w") as f:
        f.write(text)
    print(f"rewrote {dst} ({len(text.splitlines())} lines)")
