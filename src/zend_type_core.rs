#![forbid(unsafe_code)]

//! Safe kernels for Zend/zend_API.c type-name dispatch:
//! zend_get_type_by_const and the known-string selection of
//! zend_zval_get_legacy_type. Type constants are the IS_*
//! values from zend_types.h; the adapter owns zval reads,
//! reference dereferencing, object class names and the
//! zend_known_strings table access.

/// zend_get_type_by_const: NUL-terminated type name for an
/// IS_* / pseudo-type constant, None for anything else
/// (upstream hits ZEND_UNREACHABLE there).
pub fn type_name_by_const(type_const: i32) -> Option<&'static [u8]> {
    // IS_FALSE=2, IS_TRUE=3, _IS_BOOL=18
    Some(match type_const {
        2 | 3 | 18 => b"bool\0",
        4 => b"int\0",       // IS_LONG
        5 => b"float\0",     // IS_DOUBLE
        6 => b"string\0",    // IS_STRING
        8 => b"object\0",    // IS_OBJECT
        9 => b"resource\0",  // IS_RESOURCE
        1 => b"null\0",      // IS_NULL
        12 => b"callable\0", // IS_CALLABLE
        13 => b"iterable\0", // IS_ITERABLE
        7 => b"array\0",     // IS_ARRAY
        14 => b"void\0",     // IS_VOID
        16 => b"mixed\0",    // IS_MIXED
        19 => b"int|float\0", // _IS_NUMBER
        _ => return None,
    })
}

/// zend_zval_get_legacy_type known-string id for a zval type.
/// `resource_open` is zend_rsrc_list_get_rsrc_type() != NULL,
/// only consulted for IS_RESOURCE. None maps to the upstream
/// NULL return. Ids are _zend_known_string_id values.
pub fn legacy_type_known_id(zval_type: i32, resource_open: bool) -> Option<i32> {
    Some(match zval_type {
        1 => 41,      // IS_NULL -> ZEND_STR_NULL
        2 | 3 => 42,  // IS_FALSE/IS_TRUE -> ZEND_STR_BOOLEAN
        4 => 43,      // IS_LONG -> ZEND_STR_INTEGER
        5 => 44,      // IS_DOUBLE -> ZEND_STR_DOUBLE
        6 => 29,      // IS_STRING -> ZEND_STR_STRING
        7 => 45,      // IS_ARRAY -> ZEND_STR_ARRAY
        8 => 4,       // IS_OBJECT -> ZEND_STR_OBJECT
        9 => {
            if resource_open {
                46 // ZEND_STR_RESOURCE
            } else {
                47 // ZEND_STR_CLOSED_RESOURCE
            }
        }
        _ => return None,
    })
}

/// zend_is_identical dispatch on the two zval types. The
/// adapter supplies the value comparison each arm names:
/// long/double equality, counted-pointer equality (resource
/// and object), zend_string_equals, or the array pointer /
/// zend_hash_compare path.
#[derive(Debug, PartialEq)]
pub enum IdenticalDecision {
    True,
    False,
    LongEq,
    DoubleEq,
    PointerEq,
    StringEq,
    ArrayCompare,
}

pub fn identical_decision(type1: i32, type2: i32) -> IdenticalDecision {
    if type1 != type2 {
        return IdenticalDecision::False;
    }
    match type1 {
        1 | 2 | 3 => IdenticalDecision::True, // IS_NULL/IS_FALSE/IS_TRUE
        4 => IdenticalDecision::LongEq,       // IS_LONG
        9 | 8 => IdenticalDecision::PointerEq, // IS_RESOURCE/IS_OBJECT
        5 => IdenticalDecision::DoubleEq,     // IS_DOUBLE
        6 => IdenticalDecision::StringEq,     // IS_STRING
        7 => IdenticalDecision::ArrayCompare, // IS_ARRAY
        _ => IdenticalDecision::False,
    }
}

#[cfg(test)]
mod tests {
    use super::{identical_decision, legacy_type_known_id, type_name_by_const, IdenticalDecision};

    #[test]
    fn type_name_vectors() {
        assert_eq!(type_name_by_const(2), Some(&b"bool\0"[..]));
        assert_eq!(type_name_by_const(3), Some(&b"bool\0"[..]));
        assert_eq!(type_name_by_const(18), Some(&b"bool\0"[..]));
        assert_eq!(type_name_by_const(4), Some(&b"int\0"[..]));
        assert_eq!(type_name_by_const(5), Some(&b"float\0"[..]));
        assert_eq!(type_name_by_const(6), Some(&b"string\0"[..]));
        assert_eq!(type_name_by_const(7), Some(&b"array\0"[..]));
        assert_eq!(type_name_by_const(8), Some(&b"object\0"[..]));
        assert_eq!(type_name_by_const(9), Some(&b"resource\0"[..]));
        assert_eq!(type_name_by_const(1), Some(&b"null\0"[..]));
        assert_eq!(type_name_by_const(12), Some(&b"callable\0"[..]));
        assert_eq!(type_name_by_const(13), Some(&b"iterable\0"[..]));
        assert_eq!(type_name_by_const(14), Some(&b"void\0"[..]));
        assert_eq!(type_name_by_const(16), Some(&b"mixed\0"[..]));
        assert_eq!(type_name_by_const(19), Some(&b"int|float\0"[..]));
        assert_eq!(type_name_by_const(0), None);
        assert_eq!(type_name_by_const(10), None);
        assert_eq!(type_name_by_const(-1), None);
    }

    #[test]
    fn legacy_id_vectors() {
        assert_eq!(legacy_type_known_id(1, false), Some(41));
        assert_eq!(legacy_type_known_id(2, false), Some(42));
        assert_eq!(legacy_type_known_id(3, false), Some(42));
        assert_eq!(legacy_type_known_id(4, false), Some(43));
        assert_eq!(legacy_type_known_id(5, false), Some(44));
        assert_eq!(legacy_type_known_id(6, false), Some(29));
        assert_eq!(legacy_type_known_id(7, false), Some(45));
        assert_eq!(legacy_type_known_id(8, false), Some(4));
        assert_eq!(legacy_type_known_id(9, true), Some(46));
        assert_eq!(legacy_type_known_id(9, false), Some(47));
        assert_eq!(legacy_type_known_id(0, false), None);
        assert_eq!(legacy_type_known_id(10, false), None);
    }

    #[test]
    fn identical_vectors() {
        use IdenticalDecision::*;
        assert_eq!(identical_decision(1, 1), True);
        assert_eq!(identical_decision(2, 2), True);
        assert_eq!(identical_decision(3, 3), True);
        assert_eq!(identical_decision(2, 3), False);
        assert_eq!(identical_decision(4, 4), LongEq);
        assert_eq!(identical_decision(4, 5), False);
        assert_eq!(identical_decision(5, 5), DoubleEq);
        assert_eq!(identical_decision(6, 6), StringEq);
        assert_eq!(identical_decision(7, 7), ArrayCompare);
        assert_eq!(identical_decision(8, 8), PointerEq);
        assert_eq!(identical_decision(9, 9), PointerEq);
        assert_eq!(identical_decision(0, 0), False);
        assert_eq!(identical_decision(10, 10), False);
    }
}
