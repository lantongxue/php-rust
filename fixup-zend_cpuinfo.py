#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_cpuinfo.c (round 6, module 5).

1. Standard preamble drop.
2. Drop the `use ::c2rust_asm_casts::AsmCastTrait;` and
   `use ::core::arch::asm;` imports (the crate is stdlib-only; the
   c2rust-asm-casts crate is not a dependency).
3. Replace the two inline-asm functions with stable
   `core::arch::x86_64` intrinsics that run the same instructions:
   - `__zend_cpuid` (cpuid with %rbx preserved) ->
     `__cpuid_count(func, subfunc)` (stable since 1.27).
   - `get_xcr0_eax` (xgetbv via .byte 0x0f,0x01,0xd0) ->
     `_xgetbv(0) as u32` — the C code returns only EAX, the low 32
     bits of the 64-bit XCR0. Both intrinsics were verified to compile
     and run on this toolchain (Rust 1.99) before writing this fixup
     (cpuid eax=0xb10f10, xcr0=0x2e7 on this VM).

Clean transpile otherwise: 0 failed functions, no extern types,
no f128/intrinsics/alloca/VaList sites.

153-line TU; defines `zend_cpu_startup()` and `zend_cpu_supports()`
(the CPU feature detection `zend_startup` calls).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, save

MODULE = "zend_cpuinfo"

text = load(MODULE)
text = drop_preamble(text)

assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "alloca" not in text
assert "VaList" not in text

# 2. Drop the asm-casts imports.
for imp in (
    "use ::c2rust_asm_casts::AsmCastTrait;\n",
    "use ::core::arch::asm;\n",
):
    assert text.count(imp) == 1, imp
    text = text.replace(imp, "", 1)
print("dropped AsmCastTrait / asm imports")

# 3a. Replace __zend_cpuid wholesale.
CPUID_REPLACEMENT = """unsafe extern "C" fn __zend_cpuid(
    mut func: uint32_t,
    mut subfunc: uint32_t,
    mut cpuinfo_0: *mut zend_cpu_info,
) {
    // Faithful replacement for the inline-asm CPUID in
    // Zend/zend_cpuinfo.c: stable `core::arch::x86_64::__cpuid_count`
    // runs the same instruction (verified to compile and run on
    // Rust 1.99).
    let r = ::core::arch::x86_64::__cpuid_count(func, subfunc);
    (*cpuinfo_0).eax = r.eax;
    (*cpuinfo_0).ebx = r.ebx;
    (*cpuinfo_0).ecx = r.ecx;
    (*cpuinfo_0).edx = r.edx;
}
"""
start = text.index('unsafe extern "C" fn __zend_cpuid(')
end = text.index('unsafe extern "C" fn get_xcr0_eax()')
assert "asm!" in text[start:end]
text = text[:start] + CPUID_REPLACEMENT + text[end:]
print("replaced __zend_cpuid asm with __cpuid_count")

# 3b. Replace get_xcr0_eax wholesale.
XGETBV_REPLACEMENT = """unsafe extern "C" fn get_xcr0_eax() -> ::core::ffi::c_uint {
    // Faithful replacement for the xgetbv .byte sequence in
    // Zend/zend_cpuinfo.c: stable `core::arch::x86_64::_xgetbv(0)`
    // returns the 64-bit XCR0; the C code returns only EAX (low 32
    // bits). Verified to compile and run on Rust 1.99.
    ::core::arch::x86_64::_xgetbv(0) as ::core::ffi::c_uint
}
"""
start = text.index('unsafe extern "C" fn get_xcr0_eax()')
end = text.index('unsafe extern "C" fn is_avx_supported()')
assert "asm!" in text[start:end]
text = text[:start] + XGETBV_REPLACEMENT + text[end:]
print("replaced get_xcr0_eax asm with _xgetbv")

assert "asm!" not in text and "c2rust_asm_casts" not in text

save(MODULE, text)
