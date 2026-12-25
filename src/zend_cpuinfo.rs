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

// An immutable initialized snapshot retains Zend's feature-mask ABI without a
// mutable global or an x86 instruction on other architectures.
#[derive(Default)]
struct FeatureBits {
    ebx: u32,
    ecx: u32,
    edx: u32,
}

static CPU_INFO: std::sync::OnceLock<FeatureBits> = std::sync::OnceLock::new();

#[cfg(target_arch = "x86")]
use core::arch::x86::__cpuid_count;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::__cpuid_count;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn detect_cpu() -> FeatureBits {
    let max_leaf = __cpuid_count(0, 0).eax;
    if crate::zend_type_core::value_is_zero(max_leaf) {
        return FeatureBits::default();
    }
    let basic = __cpuid_count(1, 0);
    let mut bits = FeatureBits {
        ebx: if max_leaf >= 7 { __cpuid_count(7, 0).ebx } else { 0 },
        ecx: basic.ecx,
        edx: basic.edx,
    };
    // The standard detector includes OSXSAVE/XCR0 availability.
    if !std::arch::is_x86_feature_detected!("avx") {
        bits.ecx &= !ZEND_CPU_FEATURE_AVX;
        bits.ebx &= !(ZEND_CPU_FEATURE_AVX2 & !(ZEND_CPU_EBX_MASK as u32));
    }
    bits
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn detect_cpu() -> FeatureBits {
    // Zend's masks in this ABI describe x86-specific CPUID bits.
    FeatureBits::default()
}

#[no_mangle]
pub extern "C" fn zend_cpu_startup() {
    CPU_INFO.get_or_init(detect_cpu);
}

#[no_mangle]
pub extern "C" fn zend_cpu_supports(feature: zend_cpu_feature) -> ::core::ffi::c_int {
    let Some(bits) = CPU_INFO.get() else {
        return 0;
    };
    let value = if crate::zend_type_core::flags_any_set(feature, ZEND_CPU_EDX_MASK) {
        bits.edx & (feature & !ZEND_CPU_EDX_MASK)
    } else if crate::zend_type_core::flags_any_set(feature, ZEND_CPU_EBX_MASK as u32) {
        bits.ebx & (feature & !(ZEND_CPU_EBX_MASK as u32))
    } else {
        bits.ecx & feature
    };
    value as ::core::ffi::c_int
}

macro_rules! zend_x86_detector {
    ($name:ident, $feature:tt) => {
        #[no_mangle]
        pub extern "C" fn $name() -> ::core::ffi::c_int {
            #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
            { std::arch::is_x86_feature_detected!($feature).into() }
            #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
            { 0 }
        }
    };
}

zend_x86_detector!(zend_cpu_supports_sse42, "sse4.2");
zend_x86_detector!(zend_cpu_supports_ssse3, "ssse3");
zend_x86_detector!(zend_cpu_supports_avx2, "avx2");
zend_x86_detector!(zend_cpu_supports_avx512, "avx512f");
zend_x86_detector!(zend_cpu_supports_avx512_vbmi, "avx512vbmi");
