//! Round 535: local replacement for the `f128`/`num-traits`
//! crates c2rust emits for C `long double` (ext/ffi's
//! zend_ffi_double). On x86_64 SysV, `long double` is the
//! 80-bit x87 extended format stored in 16 bytes (size 16,
//! align 16); this type mirrors that storage exactly, so
//! values read from / written to FFI CData memory are
//! bit-identical to the C oracle's. Arithmetic and
//! conversions go through the x87 unit (fld/fstp tbyte),
//! matching C semantics including the strtold return
//! convention (result in st(0), stored by the caller).

#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct f128 {
    lo: u64,
    hi: u64,
}

pub trait IntoF128 {
    fn into_f128(self) -> f128;
}

impl f128 {
    pub fn new<T: IntoF128>(v: T) -> Self {
        v.into_f128()
    }

    pub fn to_f64(self) -> f64 {
        let mut out: f64 = 0.0;
        unsafe {
            core::arch::asm!(
                "fld tbyte ptr [{src}]",
                "fstp qword ptr [{dst}]",
                src = in(reg) &self,
                dst = in(reg) &mut out,
                options(nostack),
            );
        }
        out
    }

    pub fn to_i64(self) -> i64 {
        let mut out: i64 = 0;
        unsafe {
            core::arch::asm!(
                "fld tbyte ptr [{src}]",
                "fistp qword ptr [{dst}]",
                src = in(reg) &self,
                dst = in(reg) &mut out,
                options(nostack),
            );
        }
        out
    }

    pub fn to_u64(self) -> u64 {
        // fistp is signed; values >= 2^63 go through
        // (self - 2^63) + 2^63, exact in 80-bit.
        let two63 = 9223372036854775808.0f64.into_f128();
        if self < two63 {
            self.to_i64() as u64
        } else {
            (self.binop(two63, "sub").to_i64() as u64)
                .wrapping_add(1u64 << 63)
        }
    }

    pub fn to_i8(self) -> i8 {
        self.to_i64() as i8
    }

    fn binop(self, rhs: Self, op: &str) -> Self {
        let mut out = f128 { lo: 0, hi: 0 };
        unsafe {
            // st(0)=rhs after first fld, st(0)=self, st(1)=rhs
            // after second; `f<op>p st(1), st` computes
            // self <op> rhs into st(1) and pops.
            match op {
                "add" => core::arch::asm!(
                    "fld tbyte ptr [{rhs}]", "fld tbyte ptr [{lhs}]",
                    "faddp st(1), st", "fstp tbyte ptr [{dst}]",
                    lhs = in(reg) &self, rhs = in(reg) &rhs,
                    dst = in(reg) &mut out, options(nostack)),
                "sub" => core::arch::asm!(
                    "fld tbyte ptr [{rhs}]", "fld tbyte ptr [{lhs}]",
                    "fsubp st(1), st", "fstp tbyte ptr [{dst}]",
                    lhs = in(reg) &self, rhs = in(reg) &rhs,
                    dst = in(reg) &mut out, options(nostack)),
                "mul" => core::arch::asm!(
                    "fld tbyte ptr [{rhs}]", "fld tbyte ptr [{lhs}]",
                    "fmulp st(1), st", "fstp tbyte ptr [{dst}]",
                    lhs = in(reg) &self, rhs = in(reg) &rhs,
                    dst = in(reg) &mut out, options(nostack)),
                _ => core::arch::asm!(
                    "fld tbyte ptr [{rhs}]", "fld tbyte ptr [{lhs}]",
                    "fdivp st(1), st", "fstp tbyte ptr [{dst}]",
                    lhs = in(reg) &self, rhs = in(reg) &rhs,
                    dst = in(reg) &mut out, options(nostack)),
            }
        }
        out
    }

    /// -1/0/1 for self </==/> rhs, None when unordered (NaN).
    fn cmp(self, rhs: Self) -> Option<core::cmp::Ordering> {
        let mut flags: u16 = 0;
        unsafe {
            core::arch::asm!(
                "fld tbyte ptr [{rhs}]",
                "fld tbyte ptr [{lhs}]",
                "fucomip st, st(1)",
                "fstp st(0)",
                "lahf",
                lhs = in(reg) &self,
                rhs = in(reg) &rhs,
                lateout("ax") flags,
                options(nostack),
            );
        }
        // lahf: AH = SF:ZF:0:AF:0:PF:1:CF; fucomip sets
        // ZF/PF/CF like an unsigned compare of self vs rhs
        // (unordered: ZF=PF=CF=1).
        let ah = (flags >> 8) as u8;
        let zf = ah & 0x40 != 0;
        let pf = ah & 0x04 != 0;
        let cf = ah & 0x01 != 0;
        if pf {
            None
        } else if zf {
            Some(core::cmp::Ordering::Equal)
        } else if cf {
            Some(core::cmp::Ordering::Less)
        } else {
            Some(core::cmp::Ordering::Greater)
        }
    }
}

