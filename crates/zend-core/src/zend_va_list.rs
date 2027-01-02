//! VaListImpl extracted from zend_API (pure-Rust line round 171).

// SysV AMD64 va_list, by value (24 bytes): gp_offset, fp_offset,
// overflow_arg_area, reg_save_area. Verified 2026-12-01 (probe in
// /tmp/vatest): Rust's `std::ffi::VaList` on this target is exactly this
// struct (sizeof == 24; gp_offset/fp_offset/overflow/reg_save_area at
// offsets 0/4/8/16; varargs found in the register save area at the
// offsets the SysV ABI predicts), so `from_va_list` transmutes a
// received `VaList` into this struct and `as_va_list` transmutes it back.
// This is x86_64 SysV-specific; it must be revisited if the crate ever
// targets another ABI. Copy+Clone (round 8): a va_list is a 24-byte
// value type in C and callers routinely va_copy it (e.g.
// ap_php_vasprintf probes the size with a copy, then formats with the
// original), so the Rust mirror must be copyable too.
#[cfg(not(all(target_arch = "aarch64", target_vendor = "apple")))]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VaListImpl {
    gp_offset: u32,
    fp_offset: u32,
    overflow_arg_area: *mut ::core::ffi::c_void,
    reg_save_area: *mut ::core::ffi::c_void,
}

#[cfg(not(all(target_arch = "aarch64", target_vendor = "apple")))]
fn va_list_align_up(x: usize, a: usize) -> usize {
    (x + a - 1) & !(a - 1)
}

#[cfg(not(all(target_arch = "aarch64", target_vendor = "apple")))]
impl VaListImpl {
    pub fn from_va_list(ap: ::core::ffi::VaList<'_>) -> VaListImpl {
        unsafe {
        ::std::mem::transmute(ap)
            }
    }

    pub fn as_va_list(&mut self) -> ::core::ffi::VaList<'_> {
        unsafe {
        ::std::mem::transmute_copy(self)
            }
    }

    // SysV AMD64 va_arg (System V ABI section 3.5.7). GP-class values
    // (integer / pointer, at most 8 bytes) come from the register save
    // area while gp_offset < 48, then from the overflow area; FP-class
    // values (f32/f64) come from the 16-byte xmm save slots while
    // fp_offset < 48 + 16*16, then from the overflow area. Every va_arg
    // in this TU is a pointer (GP class); the FP branch is implemented
    // for completeness. Types larger than 8 bytes are not used by this
    // TU and panic rather than silently misbehave.
    pub fn arg<T: 'static>(&mut self) -> T {
        unsafe {
        let size = ::std::mem::size_of::<T>();
        assert!(
            size <= 8,
            "php-c2rust VaListImpl::arg: type larger than 8 bytes is unsupported"
        );
        let is_fp = ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f64>()
            || ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f32>();
        if is_fp {
            if self.fp_offset + 16 <= 48 + 16 * 16 {
                let ptr =
                    (self.reg_save_area as *mut u8).add(self.fp_offset as usize) as *const T;
                self.fp_offset += 16;
                return php_zend_helpers::c_read_unaligned(ptr);
            }
            let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
            self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
            return php_zend_helpers::c_read_unaligned(ovf as *const T);
        }
        if self.gp_offset < 48 {
            let ptr = (self.reg_save_area as *mut u8).add(self.gp_offset as usize);
            self.gp_offset += 8;
            let mut out = ::std::mem::MaybeUninit::<T>::uninit();
            php_zend_helpers::c_copy_nonoverlapping(ptr, out.as_mut_ptr() as *mut u8, size);
            return out.assume_init();
        }
        let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
        self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
        let mut out = ::std::mem::MaybeUninit::<T>::uninit();
        php_zend_helpers::c_copy_nonoverlapping(ovf as *const u8, out.as_mut_ptr() as *mut u8, size);
        out.assume_init()
            }
    }

    // C `long double` (x87 80-bit extended, 16-byte storage) is SysV
    // MEMORY class: always in the overflow area, 16-byte aligned, so
    // it can never be read with arg<T> (which asserts size <= 8).
    // snprintf.c's %Lf reads it and immediately casts to double
    // ((double) va_arg(ap, long double)), so this returns the f64 the
    // C code would have produced. Layout: bytes 0..8 mantissa (64-bit,
    // explicit integer bit), bytes 8..10 sign (bit 15) + exponent
    // (bits 0..15, bias 16383); value = mantissa * 2^(exp-16383-63).
    // Added round 8 for main/snprintf.c.
    pub fn arg_long_double(&mut self) -> f64 {
        unsafe {
        let ovf = va_list_align_up(self.overflow_arg_area as usize, 16);
        self.overflow_arg_area = (ovf + 16) as *mut ::core::ffi::c_void;
        let raw = php_zend_helpers::c_read_unaligned(ovf as *const [u8; 16]);
        let mantissa = u64::from_le_bytes(raw[0..8].try_into().unwrap());
        let sign_exp = u16::from_le_bytes(raw[8..10].try_into().unwrap());
        let sign = (sign_exp >> 15) != 0;
        let exp = (sign_exp & 0x7fff) as i32;
        let value = if crate::zend_type_core::value_is_zero(exp) {
            // Zero (mantissa 0) or denormal: exponent -16382, no
            // implicit leading bit. Either way the value underflows
            // to 0.0 as an f64 (the smallest long-double denormal is
            // ~1e-4932); the powi() call yields 0.0 here.
            (mantissa as f64) * 2f64.powi(-16382 - 63)
        } else if exp == 0x7fff {
            // Inf (mantissa == integer-bit only) or NaN.
            if mantissa == 0x8000_0000_0000_0000 {
                f64::INFINITY
            } else {
                f64::NAN
            }
        } else {
            (mantissa as f64) * 2f64.powi(exp - 16383 - 63)
        };
        if sign {
            -value
        } else {
            value
        }
            }
    }
}

// On Apple's AArch64 ABI a va_list is a pointer and C long double
// uses the same representation and calling convention as double.
// Keep the established x87 long-double decoder on SysV AMD64.
#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
#[repr(transparent)]
#[derive(Clone)]
pub struct VaListImpl<'a>(::core::ffi::VaList<'a>);

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
impl<'a> VaListImpl<'a> {
    pub fn from_va_list(ap: ::core::ffi::VaList<'a>) -> Self {
        Self(ap)
    }

    pub fn as_va_list(&mut self) -> ::core::ffi::VaList<'a> {
        self.0.clone()
    }

    pub fn arg<T: apple_va_arg::Arg>(&mut self) -> T {
        { T::next(&mut self.0) }
    }

    pub fn arg_long_double(&mut self) -> f64 {
        { self.0.next_arg() }
    }
}

// Rust's generic VaArgSafe trait is unstable even though next_arg itself
// is stable. Provide only the concrete C-promoted types used here.
#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
mod apple_va_arg {
    use core::ffi::VaList;

    pub trait Arg: Sized {
        fn next(args: &mut VaList<'_>) -> Self;
    }

    macro_rules! scalar_args {
        ($($t:ty),+ $(,)?) => {
            $(impl Arg for $t {
                fn next(args: &mut VaList<'_>) -> Self {
                    { args.next_arg::<$t>() }
                }
            })+
        };
    }

    scalar_args!(i32, i64, isize, u32, u64, usize, f64);

    impl<T> Arg for *mut T {
        fn next(args: &mut VaList<'_>) -> Self {
            { args.next_arg::<Self>() }
        }
    }

    impl<T> Arg for *const T {
        fn next(args: &mut VaList<'_>) -> Self {
            { args.next_arg::<Self>() }
        }
    }
}

