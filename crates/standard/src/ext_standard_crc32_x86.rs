//! Compatibility symbols for the optional CRC32 SIMD accelerator.
//!
//! The translated x86 accelerator has always processed zero bytes: its
//! batch intrinsics were not translated. The existing callers process all
//! remaining bytes using their scalar CRC tables. Keep that contract on
//! every architecture without testing CPU flags or storing function pointers.

pub type X86_CRC32_TYPE = core::ffi::c_uint;
pub type zend_result = core::ffi::c_int;
// The Zend initialization harness imports this ABI status constant.
pub const SUCCESS: zend_result = 0;

#[no_mangle]
pub extern "C" fn crc32_sse42_pclmul_update(
    _kind: X86_CRC32_TYPE,
    _crc: *mut u32,
    _input: *const u8,
    _len: usize,
) -> usize {
    0
}

#[no_mangle]
pub extern "C" fn crc32_x86_simd_update(
    kind: X86_CRC32_TYPE,
    crc: *mut u32,
    input: *const u8,
    len: usize,
) -> usize {
    crc32_sse42_pclmul_update(kind, crc, input, len)
}

#[no_mangle]
pub extern "C" fn zm_startup_crc32_x86_intrin(
    _type: core::ffi::c_int,
    _module_number: core::ffi::c_int,
) -> zend_result {
    SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callers_keep_all_input_for_scalar_crc() {
        assert_eq!(SUCCESS, 0);
        assert_eq!(zm_startup_crc32_x86_intrin(0, 0), SUCCESS);
        for kind in 0..3 {
            let mut crc = 0x1234_5678;
            let input = [255; 512];
            assert_eq!(crc32_x86_simd_update(kind, &mut crc, input.as_ptr(), input.len()), 0);
            assert_eq!(crc, 0x1234_5678);
        }
    }
}
