pub type __uint32_t = u32;
pub type uint32_t = __uint32_t;
pub type _zend_cpu_feature = ::core::ffi::c_uint;




























pub const ZEND_CPU_FEATURE_SHA: _zend_cpu_feature = 1610612736;



pub const ZEND_CPU_FEATURE_AVX2: _zend_cpu_feature = 1073741856;

pub const ZEND_CPU_FEATURE_AVX: _zend_cpu_feature = 268435456;

















pub const ZEND_CPU_FEATURE_SSSE3: _zend_cpu_feature = 512;









pub type zend_cpu_feature = _zend_cpu_feature;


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

pub fn zend_cpu_startup() {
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
