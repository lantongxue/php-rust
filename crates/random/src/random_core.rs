#![forbid(unsafe_code)]
//! Pure gamma-section float helpers for ext/random, extracted
//! on the pure-Rust line. The adapter owns engine state and
//! the range draw; this kernel is the exact upstream
//! `gammasection.c` arithmetic (nextafter spacing, split of
//! a 64-bit count into high/low doubles, error-compensated
//! ceil of the section count).

/// Spacing to the next double below `x`
/// (upstream `x - nextafter(x, -DBL_MAX)`).
pub fn gamma_low(x: f64) -> f64 {
    x - x.next_down()
}

/// Spacing to the next double above `x`
/// (upstream `nextafter(x, DBL_MAX) - x`).
pub fn gamma_high(x: f64) -> f64 {
    x.next_up() - x
}

/// Section width: spacing at whichever endpoint has the
/// larger magnitude, direction as upstream.
pub fn gamma_max(x: f64, y: f64) -> f64 {
    if x.abs() > y.abs() {
        gamma_high(x)
    } else {
        gamma_low(y)
    }
}

/// Split a count into high (v >> 2) and low (v & 3) doubles,
/// exactly representable parts as upstream.
pub fn splitint64(v: u64) -> (f64, f64) {
    ((v >> 2) as f64, (v & 0x3) as f64)
}

/// Number of gamma sections between `a` and `b` at width
/// `g`, with the upstream error term deciding the exact
/// integer boundary case.
pub fn ceilint(a: f64, b: f64, g: f64) -> u64 {
    let s = b / g - a / g;
    let e = if a.abs() <= b.abs() {
        -a / g - (s - b / g)
    } else {
        b / g - (s + a / g)
    };
    let si = s.ceil();
    if s != si {
        si as u64
    } else {
        (si as u64).wrapping_add((e > 0.0) as u64)
    }
}


/// Randomizer::nextFloat bounds must be finite.
pub fn float_bound_finite(value: f64) -> bool {
    value.is_finite()
}

/// nextFloat interval classification by bounds_type
/// (77 ClosedOpen, 79 ClosedClosed, 89 OpenClosed,
/// 87 OpenOpen): ClosedClosed allows max == min, the
/// others require max > min. NaN cannot reach here
/// (finite check first).
pub fn float_interval_valid(min: f64, max: f64, bounds_type: i32) -> bool {
    if bounds_type == 79 {
        max >= min
    } else {
        max > min
    }
}

/// getInt / random_int interval: max must not be below min.
pub fn int_interval_valid(min: i64, max: i64) -> bool {
    max >= min
}

/// getBytes / getBytesFromString / random_bytes length
/// must be greater than 0.
pub fn bytes_length_valid(length: i64) -> bool {
    length >= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert_eq!(gamma_low(1.0), f64::EPSILON / 2.0);
        assert_eq!(gamma_high(1.0), f64::EPSILON);
        assert_eq!(gamma_low(0.0), 5e-324);
        assert_eq!(gamma_high(0.0), 5e-324);
        assert_eq!(gamma_max(1.0, 2.0), gamma_low(2.0));
        assert_eq!(gamma_max(4.0, 2.0), gamma_high(4.0));
        assert_eq!(splitint64(0), (0.0, 0.0));
        assert_eq!(splitint64(7), (1.0, 3.0));
        assert_eq!(splitint64(u64::MAX).1, 3.0);
        // width at 1.0 going down is EPSILON/2; [0,1] has
        // 2^53 sections of that width above 0.5..1 plus fewer
        // below; just lock the small exact cases.
        assert_eq!(ceilint(0.0, 1.0, 0.5), 2);
        assert_eq!(ceilint(0.0, 1.0, 0.25), 4);
        assert_eq!(ceilint(1.0, 2.0, gamma_low(2.0)), 1 << 52);
        assert_eq!(ceilint(0.0, 0.0, 1.0), 0);

        assert!(float_bound_finite(1.5));
        assert!(!float_bound_finite(f64::INFINITY));
        assert!(!float_bound_finite(f64::NAN));
        assert!(float_interval_valid(1.0, 1.0, 79));
        assert!(!float_interval_valid(1.0, 1.0, 77));
        assert!(!float_interval_valid(2.0, 1.0, 79));
        assert!(float_interval_valid(1.0, 2.0, 87));
        assert!(int_interval_valid(5, 5));
        assert!(!int_interval_valid(6, 5));
        assert!(bytes_length_valid(1));
        assert!(!bytes_length_valid(0));
        assert!(!bytes_length_valid(-3));

    }
}