impl IntoF128 for f64 {
    fn into_f128(self) -> f128 {
        let mut out = f128 { lo: 0, hi: 0 };
        unsafe {
            core::arch::asm!(
                "fld qword ptr [{src}]",
                "fstp tbyte ptr [{dst}]",
                src = in(reg) &self,
                dst = in(reg) &mut out,
                options(nostack),
            );
        }
        out
    }
}

impl IntoF128 for i64 {
    fn into_f128(self) -> f128 {
        let mut out = f128 { lo: 0, hi: 0 };
        unsafe {
            core::arch::asm!(
                "fild qword ptr [{src}]",
                "fstp tbyte ptr [{dst}]",
                src = in(reg) &self,
                dst = in(reg) &mut out,
                options(nostack),
            );
        }
        out
    }
}

impl IntoF128 for u64 {
    fn into_f128(self) -> f128 {
        // fild is signed; split into high/low halves:
        // value = (self >> 1) * 2 + (self & 1), both exact.
        let half = ((self >> 1) as i64).into_f128();
        let two = 2.0f64.into_f128();
        let odd = (self & 1) as i64;
        half.binop(two, "mul").binop(odd.into_f128(), "add")
    }
}

impl IntoF128 for i8 {
    fn into_f128(self) -> f128 {
        (self as i64).into_f128()
    }
}

impl core::ops::Add for f128 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { self.binop(rhs, "add") }
}
impl core::ops::Sub for f128 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self { self.binop(rhs, "sub") }
}
impl core::ops::Mul for f128 {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self { self.binop(rhs, "mul") }
}
impl core::ops::Div for f128 {
    type Output = Self;
    fn div(self, rhs: Self) -> Self { self.binop(rhs, "div") }
}
impl core::ops::Neg for f128 {
    type Output = Self;
    fn neg(self) -> Self {
        let mut out = f128 { lo: 0, hi: 0 };
        unsafe {
            core::arch::asm!(
                "fld tbyte ptr [{src}]",
                "fchs",
                "fstp tbyte ptr [{dst}]",
                src = in(reg) &self,
                dst = in(reg) &mut out,
                options(nostack),
            );
        }
        out
    }
}
impl PartialEq for f128 {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(*other) == Some(core::cmp::Ordering::Equal)
    }
}
impl PartialOrd for f128 {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.cmp(*other)
    }
}

/// C strtold: returns long double in st(0); store it to
/// memory with fstp, exactly as a C caller would. (A Rust
/// extern fn returning this struct would use the wrong
/// return convention.)
pub fn strtold(
    nptr: *const core::ffi::c_char,
    endptr: *mut *mut core::ffi::c_char,
) -> f128 {
    unsafe {
    unsafe extern "C" {
        safe fn strtold(
            nptr: *const core::ffi::c_char,
            endptr: *mut *mut core::ffi::c_char,
        );
    }
    let mut out = f128 { lo: 0, hi: 0 };
    // Call through asm so the st(0) result can be stored
    // before anything else touches the x87 stack. SysV:
    // args in rdi/rsi, stack 16-byte aligned at call after
    // the return address push; asm block keeps rsp as-is
    // (Rust guarantees 16-byte alignment at this point in a
    // normal function frame, and the call pushes 8).
    let tmp: *mut f128;
    core::arch::asm!(
        "push rbp",
        "mov rbp, rsp",
        "push {dst}",
        "and rsp, -16",
        "call {f}",
        "lea rsp, [rbp - 8]",
        "pop {tmp}",
        "mov rsp, rbp",
        "pop rbp",
        "fstp tbyte ptr [{tmp}]",
        f = sym strtold,
        dst = in(reg) &mut out,
        tmp = lateout(reg) tmp,
        in("rdi") nptr,
        in("rsi") endptr,
        lateout("rax") _,
        lateout("rcx") _,
        lateout("rdx") _,
        lateout("r8") _,
        lateout("r9") _,
        lateout("r10") _,
        lateout("r11") _,
        lateout("xmm0") _,
        lateout("xmm1") _,
        lateout("xmm2") _,
        lateout("xmm3") _,
        lateout("xmm4") _,
        lateout("xmm5") _,
        lateout("xmm6") _,
        lateout("xmm7") _,
        lateout("xmm8") _,
        lateout("xmm9") _,
        lateout("xmm10") _,
        lateout("xmm11") _,
        lateout("xmm12") _,
        lateout("xmm13") _,
        lateout("xmm14") _,
        lateout("xmm15") _,
    );
    out
    }
}
