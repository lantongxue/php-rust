//! Tests for the translated `Zend/zend_hash.c` (module `zend_hash`).
//!
//! A hash table is initialized on the stack, filled with long values under
//! string and index keys, looked up, counted, partially deleted and finally
//! destroyed. String keys are transferred to the table on insert (the C
//! `zend_hash_add_new` ownership rule) and freed by `zend_hash_destroy`.

use php_c2rust::zend_hash::*;
use php_c2rust::zend_string::{zend_string_init, zend_string_release};
use std::ffi::CString;

const IS_LONG: u32 = 4;

fn long_zval(v: i64) -> zval {
    unsafe {
        let mut zv: zval = std::mem::zeroed();
        zv.value.lval = v;
        zv.u1.type_info = IS_LONG;
        zv
    }
}

unsafe fn zval_long(zv: *mut zval) -> Option<i64> {
    if zv.is_null() {
        return None;
    }
    if (*zv).u1.type_info & 0xff != IS_LONG {
        return None;
    }
    Some((*zv).value.lval)
}

fn key(s: &str) -> *mut php_c2rust::zend_string::zend_string {
    let c = CString::new(s).unwrap();
    unsafe { zend_string_init(c.as_ptr(), s.len(), false) }
}

// The two translated modules each define their own copy of `zend_string`
// (same #[repr(C)] layout, different Rust paths). The hash functions take
// the hash module's copy; the layout identity makes the cast sound.
fn as_hash_str(s: *mut php_c2rust::zend_string::zend_string) -> *mut zend_string {
    s as *mut _
}

#[test]
fn str_keys_add_find_count() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut ht: HashTable = std::mem::zeroed();
        _zend_hash_init(&mut ht, 8, None, false);

        for (k, v) in [("one", 1i64), ("two", 2), ("three", 3)] {
            let mut zv = long_zval(v);
            // add_new addrefs the key for the table; the caller keeps its
            // own reference and must release it (see _zend_hash_add_or_update_i).
            let kstr = key(k);
            let slot = zend_hash_add_new(&mut ht, as_hash_str(kstr), &mut zv);
            zend_string_release(kstr);
            assert!(!slot.is_null(), "insert of {k} must succeed");
        }
        assert_eq!(zend_array_count(&mut ht), 3);

        for (k, want) in [("one", 1i64), ("two", 2), ("three", 3)] {
            let c = CString::new(k).unwrap();
            let found = zend_hash_str_find(&ht, c.as_ptr(), k.len());
            assert_eq!(zval_long(found), Some(want), "lookup of {k}");
        }

        // Missing key returns NULL.
        let c = CString::new("four").unwrap();
        assert!(zend_hash_str_find(&ht, c.as_ptr(), 4).is_null());

        // Duplicate insert via add_new: in a release build (ZEND_DEBUG == 0)
        // the C code skips the duplicate check entirely — add_new is a fast
        // path whose caller contractually guarantees the key is new (the
        // debug build asserts it). So it returns a slot and inserts a
        // second bucket; the lookup still finds the first one.
        let mut zv = long_zval(99);
        let dup = key("one");
        let slot = zend_hash_add_new(&mut ht, as_hash_str(dup), &mut zv);
        zend_string_release(dup);
        assert!(!slot.is_null(), "add_new does not check for duplicates");
        assert_eq!(zend_array_count(&mut ht), 4, "duplicate bucket added");
        let c = CString::new("one").unwrap();
        assert_eq!(
            zval_long(zend_hash_str_find(&ht, c.as_ptr(), 3)),
            Some(99),
            "new buckets become the head of the hash chain, so the lookup finds the duplicate first"
        );

        // The checking variant, zend_hash_str_add, DOES reject duplicates.
        let c = CString::new("one").unwrap();
        let mut zv = long_zval(99);
        assert!(
            zend_hash_str_add(&mut ht, c.as_ptr(), 3, &mut zv).is_null(),
            "str_add rejects an existing key"
        );

        zend_hash_destroy(&mut ht);
    }
}

#[test]
fn index_keys_and_delete() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut ht: HashTable = std::mem::zeroed();
        _zend_hash_init(&mut ht, 8, None, false);

        for (idx, v) in [(0u64, 10i64), (1, 20), (5, 50), (100, 1000)] {
            let mut zv = long_zval(v);
            let slot = zend_hash_index_add_new(&mut ht, idx, &mut zv);
            assert!(!slot.is_null(), "insert of index {idx} must succeed");
        }
        assert_eq!(zend_array_count(&mut ht), 4);
        assert_eq!(zval_long(zend_hash_index_find(&ht, 5)), Some(50));
        assert_eq!(zval_long(zend_hash_index_find(&ht, 100)), Some(1000));
        assert!(zend_hash_index_find(&ht, 7).is_null());

        // Delete one index and re-check the count and the survivors.
        assert_eq!(zend_hash_index_del(&mut ht, 1), 0);
        assert_eq!(zend_array_count(&mut ht), 3);
        assert!(zend_hash_index_find(&ht, 1).is_null());
        assert_eq!(zval_long(zend_hash_index_find(&ht, 0)), Some(10));

        zend_hash_destroy(&mut ht);
    }
}

#[test]
fn str_delete_and_str_add_new() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let mut ht: HashTable = std::mem::zeroed();
        _zend_hash_init(&mut ht, 8, None, false);

        // zend_hash_str_add_new duplicates the key itself.
        for (k, v) in [("alpha", 1i64), ("beta", 2)] {
            let c = CString::new(k).unwrap();
            let mut zv = long_zval(v);
            let slot = zend_hash_str_add_new(&mut ht, c.as_ptr(), k.len(), &mut zv);
            assert!(!slot.is_null(), "insert of {k} must succeed");
        }
        assert_eq!(zend_array_count(&mut ht), 2);

        // Delete "alpha" via a fresh key string (owned by us).
        let k = key("alpha");
        assert_eq!(zend_hash_del(&mut ht, as_hash_str(k)), 0);
        zend_string_release(k);
        assert_eq!(zend_array_count(&mut ht), 1);
        let c = CString::new("alpha").unwrap();
        assert!(zend_hash_str_find(&ht, c.as_ptr(), 5).is_null());
        let c = CString::new("beta").unwrap();
        assert_eq!(
            zval_long(zend_hash_str_find(&ht, c.as_ptr(), 4)),
            Some(2)
        );

        zend_hash_destroy(&mut ht);
    }
}

#[test]
fn new_array_helper() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        let ht = _zend_new_array(4);
        assert!(!ht.is_null());
        assert_eq!(zend_array_count(ht), 0);
        let mut zv = long_zval(7);
        let slot = zend_hash_index_add_new(ht, 0, &mut zv);
        assert!(!slot.is_null());
        assert_eq!(zend_array_count(ht), 1);
        zend_hash_destroy(ht);
    }
}
