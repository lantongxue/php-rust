#![forbid(unsafe_code)]
//! Pure Reflection::getModifierNames classification.
//!
//! Flag values mirror ZEND_ACC_* as translated in ext_reflection.rs:
//! public 1, protected 2, private 4, static 1<<4, final 1<<5,
//! abstract/explicit-abstract-class 1<<6, readonly 1<<7,
//! virtual 1<<9, public(set) 1<<10, protected(set) 1<<11,
//! private(set) 1<<12, readonly-class 1<<16. Upstream order and
//! the PPP / PPP-set exact-match switches are kept (a combined
//! public|private mask matches neither arm).

/// Ordered modifier names for a modifiers bitmask. "static" is
/// reported through the known-string path in the adapter, so it is
/// returned as a name here and special-cased by the caller order:
/// abstract, final, virtual, PPP, PPP-set, static, readonly.
pub fn modifier_names(modifiers: i64) -> [&'static str; 7] {
    let mut names = [""; 7];
    let mut n = 0;
    let push = |name: &'static str, names: &mut [&'static str; 7], n: &mut usize| {
        names[*n] = name;
        *n += 1;
    };
    if modifiers & ((1 << 6) | (1 << 6)) != 0 {
        push("abstract", &mut names, &mut n);
    }
    if modifiers & (1 << 5) != 0 {
        push("final", &mut names, &mut n);
    }
    if modifiers & (1 << 9) != 0 {
        push("virtual", &mut names, &mut n);
    }
    match modifiers & (1 | 2 | 4) {
        1 => push("public", &mut names, &mut n),
        4 => push("private", &mut names, &mut n),
        2 => push("protected", &mut names, &mut n),
        _ => {}
    }
    match modifiers & ((1 << 10) | (1 << 11) | (1 << 12)) {
        2048 => push("protected(set)", &mut names, &mut n),
        4096 => push("private(set)", &mut names, &mut n),
        _ => {}
    }
    if modifiers & (1 << 4) != 0 {
        push("static", &mut names, &mut n);
    }
    if modifiers & ((1 << 7) | (1 << 16)) != 0 {
        push("readonly", &mut names, &mut n);
    }
    let _ = n;
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(m: i64) -> String {
        modifier_names(m).iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(",")
    }

    #[test]
    fn reflection_core_vectors() {
        assert_eq!(joined(0), "");
        assert_eq!(joined(1), "public");
        assert_eq!(joined(2), "protected");
        assert_eq!(joined(4), "private");
        assert_eq!(joined(1 | 4), "");
        assert_eq!(joined((1 << 6) | (1 << 5) | 1 | (1 << 4)), "abstract,final,public,static");
        assert_eq!(joined((1 << 9) | 2 | 2048), "virtual,protected,protected(set)");
        assert_eq!(joined(4096 | (1 << 7)), "private(set),readonly");
        assert_eq!(joined(1 << 16), "readonly");
        assert_eq!(joined(1024), "");
    }
}
