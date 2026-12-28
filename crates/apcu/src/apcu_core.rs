#![forbid(unsafe_code)]
//! Pure APCu cache-entry expiry predicates.

/// Hard expiry: entry has its own TTL and ctime + ttl is before t.
/// Strictly-before comparison and plain (wrapping in release)
/// addition kept from upstream.
pub fn hard_expired(entry_ttl: i64, ctime: i64, t: i64) -> bool {
    entry_ttl != 0 && ctime.wrapping_add(entry_ttl) < t
}

/// Soft expiry: entry has no TTL, cache TTL applies from atime.
pub fn soft_expired(entry_ttl: i64, cache_ttl: i64, atime: i64, t: i64) -> bool {
    entry_ttl == 0 && cache_ttl != 0 && atime.wrapping_add(cache_ttl) < t
}

/// Combined expiry used by the cache sweep.
pub fn expired(entry_ttl: i64, cache_ttl: i64, ctime: i64, atime: i64, t: i64) -> bool {
    hard_expired(entry_ttl, ctime, t) || soft_expired(entry_ttl, cache_ttl, atime, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apcu_core_vectors() {
        assert!(hard_expired(10, 100, 111));
        assert!(!hard_expired(10, 100, 110));
        assert!(!hard_expired(0, 100, 9999));
        assert!(soft_expired(0, 10, 100, 111));
        assert!(!soft_expired(0, 10, 100, 110));
        assert!(!soft_expired(5, 10, 100, 9999));
        assert!(!soft_expired(0, 0, 100, 9999));
        assert!(expired(10, 0, 100, 0, 111));
        assert!(expired(0, 10, 0, 100, 111));
        assert!(!expired(10, 10, 100, 100, 110));
    }
}
