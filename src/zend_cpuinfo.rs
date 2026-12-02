pub type __uint32_t = u32;
pub type uint32_t = __uint32_t;
pub type _zend_cpu_feature = ::core::ffi::c_uint;
pub const ZEND_CPU_FEATURE_TM: _zend_cpu_feature = 2684354560;
pub const ZEND_CPU_FEATURE_HT: _zend_cpu_feature = 2415919104;
pub const ZEND_CPU_FEATURE_SS: _zend_cpu_feature = 2281701376;
pub const ZEND_CPU_FEATURE_SSE2: _zend_cpu_feature = 2214592512;
pub const ZEND_CPU_FEATURE_SSE: _zend_cpu_feature = 2181038080;
pub const ZEND_CPU_FEATURE_FXSR: _zend_cpu_feature = 2164260864;
pub const ZEND_CPU_FEATURE_MMX: _zend_cpu_feature = 2155872256;
pub const ZEND_CPU_FEATURE_ACPI: _zend_cpu_feature = 2151677952;
pub const ZEND_CPU_FEATURE_DS: _zend_cpu_feature = 2149580800;
pub const ZEND_CPU_FEATURE_CLFLUSH: _zend_cpu_feature = 2148007936;
pub const ZEND_CPU_FEATURE_PN: _zend_cpu_feature = 2147745792;
pub const ZEND_CPU_FEATURE_PSE36: _zend_cpu_feature = 2147614720;
pub const ZEND_CPU_FEATURE_PAT: _zend_cpu_feature = 2147549184;
pub const ZEND_CPU_FEATURE_CMOV: _zend_cpu_feature = 2147516416;
pub const ZEND_CPU_FEATURE_MCA: _zend_cpu_feature = 2147500032;
pub const ZEND_CPU_FEATURE_PGE: _zend_cpu_feature = 2147491840;
pub const ZEND_CPU_FEATURE_MTRR: _zend_cpu_feature = 2147487744;
pub const ZEND_CPU_FEATURE_SEP: _zend_cpu_feature = 2147485696;
pub const ZEND_CPU_FEATURE_APIC: _zend_cpu_feature = 2147484160;
pub const ZEND_CPU_FEATURE_CX8: _zend_cpu_feature = 2147483904;
pub const ZEND_CPU_FEATURE_MCE: _zend_cpu_feature = 2147483776;
pub const ZEND_CPU_FEATURE_PAE: _zend_cpu_feature = 2147483712;
pub const ZEND_CPU_FEATURE_MSR: _zend_cpu_feature = 2147483680;
pub const ZEND_CPU_FEATURE_TSC: _zend_cpu_feature = 2147483664;
pub const ZEND_CPU_FEATURE_PSE: _zend_cpu_feature = 2147483656;
pub const ZEND_CPU_FEATURE_DE: _zend_cpu_feature = 2147483652;
pub const ZEND_CPU_FEATURE_VME: _zend_cpu_feature = 2147483650;
pub const ZEND_CPU_FEATURE_FPU: _zend_cpu_feature = 2147483649;
pub const ZEND_CPU_FEATURE_SHA: _zend_cpu_feature = 1610612736;
pub const ZEND_CPU_FEATURE_AVX512CD: _zend_cpu_feature = 1342177280;
pub const ZEND_CPU_FEATURE_AVX512DQ: _zend_cpu_feature = 1073872896;
pub const ZEND_CPU_FEATURE_AVX512F: _zend_cpu_feature = 1073807360;
pub const ZEND_CPU_FEATURE_AVX2: _zend_cpu_feature = 1073741856;
pub const ZEND_CPU_FEATURE_F16C: _zend_cpu_feature = 536870912;
pub const ZEND_CPU_FEATURE_AVX: _zend_cpu_feature = 268435456;
pub const ZEND_CPU_FEATURE_OSXSAVE: _zend_cpu_feature = 134217728;
pub const ZEND_CPU_FEATURE_XSAVE: _zend_cpu_feature = 67108864;
pub const ZEND_CPU_FEATURE_AES: _zend_cpu_feature = 33554432;
pub const ZEND_CPU_FEATURE_TSC_DEADLINE: _zend_cpu_feature = 16777216;
pub const ZEND_CPU_FEATURE_POPCNT: _zend_cpu_feature = 8388608;
pub const ZEND_CPU_FEATURE_MOVBE: _zend_cpu_feature = 4194304;
pub const ZEND_CPU_FEATURE_X2APIC: _zend_cpu_feature = 2097152;
pub const ZEND_CPU_FEATURE_SSE42: _zend_cpu_feature = 1048576;
pub const ZEND_CPU_FEATURE_SSE41: _zend_cpu_feature = 524288;
pub const ZEND_CPU_FEATURE_DCA: _zend_cpu_feature = 262144;
pub const ZEND_CPU_FEATURE_PCID: _zend_cpu_feature = 131072;
pub const ZEND_CPU_FEATURE_PDCM: _zend_cpu_feature = 32768;
pub const ZEND_CPU_FEATURE_XTPR: _zend_cpu_feature = 16384;
pub const ZEND_CPU_FEATURE_CX16: _zend_cpu_feature = 8192;
pub const ZEND_CPU_FEATURE_FMA: _zend_cpu_feature = 4096;
pub const ZEND_CPU_FEATURE_SDBG: _zend_cpu_feature = 2048;
pub const ZEND_CPU_FEATURE_CID: _zend_cpu_feature = 1024;
pub const ZEND_CPU_FEATURE_SSSE3: _zend_cpu_feature = 512;
pub const ZEND_CPU_FEATURE_TM2: _zend_cpu_feature = 256;
pub const ZEND_CPU_FEATURE_EST: _zend_cpu_feature = 128;
pub const ZEND_CPU_FEATURE_SMX: _zend_cpu_feature = 64;
pub const ZEND_CPU_FEATURE_VMX: _zend_cpu_feature = 32;
pub const ZEND_CPU_FEATURE_DSCPL: _zend_cpu_feature = 16;
pub const ZEND_CPU_FEATURE_MONITOR: _zend_cpu_feature = 8;
pub const ZEND_CPU_FEATURE_DTES64: _zend_cpu_feature = 4;
pub const ZEND_CPU_FEATURE_PCLMULQDQ: _zend_cpu_feature = 2;
pub const ZEND_CPU_FEATURE_SSE3: _zend_cpu_feature = 1;
pub type zend_cpu_feature = _zend_cpu_feature;
pub type zend_cpu_info = _zend_cpu_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_cpu_info {
    pub eax: uint32_t,
    pub ebx: uint32_t,
    pub ecx: uint32_t,
    pub edx: uint32_t,
    pub initialized: uint32_t,
}
pub const ZEND_CPU_EBX_MASK: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << 30 as ::core::ffi::c_int;
pub const ZEND_CPU_EDX_MASK: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
static mut cpuinfo: zend_cpu_info = _zend_cpu_info {
    eax: 0 as uint32_t,
    ebx: 0,
    ecx: 0,
    edx: 0,
    initialized: 0,
};
unsafe extern "C" fn __zend_cpuid(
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
unsafe extern "C" fn get_xcr0_eax() -> ::core::ffi::c_uint {
    // Faithful replacement for the xgetbv .byte sequence in
    // Zend/zend_cpuinfo.c: stable `core::arch::x86_64::_xgetbv(0)`
    // returns the 64-bit XCR0; the C code returns only EAX (low 32
    // bits). Verified to compile and run on Rust 1.99.
    ::core::arch::x86_64::_xgetbv(0) as ::core::ffi::c_uint
}
unsafe extern "C" fn is_avx_supported() -> bool {
    if cpuinfo.ecx & ZEND_CPU_FEATURE_AVX as ::core::ffi::c_int as uint32_t == 0 {
        return 0 as ::core::ffi::c_int != 0;
    }
    if cpuinfo.ecx & ZEND_CPU_FEATURE_OSXSAVE as ::core::ffi::c_int as uint32_t == 0 {
        return 0 as ::core::ffi::c_int != 0;
    }
    if get_xcr0_eax() & 0x6 as ::core::ffi::c_uint != 0x6 as ::core::ffi::c_uint {
        return 0 as ::core::ffi::c_int != 0;
    }
    return 1 as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn zend_cpu_startup() {
    if cpuinfo.initialized == 0 {
        let mut ebx: zend_cpu_info = _zend_cpu_info {
            eax: 0,
            ebx: 0,
            ecx: 0,
            edx: 0,
            initialized: 0,
        };
        let mut max_feature: ::core::ffi::c_int = 0;
        cpuinfo.initialized = 1 as uint32_t;
        __zend_cpuid(0 as uint32_t, 0 as uint32_t, &raw mut cpuinfo);
        max_feature = cpuinfo.eax as ::core::ffi::c_int;
        if max_feature == 0 as ::core::ffi::c_int {
            return;
        }
        __zend_cpuid(1 as uint32_t, 0 as uint32_t, &raw mut cpuinfo);
        if max_feature >= 7 as ::core::ffi::c_int {
            __zend_cpuid(7 as uint32_t, 0 as uint32_t, &raw mut ebx);
            cpuinfo.ebx = ebx.ebx;
        } else {
            cpuinfo.ebx = 0 as uint32_t;
        }
        if !is_avx_supported() {
            cpuinfo.ecx &= !(ZEND_CPU_FEATURE_AVX as ::core::ffi::c_int) as uint32_t;
            cpuinfo.ebx &=
                !(ZEND_CPU_FEATURE_AVX2 as ::core::ffi::c_int & !ZEND_CPU_EBX_MASK) as uint32_t;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_cpu_supports(mut feature: zend_cpu_feature) -> ::core::ffi::c_int {
    if feature as ::core::ffi::c_uint & ZEND_CPU_EDX_MASK != 0 {
        return (cpuinfo.edx & (feature as uint32_t & !(ZEND_CPU_EDX_MASK as uint32_t)))
            as ::core::ffi::c_int;
    } else if feature as ::core::ffi::c_uint & ZEND_CPU_EBX_MASK as ::core::ffi::c_uint != 0 {
        return (cpuinfo.ebx & (feature as uint32_t & !ZEND_CPU_EBX_MASK as uint32_t))
            as ::core::ffi::c_int;
    } else {
        return (cpuinfo.ecx & feature as uint32_t) as ::core::ffi::c_int;
    };
}

// Hand-written (round 11): c2rust cannot translate
// `__builtin_cpu_init` / `__builtin_cpu_supports` in
// Zend/zend_cpuinfo.h, so the header's `zend_cpu_supports_sse42`
// (used by crc32_x86.c's MINIT) has no translated definition.
// Same CPUID approach as the private copy in
// ext_standard_string.rs (round 7): CPUID.1:ECX bit 20 is SSE4.2,
// via the stable `__cpuid_count` intrinsic. Exported here (the
// cpuinfo module is its natural home) so the crc32_x86 module's
// extern decl links; the string module keeps its private copy.
#[no_mangle]
pub unsafe extern "C" fn zend_cpu_supports_sse42() -> ::core::ffi::c_int {
    let cpuid = ::core::arch::x86_64::__cpuid_count(1, 0);
    ((cpuid.ecx >> 20) & 1) as ::core::ffi::c_int
}

// Hand-written (round 11, base64.c): the other four `static inline`
// helpers in Zend/zend_cpuinfo.h — `zend_cpu_supports_ssse3`,
// `_avx2`, `_avx512`, `_avx512_vbmi` — are also untranslatable
// (`__builtin_cpu_init`), and base64.c's MINIT calls all four.
// `std::arch::is_x86_feature_detected!` is the faithful stable-Rust
// equivalent of the header's `__builtin_cpu_supports("...")`
// (it does the same OS-support checks, e.g. XCR0 for AVX/AVX512).
#[no_mangle]
pub unsafe extern "C" fn zend_cpu_supports_ssse3() -> ::core::ffi::c_int {
    ::std::arch::is_x86_feature_detected!("ssse3") as ::core::ffi::c_int
}
#[no_mangle]
pub unsafe extern "C" fn zend_cpu_supports_avx2() -> ::core::ffi::c_int {
    ::std::arch::is_x86_feature_detected!("avx2") as ::core::ffi::c_int
}
#[no_mangle]
pub unsafe extern "C" fn zend_cpu_supports_avx512() -> ::core::ffi::c_int {
    ::std::arch::is_x86_feature_detected!("avx512f") as ::core::ffi::c_int
}
#[no_mangle]
pub unsafe extern "C" fn zend_cpu_supports_avx512_vbmi() -> ::core::ffi::c_int {
    ::std::arch::is_x86_feature_detected!("avx512vbmi") as ::core::ffi::c_int
}
