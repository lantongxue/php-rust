#![forbid(unsafe_code)]
//! Pure redis backoff arithmetic (random draws stay in the adapter).

/// min(cap, backoff), upstream comparison order kept.
pub fn capped(cap: u64, backoff: u64) -> u64 {
    if cap < backoff { cap } else { backoff }
}

/// base * 2^min(retry_index, 10), wrapping like upstream zend_ulong.
pub fn exponential(base: u64, retry_index: u32) -> u64 {
    let pow = if retry_index < 10 { retry_index } else { 10 } as u64;
    base.wrapping_mul((1i32 << pow) as u64)
}

/// temp/2 + rand(0..temp)/2 with the draw supplied by the adapter.
pub fn equal_jitter(temp: u64, draw: u64) -> u64 {
    temp.wrapping_div(2).wrapping_add(draw.wrapping_div(2))
}

/// Decorrelated jitter upper bound: previous * 3, wrapping.
pub fn decorrelated_upper(previous: u64) -> u64 {
    previous.wrapping_mul(3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redis_core_vectors() {
        assert_eq!(capped(100, 50), 50);
        assert_eq!(capped(100, 150), 100);
        assert_eq!(capped(0, 0), 0);
        assert_eq!(exponential(100, 0), 100);
        assert_eq!(exponential(100, 3), 800);
        assert_eq!(exponential(100, 10), 102400);
        assert_eq!(exponential(100, 99), 102400);
        assert_eq!(exponential(u64::MAX, 1), u64::MAX - 1);
        assert_eq!(equal_jitter(100, 40), 70);
        assert_eq!(equal_jitter(0, 0), 0);
        assert_eq!(decorrelated_upper(7), 21);
        assert_eq!(decorrelated_upper(u64::MAX), u64::MAX - 2);
    }
}
