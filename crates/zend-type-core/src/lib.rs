#![forbid(unsafe_code)]

//! Safe kernels for Zend/zend_API.c type-name dispatch:
//! zend_get_type_by_const and the known-string selection of
//! zend_zval_get_legacy_type. Type constants are the IS_*
//! values from zend_types.h; the adapter owns zval reads,
//! reference dereferencing, object class names and the
//! zend_known_strings.get() table access.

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

/// i_zend_is_true scalar input, extracted by the adapter from
/// the zval union arm matching its type.
#[derive(Debug, PartialEq)]
pub enum IsTrueInput {
    True,
    Long(i64),
    Double(f64),
    /// String length and first byte (0 when empty).
    Str { len: usize, first: u8 },
    Array(u32),
    Object,
    /// Resource handle.
    Resource(i64),
    Reference,
    Other,
}

#[derive(Debug, PartialEq)]
pub enum IsTrueDecision {
    Bool(bool),
    /// NaN double: adapter emits the coerced-to-bool warning,
    /// value is true (NaN != 0.0).
    NanBool(bool),
    /// Adapter runs the std cast_object shortcut /
    /// zend_object_is_true path.
    Object,
    /// Adapter dereferences and retries.
    Reference,
}

pub fn is_true_value(input: IsTrueInput) -> IsTrueDecision {
    use IsTrueDecision::*;
    match input {
        IsTrueInput::True => Bool(true),
        IsTrueInput::Long(v) => Bool(v != 0),
        IsTrueInput::Double(v) => {
            if v.is_nan() {
                NanBool(v != 0.0)
            } else {
                Bool(v != 0.0)
            }
        }
        // "" and "0" are the only false strings.
        IsTrueInput::Str { len, first } => Bool(len > 1 || (len != 0 && first != b'0')),
        IsTrueInput::Array(n) => Bool(n != 0),
        IsTrueInput::Object => Object,
        IsTrueInput::Resource(handle) => Bool(handle != 0),
        IsTrueInput::Reference => Reference,
        IsTrueInput::Other => Bool(false),
    }
}

/// zend_compare fast-path dispatch on the two zval types
/// (the (type1 << 4) | type2 switch). Slow is everything the
/// switch does not name: references, objects, bool/null/array
/// mixes needing conversion - the adapter keeps that loop.
#[derive(Debug, PartialEq)]
pub enum CompareFastDecision {
    LongLong,
    DoubleLong,
    LongDouble,
    DoubleDouble,
    Arrays,
    Const(i32),
    StringString,
    /// IS_NULL vs IS_STRING: 0 when the string is empty, else -1.
    NullString,
    /// IS_STRING vs IS_NULL: 0 when the string is empty, else 1.
    StringNull,
    LongString,
    /// Negated compare_long_to_string.
    StringLong,
    /// NaN double yields 1 before compare_double_to_string.
    DoubleString,
    /// NaN double yields 1, else negated compare_double_to_string.
    StringDouble,
    Slow,
}

pub fn compare_fast_decision(type1: i32, type2: i32) -> CompareFastDecision {
    use CompareFastDecision::*;
    match (type1 << 4) | type2 {
        68 => LongLong,     // IS_LONG / IS_LONG
        84 => DoubleLong,   // IS_DOUBLE / IS_LONG
        69 => LongDouble,   // IS_LONG / IS_DOUBLE
        85 => DoubleDouble, // IS_DOUBLE / IS_DOUBLE
        119 => Arrays,      // IS_ARRAY / IS_ARRAY
        17 | 18 | 33 | 34 | 51 => Const(0),
        19 => Const(-1), // IS_NULL / IS_TRUE
        49 => Const(1),  // IS_TRUE / IS_NULL
        102 => StringString,
        22 => NullString,
        97 => StringNull,
        70 => LongString,
        100 => StringLong,
        86 => DoubleString,
        101 => StringDouble,
        129 => Const(1),  // IS_OBJECT / IS_NULL
        24 => Const(-1),  // IS_NULL / IS_OBJECT
        _ => Slow,
    }
}

/// zend_compare numeric arms. The double arms keep the C
/// equality-then-less shape, so NaN compares greater (1)
/// against everything, including itself.
pub fn compare_long_long(a: i64, b: i64) -> i32 {
    if a > b { 1 } else if a < b { -1 } else { 0 }
}

pub fn compare_double_long(a: f64, b: i64) -> i32 {
    if a == b as f64 { 0 } else if a < b as f64 { -1 } else { 1 }
}

pub fn compare_long_double(a: i64, b: f64) -> i32 {
    if a as f64 == b { 0 } else if (a as f64) < b { -1 } else { 1 }
}

pub fn compare_double_double(a: f64, b: f64) -> i32 {
    if a == b { 0 } else if a < b { -1 } else { 1 }
}

/// zend_compare slow-loop fallback decision, after references
/// and objects are handled by the adapter. `nan_present` is
/// (type1 is IS_DOUBLE and NaN) or (type2 is IS_DOUBLE and
/// NaN), read by the adapter only from double arms. Bool arms
/// name which side the adapter must run zend_is_true on, so
/// its possible cast_object side effects happen exactly once
/// and only on that side, as upstream.
#[derive(Debug, PartialEq)]
pub enum CompareSlowDecision {
    Const(i32),
    /// Convert op1 scalar to number, loop again.
    ConvertOp1,
    ConvertOp2,
    /// Convert both; adapter returns 1 if an exception is set.
    ConvertBoth,
    /// type1 < IS_TRUE: zend_is_true(op2) ? -1 : 0.
    Op1BelowTrue,
    /// type1 == IS_TRUE: zend_is_true(op2) ? 0 : 1.
    Op1True,
    /// type2 < IS_TRUE: zend_is_true(op1) ? 1 : 0.
    Op2BelowTrue,
    /// type2 == IS_TRUE: zend_is_true(op1) ? 0 : -1.
    Op2True,
    Unreachable,
}

pub fn compare_slow_decision(
    type1: i32,
    type2: i32,
    converted: bool,
    nan_present: bool,
) -> CompareSlowDecision {
    use CompareSlowDecision::*;
    const IS_TRUE: i32 = 3;
    const IS_DOUBLE: i32 = 5;
    const IS_ARRAY: i32 = 7;
    if !converted {
        if nan_present {
            if type1 < IS_TRUE {
                Const(-1)
            } else if type1 == IS_TRUE || type2 == IS_TRUE {
                Const(0)
            } else if type2 < IS_TRUE {
                Const(1)
            } else if type1 != IS_DOUBLE {
                ConvertOp1
            } else if type2 != IS_DOUBLE {
                ConvertOp2
            } else {
                // Both double with a NaN never reaches the slow
                // loop (fast DoubleDouble arm); upstream falls
                // through to the next loop iteration unchanged.
                Unreachable
            }
        } else if type1 < IS_TRUE {
            Op1BelowTrue
        } else if type1 == IS_TRUE {
            Op1True
        } else if type2 < IS_TRUE {
            Op2BelowTrue
        } else if type2 == IS_TRUE {
            Op2True
        } else {
            ConvertBoth
        }
    } else if type1 == IS_ARRAY {
        Const(1)
    } else if type2 == IS_ARRAY {
        Const(-1)
    } else {
        Unreachable
    }
}

/// convert_to_long / convert_to_double / convert_to_boolean /
/// _convert_to_string / convert_to_array / convert_to_object
/// dispatch on (target, source) zval types. Target is IS_LONG
/// (4), IS_DOUBLE (5), IS_STRING (6), IS_ARRAY (7), IS_OBJECT
/// (8) or _IS_BOOL (18). The adapter executes
/// each arm: value reads, zval_ptr_dtor / string release
/// ordering, cast_object and its warning stay there.
#[derive(Debug, PartialEq)]
pub enum ConvertDecision {
    Keep,
    /// Constant result: long/double 0 or 1; bool false for 0.
    Const(i64),
    Resource,
    FromLong,
    FromDouble,
    FromString,
    /// 1 when the array is non-empty, else 0.
    Array,
    Object,
    Reference,
    /// Boolean scalar arms, value via is_true_value.
    BoolScalar,
    /// _convert_to_string arms.
    EmptyString,
    OneString,
    ResourceString,
    LongString,
    DoubleString,
    ArrayString,
    /// convert_to_array arms.
    ObjectToArray,
    NullArray,
    ScalarToArray,
    /// convert_to_object arms; ScalarToObject includes the
    /// double arm (adapter emits the NaN warning for it).
    ArrayToObject,
    NullObject,
    ScalarToObject,
    Unreachable,
}

pub fn convert_decision(target: i32, src: i32) -> ConvertDecision {
    use ConvertDecision::*;
    // IS_STRING / IS_ARRAY / IS_OBJECT targets have their own
    // arm sets (src IS_OBJECT is not the cast_object arm there).
    match target {
        6 => {
            return match src {
                0 | 1 | 2 => EmptyString, // IS_UNDEF/IS_NULL/IS_FALSE
                3 => OneString,           // IS_TRUE
                6 => Keep,
                9 => ResourceString,
                4 => LongString,
                5 => DoubleString,
                7 => ArrayString,
                8 => Object,
                10 => Reference,
                _ => Unreachable,
            }
        }
        7 => {
            return match src {
                7 => Keep,
                8 => ObjectToArray,
                1 => NullArray,
                10 => Reference,
                _ => ScalarToArray,
            }
        }
        8 => {
            return match src {
                7 => ArrayToObject,
                8 => Keep,
                1 => NullObject,
                10 => Reference,
                _ => ScalarToObject,
            }
        }
        _ => {}
    }
    match src {
        10 => Reference, // IS_REFERENCE
        8 => Object,     // IS_OBJECT
        _ if target == 18 => match src {
            2 | 3 => Keep,     // IS_FALSE / IS_TRUE
            1 => Const(0),     // IS_NULL
            9 | 4 | 5 | 6 | 7 => BoolScalar,
            _ => Unreachable,
        },
        _ => match src {
            1 | 2 => Const(0), // IS_NULL / IS_FALSE
            3 => Const(1),     // IS_TRUE
            9 => Resource,     // IS_RESOURCE
            4 => {
                if target == 4 {
                    Keep
                } else {
                    FromLong
                }
            }
            5 => {
                if target == 5 {
                    Keep
                } else {
                    FromDouble
                }
            }
            6 => FromString, // IS_STRING
            7 => Array,      // IS_ARRAY
            _ => Unreachable,
        },
    }
}

/// fast_is_not_identical_function shortcut: differing types
/// are not identical, equal types up to IS_TRUE (undef/null/
/// false/true) are identical, everything else defers to
/// zend_is_identical in the adapter.
#[derive(Debug, PartialEq)]
pub enum NotIdenticalDecision {
    NotIdentical,
    Identical,
    Defer,
}

pub fn not_identical_fast_decision(type1: i32, type2: i32) -> NotIdenticalDecision {
    if type1 != type2 {
        NotIdenticalDecision::NotIdentical
    } else if type1 <= 3 {
        // IS_TRUE
        NotIdenticalDecision::Identical
    } else {
        NotIdenticalDecision::Defer
    }
}

/// boolean_xor_function / boolean_not_function operand
/// dispatch on the zval type. The adapter dereferences a
/// reference once and re-decides, tries the object
/// do_operation handler (opcode 15 xor / 14 not) when the
/// decision names it, and otherwise falls back to
/// zend_is_true. xor names IS_FALSE/IS_TRUE exactly; not
/// treats every type below IS_TRUE (undef/null/false) as
/// false. The final xor/not result type is also decided
/// here from the two operand truth values.
#[derive(Debug, PartialEq)]
pub enum BoolOperandDecision {
    False,
    True,
    DerefReference,
    DoOperationOrIsTrue,
    IsTrue,
}

pub fn xor_operand_decision(zval_type: i32) -> BoolOperandDecision {
    use BoolOperandDecision::*;
    match zval_type {
        2 => False,  // IS_FALSE
        3 => True,   // IS_TRUE
        10 => DerefReference, // IS_REFERENCE
        8 => DoOperationOrIsTrue, // IS_OBJECT
        _ => IsTrue,
    }
}

pub fn not_operand_decision(zval_type: i32) -> BoolOperandDecision {
    use BoolOperandDecision::*;
    if zval_type < 3 {
        False // IS_UNDEF / IS_NULL / IS_FALSE
    } else if zval_type == 3 {
        True // IS_TRUE
    } else if zval_type == 10 {
        DerefReference // IS_REFERENCE
    } else if zval_type == 8 {
        DoOperationOrIsTrue // IS_OBJECT
    } else {
        IsTrue
    }
}

/// Result zval type (IS_TRUE=3 / IS_FALSE=2) for xor / not.
pub fn xor_result_type(op1: bool, op2: bool) -> i32 {
    if op1 ^ op2 { 3 } else { 2 }
}

pub fn not_result_type(op: bool) -> i32 {
    if op { 2 } else { 3 }
}

/// is_equal / is_not_equal / is_smaller /
/// is_smaller_or_equal result type from a zend_compare
/// return value, and the identical/not-identical pair
/// from zend_is_identical. IS_TRUE=3, IS_FALSE=2.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum CompareBoolOp {
    Equal,
    NotEqual,
    Smaller,
    SmallerOrEqual,
}

pub fn compare_bool_result_type(op: CompareBoolOp, cmp: i32) -> i32 {
    let v = match op {
        CompareBoolOp::Equal => cmp == 0,
        CompareBoolOp::NotEqual => cmp != 0,
        CompareBoolOp::Smaller => cmp < 0,
        CompareBoolOp::SmallerOrEqual => cmp <= 0,
    };
    if v { 3 } else { 2 }
}

pub fn identical_bool_result_type(identical: bool, negate: bool) -> i32 {
    if identical != negate { 3 } else { 2 }
}

/// increment_function / decrement_function dispatch on
/// the zval type. Asymmetries kept: increment turns null
/// into long 1, decrement warns on null with no effect;
/// decrement on an empty string is deprecated and yields
/// long -1, on a non-numeric string deprecated with no
/// effect, while increment runs increment_string there.
/// The adapter owns deref, do_operation/cast_object,
/// warnings, dtors and the numeric-string probe; the
/// string sub-decision is inc_dec_string_decision.
#[derive(Debug, PartialEq)]
pub enum IncDecDecision {
    Long,
    Double,
    NullIncrement,
    String,
    EmptyStringDecrement,
    BoolWarn,
    NullWarn,
    DerefReference,
    Object,
    TypeError,
}

pub fn increment_decision(zval_type: i32) -> IncDecDecision {
    use IncDecDecision::*;
    match zval_type {
        4 => Long,          // IS_LONG
        5 => Double,        // IS_DOUBLE
        1 => NullIncrement, // IS_NULL
        6 => String,        // IS_STRING
        2 | 3 => BoolWarn,  // IS_FALSE / IS_TRUE
        10 => DerefReference, // IS_REFERENCE
        8 => Object,        // IS_OBJECT
        _ => TypeError,     // IS_ARRAY / IS_RESOURCE / rest
    }
}

pub fn decrement_decision(zval_type: i32, string_empty: bool) -> IncDecDecision {
    use IncDecDecision::*;
    match zval_type {
        4 => Long,
        5 => Double,
        6 => {
            if string_empty {
                EmptyStringDecrement
            } else {
                String
            }
        }
        1 => NullWarn,
        2 | 3 => BoolWarn,
        10 => DerefReference,
        8 => Object,
        _ => TypeError,
    }
}

/// is_numeric_string result dispatch shared by increment
/// and decrement string arms: IS_LONG / IS_DOUBLE step
/// numerically, anything else is the non-numeric path
/// (increment_string for ++, deprecated no-op for --).
#[derive(Debug, PartialEq)]
pub enum IncDecStringDecision {
    Long,
    Double,
    NonNumeric,
}

pub fn inc_dec_string_decision(numeric_type: i32) -> IncDecStringDecision {
    match numeric_type {
        4 => IncDecStringDecision::Long,
        5 => IncDecStringDecision::Double,
        _ => IncDecStringDecision::NonNumeric,
    }
}

/// convert_scalar_to_number family dispatch. Modes:
/// 0 = convert_scalar_to_number (unwrap reference, loop),
/// 1 = silent holder variant (long/double/reference/array
/// returned as-is), 2 = try variant (resource/array fail,
/// long/double handled by the caller's fast copy).
/// Asymmetries kept: resource converts to its handle in
/// modes 0/1 but fails in mode 2; object cast failure
/// warns and yields long 1 in modes 0/1, fails in mode 2
/// (adapter). Non-numeric string yields long 0 in modes
/// 0/1, fails in mode 2 (adapter).
#[derive(Debug, PartialEq)]
pub enum ScalarToNumberDecision {
    UnwrapReference,
    FromString,
    ConstZero,
    ConstOne,
    Resource,
    Object,
    Keep,
    Fail,
}

pub fn scalar_to_number_decision(zval_type: i32, mode: i32) -> ScalarToNumberDecision {
    use ScalarToNumberDecision::*;
    match zval_type {
        1 | 2 => ConstZero, // IS_NULL / IS_FALSE
        3 => ConstOne,      // IS_TRUE
        6 => FromString,    // IS_STRING
        8 => Object,        // IS_OBJECT
        9 => {
            if mode == 2 {
                Fail
            } else {
                Resource
            }
        }
        7 => {
            if mode == 2 {
                Fail
            } else {
                Keep // IS_ARRAY
            }
        }
        10 => {
            if mode == 0 {
                UnwrapReference
            } else {
                Keep
            }
        }
        _ => Keep, // IS_LONG / IS_DOUBLE / rest
    }
}

/// concat_function operand dispatch. The adapter passes
/// the reference inner type (or -1 when not a reference);
/// RefConvert still dereferences before the do_operation
/// attempt and string conversion, RefString reads the
/// string through the reference.
#[derive(Debug, PartialEq)]
pub enum ConcatOperandDecision {
    DirectString,
    RefString,
    RefConvert,
    Convert,
}

pub fn concat_operand_decision(zval_type: i32, ref_inner_type: i32) -> ConcatOperandDecision {
    use ConcatOperandDecision::*;
    match zval_type {
        6 => DirectString, // IS_STRING
        10 => {
            if ref_inner_type == 6 {
                RefString
            } else {
                RefConvert
            }
        }
        _ => Convert,
    }
}

/// concat_function result selection once both operands
/// are strings: an empty op1 yields op2, an empty op2
/// yields op1, otherwise allocate/extend.
#[derive(Debug, PartialEq)]
pub enum ConcatResultDecision {
    UseOp2,
    UseOp1,
    Allocate,
}

pub fn concat_result_decision(op1_len: u64, op2_len: u64) -> ConcatResultDecision {
    if op1_len == 0 {
        ConcatResultDecision::UseOp2
    } else if op2_len == 0 {
        ConcatResultDecision::UseOp1
    } else {
        ConcatResultDecision::Allocate
    }
}

/// concat_function size-overflow guard: the result plus
/// the aligned zend_string header (32 bytes) must fit.
pub fn concat_overflow(op1_len: u64, op2_len: u64) -> bool {
    op1_len > u64::MAX.wrapping_sub(32).wrapping_sub(op2_len)
}

/// zval_get_long_func / zval_get_double_func dispatch on the
/// zval type. The adapter owns union reads, numeric-string
/// parsing, hash element counts, cast_object and warnings.
/// Asymmetry kept: get_long maps IS_UNDEF to 0, get_double
/// has no IS_UNDEF arm (unreachable upstream).
#[derive(Debug, PartialEq)]
pub enum GetNumberDecision {
    Zero,
    One,
    ResourceHandle,
    LongValue,
    DoubleValue,
    StringValue,
    ArrayCount,
    ObjectCast,
    Reference,
    Unreachable,
}

pub fn get_long_decision(zval_type: i32) -> GetNumberDecision {
    use GetNumberDecision::*;
    match zval_type {
        0 | 1 | 2 => Zero,   // IS_UNDEF/IS_NULL/IS_FALSE
        3 => One,            // IS_TRUE
        9 => ResourceHandle, // IS_RESOURCE
        4 => LongValue,      // IS_LONG
        5 => DoubleValue,    // IS_DOUBLE
        6 => StringValue,    // IS_STRING
        7 => ArrayCount,     // IS_ARRAY
        8 => ObjectCast,     // IS_OBJECT
        10 => Reference,     // IS_REFERENCE
        _ => Unreachable,
    }
}

pub fn get_double_decision(zval_type: i32) -> GetNumberDecision {
    use GetNumberDecision::*;
    match zval_type {
        1 | 2 => Zero,       // IS_NULL/IS_FALSE (no IS_UNDEF arm)
        3 => One,            // IS_TRUE
        9 => ResourceHandle, // IS_RESOURCE
        4 => LongValue,      // IS_LONG
        5 => DoubleValue,    // IS_DOUBLE
        6 => StringValue,    // IS_STRING
        7 => ArrayCount,     // IS_ARRAY
        8 => ObjectCast,     // IS_OBJECT
        10 => Reference,     // IS_REFERENCE
        _ => Unreachable,
    }
}

/// zval_get_long_func IS_STRING arm on the is_numeric_string
/// result type: 0 non-numeric, IS_LONG integer, anything
/// else the capped double conversion.
#[derive(Debug, PartialEq)]
pub enum GetLongStringDecision {
    Zero,
    LongValue,
    DoubleCap,
}

pub fn get_long_string_decision(numeric_type: i32) -> GetLongStringDecision {
    match numeric_type {
        0 => GetLongStringDecision::Zero,
        4 => GetLongStringDecision::LongValue, // IS_LONG
        _ => GetLongStringDecision::DoubleCap,
    }
}

/// cast_object result check shared by both getters: the
/// converted dst is used only when its type is exactly the
/// target type, otherwise the constant 1 fallback applies.
pub fn get_number_cast_usable(dst_type: i32, target_type: i32) -> bool {
    dst_type == target_type
}

/// zendi_try_get_long dispatch on the zval type. IS_LONG
/// itself never reaches the loop (caller fast path and the
/// reference arm return it directly) and IS_UNDEF has no
/// arm; both are Unreachable. Resource/array fail instead
/// of converting, unlike zval_get_long_func.
#[derive(Debug, PartialEq)]
pub enum TryGetLongDecision {
    Zero,
    One,
    DoubleValue,
    StringValue,
    ObjectCast,
    Fail,
    Reference,
    Unreachable,
}

pub fn try_get_long_decision(zval_type: i32) -> TryGetLongDecision {
    use TryGetLongDecision::*;
    match zval_type {
        1 | 2 => Zero,    // IS_NULL/IS_FALSE
        3 => One,         // IS_TRUE
        5 => DoubleValue, // IS_DOUBLE
        6 => StringValue, // IS_STRING
        8 => ObjectCast,  // IS_OBJECT
        9 | 7 => Fail,    // IS_RESOURCE/IS_ARRAY
        10 => Reference,  // IS_REFERENCE
        _ => Unreachable,
    }
}

/// zendi_try_get_long string arm: with trailing data the
/// string is copied for the warning path only when the
/// numeric type is not already IS_LONG.
pub fn try_get_long_trailing_copy(trailing_data: bool, numeric_type: i32) -> bool {
    trailing_data && numeric_type != 4 // IS_LONG
}

/// Long-operand acquisition decision shared by the shift
/// functions (upstream ZEND_BINOP_LONG_OP1/OP2 shape):
/// a plain IS_LONG reads directly, a reference to IS_LONG
/// unwraps and reads directly, everything else takes the
/// slow path (object do_operation, then zendi_try_get_long)
/// in the adapter. `ref_inner_type` is -1 when the operand
/// is not a reference.
#[derive(Debug, PartialEq)]
pub enum LongOperandDecision {
    Direct,
    UnwrapDirect,
    Slow,
}

pub fn long_operand_decision(zval_type: i32, ref_inner_type: i32) -> LongOperandDecision {
    if zval_type == 4 {
        LongOperandDecision::Direct // IS_LONG
    } else if zval_type == 10 && ref_inner_type == 4 {
        LongOperandDecision::UnwrapDirect // IS_REFERENCE to IS_LONG
    } else {
        LongOperandDecision::Slow
    }
}

/// Bitwise or/and/xor entry checks: both operands plain
/// IS_LONG takes the fast long path before references are
/// unwrapped; each operand is then unwrapped once before
/// the string-path and per-operand long decisions.
pub fn bitwise_both_long(type1: i32, type2: i32) -> bool {
    type1 == 4 && type2 == 4 // IS_LONG
}

pub fn is_reference_type(zval_type: i32) -> bool {
    zval_type == 10 // IS_REFERENCE
}

/// Binary-operator object dispatch (add/sub/mul/pow/div slow
/// paths): op1's do_operation handler is tried first when op1
/// is an object that has one; op2's is only considered when
/// op1 is not such an object (upstream if/else-if, so an op1
/// handler that returns FAILURE does NOT fall through to op2).
/// `has_do_operation(which)` is consulted only for an operand
/// that is actually IS_OBJECT, preserving the adapter's
/// short-circuit handler dereference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinopDoOperation {
    Op1,
    Op2,
    None,
}

pub fn binop_do_operation_decision(
    type1: i32,
    type2: i32,
    has_do_operation: &dyn Fn(i32) -> bool,
) -> BinopDoOperation {
    if type1 == 8 && has_do_operation(0) {
        // IS_OBJECT
        BinopDoOperation::Op1
    } else if type2 == 8 && has_do_operation(1) {
        BinopDoOperation::Op2
    } else {
        BinopDoOperation::None
    }
}

/// Single-operand object dispatch (mod/bitwise/shift slow
/// paths, boolean/concat variants): the operand's
/// do_operation handler is tried only when the operand is an
/// object that has one. `has_do_operation` is consulted only
/// for IS_OBJECT, preserving the adapter's short-circuit
/// handler dereference.
pub fn object_do_operation_applies(
    zval_type: i32,
    has_do_operation: &dyn Fn() -> bool,
) -> bool {
    zval_type == 8 && has_do_operation() // IS_OBJECT
}

/// __zval_get_string_func dispatch: which conversion arm a
/// zval type takes. Adapter owns the string materialisation,
/// warnings, cast_object call and reference dereference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetStringDecision {
    Empty,       // IS_UNDEF/IS_NULL/IS_FALSE -> ""
    One,         // IS_TRUE -> "1"
    Resource,    // "Resource id #handle"
    Long,
    Double,
    Array,       // warning + "Array" (or null, see below)
    Object,      // cast_object, else error (or null/empty)
    DerefReference,
    Str,
    Unreachable,
}

pub fn get_string_decision(zval_type: i32) -> GetStringDecision {
    use GetStringDecision::*;
    match zval_type {
        0 | 1 | 2 => Empty,   // IS_UNDEF/IS_NULL/IS_FALSE
        3 => One,             // IS_TRUE
        9 => Resource,        // IS_RESOURCE
        4 => Long,            // IS_LONG
        5 => Double,          // IS_DOUBLE
        7 => Array,           // IS_ARRAY
        8 => Object,          // IS_OBJECT
        10 => DerefReference, // IS_REFERENCE
        6 => Str,             // IS_STRING
        _ => Unreachable,
    }
}

/// Array arm result: null only in try mode when the warning
/// left a pending exception; otherwise "Array".
pub fn get_string_array_is_null(try_mode: bool, exception_pending: bool) -> bool {
    try_mode && exception_pending
}

/// Object arm failure result: null in try mode, "" otherwise
/// (note: no exception check here, unlike the array arm).
pub fn get_string_object_is_null(try_mode: bool) -> bool {
    try_mode
}

/// add_function_array preparation: array union writes into
/// result, duplicating op1's array unless result already is
/// op1 with a sole reference. Self-union is a no-op.
/// `refcount` is consulted only when result is op1 and the
/// arrays differ, preserving adapter read order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddArrayDecision {
    Noop,        // result == op1 and same array
    DupToResult, // result != op1: dup op1 array into result
    DupInPlace,  // result == op1, refcount > 1: dup + delref
    MergeOnly,   // result == op1, sole ref: merge directly
}

pub fn add_array_decision(
    result_is_op1: bool,
    same_array: bool,
    refcount: &dyn Fn() -> u32,
) -> AddArrayDecision {
    use AddArrayDecision::*;
    if result_is_op1 && same_array {
        Noop
    } else if !result_is_op1 {
        DupToResult
    } else if refcount() > 1 {
        DupInPlace
    } else {
        MergeOnly
    }
}

/// convert_scalar_to_array NaN warning: only a double NaN
/// coerced to array warns. `is_nan` consulted only for
/// IS_DOUBLE.
pub fn scalar_to_array_nan_warning(zval_type: i32, is_nan: &dyn Fn() -> bool) -> bool {
    zval_type == 5 && is_nan() // IS_DOUBLE
}

/// zend_compare_objects dispatch: identical object pointer
/// compares equal without consulting handlers; a missing
/// compare handler yields 1 (o1 greater) regardless of o2;
/// otherwise the handler decides. `has_handler` is consulted
/// only for distinct objects, preserving adapter read order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareObjectsDecision {
    Equal,        // same object pointer: 0
    NoHandler,    // no compare handler: 1
    CallHandler,  // handler compare decides
}

pub fn compare_objects_decision(
    same_object: bool,
    has_handler: &dyn Fn() -> bool,
) -> CompareObjectsDecision {
    use CompareObjectsDecision::*;
    if same_object {
        Equal
    } else if !has_handler() {
        NoHandler
    } else {
        CallHandler
    }
}

/// zend_compare_symbol_tables shortcut: identical hash table
/// pointer compares equal (0) without addref/hash walk.
pub fn compare_symbol_tables_equal(same_table: bool) -> bool {
    same_table
}


/// string_compare_function / string_case_compare_function
/// dispatch: both operands already strings compare directly
/// (identical zend_string pointer is equal without memcmp);
/// anything else converts through tmp strings first. The
/// same-pointer check is only consulted for two strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringCompareDecision {
    SameString,
    DirectStrings,
    TmpStrings,
}

pub fn string_compare_decision(
    type1: i32,
    type2: i32,
    same_string: &dyn Fn() -> bool,
) -> StringCompareDecision {
    use StringCompareDecision::*;
    // IS_STRING == 6
    if type1 == 6 && type2 == 6 {
        if same_string() { SameString } else { DirectStrings }
    } else {
        TmpStrings
    }
}


/// instanceof_function_slow dispatch: interface targets scan
/// the instance class interface table, class targets walk the
/// parent chain. ZEND_ACC_INTERFACE == 1 << 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceofMode {
    InterfaceScan,
    ParentWalk,
}

pub fn instanceof_mode(ce_flags: u32) -> InstanceofMode {
    if ce_flags & 1 != 0 {
        InstanceofMode::InterfaceScan
    } else {
        InstanceofMode::ParentWalk
    }
}

/// Interface table scan shared by instanceof_function_slow and
/// zend_class_implements_interface: first pointer-equal entry
/// wins, empty table never matches.
pub fn interface_scan_contains(count: u32, eq: &dyn Fn(u32) -> bool) -> bool {
    let mut i = 0;
    while i < count {
        if eq(i) {
            return true;
        }
        i += 1;
    }
    false
}

/// One parent-chain step: reaching the target class matches
/// (checked before the null terminator, as in C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParentWalkStep {
    Match,
    End,
    Continue,
}

pub fn parent_walk_step(is_target: bool, is_null: bool) -> ParentWalkStep {
    use ParentWalkStep::*;
    if is_target {
        Match
    } else if is_null {
        End
    } else {
        Continue
    }
}


/// zval_copy_ctor_func dispatch: arrays and strings dup,
/// anything else is unreachable in C.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyCtorDecision {
    Array,
    String,
    Unreachable,
}

pub fn copy_ctor_decision(zval_type: i32) -> CopyCtorDecision {
    use CopyCtorDecision::*;
    match zval_type {
        7 => Array,  // IS_ARRAY
        6 => String, // IS_STRING
        _ => Unreachable,
    }
}

/// zval_add_ref: a singly-referenced IS_REFERENCE unwraps
/// into its inner zval (addref only when the inner type_info
/// carries type flags), other counted zvals addref in place,
/// non-counted zvals (type_flags == 0) do nothing. The
/// refcount is only consulted for references.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddRefDecision {
    Noop,
    UnwrapReference,
    AddRef,
}

pub fn add_ref_decision(
    type_flags_nonzero: bool,
    zval_type: i32,
    refcount: &dyn Fn() -> u32,
) -> AddRefDecision {
    use AddRefDecision::*;
    if !type_flags_nonzero {
        Noop
    } else if zval_type == 10 && refcount() == 1 {
        // IS_REFERENCE
        UnwrapReference
    } else {
        AddRef
    }
}

/// Inner addref after unwrap: only when the inner type_info
/// has any Z_TYPE_FLAGS_MASK bit set.
pub fn add_ref_inner_needs_addref(type_info: u32, type_flags_mask: u32) -> bool {
    type_info & type_flags_mask != 0
}

/// zval_internal_ptr_dtor: internal zvals may only hold
/// strings; anything else counted is a core error.
pub fn internal_dtor_is_string(zval_type: i32) -> bool {
    zval_type == 6 // IS_STRING
}


/// zend_zval_value_name / zend_zval_type_name dispatch.
/// IS_REFERENCE (10) is unwrapped by the adapter first;
/// IS_UNDEF (0) prints "null", IS_OBJECT (8) the class name,
/// and only the value-name variant spells IS_FALSE (2) /
/// IS_TRUE (3) out instead of the by-const "bool".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueNameDecision {
    Null,
    ClassName,
    FalseLiteral,
    TrueLiteral,
    ByConst,
}

pub fn value_name_unwrap_reference(zval_type: i32) -> bool {
    zval_type == 10
}

pub fn value_name_decision(zval_type: i32, is_value_name: bool) -> ValueNameDecision {
    use ValueNameDecision::*;
    match zval_type {
        0 => Null,
        8 => ClassName,
        2 if is_value_name => FalseLiteral,
        3 if is_value_name => TrueLiteral,
        _ => ByConst,
    }
}

pub fn value_name_null_literal() -> &'static [u8] {
    b"null\0"
}

pub fn value_name_false_literal() -> &'static [u8] {
    b"false\0"
}

pub fn value_name_true_literal() -> &'static [u8] {
    b"true\0"
}


/// zend_wrong_parameters_count_error wording: equal bounds
/// say "exactly", too few "at least" (bound is the minimum),
/// too many "at most" (bound is the maximum); the plural
/// suffix follows the printed bound, not the given count.
pub fn wrong_count_qualifier(min_num_args: u32, max_num_args: u32, num_args: u32) -> &'static [u8] {
    if min_num_args == max_num_args {
        b"exactly\0"
    } else if num_args < min_num_args {
        b"at least\0"
    } else {
        b"at most\0"
    }
}

pub fn wrong_count_bound(min_num_args: u32, num_args: u32, max_num_args: u32) -> u32 {
    if num_args < min_num_args {
        min_num_args
    } else {
        max_num_args
    }
}

pub fn wrong_count_plural(bound: u32) -> &'static [u8] {
    if bound == 1 {
        b"\0"
    } else {
        b"s\0"
    }
}

pub fn wrong_count_format() -> &'static [u8] {
    b"%s() expects %s %d argument%s, %d given\0"
}

pub fn wrong_none_format() -> &'static [u8] {
    b"%s() expects exactly 0 arguments, %d given\0"
}


/// zend_operators conversion-error formats (NUL-terminated
/// for zend_error/zend_error_unchecked).
pub fn incompatible_double_to_long_format() -> &'static [u8] {
    b"Implicit conversion from float %.*H to int loses precision\0"
}

pub fn incompatible_string_to_long_format() -> &'static [u8] {
    b"Implicit conversion from float-string \"%s\" to int loses precision\0"
}

pub fn oob_double_to_long_format() -> &'static [u8] {
    b"The float %.*H is not representable as an int, cast occurred\0"
}

pub fn oob_string_to_long_format() -> &'static [u8] {
    b"The float-string \"%s\" is not representable as an int, cast occurred\0"
}

pub fn nan_coerced_format() -> &'static [u8] {
    b"unexpected NAN value was coerced to %s\0"
}


/// zend_wrong_parameter_error dispatch (zend_API.c): maps a
/// ZPP_ERROR_* code to the error routine arm. Code 10 is
/// unused upstream and, like any unknown code, unreachable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrongParameterDispatch {
    Callback,
    CallbackOrNull,
    Class,
    ClassOrNull,
    ClassOrString,
    ClassOrStringOrNull,
    ClassOrLong,
    ClassOrLongOrNull,
    WrongArg,
    UnexpectedExtraNamed,
    Failure,
}

pub fn wrong_parameter_dispatch(error_code: i32) -> Option<WrongParameterDispatch> {
    Some(match error_code {
        2 => WrongParameterDispatch::Callback,
        12 => WrongParameterDispatch::CallbackOrNull,
        3 => WrongParameterDispatch::Class,
        4 => WrongParameterDispatch::ClassOrNull,
        5 => WrongParameterDispatch::ClassOrString,
        6 => WrongParameterDispatch::ClassOrStringOrNull,
        7 => WrongParameterDispatch::ClassOrLong,
        8 => WrongParameterDispatch::ClassOrLongOrNull,
        9 => WrongParameterDispatch::WrongArg,
        11 => WrongParameterDispatch::UnexpectedExtraNamed,
        1 => WrongParameterDispatch::Failure,
        _ => return None,
    })
}


/// zend_wrong_parameter_type_error expected-type table
/// (zend_API.c): index is zend_expected_type; entry 34
/// (Z_EXPECTED_LAST) is NULL upstream.
pub fn expected_type_error_str(expected_type: u32) -> Option<&'static [u8]> {
    Some(match expected_type {
        0 => b"of type int\0",
        1 => b"of type ?int\0",
        2 => b"of type bool\0",
        3 => b"of type ?bool\0",
        4 => b"of type string\0",
        5 => b"of type ?string\0",
        6 => b"of type array\0",
        7 => b"of type ?array\0",
        8 => b"of type array|int\0",
        9 => b"of type array|int|null\0",
        10 => b"of type Traversable|array\0",
        11 => b"of type Traversable|array|null\0",
        12 => b"a valid callback\0",
        13 => b"a valid callback or null\0",
        14 => b"of type resource\0",
        15 => b"of type resource or null\0",
        16 => b"of type string\0",
        17 => b"of type ?string\0",
        18 => b"of type object\0",
        19 => b"of type ?object\0",
        20 => b"of type float\0",
        21 => b"of type ?float\0",
        22 => b"of type int|float\0",
        23 => b"of type int|float|null\0",
        24 => b"of type string|int|float\0",
        25 => b"of type string|int|float|null\0",
        26 => b"of type array|string\0",
        27 => b"of type array|string|null\0",
        28 => b"of type string|int\0",
        29 => b"of type string|int|null\0",
        30 => b"an object or a valid class name\0",
        31 => b"an object, a valid class name, or null\0",
        32 => b"of type object|string\0",
        33 => b"of type object|string|null\0",
        _ => return None,
    })
}

/// Path parameters given a string with null bytes get a
/// value error instead of a type error (Z_EXPECTED_PATH=16,
/// Z_EXPECTED_PATH_OR_NULL=17, IS_STRING=6).
pub fn wrong_type_is_path_null_bytes(expected_type: u32, arg_type: i32) -> bool {
    (expected_type == 16 || expected_type == 17) && arg_type == 6
}

pub fn wrong_type_null_bytes_format() -> &'static [u8] {
    b"must not contain any null bytes\0"
}

pub fn wrong_type_must_be_format() -> &'static [u8] {
    b"must be %s, %s given\0"
}


/// zend_wrong_parameter_class*/callback/extra-named and
/// must-not-be-empty error formats (zend_API.c).
pub fn wrong_class_format() -> &'static [u8] {
    b"must be of type %s, %s given\0"
}

pub fn wrong_class_or_null_format() -> &'static [u8] {
    b"must be of type ?%s, %s given\0"
}

pub fn wrong_class_or_long_format() -> &'static [u8] {
    b"must be of type %s|int, %s given\0"
}

pub fn wrong_class_or_long_or_null_format() -> &'static [u8] {
    b"must be of type %s|int|null, %s given\0"
}

pub fn wrong_class_or_string_format() -> &'static [u8] {
    b"must be of type %s|string, %s given\0"
}

pub fn wrong_class_or_string_or_null_format() -> &'static [u8] {
    b"must be of type %s|string|null, %s given\0"
}

pub fn wrong_callback_format() -> &'static [u8] {
    b"must be a valid callback, %s\0"
}

pub fn wrong_callback_or_null_format() -> &'static [u8] {
    b"must be a valid callback or null, %s\0"
}

pub fn unexpected_extra_named_format() -> &'static [u8] {
    b"%s%s%s() does not accept unknown named parameters\0"
}

pub fn must_not_be_empty_format() -> &'static [u8] {
    b"must not be empty\0"
}


/// zend_argument_error_variadic message assembly (zend_API.c):
/// the " ($name)" fragment appears only when the active
/// function has a name for this argument.
pub fn argument_error_format() -> &'static [u8] {
    b"%s(): Argument #%d%s%s%s %s\0"
}

pub fn argument_name_open(has_name: bool) -> &'static [u8] {
    if has_name { b" ($\0" } else { b"\0" }
}

pub fn argument_name_close(has_name: bool) -> &'static [u8] {
    if has_name { b")\0" } else { b"\0" }
}

pub fn argument_name_empty() -> &'static [u8] {
    b"\0"
}


/// zend_wrong_string_offset_error message selection
/// (zend_execute.c): opcode/extended_value pairs outside
/// the table are unreachable upstream.
pub fn wrong_string_offset_message(opcode: i32, extended_value: u32) -> Option<&'static [u8]> {
    Some(match opcode {
        27 => b"Cannot use assign-op operators with string offsets\0",
        155 => b"Cannot create references to/from string offsets\0",
        84 | 87 | 93 | 96 => match extended_value {
            1 => b"Cannot create references to/from string offsets\0",
            2 => b"Cannot use string offset as an array\0",
            3 => b"Cannot use string offset as an object\0",
            4 => b"Cannot increment/decrement string offsets\0",
            _ => return None,
        },
        _ => return None,
    })
}

pub fn wrong_param_count_format() -> &'static [u8] {
    b"Wrong parameter count for %s%s%s()\0"
}

pub fn wrong_property_read_format() -> &'static [u8] {
    b"Attempt to read property \"%s\" on %s\0"
}


/// zend_parse_arg_bool_ex fast dispatch (zend_API.h):
/// IS_TRUE/IS_FALSE direct, IS_NULL only when check_null,
/// otherwise the slow (or frameless slow) path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseBoolDecision { True, False, Null, Slow, FramelessSlow }
pub fn parse_arg_bool_decision(zval_type: i32, check_null: bool, frameless: bool) -> ParseBoolDecision {
    match zval_type {
        3 => ParseBoolDecision::True,  // IS_TRUE
        2 => ParseBoolDecision::False, // IS_FALSE
        1 if check_null => ParseBoolDecision::Null, // IS_NULL
        _ if frameless => ParseBoolDecision::FramelessSlow,
        _ => ParseBoolDecision::Slow,
    }
}

/// zend_parse_arg_long_ex / zend_parse_arg_double fast
/// dispatch: direct type, IS_NULL only when check_null,
/// otherwise slow. Double has no frameless variant, so
/// frameless is always false there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseScalarDecision { Direct, Null, Slow, FramelessSlow }
pub fn parse_arg_long_decision(zval_type: i32, check_null: bool, frameless: bool) -> ParseScalarDecision {
    match zval_type {
        4 => ParseScalarDecision::Direct, // IS_LONG
        1 if check_null => ParseScalarDecision::Null,
        _ if frameless => ParseScalarDecision::FramelessSlow,
        _ => ParseScalarDecision::Slow,
    }
}
pub fn parse_arg_double_decision(zval_type: i32, check_null: bool) -> ParseScalarDecision {
    match zval_type {
        5 => ParseScalarDecision::Direct, // IS_DOUBLE
        1 if check_null => ParseScalarDecision::Null,
        _ => ParseScalarDecision::Slow,
    }
}


/// zend_parse_arg_number fast dispatch: IS_LONG/IS_DOUBLE
/// direct, IS_NULL only when check_null, otherwise slow.
pub fn parse_arg_number_decision(zval_type: i32, check_null: bool) -> ParseScalarDecision {
    match zval_type {
        4 | 5 => ParseScalarDecision::Direct,
        1 if check_null => ParseScalarDecision::Null,
        _ => ParseScalarDecision::Slow,
    }
}

/// zend_parse_arg_str_ex fast dispatch: IS_STRING direct,
/// IS_NULL only when check_null, otherwise slow/frameless.
pub fn parse_arg_str_decision(zval_type: i32, check_null: bool, frameless: bool) -> ParseScalarDecision {
    match zval_type {
        6 => ParseScalarDecision::Direct, // IS_STRING
        1 if check_null => ParseScalarDecision::Null,
        _ if frameless => ParseScalarDecision::FramelessSlow,
        _ => ParseScalarDecision::Slow,
    }
}

/// zend_parse_arg_string / zend_parse_arg_path tail: the
/// null dest/len pair is written only for a checked null.
pub fn parse_arg_string_is_null(check_null: bool, str_is_null: bool) -> bool {
    check_null && str_is_null
}

/// zend_parse_arg_path_str rejection: parse failure, or a
/// non-null path containing a NUL byte.
pub fn parse_arg_path_rejected(parse_ok: bool, dest_is_null: bool, has_nul_byte: bool) -> bool {
    !parse_ok || (!dest_is_null && has_nul_byte)
}


/// zend_parse_arg_array / _array_ht / _object / _resource
/// fast dispatch. ObjectProperties is the array_ht arm that
/// goes through the object handlers; Fail returns false
/// with no slow path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseContainerDecision { Direct, ObjectProperties, Null, Fail }
pub fn parse_arg_array_decision(zval_type: i32, check_null: bool, or_object: bool) -> ParseContainerDecision {
    if zval_type == 7 || (or_object && zval_type == 8) {
        ParseContainerDecision::Direct
    } else if check_null && zval_type == 1 {
        ParseContainerDecision::Null
    } else {
        ParseContainerDecision::Fail
    }
}
pub fn parse_arg_array_ht_decision(zval_type: i32, check_null: bool, or_object: bool) -> ParseContainerDecision {
    if zval_type == 7 {
        ParseContainerDecision::Direct
    } else if or_object && zval_type == 8 {
        ParseContainerDecision::ObjectProperties
    } else if check_null && zval_type == 1 {
        ParseContainerDecision::Null
    } else {
        ParseContainerDecision::Fail
    }
}
/// zend_parse_arg_array_ht separate arm: duplicate the
/// properties table only when separate, non-null and
/// shared; delref first unless IS_ARRAY_IMMUTABLE (1<<6).
pub fn parse_arg_ht_separate(separate: bool, properties_non_null: bool, refcount: u32) -> bool {
    separate && properties_non_null && refcount > 1
}
pub fn parse_arg_ht_delref(gc_flags: u32) -> bool {
    gc_flags & (1 << 6) == 0
}
/// zend_parse_arg_object: `instanceof_ok` is only consulted
/// for IS_OBJECT with a non-null class entry; the adapter
/// evaluates it lazily in that case.
pub fn parse_arg_object_decision(zval_type: i32, check_null: bool, ce_is_null: bool, instanceof_ok: bool) -> ParseContainerDecision {
    if zval_type == 8 && (ce_is_null || instanceof_ok) {
        ParseContainerDecision::Direct
    } else if check_null && zval_type == 1 {
        ParseContainerDecision::Null
    } else {
        ParseContainerDecision::Fail
    }
}
pub fn parse_arg_resource_decision(zval_type: i32, check_null: bool) -> ParseContainerDecision {
    if zval_type == 9 {
        ParseContainerDecision::Direct
    } else if check_null && zval_type == 1 {
        ParseContainerDecision::Null
    } else {
        ParseContainerDecision::Fail
    }
}
/// zend_parse_arg_zval_deref null selection.
pub fn parse_arg_deref_is_null(zval_type: i32, check_null: bool) -> bool {
    check_null && zval_type == 1
}


/// ZEND_ACC_STRICT_TYPES (1<<31) on the calling function:
/// slow parse-arg paths reject coercion under strict types.
pub fn parse_strict_types(fn_flags: u32) -> bool {
    fn_flags & (1 << 31) != 0
}

/// zend_parse_arg_bool_weak: scalar types up to IS_STRING
/// convert via zend_is_true, anything else fails. IS_NULL
/// additionally needs the deprecation notice.
pub fn parse_arg_bool_weak_convertible(zval_type: i32) -> bool {
    zval_type <= 6
}
pub fn parse_null_deprecated_needed(zval_type: i32) -> bool {
    zval_type == 1
}

/// zend_parse_arg_long_weak double arm rejection: NaN, or
/// outside [LONG_MIN, LONG_MAX] as doubles (LONG_MAX as
/// f64 rounds up to 2^63, so >= rejects it too).
pub fn parse_arg_long_double_rejected(dval: f64) -> bool {
    dval.is_nan() || dval >= 9223372036854775807i64 as f64 || dval < i64::MIN as f64
}

/// zend_parse_arg_long_weak / _double_weak type dispatch.
/// Zero covers IS_UNDEF/IS_NULL/IS_FALSE (< IS_TRUE), One
/// is IS_TRUE; the named arms are handled by the adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseWeakDecision { Double, String, Long, Zero, One, Fail }
pub fn parse_arg_long_weak_decision(zval_type: i32) -> ParseWeakDecision {
    match zval_type {
        5 => ParseWeakDecision::Double,
        6 => ParseWeakDecision::String,
        t if t < 3 => ParseWeakDecision::Zero,
        3 => ParseWeakDecision::One,
        _ => ParseWeakDecision::Fail,
    }
}
pub fn parse_arg_double_weak_decision(zval_type: i32) -> ParseWeakDecision {
    match zval_type {
        4 => ParseWeakDecision::Long,
        6 => ParseWeakDecision::String,
        t if t < 3 => ParseWeakDecision::Zero,
        3 => ParseWeakDecision::One,
        _ => ParseWeakDecision::Fail,
    }
}

/// is_numeric_str_function result handling in the weak
/// paths: already the target type, convertible from the
/// other numeric type, or not numeric (0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumericStrDecision { Already, Convert, Fail }
pub fn numeric_str_long_decision(numeric_type: i32) -> NumericStrDecision {
    match numeric_type {
        4 => NumericStrDecision::Already,
        0 => NumericStrDecision::Fail,
        _ => NumericStrDecision::Convert,
    }
}
pub fn numeric_str_double_decision(numeric_type: i32) -> NumericStrDecision {
    match numeric_type {
        5 => NumericStrDecision::Already,
        0 => NumericStrDecision::Fail,
        _ => NumericStrDecision::Convert,
    }
}


/// zend_parse_arg_str_weak dispatch: types below IS_STRING
/// convert, IS_OBJECT goes through cast_object, IS_STRING
/// itself and everything else fail (already handled fast).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseStrWeakDecision { Convert, ObjectCast, Fail }
pub fn parse_arg_str_weak_decision(zval_type: i32) -> ParseStrWeakDecision {
    match zval_type {
        t if t < 6 => ParseStrWeakDecision::Convert,
        8 => ParseStrWeakDecision::ObjectCast,
        _ => ParseStrWeakDecision::Fail,
    }
}

/// zend_parse_arg_number_slow dispatch: IS_STRING parses
/// numeric, below IS_TRUE becomes long 0, IS_TRUE long 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseNumberSlowDecision { String, Zero, One, ObjectCast, Fail }
pub fn parse_arg_number_slow_decision(zval_type: i32) -> ParseNumberSlowDecision {
    match zval_type {
        6 => ParseNumberSlowDecision::String,
        t if t < 3 => ParseNumberSlowDecision::Zero,
        3 => ParseNumberSlowDecision::One,
        _ => ParseNumberSlowDecision::Fail,
    }
}

/// zend_parse_arg_number_or_str_slow dispatch: same zero/
/// one arms, IS_OBJECT cast to string, the rest fail.
pub fn parse_arg_number_or_str_decision(zval_type: i32) -> ParseNumberSlowDecision {
    match zval_type {
        t if t < 3 => ParseNumberSlowDecision::Zero,
        3 => ParseNumberSlowDecision::One,
        8 => ParseNumberSlowDecision::ObjectCast,
        _ => ParseNumberSlowDecision::Fail,
    }
}

/// cast_object result check against SUCCESS.
pub fn parse_cast_object_ok(result: i32, success: i32) -> bool {
    result == success
}


/// zend_parse_va_args type-spec scan classification
/// (zend_API.c): argument specifiers count toward max,
/// '|' marks optionals, '/' and '!' are modifiers, '*'
/// and '+' are varargs ('+' also counts one required).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecScanDecision { Arg, Optional, Modifier, Varargs, VarargsPlus, Bad }
pub fn parse_spec_scan_decision(c: i32) -> SpecScanDecision {
    match c {
        // l d s b r a o O z Z C h f F A H p S P L n
        108 | 100 | 115 | 98 | 114 | 97 | 111 | 79 | 122 | 90 | 67 | 104 | 102 | 70 | 65
        | 72 | 112 | 83 | 80 | 76 | 110 => SpecScanDecision::Arg,
        124 => SpecScanDecision::Optional, // |
        47 | 33 => SpecScanDecision::Modifier, // / !
        42 => SpecScanDecision::Varargs, // *
        43 => SpecScanDecision::VarargsPlus, // +
        _ => SpecScanDecision::Bad,
    }
}

/// zend_parse_va_args count finalization: without '|'
/// min = max; with varargs post = max - post (wrapping)
/// and max becomes UINT32_MAX. Returns (min, max, post).
pub fn parse_spec_counts_finalize(
    have_optional_args: bool,
    have_varargs: bool,
    mut min_num_args: u32,
    mut max_num_args: u32,
    mut post_varargs: u32,
) -> (u32, u32, u32) {
    if !have_optional_args {
        min_num_args = max_num_args;
    }
    if have_varargs {
        post_varargs = max_num_args.wrapping_sub(post_varargs);
        max_num_args = u32::MAX;
    }
    (min_num_args, max_num_args, post_varargs)
}


/// zend_parse_va_args argument-count check and the
/// zend_argument_count_error wording selection:
/// qualifier ("exactly"/"at least"/"at most"), the
/// bound reported, and the plural suffix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgCountDecision { Ok, TooFew, TooMany }
pub fn parse_arg_count_decision(num_args: u32, min_num_args: u32, max_num_args: u32) -> ArgCountDecision {
    if num_args < min_num_args {
        ArgCountDecision::TooFew
    } else if num_args > max_num_args {
        ArgCountDecision::TooMany
    } else {
        ArgCountDecision::Ok
    }
}
pub fn parse_arg_count_error_parts(
    num_args: u32,
    min_num_args: u32,
    max_num_args: u32,
) -> (&'static [u8], u32, &'static [u8]) {
    let qualifier: &'static [u8] = if min_num_args == max_num_args {
        b"exactly\0"
    } else if num_args < min_num_args {
        b"at least\0"
    } else {
        b"at most\0"
    };
    let bound = if num_args < min_num_args { min_num_args } else { max_num_args };
    let plural: &'static [u8] = if bound == 1 { b"\0" } else { b"s\0" };
    (qualifier, bound, plural)
}


/// zend_parse_arg_impl spec modifier step: '/' separates
/// (array dup when refcount > 1), '!' allows null, any
/// other byte ends the modifier scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecModifierDecision { Separate, CheckNull, Break }
pub fn parse_spec_modifier_decision(c: i32) -> SpecModifierDecision {
    match c {
        47 => SpecModifierDecision::Separate, // /
        33 => SpecModifierDecision::CheckNull, // !
        _ => SpecModifierDecision::Break,
    }
}
pub fn parse_arg_separate_dup(arg_type: i32, refcount: u32) -> bool {
    arg_type == 7 && refcount > 1 // IS_ARRAY
}


/// zend_parse_arg_impl expected-type literal per spec
/// char and check_null ('!' modifier). 'O' with a class
/// entry and 'C' format their own errors in the adapter;
/// unknown specs report "unknown".
pub fn parse_arg_expected(spec: i32, check_null: bool) -> &'static [u8] {
    match (spec, check_null) {
        (108, true) => b"?int\0",
        (108, false) => b"int\0",
        (100, true) => b"?float\0",
        (100, false) => b"float\0",
        (110, true) => b"int|float|null\0",
        (110, false) => b"int|float\0",
        (115 | 112 | 80 | 83, true) => b"?string\0",
        (115 | 112 | 80 | 83, false) => b"string\0",
        (98, true) => b"?bool\0",
        (98, false) => b"bool\0",
        (114, true) => b"resource or null\0",
        (114, false) => b"resource\0",
        (65 | 97 | 72 | 104, true) => b"?array\0",
        (65 | 97 | 72 | 104, false) => b"array\0",
        (111 | 79, true) => b"?object\0",
        (111 | 79, false) => b"object\0",
        (70 | 102, true) => b"a valid callback or null\0",
        (70 | 102, false) => b"a valid callback\0",
        _ => b"unknown\0",
    }
}

/// " or null" suffix in 'C'/'F' formatted errors.
pub fn parse_arg_or_null_suffix(check_null: bool) -> &'static [u8] {
    if check_null { b" or null\0" } else { b"\0" }
}

/// 'p'/'P' path failure on a string means null bytes.
pub fn parse_arg_path_null_bytes(arg_type: i32) -> bool {
    arg_type == 6 // IS_STRING
}


/// zend_parse_arg wrapper outcome (zend_API.c): success
/// when impl returns no expected type; a pending
/// exception fails silently WITHOUT freeing error (kept
/// as-is); otherwise report unless QUIET or the expected
/// string is empty with no error, freeing error when it
/// is not reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseArgWrapperDecision {
    Success,
    FailureException,
    ReportError,
    ReportExpected,
    FailureFreeError,
    FailureSilent,
}
pub fn parse_arg_wrapper_decision(
    has_expected: bool,
    has_exception: bool,
    quiet: bool,
    expected_empty: bool,
    has_error: bool,
) -> ParseArgWrapperDecision {
    if !has_expected {
        ParseArgWrapperDecision::Success
    } else if has_exception {
        ParseArgWrapperDecision::FailureException
    } else if !quiet && (!expected_empty || has_error) {
        if has_error {
            ParseArgWrapperDecision::ReportError
        } else {
            ParseArgWrapperDecision::ReportExpected
        }
    } else if has_error {
        ParseArgWrapperDecision::FailureFreeError
    } else {
        ParseArgWrapperDecision::FailureSilent
    }
}

/// Reported parse error kind: the null-bytes message is a
/// ValueError, every other formatted error a TypeError.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseArgErrorKind { Value, Type }
pub fn parse_arg_error_kind(is_null_bytes_message: bool) -> ParseArgErrorKind {
    if is_null_bytes_message { ParseArgErrorKind::Value } else { ParseArgErrorKind::Type }
}
pub fn parse_arg_null_bytes_message() -> &'static [u8] {
    b"must not contain any null bytes\0"
}
pub fn parse_arg_must_be_format() -> &'static [u8] {
    b"must be of type %s, %s given\0"
}


/// zend_parse_va_args loop step (zend_API.c): a leading
/// '|' is skipped once, then '*' or '+' starts varargs
/// capture; anything else is a normal argument.
pub fn parse_loop_is_optional(c: i32) -> bool { c == 124 } // |
pub fn parse_loop_is_varargs(c: i32) -> bool { c == 42 || c == 43 } // * +
/// Varargs count from the already-decremented num_args.
pub fn parse_varargs_count(num_args: u32, post_varargs: u32) -> u32 {
    num_args.wrapping_add(1).wrapping_sub(post_varargs)
}
pub fn parse_varargs_fill(num_varargs: u32) -> bool { num_varargs > 0 }
/// num_args after consuming the varargs block.
pub fn parse_varargs_num_args(num_args: u32, num_varargs: u32) -> u32 {
    num_args.wrapping_add(1u32.wrapping_sub(num_varargs))
}
/// On parse failure a captured varargs pointer is reset.
pub fn parse_failure_clears_varargs(varargs_set: bool, pointee_set: bool) -> bool {
    varargs_set && pointee_set
}
/// Requested args beyond the call frame are a debug error.
pub fn parse_frame_args_exceeded(num_args: u32, frame_num_args: u32) -> bool {
    num_args > frame_num_args
}
/// Argument-count errors are reported unless QUIET.
pub fn parse_count_error_report(quiet: bool) -> bool { !quiet }
/// Scan-time varargs rules: only one specifier, and '+'
/// also counts one required argument.
pub fn parse_varargs_duplicate(have_varargs: bool) -> bool { have_varargs }
pub fn parse_varargs_plus_counts(c: i32) -> bool { c == 43 } // +
pub fn parse_debug_only_one_varargs() -> &'static [u8] {
    b"only one varargs specifier (* or +) is permitted\0"
}
pub fn parse_debug_bad_specifier() -> &'static [u8] {
    b"bad type specifier while parsing parameters\0"
}
pub fn parse_debug_could_not_obtain() -> &'static [u8] {
    b"could not obtain parameters for parsing\0"
}


/// zend_parse_method_parameters dispatch (zend_API.c):
/// plain parameter parsing unless this is a method call
/// with a non-null object $this; the _ex variant only
/// checks $this for null. In method mode the first spec
/// char ('O') is skipped and the class-entry derivation
/// check runs when a base class was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MethodParamsDecision { Plain, Method }
pub fn parse_method_params_decision(
    is_method: bool,
    this_is_null: bool,
    this_type: i32,
) -> MethodParamsDecision {
    if !is_method || this_is_null || this_type != 8 {
        MethodParamsDecision::Plain // IS_OBJECT
    } else {
        MethodParamsDecision::Method
    }
}
pub fn parse_method_params_ex_decision(this_is_null: bool) -> MethodParamsDecision {
    if this_is_null { MethodParamsDecision::Plain } else { MethodParamsDecision::Method }
}
/// Derivation error when a base class is given and the
/// object is not an instance of it (instanceof result
/// computed by the adapter only when ce is non-null).
pub fn parse_method_ce_error(ce_is_null: bool, instanceof_ok: bool) -> bool {
    !ce_is_null && !instanceof_ok
}
/// The _ex variant reports the derivation error unless
/// QUIET, then returns FAILURE either way.
pub fn parse_method_ex_error_report(quiet: bool) -> bool { !quiet }
pub fn parse_method_derived_format() -> &'static [u8] {
    b"%s::%s() must be derived from %s::%s()\0"
}


/// zend_parse_arg_class decisions (zend_API.c): null is
/// accepted only with check_null; with a base class the
/// looked-up class must exist and derive from it; without
/// a base it must at least exist.
pub fn parse_arg_class_null_ok(check_null: bool, arg_type: i32) -> bool {
    check_null && arg_type == 1 // IS_NULL
}
pub fn parse_arg_class_base_error(
    ce_base_is_null: bool,
    pce_is_null: bool,
    instanceof_ok: bool,
) -> bool {
    !ce_base_is_null && (pce_is_null || !instanceof_ok)
}
pub fn parse_arg_class_valid_error(pce_is_null: bool) -> bool { pce_is_null }
pub fn parse_arg_class_derived_format() -> &'static [u8] {
    b"must be a class name derived from %s, %s given\0"
}
pub fn parse_arg_class_valid_format() -> &'static [u8] {
    b"must be a valid class name, %s given\0"
}

/// zend_null_arg_deprecated parts: arg-info offset clamps
/// to num_args, the " ($name)" fragments appear only with
/// a name, the type falls back when arg-info has none,
/// and the result is whether no exception is pending.
pub fn null_arg_offset(arg_num: u32, num_args: u32) -> u32 {
    let offset = arg_num.wrapping_sub(1);
    if offset >= num_args { num_args } else { offset }
}
pub fn null_arg_name_open(has_name: bool) -> &'static [u8] {
    if has_name { b" ($\0" } else { b"\0" }
}
pub fn null_arg_name_close(has_name: bool) -> &'static [u8] {
    if has_name { b")\0" } else { b"\0" }
}
pub fn null_arg_use_fallback_type(type_str_is_null: bool) -> bool { type_str_is_null }
pub fn null_arg_deprecated_result(exception_is_null: bool) -> bool { exception_is_null }
pub fn null_arg_deprecated_format() -> &'static [u8] {
    b"%s(): Passing null to parameter #%u%s%s%s of type %s is deprecated\0"
}

/// zend_parse_parameters_debug_error: "::" separator only
/// when the active function has a class scope.
pub fn parse_debug_separator(has_class_name: bool) -> &'static [u8] {
    if has_class_name { b"::\0" } else { b"\0" }
}
pub fn parse_debug_error_format() -> &'static [u8] { b"%s%s%s(): %s\0" }


/// Slow-path strict gate (zend_API.c): weak coercion is
/// rejected only when the relevant frame and its function
/// exist and strict_types is set on it. The frameless
/// variants check the current frame, the rest the caller.
pub fn parse_strict_slow_reject(frame_present: bool, func_present: bool, strict: bool) -> bool {
    frame_present && func_present && strict
}
/// Pending-exception check after a weak conversion.
pub fn parse_exception_pending(exception_is_null: bool) -> bool { !exception_is_null }
/// Fallback type names for null-deprecation messages.
pub fn parse_fallback_bool() -> &'static [u8] { b"bool\0" }
pub fn parse_fallback_int() -> &'static [u8] { b"int\0" }
pub fn parse_fallback_float() -> &'static [u8] { b"float\0" }
pub fn parse_fallback_number() -> &'static [u8] { b"int|float\0" }
pub fn parse_fallback_string() -> &'static [u8] { b"string\0" }
pub fn parse_fallback_string_number() -> &'static [u8] { b"string|int|float\0" }
/// zend_parse_arg_str_or_long_slow outcome: long wins and
/// clears the string dest, else string clears the long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrOrLongDecision { Long, Str, Fail }
pub fn parse_str_or_long_decision(long_ok: bool, str_ok: bool) -> StrOrLongDecision {
    if long_ok { StrOrLongDecision::Long }
    else if str_ok { StrOrLongDecision::Str }
    else { StrOrLongDecision::Fail }
}


/// trigger_error level dispatch (zend_builtin_functions.c):
/// E_USER_ERROR (256) is deprecated since 8.4 but still
/// raised, warning/notice/deprecated pass, rest rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerErrorDecision { DeprecatedUserError, Raise, Reject }
pub fn trigger_error_decision(error_type: i64) -> TriggerErrorDecision {
    match error_type {
        256 => TriggerErrorDecision::DeprecatedUserError,
        512 | 1024 | 16384 => TriggerErrorDecision::Raise,
        _ => TriggerErrorDecision::Reject,
    }
}
pub fn trigger_error_deprecated_literal() -> &'static [u8] {
    b"Passing E_USER_ERROR to trigger_error() is deprecated since 8.4, throw an exception or call exit with a string message instead\0"
}
pub fn trigger_error_reject_literal() -> &'static [u8] {
    b"must be one of E_USER_ERROR, E_USER_WARNING, E_USER_NOTICE, or E_USER_DEPRECATED\0"
}
/// strncmp/strncasecmp length argument must be non-negative.
pub fn strncmp_length_rejected(len: i64) -> bool { len < 0 }
pub fn strncmp_length_literal() -> &'static [u8] { b"must be greater than or equal to 0\0" }


/// func_num_args/func_get_arg/func_get_args frame decisions
/// (zend_builtin_functions.c): a present caller frame whose
/// call-code flag is set means global scope. Note a null
/// caller is NOT rejected here (kept as-is).
pub fn func_global_scope_rejected(ex_present: bool, call_code_set: bool) -> bool {
    ex_present && call_code_set
}
pub fn func_num_args_context_literal() -> &'static [u8] {
    b"func_num_args() must be called from a function context\0"
}
pub fn func_get_arg_global_literal() -> &'static [u8] {
    b"func_get_arg() cannot be called from the global scope\0"
}
pub fn func_get_args_global_literal() -> &'static [u8] {
    b"func_get_args() cannot be called from the global scope\0"
}
/// func_get_arg offset range decisions.
pub fn func_arg_offset_negative(offset: i64) -> bool { offset < 0 }
pub fn func_arg_offset_out_of_range(offset: u64, arg_count: u64) -> bool {
    offset >= arg_count
}
pub fn func_arg_offset_range_literal() -> &'static [u8] {
    b"must be less than the number of the arguments passed to the currently executed function\0"
}
/// Extra (variadic) arguments live past last_var+T slots;
/// the slot is used only when the offset reaches the first
/// extra and extras were actually passed.
pub fn func_arg_extra_slot(offset: u64, first_extra: u64, num_args: u32) -> bool {
    offset >= first_extra && (num_args as u64) > first_extra
}
pub fn func_args_has_extra(arg_count: u32, first_extra: u32) -> bool {
    arg_count > first_extra
}


/// define()/defined() decisions (zend_builtin_functions.c):
/// a name containing "::" is a class constant and rejected,
/// the ignored case-insensitive flag warns, array values
/// with type flags need validation before copying, and the
/// boolean result mirrors registration/lookup success.
pub fn define_class_constant_rejected(contains_colons: bool) -> bool { contains_colons }
pub fn define_class_constant_literal() -> &'static [u8] { b"cannot be a class constant\0" }
pub fn define_case_insensitive_warns(non_cs: bool) -> bool { non_cs }
pub fn define_case_insensitive_literal() -> &'static [u8] {
    b"define(): Argument #3 ($case_insensitive) is ignored since declaration of case-insensitive constants is no longer supported\0"
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefineArrayDecision { ValidateAndCopy, PlainCopy }
pub fn define_array_decision(is_array: bool, type_flags_nonzero: bool) -> DefineArrayDecision {
    if is_array && type_flags_nonzero {
        DefineArrayDecision::ValidateAndCopy
    } else {
        DefineArrayDecision::PlainCopy
    }
}
pub fn define_result_is_true(registered: bool) -> bool { registered }
pub fn defined_result_is_true(found: bool) -> bool { found }


/// class_exists family decisions (zend_builtin_functions.c):
/// the entry must carry every required flag and none of the
/// skipped ones; without autoload only the class table is
/// consulted, with a leading backslash stripped first.
pub fn class_exists_flags_match(ce_flags: u32, flags: i32, skip_flags: i32) -> bool {
    ce_flags & flags as u32 == flags as u32 && ce_flags & skip_flags as u32 == 0
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassExistsLookup { HashOnly, Autoload }
pub fn class_exists_lookup(autoload: bool) -> ClassExistsLookup {
    if autoload { ClassExistsLookup::Autoload } else { ClassExistsLookup::HashOnly }
}
pub fn name_leading_backslash(first_byte: i32) -> bool { first_byte == '\\' as i32 }
pub fn exists_result_is_true(exists: bool) -> bool { exists }


/// get_class/get_called_class/get_parent_class decisions
/// (zend_builtin_functions.c): no argument falls back to
/// the executed scope with a deprecation, and errors when
/// there is no scope at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GetClassDecision { Object, ScopeDeprecated, NoScope }
pub fn get_class_decision(obj_present: bool, scope_present: bool) -> GetClassDecision {
    if obj_present {
        GetClassDecision::Object
    } else if scope_present {
        GetClassDecision::ScopeDeprecated
    } else {
        GetClassDecision::NoScope
    }
}
pub fn get_class_deprecated_literal() -> &'static [u8] {
    b"Calling get_class() without arguments is deprecated\0"
}
pub fn get_class_no_scope_literal() -> &'static [u8] {
    b"get_class() without arguments must be called from within a class\0"
}
pub fn get_called_class_rejected(scope_present: bool) -> bool { !scope_present }
pub fn get_called_class_literal() -> &'static [u8] {
    b"get_called_class() must be called from within a class\0"
}
pub fn get_parent_deprecated(ce_present: bool) -> bool { !ce_present }
pub fn get_parent_deprecated_literal() -> &'static [u8] {
    b"Calling get_parent_class() without arguments is deprecated\0"
}
pub fn get_parent_has_parent(ce_present: bool, parent_present: bool) -> bool {
    ce_present && parent_present
}
/// get_extension_funcs: the name "zend" (case-insensitive,
/// compared over 5 bytes incl. NUL) maps to the core module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtensionLookup { Named, Core }
pub fn extension_lookup(strncasecmp_result: i32) -> ExtensionLookup {
    if strncasecmp_result != 0 { ExtensionLookup::Named } else { ExtensionLookup::Core }
}
pub fn extension_zend_literal() -> &'static [u8] { b"zend\0" }
pub fn extension_core_literal() -> &'static [u8] { b"core\0" }


/// is_a/is_subclass_of subject dispatch (zend_builtin_functions.c
/// is_a_impl): a class-name string is only consulted when
/// allow_string, an object always is, anything else is false.
/// IS_STRING=6, IS_OBJECT=8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsASubject { LookupClassName, ObjectClass, Reject }
pub fn is_a_subject(allow_string: bool, obj_type: i32) -> IsASubject {
    if allow_string && obj_type == 6 {
        IsASubject::LookupClassName
    } else if obj_type == 8 {
        IsASubject::ObjectClass
    } else {
        IsASubject::Reject
    }
}
/// Same-name shortcut: only is_a (not is_subclass_of) is true
/// when the instance class name equals the target name exactly.
pub fn is_a_same_name_shortcut(only_subclass: bool, names_equal: bool) -> bool {
    !only_subclass && names_equal
}
/// Target resolution once the shortcut does not apply: unknown
/// target is false, is_subclass_of against itself is false,
/// otherwise the instanceof walk decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsATarget { UnknownClass, SameClassSubclass, InstanceofWalk }
pub fn is_a_target(only_subclass: bool, target_found: bool, same_class: bool) -> IsATarget {
    if !target_found {
        IsATarget::UnknownClass
    } else if only_subclass && same_class {
        IsATarget::SameClassSubclass
    } else {
        IsATarget::InstanceofWalk
    }
}


/// property_exists/method_exists subject dispatch
/// (zend_builtin_functions.c): object or class-name string,
/// anything else is an argument type error. IS_STRING=6,
/// IS_OBJECT=8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjOrClassSubject { ObjectClass, LookupClassName, TypeError }
pub fn obj_or_class_subject(obj_type: i32) -> ObjOrClassSubject {
    match obj_type {
        8 => ObjOrClassSubject::ObjectClass,
        6 => ObjOrClassSubject::LookupClassName,
        _ => ObjOrClassSubject::TypeError,
    }
}
pub fn obj_or_class_literal() -> &'static [u8] {
    b"must be of type object|string, %s given\0"
}
/// Declared property counts unless it is private to another
/// class (ZEND_ACC_PRIVATE = 1<<2); a parent private property
/// seen through a child class name does not count.
pub fn property_exists_declared(info_found: bool, flags: u32, same_ce: bool) -> bool {
    info_found && (flags & (1 << 2) == 0 || same_ce)
}
/// The has_property handler is only consulted for objects.
pub fn property_exists_handler_applies(obj_type: i32) -> bool { obj_type == 8 }
/// Declared method counts for an object subject regardless of
/// visibility; for a class-name subject a private method only
/// counts when declared in that very class.
pub fn method_exists_declared(object_subject: bool, fn_flags: u32, scope_is_ce: bool) -> bool {
    object_subject || fn_flags & (1 << 2) == 0 || scope_is_ce
}
/// get_method trampoline results (ZEND_ACC_CALL_VIA_TRAMPOLINE
/// = 1<<18) only count for the fake Closure::__invoke.
pub fn method_exists_trampoline(fn_flags: u32) -> bool { fn_flags & (1 << 18) != 0 }
pub fn method_exists_closure_invoke(is_closure_ce: bool, is_invoke_name: bool) -> bool {
    is_closure_ce && is_invoke_name
}


/// class_alias fetch flags (zend_builtin_functions.c):
/// autoload=false adds ZEND_FETCH_CLASS_NO_AUTOLOAD (0x80).
pub fn class_alias_fetch_flags(autoload: bool) -> u32 {
    if autoload { 0 } else { 0x80 }
}
/// class_alias outcome: unknown original warns not-found,
/// a failed alias registration is a redeclaration warning,
/// success returns true.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassAliasOutcome { Registered, Redeclaration, NotFound }
pub fn class_alias_outcome(ce_found: bool, register_success: bool) -> ClassAliasOutcome {
    if !ce_found {
        ClassAliasOutcome::NotFound
    } else if register_success {
        ClassAliasOutcome::Registered
    } else {
        ClassAliasOutcome::Redeclaration
    }
}
pub fn class_alias_not_found_literal() -> &'static [u8] { b"Class \"%s\" not found\0" }


/// Error/exception handler decisions (zend_builtin_functions.c):
/// the previous handler is returned only when one is set
/// (not IS_UNDEF=0); a null callback (empty fcall info)
/// clears the handler; restore pops the stack or clears when
/// empty; restore/get take no arguments.
pub fn handler_previous_returned(handler_type: i32) -> bool { handler_type != 0 }
pub fn handler_callback_clears(fci_size: u64) -> bool { fci_size == 0 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandlerRestore { Clear, PopStack }
pub fn handler_restore_decision(stack_empty: bool) -> HandlerRestore {
    if stack_empty { HandlerRestore::Clear } else { HandlerRestore::PopStack }
}
pub fn handler_none_args_rejected(num_args: u32) -> bool { num_args != 0 }


/// class/interface/trait/enum_exists flag pairs
/// (zend_builtin_functions.c): (required, skipped) ce_flags.
/// ZEND_ACC_INTERFACE=1<<0, TRAIT=1<<1, LINKED=1<<3,
/// ENUM=1<<28. class_exists requires LINKED and skips
/// interfaces/traits; the others require their own flag
/// (interface also LINKED) and skip nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExistsKind { Class, Interface, Trait, Enum }
pub fn exists_kind_flags(kind: ExistsKind) -> (i32, i32) {
    match kind {
        ExistsKind::Class => (1 << 3, (1 << 0) | (1 << 1)),
        ExistsKind::Interface => ((1 << 3) | (1 << 0), 0),
        ExistsKind::Trait => (1 << 1, 0),
        ExistsKind::Enum => (1 << 28, 0),
    }
}


/// Special-constant name classification (zend_constants.c
/// _zend_get_special_const): len 4 matches null/true ASCII
/// case-insensitively; any other length checks the first five
/// bytes against false (the C reads name[0..5] in that branch,
/// so a longer false-prefixed name also matches; callers gate
/// to 4/5 via zend_get_special_const).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialConst { Null, True, False, None }
pub fn special_const_kind(name: &[u8]) -> SpecialConst {
    if name.len() == 4 {
        if name.eq_ignore_ascii_case(b"null") {
            return SpecialConst::Null;
        }
        if name.eq_ignore_ascii_case(b"true") {
            return SpecialConst::True;
        }
    } else if name.len() >= 5 && name[..5].eq_ignore_ascii_case(b"false") {
        return SpecialConst::False;
    }
    SpecialConst::None
}
/// zend_get_special_const length gate: only 4/5 consult the
/// special table.
pub fn special_const_len_gate(len: usize) -> bool {
    len == 4 || len == 5
}
/// __COMPILER_HALT_OFFSET__ name match (exact, case-sensitive).
pub fn is_halt_offset_name(name: &[u8]) -> bool {
    name == b"__COMPILER_HALT_OFFSET__"
}
/// clean_module_constant: remove when the constant's module
/// number (flags >> 8) equals the target module.
pub fn const_module_matches(constant_flags: u32, module_number: i32) -> bool {
    (constant_flags >> 8) == module_number as u32
}
/// Constant persistent bit: low byte of constant_flags & 1
/// (CONST_PERSISTENT).
pub fn const_is_persistent(constant_flags: u32) -> bool {
    constant_flags & 0xff & 1 != 0
}


/// zend_register_*_constant flag packing: low byte flags,
/// module number shifted into the high bytes.
pub fn const_flags_pack(flags: i32, module_number: i32) -> u32 {
    (flags & 0xff | module_number.wrapping_shl(8)) as u32
}
/// CONST_PERSISTENT (1) in a register-call flags argument.
pub fn const_flags_persistent_arg(flags: i32) -> bool {
    flags & 1 != 0
}
/// Bool constant type_info: IS_TRUE=3 / IS_FALSE=2.
pub fn const_bool_type(bval: bool) -> i32 {
    if bval { 3 } else { 2 }
}
/// zend_verify_const_access: public (1) always, private (4)
/// same-scope only, otherwise the protected check decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstAccess { Public, Private, Protected }
pub fn const_access_decision(constant_flags: u32) -> ConstAccess {
    if constant_flags & 1 != 0 {
        ConstAccess::Public
    } else if constant_flags & 4 != 0 {
        ConstAccess::Private
    } else {
        ConstAccess::Protected
    }
}
/// PHP_USER_CONSTANT module number 0x7fffff in flags >> 8.
pub fn const_is_user(constant_flags: u32) -> bool {
    (constant_flags >> 8) == 0x7fffff
}
/// Deprecated-constant notice gate (zend_get_constant_ex):
/// silent fetch (0x100) or no CONST_DEPRECATED (4, low byte)
/// means no notice; CONST_RECURSIVE (16) already set means
/// skip the re-entrant notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstDeprecated { NoNotice, Notice, RecursiveSkip }
pub fn const_deprecated_decision(fetch_flags: u32, constant_flags: u32) -> ConstDeprecated {
    if fetch_flags & 0x100 != 0 || constant_flags & 0xff & 4 == 0 {
        ConstDeprecated::NoNotice
    } else if constant_flags & 16 != 0 {
        ConstDeprecated::RecursiveSkip
    } else {
        ConstDeprecated::Notice
    }
}
/// zend_constant_add_attributes deprecated flag update,
/// exact flag arithmetic of the original.
pub fn const_set_deprecated(constant_flags: u32) -> u32 {
    ((constant_flags & 0xff | 4) & 0xff) | ((constant_flags >> 8) << 8)
}
/// Global constant attribute flags: user constants are not
/// persistent (0), others ZEND_ATTRIBUTE_PERSISTENT (1).
pub fn const_attribute_flags(constant_flags: u32) -> u32 {
    if const_is_user(constant_flags) { 0 } else { 1 }
}


/// get_declared_traits/classes/interfaces flag argument:
/// ZEND_ACC_LINKED=8 plus TRAIT=2 / INTERFACE=1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclaredKind { Traits, Classes, Interfaces }
pub fn declared_kind_flags(kind: DeclaredKind) -> i32 {
    match kind {
        DeclaredKind::Traits => 8 | 2,
        DeclaredKind::Classes => 8,
        DeclaredKind::Interfaces => 8 | 1,
    }
}
/// get_declared_class_impl filter: ce_flags masked to
/// LINKED|INTERFACE|TRAIT (8|1|2) must equal the requested
/// flags exactly, and the hash key must be a non-anonymous
/// name (first byte non-zero; adapter passes key presence).
pub fn declared_class_included(ce_flags: u32, flags: i32, key_visible: bool) -> bool {
    ce_flags & (8 | 1 | 2) == flags as u32 && key_visible
}
/// Declared name source: IS_PTR (13) entries report the ce
/// name, others the hash key.
pub fn declared_name_is_ce(zv_type: i32) -> bool {
    zv_type == 13
}
/// get_defined_functions: passing the deprecated
/// $exclude_disabled argument (exactly one arg) warns.
pub fn defined_functions_deprecated_arg(num_args: u32) -> bool {
    num_args == 1
}
/// get_defined_functions bucket: ZEND_INTERNAL_FUNCTION=1,
/// ZEND_USER_FUNCTION=2, anything else skipped; anonymous
/// keys (first byte zero) skipped before that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinedFuncBucket { Internal, User, Skip }
pub fn defined_func_bucket(key_visible: bool, func_type: i32) -> DefinedFuncBucket {
    if !key_visible {
        DefinedFuncBucket::Skip
    } else if func_type == 1 {
        DefinedFuncBucket::Internal
    } else if func_type == 2 {
        DefinedFuncBucket::User
    } else {
        DefinedFuncBucket::Skip
    }
}
pub fn defined_functions_internal_literal() -> &'static [u8] {
    b"internal"
}
/// get_defined_vars: null symbol table yields the empty array.
pub fn defined_vars_empty(symbol_table_null: bool) -> bool {
    symbol_table_null
}


/// get_resource_type: a null type name reports "Unknown".
pub fn resource_type_is_unknown(type_name_null: bool) -> bool {
    type_name_null
}
pub fn resource_unknown_literal() -> &'static [u8] {
    b"Unknown"
}
/// get_resources mode: no type argument lists all, the
/// literal "Unknown" lists only unknown-type resources,
/// any other name resolves to a list-dtor id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourcesMode { All, UnknownOnly, Named }
pub fn resources_mode(type_null: bool, type_is_unknown: bool) -> ResourcesMode {
    if type_null {
        ResourcesMode::All
    } else if type_is_unknown {
        ResourcesMode::UnknownOnly
    } else {
        ResourcesMode::Named
    }
}
/// get_resources entry inclusion: only integer-keyed
/// entries; unknown mode keeps type <= 0, named mode keeps
/// exactly the resolved id.
pub fn resource_included(
    mode: ResourcesMode,
    key_null: bool,
    res_type: i32,
    named_id: i32,
) -> bool {
    if !key_null {
        return false;
    }
    match mode {
        ResourcesMode::All => true,
        ResourcesMode::UnknownOnly => res_type <= 0,
        ResourcesMode::Named => res_type == named_id,
    }
}
/// Named mode rejects a non-positive resolved id.
pub fn resource_named_id_invalid(id: i32) -> bool {
    id <= 0
}
pub fn resource_invalid_type_literal() -> &'static [u8] {
    b"must be a valid resource type"
}


/// get_defined_constants(true) category slot: user constants
/// (module 0x7fffff) go to slot i (the "user" bucket after
/// the registered modules), a module number beyond i is
/// skipped, otherwise the module number is the slot.
pub fn const_category_slot(constant_flags: u32, i: i32) -> Option<i32> {
    let module = constant_flags >> 8;
    if module == 0x7fffff {
        Some(i)
    } else if module > i as u32 {
        None
    } else {
        Some(module as i32)
    }
}
/// get_defined_constants only lists named constants.
pub fn defined_const_named(name_null: bool) -> bool {
    !name_null
}
/// get_loaded_extensions: true lists Zend extensions,
/// false lists modules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadedExtensionsMode { ZendExtensions, Modules }
pub fn loaded_extensions_mode(zendext: bool) -> LoadedExtensionsMode {
    if zendext {
        LoadedExtensionsMode::ZendExtensions
    } else {
        LoadedExtensionsMode::Modules
    }
}
/// extension_loaded result type: IS_TRUE=3 / IS_FALSE=2.
pub fn extension_loaded_type(exists: bool) -> i32 {
    if exists { 3 } else { 2 }
}
/// get_extension_funcs: unknown module is false, a module
/// with a function table yields an array, without one the
/// (still false) return is left for the caller scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtensionFuncsDecision { NotFound, Array, NoFunctions }
pub fn extension_funcs_decision(
    module_null: bool,
    functions_null: bool,
) -> ExtensionFuncsDecision {
    if module_null {
        ExtensionFuncsDecision::NotFound
    } else if !functions_null {
        ExtensionFuncsDecision::Array
    } else {
        ExtensionFuncsDecision::NoFunctions
    }
}


/// zend_get_class_constant_ex class-name dispatch: "self"
/// (len 4), "parent" / "static" (len 6) matched
/// case-insensitively in that order, anything else is a
/// plain class fetch. The compare closures run only when
/// the length gate passes, as upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassConstName { SelfScope, ParentScope, StaticScope, Fetch }
pub fn class_const_name_kind(
    len: u64,
    self_cmp: impl FnOnce() -> i32,
    parent_cmp: impl FnOnce() -> i32,
    static_cmp: impl FnOnce() -> i32,
) -> ClassConstName {
    if len == 4 && self_cmp() == 0 {
        ClassConstName::SelfScope
    } else if len == 6 && parent_cmp() == 0 {
        ClassConstName::ParentScope
    } else if len == 6 && static_cmp() == 0 {
        ClassConstName::StaticScope
    } else {
        ClassConstName::Fetch
    }
}
/// Scope resolution for the special class names: which ce
/// to use, or which error to throw. has_called is the
/// zend_get_called_scope() result, only consulted for
/// "static".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassConstScope {
    UseScope, UseParent, UseCalled,
    NoScopeSelf, NoScopeParent, NoParent, NoCalledScope,
}
pub fn class_const_scope_decision(
    kind: ClassConstName,
    has_scope: bool,
    has_parent: bool,
    has_called: bool,
) -> ClassConstScope {
    match kind {
        ClassConstName::SelfScope => {
            if has_scope { ClassConstScope::UseScope }
            else { ClassConstScope::NoScopeSelf }
        }
        ClassConstName::ParentScope => {
            if !has_scope { ClassConstScope::NoScopeParent }
            else if !has_parent { ClassConstScope::NoParent }
            else { ClassConstScope::UseParent }
        }
        ClassConstName::StaticScope => {
            if has_called { ClassConstScope::UseCalled }
            else { ClassConstScope::NoCalledScope }
        }
        ClassConstName::Fetch => ClassConstScope::UseCalled,
    }
}
pub fn class_const_no_scope_self_literal() -> &'static [u8] {
    b"Cannot access \"self\" when no class scope is active\0"
}
pub fn class_const_no_scope_parent_literal() -> &'static [u8] {
    b"Cannot access \"parent\" when no class scope is active\0"
}
pub fn class_const_no_parent_literal() -> &'static [u8] {
    b"Cannot access \"parent\" when current class scope has no parent\0"
}
pub fn class_const_no_scope_static_literal() -> &'static [u8] {
    b"Cannot access \"static\" when no class scope is active\0"
}


/// zend_get_class_constant_ex outcome once the class is
/// resolved: undefined constant, failed access check, or
/// trait constant, each throwing unless
/// ZEND_FETCH_CLASS_SILENT (0x100) is set; otherwise the
/// constant proceeds (deprecated/AST handling follows).
/// access_ok is only consulted when the constant exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassConstOutcome {
    UndefinedThrow, UndefinedSilent,
    AccessThrow, AccessSilent,
    TraitThrow, TraitSilent,
    Proceed,
}
pub fn class_const_outcome(
    c_null: bool,
    access_ok: bool,
    ce_is_trait: bool,
    flags: u32,
) -> ClassConstOutcome {
    let silent = flags & 0x100 != 0;
    if c_null {
        if silent { ClassConstOutcome::UndefinedSilent }
        else { ClassConstOutcome::UndefinedThrow }
    } else if !access_ok {
        if silent { ClassConstOutcome::AccessSilent }
        else { ClassConstOutcome::AccessThrow }
    } else if ce_is_trait {
        if silent { ClassConstOutcome::TraitSilent }
        else { ClassConstOutcome::TraitThrow }
    } else {
        ClassConstOutcome::Proceed
    }
}
/// ce_flags trait bit (ZEND_ACC_TRAIT = 1<<1).
pub fn ce_is_trait(ce_flags: u32) -> bool {
    ce_flags & (1 << 1) != 0
}
pub fn class_const_undefined_format() -> &'static [u8] {
    b"Undefined constant %s::%s\0"
}
pub fn class_const_access_format() -> &'static [u8] {
    b"Cannot access %s constant %s::%s\0"
}
pub fn class_const_trait_format() -> &'static [u8] {
    b"Cannot access trait constant %s::%s directly\0"
}


/// Deprecated class-constant notice gate in
/// zend_get_class_constant_ex: the constant is deprecated
/// (flags bit 11, CONST_DEPRECATED), the fetch is not
/// silent, and no recursive notice is in flight
/// (CONST_RECURSIVE = 1<<4). The recursive mark is only toggled around the
/// notice for user classes (ZEND_USER_CLASS=2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassConstDeprecated { Notice, Skip }
pub fn class_const_deprecated_decision(
    constant_flags: u32,
    flags: u32,
) -> ClassConstDeprecated {
    if constant_flags & (1 << 11) != 0
        && flags & 0x100 == 0
        && constant_flags & 0x10 == 0
    {
        ClassConstDeprecated::Notice
    } else {
        ClassConstDeprecated::Skip
    }
}
pub fn class_const_deprecated_toggles_recursive(ce_type: i32) -> bool {
    ce_type == 2
}
/// After the notice, a pending exception aborts the fetch.
pub fn class_const_deprecated_aborts(exception_pending: bool) -> bool {
    exception_pending
}


/// Class-constant AST resolution tail of
/// zend_get_class_constant_ex: a non-null result whose type
/// is IS_CONSTANT_AST (11) must be updated once; the
/// visited mark (0x80) means a self-referencing constant
/// error, a failed update (ret != SUCCESS=0) nulls the
/// result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassConstAst { NotAst, SelfReferencing, Update }
pub fn class_const_ast_decision(
    ret_null: bool,
    ret_type: i32,
    constant_flags: u32,
) -> ClassConstAst {
    if ret_null || ret_type != 11 {
        ClassConstAst::NotAst
    } else if constant_flags & 0x80 != 0 {
        ClassConstAst::SelfReferencing
    } else {
        ClassConstAst::Update
    }
}
pub fn class_const_ast_update_failed(ret: i32) -> bool {
    ret != 0
}
pub fn class_const_self_referencing_format() -> &'static [u8] {
    b"Cannot declare self-referencing constant %s::%s\0"
}


/// zend_get_constant_ex name parsing: a leading backslash
/// is stripped (and the interned name dropped), a "::"
/// splits class/constant, a namespace backslash builds a
/// lowercased-prefix lookup name (heap above 32K), an
/// unqualified-in-namespace fetch (0x800) falls back to the
/// plain name, and an undefined constant throws unless
/// silent (0x100).
pub fn const_name_strip_leading_backslash(first_byte: i32) -> bool {
    first_byte == '\\' as i32
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstNameSplit { ClassConst, Namespaced, Plain }
pub fn const_name_split(
    colon_found: bool,
    colon_after_start: bool,
    prev_is_colon: bool,
    backslash_found: bool,
) -> ConstNameSplit {
    if colon_found && colon_after_start && prev_is_colon {
        ConstNameSplit::ClassConst
    } else if backslash_found {
        ConstNameSplit::Namespaced
    } else {
        ConstNameSplit::Plain
    }
}
/// (class_name_len, const_name_len) for a "::" split at
/// colon offset (the second colon) in a name of name_len.
pub fn const_class_split_lens(colon_offset: i64, name_len: u64) -> (i32, u64) {
    let class_len = (colon_offset - 1) as i32;
    (class_len, name_len - class_len as u64 - 2)
}
/// (prefix_len, const_name_len, lcname_len, use_heap) for a
/// namespace split at backslash offset.
pub fn const_namespace_lens(backslash_offset: i64, name_len: u64) -> (i32, u64, u64, bool) {
    let prefix_len = backslash_offset as i32;
    let const_len = name_len - prefix_len as u64 - 1;
    let lcname_len = (prefix_len + 1) as u64 + const_len;
    (prefix_len, const_len, lcname_len, lcname_len + 1 > 32 * 1024)
}
pub fn const_unqualified_fallback(c_null: bool, flags: u32) -> bool {
    c_null && flags & 0x800 != 0
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstPlainLookup { ByPtr, ByStr }
pub fn const_plain_lookup(cname_null: bool) -> ConstPlainLookup {
    if cname_null { ConstPlainLookup::ByStr } else { ConstPlainLookup::ByPtr }
}
pub fn const_undefined_throws(c_null: bool, flags: u32) -> bool {
    c_null && flags & 0x100 == 0
}
pub fn const_undefined_format() -> &'static [u8] {
    b"Undefined constant \"%s\"\0"
}


/// zend_register_constant rejection pre-check, evaluated
/// before the hash add (which only runs when this is false):
/// the halt-offset name is always rejected, and a special
/// constant (null/true/false) is rejected for non-persistent
/// registrations.
pub fn const_register_pre_rejected(
    is_halt_name: bool,
    persistent: bool,
    special_found: bool,
) -> bool {
    is_halt_name || (!persistent && special_found)
}
pub fn const_already_defined_format() -> &'static [u8] {
    b"Constant %s already defined, this will be an error in PHP 9\0"
}
/// On rejection the value is destructed only for
/// non-persistent constants (persistent storage outlives
/// the request).
pub fn const_register_dtor_value(persistent: bool) -> bool {
    !persistent
}
/// zend_register_stringl_constant value type_info from the
/// string GC flags: interned (GC_IMMUTABLE=64) strings are
/// IS_INTERNED_STRING_EX=IS_STRING=6, others IS_STRING_EX
/// = 6 | IS_TYPE_REFCOUNTED(1) << Z_TYPE_FLAGS_SHIFT(8).
pub fn const_string_type_info(gc_flags: u32) -> u32 {
    if gc_flags & 64 != 0 { 6 } else { 6 | (1 << 8) }
}


/// zend_attribute_attribute_get_flags: with no argument the
/// target defaults to TARGET_ALL (127); the argument must be
/// IS_LONG (4) and within ZEND_ATTRIBUTE_FLAGS (255, target
/// bits plus IS_REPEATABLE 128).
pub fn attribute_flags_default() -> u32 { 127 }
pub fn attribute_flags_type_ok(zv_type: i32) -> bool { zv_type == 4 }
pub fn attribute_flags_valid(flags: u32) -> bool { flags & !255 == 0 }
pub fn attribute_flags_type_format() -> &'static [u8] {
    b"Attribute::__construct(): Argument #1 ($flags) must be of type int, %s given\0"
}
pub fn attribute_flags_invalid_literal() -> &'static [u8] {
    b"Invalid attribute flags specified\0"
}
/// validate_allow_dynamic_properties scope rejection, in
/// check order: trait (2), interface (1), readonly class
/// (1<<16), enum (1<<28); otherwise the class gains
/// ALLOW_DYNAMIC_PROPERTIES (1<<15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllowDynDecision { Trait, Interface, ReadonlyClass, Enum, Allow }
pub fn allow_dynamic_properties_decision(ce_flags: u32) -> AllowDynDecision {
    if ce_flags & 2 != 0 {
        AllowDynDecision::Trait
    } else if ce_flags & 1 != 0 {
        AllowDynDecision::Interface
    } else if ce_flags & (1 << 16) != 0 {
        AllowDynDecision::ReadonlyClass
    } else if ce_flags & (1 << 28) != 0 {
        AllowDynDecision::Enum
    } else {
        AllowDynDecision::Allow
    }
}
pub fn allow_dynamic_properties_format(d: AllowDynDecision) -> Option<&'static [u8]> {
    match d {
        AllowDynDecision::Trait =>
            Some(b"Cannot apply #[\\AllowDynamicProperties] to trait %s\0"),
        AllowDynDecision::Interface =>
            Some(b"Cannot apply #[\\AllowDynamicProperties] to interface %s\0"),
        AllowDynDecision::ReadonlyClass =>
            Some(b"Cannot apply #[\\AllowDynamicProperties] to readonly class %s\0"),
        AllowDynDecision::Enum =>
            Some(b"Cannot apply #[\\AllowDynamicProperties] to enum %s\0"),
        AllowDynDecision::Allow => None,
    }
}
pub fn allow_dynamic_properties_flag() -> u32 { 1 << 15 }
/// validate_attribute scope rejection, in check order:
/// trait (2), interface (1), enum (1<<28), explicit
/// abstract class (1<<6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidateAttrDecision { Trait, Interface, Enum, AbstractClass, Allow }
pub fn validate_attribute_decision(ce_flags: u32) -> ValidateAttrDecision {
    if ce_flags & 2 != 0 {
        ValidateAttrDecision::Trait
    } else if ce_flags & 1 != 0 {
        ValidateAttrDecision::Interface
    } else if ce_flags & (1 << 28) != 0 {
        ValidateAttrDecision::Enum
    } else if ce_flags & (1 << 6) != 0 {
        ValidateAttrDecision::AbstractClass
    } else {
        ValidateAttrDecision::Allow
    }
}
pub fn validate_attribute_format(d: ValidateAttrDecision) -> Option<&'static [u8]> {
    match d {
        ValidateAttrDecision::Trait =>
            Some(b"Cannot apply #[\\Attribute] to trait %s\0"),
        ValidateAttrDecision::Interface =>
            Some(b"Cannot apply #[\\Attribute] to interface %s\0"),
        ValidateAttrDecision::Enum =>
            Some(b"Cannot apply #[\\Attribute] to enum %s\0"),
        ValidateAttrDecision::AbstractClass =>
            Some(b"Cannot apply #[\\Attribute] to abstract class %s\0"),
        ValidateAttrDecision::Allow => None,
    }
}
/// validate_deprecated: only class targets (1) are checked;
/// a non-trait scope is rejected, a trait gains DEPRECATED
/// (1<<11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidateDeprecatedDecision { NotClassTarget, Reject, MarkDeprecated }
pub fn validate_deprecated_decision(target: u32, ce_flags: u32) -> ValidateDeprecatedDecision {
    if target != 1 {
        ValidateDeprecatedDecision::NotClassTarget
    } else if ce_flags & 2 == 0 {
        ValidateDeprecatedDecision::Reject
    } else {
        ValidateDeprecatedDecision::MarkDeprecated
    }
}
pub fn validate_deprecated_format() -> &'static [u8] {
    b"Cannot apply #[\\Deprecated] to %s %s\0"
}
pub fn deprecated_ce_flag() -> u32 { 1 << 11 }
/// validate_nodiscard: property hooks reject, otherwise the
/// op_array gains NODISCARD (1<<29).
pub fn nodiscard_rejected(has_prop_info_name: bool) -> bool { has_prop_info_name }
pub fn nodiscard_format() -> &'static [u8] {
    b"#[\\NoDiscard] is not supported for property hooks\0"
}
pub fn nodiscard_flag() -> u32 { 1 << 29 }


/// get_attribute/get_attribute_str scan match: same offset
/// and equal lowercased name (adapter evaluates the string
/// compare; it is a pure comparison).
pub fn attribute_match(attr_offset: u32, offset: u32, lcname_equal: bool) -> bool {
    attr_offset == offset && lcname_equal
}
/// zend_get_attribute_value index gate.
pub fn attribute_value_in_range(i: u32, argc: u32) -> bool {
    i < argc
}
/// zend_get_attribute_value copy decision: no type flags
/// (Z_TYPE_FLAGS_MASK 0xff00) means a plain copy; otherwise
/// addref unless the counted value is persistent
/// (GC_PERSISTENT 128 in GC flags) and not an object
/// (GC type 8), which goes through the copy ctor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeValueCopy { Plain, AddRef, CopyCtor }
pub fn attribute_value_copy_decision(
    type_info: u32,
    gc_flags: u32,
    gc_type: i32,
) -> AttributeValueCopy {
    if type_info & 0xff00 == 0 {
        AttributeValueCopy::Plain
    } else if gc_flags & 128 == 0 || gc_type == 8 {
        AttributeValueCopy::AddRef
    } else {
        AttributeValueCopy::CopyCtor
    }
}
/// IS_CONSTANT_AST (11) values are updated in place; a
/// failed update destructs and fails.
pub fn attribute_value_is_constant_ast(zv_type: i32) -> bool {
    zv_type == 11
}
/// zend_get_attribute_object dummy frame fn_flags: strict
/// types (attribute flag 2) maps to ACC_STRICT_TYPES
/// (1<<31), always plus CALL_VIA_TRAMPOLINE (1<<18).
pub fn attribute_object_fn_flags(attr_flags: u32) -> u32 {
    (if attr_flags & 2 != 0 { 1 << 31 } else { 0 }) | (1 << 18)
}
/// Named attribute arguments go to named_params, positional
/// ones to the args array (argc counts positional only).
pub fn attribute_arg_is_named(name_null: bool) -> bool {
    !name_null
}


/// zend_get_attribute_target_names table, in flag-bit order
/// (class, function, method, property, class constant,
/// parameter, constant); None past the end.
pub fn attribute_target_name(i: u32) -> Option<&'static [u8]> {
    match i {
        0 => Some(b"class\0"),
        1 => Some(b"function\0"),
        2 => Some(b"method\0"),
        3 => Some(b"property\0"),
        4 => Some(b"class constant\0"),
        5 => Some(b"parameter\0"),
        6 => Some(b"constant\0"),
        _ => None,
    }
}
pub fn attribute_target_flag_set(flags: u32, i: u32) -> bool {
    flags & (1u32 << i) != 0
}
pub fn attribute_target_separator() -> &'static [u8] {
    b", \0"
}
/// A separator is emitted only when something precedes it.
pub fn attribute_target_needs_separator(current_len: usize) -> bool {
    current_len != 0
}
/// zend_is_attribute_repeated candidate: a different entry
/// at the same offset with an equal lowercased name.
pub fn attribute_repeated_candidate(
    same_entry: bool,
    other_offset: u32,
    attr_offset: u32,
    lcname_equal: bool,
) -> bool {
    !same_entry && other_offset == attr_offset && lcname_equal
}
/// ZEND_ATTRIBUTE_PERSISTENT (1) in attribute flags; shared
/// by attr_free and zend_add_attribute.
pub fn attribute_persistent(flags: u32) -> bool {
    flags & 1 != 0
}


/// zend_add_attribute name handling: copy when the name's
/// persistence (GC_PERSISTENT 128 in GC flags) already
/// matches the attribute's, duplicate otherwise.
pub fn attribute_name_copy(persistent: bool, name_gc_flags: u32) -> bool {
    persistent == (name_gc_flags & 128 != 0)
}
/// zend_add_attribute allocation size: base struct plus
/// argc args, minus the one arg slot already in the base
/// (wrapping, as in the original size expression).
pub fn attribute_alloc_size(base: usize, arg_size: usize, argc: u32) -> usize {
    base.wrapping_add(arg_size.wrapping_mul(argc as usize))
        .wrapping_sub(arg_size)
}
/// zend_add_class_attribute flags: internal classes get
/// persistent attributes (1), user classes (type 2) do not.
pub fn attribute_class_flags(ce_type: i32) -> u32 {
    if ce_type != 2 { 1 } else { 0 }
}
/// zend_mark_internal_attribute: only internal classes
/// (type 1) may be registered as compiler attributes.
pub fn internal_attribute_ce_ok(ce_type: i32) -> bool {
    ce_type == 1
}
pub fn internal_attribute_only_internal_format() -> &'static [u8] {
    b"Only internal classes can be registered as compiler attribute\0"
}
pub fn internal_attribute_not_marked_format() -> &'static [u8] {
    b"Classes must be first marked as attribute before being able to be registered as internal attribute class\0"
}


/// add_class_vars (get_class_vars) property inclusion:
/// protected (2) needs the protected check to pass, private
/// (4) needs the declaring class to be the scope, virtual
/// (1<<9) properties are always excluded. The protected
/// check result is passed in (adapter only calls it for
/// protected properties, as in the original short-circuit).
pub fn class_var_included(
    prop_flags: u32,
    protected_ok: bool,
    same_scope: bool,
) -> bool {
    !(prop_flags & 2 != 0 && !protected_ok
        || prop_flags & 4 != 0 && !same_scope
        || prop_flags & (1 << 9) != 0)
}
/// add_class_vars value source: static pass takes static
/// (16) properties, instance pass the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassVarSource { Static, Instance, Skip }
pub fn class_var_source(statics: bool, prop_flags: u32) -> ClassVarSource {
    if statics && prop_flags & 16 != 0 {
        ClassVarSource::Static
    } else if !statics && prop_flags & 16 == 0 {
        ClassVarSource::Instance
    } else {
        ClassVarSource::Skip
    }
}
/// Uninitialized (IS_UNDEF=0) class vars report as null;
/// IS_CONSTANT_AST (11, low byte of type_info) values are
/// updated before reporting.
pub fn class_var_is_undef(zv_type: i32) -> bool { zv_type == 0 }
pub fn class_var_is_constant_ast(type_info: u32) -> bool {
    type_info & 0xff == 11
}
/// get_object_vars fast path: no default properties, the
/// properties table is the object's own, and it is not
/// GC_PROTECTED (32 in GC flags). Always-duplicate when
/// the handlers are not the standard ones.
pub fn object_vars_fast_path(
    default_properties_count: i32,
    properties_is_own: bool,
    properties_gc_flags: u32,
) -> bool {
    default_properties_count == 0
        && properties_is_own
        && properties_gc_flags & 32 == 0
}
pub fn object_vars_always_duplicate(handlers_is_std: bool) -> bool {
    !handlers_is_std
}
/// get_mangled_object_vars duplicate decision: default
/// properties exist, non-standard handlers, or a protected
/// properties table.
pub fn mangled_vars_duplicate(
    default_properties_count: i32,
    handlers_is_std: bool,
    properties_gc_flags: u32,
) -> bool {
    default_properties_count != 0
        || !handlers_is_std
        || properties_gc_flags & 32 != 0
}


/// get_object_vars loop dispatch on a properties entry:
/// IS_INDIRECT (12) unwraps (undef target skips, otherwise
/// the property is declared, not dynamic); IS_PTR (13)
/// is a declared property-info entry; anything else is a
/// dynamic property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectVarEntry { Indirect, Ptr, Dynamic }
pub fn object_var_entry(zv_type: i32) -> ObjectVarEntry {
    match zv_type {
        12 => ObjectVarEntry::Indirect,
        13 => ObjectVarEntry::Ptr,
        _ => ObjectVarEntry::Dynamic,
    }
}
/// After unwrapping an indirect entry, IS_UNDEF (0) skips.
pub fn object_var_indirect_undef(zv_type: i32) -> bool { zv_type == 0 }
/// Property access gate: only a named property whose
/// access check returns FAILURE (-1) is skipped; numeric
/// keys (no key) are never access-checked. The check
/// result is passed in; the adapter only calls it for
/// named properties, as in the original short-circuit.
pub fn object_var_access_skipped(has_key: bool, check_result: i32) -> bool {
    has_key && check_result == -1
}
/// A sole-reference (IS_REFERENCE=10, refcount 1) value is
/// unwrapped before reporting.
pub fn object_var_unwrap_reference(zv_type: i32, refcount: u32) -> bool {
    zv_type == 10 && refcount == 1
}
/// Virtual (1<<9) property without a get hook is skipped.
pub fn object_var_virtual_skipped(prop_flags: u32, has_get_hook: bool) -> bool {
    prop_flags & (1 << 9) != 0 && !has_get_hook
}
/// Result key dispatch: numeric key, mangled declared
/// name (leading NUL byte), or plain symbol-table key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectVarKey { Index, Unmangle, Symtable }
pub fn object_var_key(
    has_key: bool,
    is_dynamic: bool,
    first_byte: u8,
) -> ObjectVarKey {
    if !has_key {
        ObjectVarKey::Index
    } else if !is_dynamic && first_byte == 0 {
        ObjectVarKey::Unmangle
    } else {
        ObjectVarKey::Symtable
    }
}
/// get_included_files: only named entries are reported.
pub fn included_file_included(has_key: bool) -> bool { has_key }


/// debug_backtrace options: PROVIDE_OBJECT (1) and
/// IGNORE_ARGS (2); args are collected only without
/// IGNORE_ARGS.
pub fn backtrace_provide_object(options: i32) -> bool { options & 1 != 0 }
pub fn backtrace_ignore_args(options: i32) -> bool { options & 2 != 0 }
pub fn backtrace_collect_args(options: i32) -> bool { options & 2 == 0 }
/// Frame limit: 0 means unlimited.
pub fn backtrace_frame_within_limit(limit: i32, frameno: i32) -> bool {
    limit == 0 || frameno < limit
}
/// Frameless internal calls: opcodes 204..=207 encode
/// 0..=3 arguments.
pub fn backtrace_frameless_num_args(opcode: i32) -> Option<i32> {
    if (204..=207).contains(&opcode) {
        Some(opcode - 204)
    } else {
        None
    }
}
/// Include/eval fake-frame gate: the call frame carries
/// exactly the (1<<17) type_info bit of the (1<<16|1<<17)
/// mask, is not already a fake frame, and the previous
/// frame is a user function executing INCLUDE_OR_EVAL
/// (73). Pointer/opcode facts are passed in; the adapter
/// only reads the opcode when the previous frame exists
/// with a user function, as in the original short-circuit.
pub fn backtrace_fake_frame(
    this_type_info: u32,
    already_fake: bool,
    prev_is_user_func: bool,
    prev_opcode: i32,
) -> bool {
    this_type_info & ((1 << 16) | (1 << 17)) == (1 << 17)
        && !already_fake
        && prev_is_user_func
        && prev_opcode == 73
}


/// debug_backtrace_get_args named-args path: user function
/// (type 2) not called via trampoline (fn_flags 1<<18),
/// with the call frame carrying the (1<<20) type_info bit
/// (symbol table present).
pub fn backtrace_args_named_path(
    func_type: i32,
    fn_flags: u32,
    this_type_info: u32,
) -> bool {
    func_type == 2
        && fn_flags & (1 << 18) == 0
        && this_type_info & (1 << 20) != 0
}
/// First extra (unnamed) argument index.
pub fn backtrace_first_extra_arg(num_args: u32, declared: u32) -> u32 {
    if num_args < declared { num_args } else { declared }
}
/// SensitiveParameter attribute lookup name (lowercase,
/// NUL-terminated) and its length without the NUL.
pub fn sensitive_parameter_name() -> &'static [u8] {
    b"sensitiveparameter\0"
}
pub fn sensitive_parameter_name_len() -> usize { 18 }
/// Positional-path sensitivity check applies to declared
/// parameters and to variadic (fn_flags 1<<14) overflow;
/// the attribute index clamps to the last declared slot.
pub fn backtrace_sensitive_check_applies(
    i: u32,
    declared: u32,
    fn_flags: u32,
) -> bool {
    i < declared || fn_flags & (1 << 14) != 0
}
pub fn backtrace_sensitive_index(i: u32, declared: u32) -> u32 {
    if i < declared { i } else { declared }
}
/// Extra named params are appended only for variadic
/// functions when the frame has them (type_info 1<<27).
pub fn backtrace_extra_named_applies(
    this_type_info: u32,
    fn_flags: u32,
) -> bool {
    this_type_info & (1 << 27) != 0 && fn_flags & (1 << 14) != 0
}
/// Reference (IS_REFERENCE=10) arguments unwrap.
pub fn backtrace_arg_unwrap_reference(zv_type: i32) -> bool {
    zv_type == 10
}


/// Backtrace frame naming: a real function name is
/// reported unless this is a fake (include/eval) frame.
pub fn backtrace_frame_named(fake_frame: bool, has_name: bool) -> bool {
    !fake_frame && has_name
}
/// Call kind inside a named frame: object method
/// (This is IS_OBJECT=8), static/class method (scope
/// present), or plain function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BacktraceCallKind { ObjectMethod, StaticMethod, PlainFunction }
pub fn backtrace_call_kind(this_type: i32, has_scope: bool) -> BacktraceCallKind {
    if this_type == 8 {
        BacktraceCallKind::ObjectMethod
    } else if has_scope {
        BacktraceCallKind::StaticMethod
    } else {
        BacktraceCallKind::PlainFunction
    }
}
/// Class-name source for an object method frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BacktraceClassName { Scope, StdHandler, CustomHandler }
pub fn backtrace_class_name_source(
    has_scope: bool,
    handler_is_std: bool,
) -> BacktraceClassName {
    if has_scope {
        BacktraceClassName::Scope
    } else if handler_is_std {
        BacktraceClassName::StdHandler
    } else {
        BacktraceClassName::CustomHandler
    }
}
/// Args are collected unless IGNORE_ARGS and never for
/// eval code (func type 4).
pub fn backtrace_args_applies(options: i32, func_type: i32) -> bool {
    options & 2 == 0 && func_type != 4
}
/// Include/eval pseudo-frame kind from extended_value:
/// 1 eval, 2 include, 4 include_once, 8 require,
/// 16 require_once, anything else unknown. The filename
/// argument is built only for the include/require kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BacktraceIncludeKind {
    Eval, Include, IncludeOnce, Require, RequireOnce, Unknown,
}
pub fn backtrace_include_kind(extended_value: u32) -> BacktraceIncludeKind {
    match extended_value {
        1 => BacktraceIncludeKind::Eval,
        2 => BacktraceIncludeKind::Include,
        4 => BacktraceIncludeKind::IncludeOnce,
        8 => BacktraceIncludeKind::Require,
        16 => BacktraceIncludeKind::RequireOnce,
        _ => BacktraceIncludeKind::Unknown,
    }
}
pub fn backtrace_include_builds_filename(kind: BacktraceIncludeKind) -> bool {
    matches!(
        kind,
        BacktraceIncludeKind::Include
            | BacktraceIncludeKind::IncludeOnce
            | BacktraceIncludeKind::Require
            | BacktraceIncludeKind::RequireOnce
    )
}


/// Trace-string building (zend_exceptions): frame field
/// type checks. File/class/type/function must be strings
/// (6), line an int (4), args/frame arrays (7).
pub fn trace_field_is_string(zv_type: i32) -> bool { zv_type == 6 }
pub fn trace_line_is_int(zv_type: i32) -> bool { zv_type == 4 }
pub fn trace_args_is_array(zv_type: i32) -> bool { zv_type == 7 }
pub fn trace_frame_is_array(zv_type: i32) -> bool { zv_type == 7 }
/// Trace argument rendering fallback when the zval cannot
/// be appended directly: resource (9), array (7), object
/// (8), or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceArgKind { Resource, Array, Object, Other }
pub fn trace_arg_kind(zv_type: i32) -> TraceArgKind {
    match zv_type {
        9 => TraceArgKind::Resource,
        7 => TraceArgKind::Array,
        8 => TraceArgKind::Object,
        _ => TraceArgKind::Other,
    }
}
/// Trace-string literals (NUL-terminated).
pub fn trace_unknown_file_literal() -> &'static [u8] { b"[unknown file]: \0" }
pub fn trace_internal_function_literal() -> &'static [u8] {
    b"[internal function]: \0"
}
pub fn trace_unknown_literal() -> &'static [u8] { b"[unknown]\0" }
pub fn trace_main_literal() -> &'static [u8] { b" {main}\0" }
pub fn trace_file_not_string_literal() -> &'static [u8] {
    b"File name is not a string\0"
}
pub fn trace_line_not_int_literal() -> &'static [u8] { b"Line is not an int\0" }
pub fn trace_value_not_string_format() -> &'static [u8] {
    b"Value for %s is not a string\0"
}
pub fn trace_args_not_array_literal() -> &'static [u8] {
    b"args element is not an array\0"
}
pub fn trace_frame_not_array_format() -> &'static [u8] {
    b"Expected array for frame %lu\0"
}
pub fn trace_resource_literal() -> &'static [u8] { b"Resource id #\0" }
pub fn trace_array_literal() -> &'static [u8] { b"Array, \0" }
pub fn trace_object_open_literal() -> &'static [u8] { b"Object(\0" }
pub fn trace_object_close_literal() -> &'static [u8] { b"), \0" }
pub fn trace_arg_separator_literal() -> &'static [u8] { b", \0" }


/// Exception::__toString decisions: the getTraceAsString
/// result is usable only as a non-empty string (6);
/// TypeError/ArgumentCountError messages containing
/// ", called in " gain an " and defined" suffix; the
/// format differs by message emptiness; a previous
/// exception is joined with a Next separator.
pub fn exception_trace_usable(zv_type: i32, len: usize) -> bool {
    zv_type == 6 && len != 0
}
pub fn exception_trace_is_string(zv_type: i32) -> bool { zv_type == 6 }
pub fn exception_called_in_applies(
    is_type_error: bool,
    is_argument_count_error: bool,
    message_has_called_in: bool,
) -> bool {
    (is_type_error || is_argument_count_error) && message_has_called_in
}
pub fn exception_called_in_needle() -> &'static [u8] { b", called in \0" }
pub fn exception_and_defined_format() -> &'static [u8] { b"%S and defined\0" }
pub fn exception_main_trace_literal() -> &'static [u8] { b"#0 {main}\n\0" }
pub fn exception_tostring_format(has_message: bool) -> &'static [u8] {
    if has_message {
        b"%S: %S in %S:%ld\nStack trace:\n%S%s%S\0"
    } else {
        b"%S in %S:%ld\nStack trace:\n%S%s%S\0"
    }
}
pub fn exception_next_separator(prev_len: usize) -> &'static [u8] {
    if prev_len != 0 { b"\n\nNext \0" } else { b"\0" }
}
pub fn exception_gettraceasstring_name() -> &'static [u8] {
    b"gettraceasstring\0"
}


/// zend_exception_set_previous gates: missing operands
/// no-op; self-linking or unwind/graceful exits are
/// rejected (and released); the ancestor chain walk
/// continues while entries are objects (8) and rejects
/// on a cycle back to the exception; attachment happens
/// at the first null (1) previous slot.
pub fn exception_set_previous_missing(
    exception_null: bool,
    add_previous_null: bool,
) -> bool {
    exception_null || add_previous_null
}
pub fn exception_set_previous_rejected(
    same_object: bool,
    exception_unwind: bool,
    exception_graceful: bool,
    add_unwind: bool,
    add_graceful: bool,
) -> bool {
    same_object
        || exception_unwind
        || exception_graceful
        || add_unwind
        || add_graceful
}
pub fn exception_ancestor_is_object(zv_type: i32) -> bool { zv_type == 8 }
pub fn exception_previous_is_null(zv_type: i32) -> bool { zv_type == 1 }
/// zend_update_exception_properties gates: message/code/
/// previous are written only when provided (code non-zero).
pub fn exception_update_message(has_message: bool) -> bool { has_message }
pub fn exception_update_code(code: i64) -> bool { code != 0 }
pub fn exception_update_previous(has_previous: bool) -> bool { has_previous }
/// ErrorException constructor extra gates.
pub fn error_exception_update_filename(has_filename: bool) -> bool {
    has_filename
}
pub fn error_exception_update_lineno(lineno_is_null: bool) -> bool {
    !lineno_is_null
}


/// zend_exception_error dispatch: ParseError/CompileError
/// report as E_PARSE (4) / E_COMPILE_ERROR (64), both with
/// E_DONT_BAIL (1<<15); Throwables go through __toString;
/// unwind/graceful exits stay silent; anything else is an
/// uncaught-exception error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExceptionErrorKind { ParseOrCompile, Throwable, SilentExit, Uncaught }
pub fn exception_error_kind(
    is_parse_error: bool,
    is_compile_error: bool,
    is_throwable: bool,
    is_unwind_exit: bool,
    is_graceful_exit: bool,
) -> ExceptionErrorKind {
    if is_parse_error || is_compile_error {
        ExceptionErrorKind::ParseOrCompile
    } else if is_throwable {
        ExceptionErrorKind::Throwable
    } else if is_unwind_exit || is_graceful_exit {
        ExceptionErrorKind::SilentExit
    } else {
        ExceptionErrorKind::Uncaught
    }
}
pub fn exception_error_severity(is_parse_error: bool) -> i32 {
    (if is_parse_error { 4 } else { 64 }) | (1 << 15)
}
pub fn exception_severity_dont_bail(severity: i32) -> i32 {
    severity | (1 << 15)
}
/// The __toString result must be a string (6).
pub fn exception_tostring_is_string(zv_type: i32) -> bool { zv_type == 6 }
/// File/line are read for the nested-uncaught warning only
/// for Exception/Error instances.
pub fn exception_nested_reads_file(
    is_exception: bool,
    is_error: bool,
) -> bool {
    is_exception || is_error
}
/// A non-empty file string is passed to the error
/// reporter, otherwise null.
pub fn exception_file_usable(has_file: bool, len: usize) -> bool {
    has_file && len > 0
}
/// zend_throw_exception_object gates.
pub fn throw_object_missing(is_null: bool, zv_type: i32) -> bool {
    is_null || zv_type != 8
}
pub fn throw_object_not_throwable(
    ce_null: bool,
    is_throwable: bool,
) -> bool {
    ce_null || !is_throwable
}
/// Uncaught-message literals (NUL-terminated).
pub fn exception_tostring_not_string_format() -> &'static [u8] {
    b"%s::__toString() must return a string\0"
}
pub fn exception_uncaught_nested_format() -> &'static [u8] {
    b"Uncaught %s in exception handling during call to %s::__toString()\0"
}
pub fn exception_uncaught_format() -> &'static [u8] { b"Uncaught %S\n  thrown\0" }
pub fn exception_uncaught_named_format() -> &'static [u8] {
    b"Uncaught exception %s\0"
}
pub fn throw_need_object_literal() -> &'static [u8] {
    b"Need to supply an object when throwing an exception\0"
}
pub fn throw_not_throwable_literal() -> &'static [u8] {
    b"Cannot throw objects that do not implement Throwable\0"
}


/// Exception::__wakeup property sanitization: a non-null
/// (1) message that is not a string (6) is unset; a
/// non-null code that is neither int (4) nor string (6)
/// is unset. Type-mask form, as upstream.
pub fn exception_wakeup_unset_message(zv_type: i32) -> bool {
    zv_type != 1 && (1u32 << 6) & (1u32 << zv_type) == 0
}
pub fn exception_wakeup_unset_code(zv_type: i32) -> bool {
    zv_type != 1 && ((1u32 << 4) | (1u32 << 6)) & (1u32 << zv_type) == 0
}
/// Exception::__clone always throws.
pub fn exception_clone_literal() -> &'static [u8] {
    b"Cannot clone object using __clone()\0"
}


/// Exception::__construct parameter spec and the shared
/// FAILURE (-1) early-return gate for parse/update steps.
pub fn exception_construct_spec() -> &'static [u8] {
    b"|SlO!\0"
}
pub fn error_exception_construct_spec() -> &'static [u8] {
    b"|SllS!l!O!\0"
}
pub fn exception_construct_failed(result: i32) -> bool {
    result == -1
}
/// ErrorException: filename given but lineno null resets
/// the line property to 0.
pub fn error_exception_zero_lineno(lineno_is_null: bool, has_filename: bool) -> bool {
    lineno_is_null && has_filename
}


/// Exception getter/wakeup none-args gate, reference
/// unwrap (IS_REFERENCE = 10) and copy-addref flag test.
pub fn exception_none_args_rejected(num_args: u32) -> bool {
    num_args != 0
}
pub fn exception_unwrap_reference(zv_type: i32) -> bool {
    zv_type == 10
}
pub fn exception_copy_addref(type_info: u32, flags_mask: u32) -> bool {
    type_info & flags_mask != 0
}


/// Exception::getPrevious return addref decision: no
/// type flags -> none; reference (low byte 10) -> unwrap
/// then addref if inner flags set; otherwise direct.
#[derive(Debug, PartialEq, Eq)]
pub enum PreviousAddref {
    None,
    Direct,
    Unwrap,
}
pub fn exception_previous_addref(type_info: u32, flags_mask: u32) -> PreviousAddref {
    if type_info & flags_mask == 0 {
        PreviousAddref::None
    } else if type_info & 0xff == 10 {
        PreviousAddref::Unwrap
    } else {
        PreviousAddref::Direct
    }
}


/// Exception save/restore/clear decisions over
/// (has_prev, has_current) presence flags.
pub fn exception_save_link(has_prev: bool) -> bool {
    has_prev
}
pub fn exception_save_stash(has_current: bool) -> bool {
    has_current
}
#[derive(Debug, PartialEq, Eq)]
pub enum ExceptionRestore {
    LinkPrevious,
    PromotePrevious,
    Nothing,
}
pub fn exception_restore_decision(has_prev: bool, has_current: bool) -> ExceptionRestore {
    match (has_prev, has_current) {
        (true, true) => ExceptionRestore::LinkPrevious,
        (true, false) => ExceptionRestore::PromotePrevious,
        _ => ExceptionRestore::Nothing,
    }
}
pub fn exception_clear_release_prev(has_prev: bool) -> bool {
    has_prev
}
pub fn exception_clear_nothing(has_current: bool) -> bool {
    !has_current
}
/// is_handle_exception_set: no frame, no func, internal
/// function, or HANDLE_EXCEPTION opcode.
pub fn handle_exception_set(
    no_frame: bool,
    no_func: bool,
    is_internal: bool,
    is_handle_opcode: bool,
) -> bool {
    no_frame || no_func || is_internal || is_handle_opcode
}


/// zend_throw_exception_internal decisions: unwind-exit
/// previous discards the new exception; parse/compile
/// error without a frame returns silently; user handler
/// applies only for defined handler and non-exit types.
pub fn throw_internal_discard(has_previous: bool, previous_is_unwind: bool) -> bool {
    has_previous && previous_is_unwind
}
pub fn throw_internal_return_after_link(has_previous: bool) -> bool {
    has_previous
}
pub fn throw_internal_silent_parse_error(
    has_exception: bool,
    is_parse_error: bool,
    is_compile_error: bool,
) -> bool {
    has_exception && (is_parse_error || is_compile_error)
}
pub fn throw_internal_user_handler(
    handler_defined: bool,
    is_unwind: bool,
    is_graceful: bool,
) -> bool {
    handler_defined && !is_unwind && !is_graceful
}
pub fn throw_no_stack_frame_literal() -> &'static [u8] {
    b"Exception thrown without a stack frame\0"
}


/// zend_default_exception_new decisions: trace fetched
/// only with a frame, ignore-args option value, and
/// executed vs compiled filename/line source (parse and
/// compile errors use compiled location when present).
pub fn exception_fetch_trace(has_frame: bool) -> bool {
    has_frame
}
pub fn exception_trace_options(ignore_args: bool, ignore_args_flag: i32) -> i32 {
    if ignore_args {
        ignore_args_flag
    } else {
        0
    }
}
pub fn exception_use_executed_location(
    is_parse_or_compile: bool,
    compiled_filename_is_null: bool,
) -> bool {
    !is_parse_or_compile || compiled_filename_is_null
}
/// zend_update_property_num_checked hooked-property gate
/// and scope fallback; update-properties pending return.
pub fn exception_hooked_props(num_hooked_props: u32) -> bool {
    num_hooked_props > 0
}
pub fn exception_scope_fallback(scope_is_null: bool) -> bool {
    scope_is_null
}
pub fn exception_pending_return(has_exception: bool) -> bool {
    has_exception
}


/// Default exception registration names and
/// zend_throw_exception_zstr / zend_throw_exception /
/// zend_throw_error_exception decisions.
pub fn unwind_exit_name() -> &'static [u8] {
    b"UnwindExit\0"
}
pub fn graceful_exit_name() -> &'static [u8] {
    b"GracefulExit\0"
}
pub fn throw_default_ce(ce_is_null: bool) -> bool {
    ce_is_null
}
pub fn throw_update_message(has_message: bool) -> bool {
    has_message
}
pub fn throw_update_code(code: i64) -> bool {
    code != 0
}
pub fn throw_make_message(has_message: bool) -> bool {
    has_message
}
pub fn throw_release_message(has_message: bool) -> bool {
    has_message
}
pub fn throw_error_update_severity(has_ce: bool, is_error_exception: bool) -> bool {
    has_ce && is_error_exception
}


/// zend_exception_set_previous chain walk: ancestor
/// cycle detection and loop continuation.
pub fn exception_ancestor_cycle(same_object: bool) -> bool {
    same_object
}
pub fn exception_chain_continue(same_object: bool) -> bool {
    !same_object
}


/// Uncaught-exception format and unwind/graceful exit
/// class-entry identity tests.
pub fn exception_uncaught_prefix_format() -> &'static [u8] {
    b"%s: Uncaught %s\0"
}
pub fn is_unwind_exit_ce(ce_matches: bool) -> bool {
    ce_matches
}
pub fn is_graceful_exit_ce(ce_matches: bool) -> bool {
    ce_matches
}


/// zend_exception_error __toString result handling:
/// only when no new exception is pending, and nested
/// reporting only when one is.
pub fn exception_error_tostring_usable(has_exception: bool) -> bool {
    !has_exception
}
pub fn exception_error_nested(has_exception: bool) -> bool {
    has_exception
}


/// zend_error_zstr_at type handling: orig_type masked by
/// E_ALL (30719, dropping E_DONT_BAIL 1<<15 and above);
/// recorded errors flush before a bailout fatal
/// (E_FATAL_ERRORS 4437 without dont-bail) when any are
/// pending; after recording, non-fatal or dont-bail
/// errors return immediately. The adapter passes the
/// dont-bail test on the already-masked type, so it is
/// always false there; that existing shape is kept.
pub fn error_type_masked(orig_type: i32) -> i32 {
    orig_type & 30719
}
pub fn error_is_fatal(type_: i32) -> bool {
    type_ & 4437 != 0
}
pub fn error_flush_recorded(type_: i32, dont_bail: bool,
    num_errors: u32) -> bool {
    error_is_fatal(type_) && !dont_bail && num_errors != 0
}
pub fn error_recorded_return(type_: i32, dont_bail: bool) -> bool {
    !error_is_fatal(type_) || dont_bail
}


/// zend_error_zstr_at pending-exception / fatal-backtrace
/// branch: a pending exception is reported first unless
/// delayed-OOM handling (state 2) owns it; only a fatal
/// type walks to the user frame. Otherwise the fatal
/// backtrace is fetched when enabled for a fatal type,
/// with DEBUG_BACKTRACE_IGNORE_ARGS (2) when configured.
pub fn error_pending_exception(has_exception: bool,
    oom_state: i32) -> bool {
    has_exception && oom_state != 2
}
pub fn error_fatal_backtrace(backtrace_on: bool,
    type_: i32) -> bool {
    backtrace_on && error_is_fatal(type_)
}
pub fn error_backtrace_options(ignore_args: bool) -> i32 {
    if ignore_args { 2 } else { 0 }
}


/// zend_error_zstr_at user-handler dispatch: the default
/// callback runs when no handler is set (IS_UNDEF 0), the
/// handler reporting mask excludes the type, or error
/// handling is not EH_NORMAL (0); core/compile/parse
/// types (1, 4, 16, 32, 64, 128) always bypass the user
/// handler even when one is set.
pub fn error_use_default_cb(handler_type: i32,
    handler_reporting: i32, type_: i32,
    error_handling: i32) -> bool {
    handler_type == 0 || handler_reporting & type_ == 0
        || error_handling != 0
}
pub fn error_bypasses_user_handler(type_: i32) -> bool {
    matches!(type_, 1 | 4 | 16 | 32 | 64 | 128)
}


/// zend_error_zstr_at handler outcome: a handler return
/// of exactly false (IS_FALSE 2) falls through to the
/// default callback, as does a failed call with no
/// pending exception; the saved handler is restored only
/// when the slot is still IS_UNDEF (0). A parse error
/// (E_PARSE 4) sets exit status 255 unless it came from
/// eval (ZEND_INCLUDE_OR_EVAL 73 with extended ZEND_EVAL
/// 1 in a user function).
pub fn error_handler_fell_through(retval_type: i32) -> bool {
    retval_type == 2
}
pub fn error_handler_failed_cb(has_exception: bool) -> bool {
    !has_exception
}
pub fn error_restore_handler(handler_type: i32) -> bool {
    handler_type == 0
}
pub fn error_parse_sets_exit(type_: i32, in_eval: bool) -> bool {
    type_ == 4 && !in_eval
}
pub fn error_in_eval(has_frame: bool, has_func: bool,
    func_type: i32, opcode: i32, extended: u32) -> bool {
    has_frame && has_func && func_type != 1 && opcode == 73
        && extended == 1
}


/// get_filename_lineno dispatch: core types (16, 32)
/// have no location; the located types (1, 2, 4, 8, 64,
/// 128, 256, 512, 1024, 4096, 8192, 16384) take the
/// compiled location while compiling, else the executed
/// location while executing, else none. The default
/// callback label masks E_DONT_BAIL via E_ALL first, and
/// display is suppressed when the type is outside
/// error_reporting unless it is a core type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrorLocation { None, Compiled, Executed }
pub fn error_location(type_: i32, compiling: bool,
    executing: bool) -> ErrorLocation {
    match type_ {
        1 | 2 | 4 | 8 | 64 | 128 | 256 | 512 | 1024 | 4096
        | 8192 | 16384 => {
            if compiling { ErrorLocation::Compiled }
            else if executing { ErrorLocation::Executed }
            else { ErrorLocation::None }
        }
        _ => ErrorLocation::None,
    }
}
pub fn error_type_label(type_: i32) -> &'static str {
    match error_type_masked(type_) {
        1 | 16 | 64 | 256 => "Fatal error",
        4096 => "Recoverable fatal error",
        2 | 512 | 32 | 128 => "Warning",
        4 => "Parse error",
        8 | 1024 => "Notice",
        8192 | 16384 => "Deprecated",
        _ => "Unknown error",
    }
}
pub fn error_display_suppressed(error_reporting: i32,
    type_: i32) -> bool {
    let t = error_type_masked(type_);
    error_reporting & t == 0 && t & (16 | 32) == 0
}


/// zend_throw_error dispatch: a null class defaults to
/// Error, the unwind sentinel (-1) suppresses the throw,
/// and the exception is thrown only with a live frame
/// outside compilation (otherwise a noreturn error).
/// zend_illegal_container_offset: BP_VAR_IS (3) isset
/// wording, BP_VAR_UNSET (5) unset wording with the
/// string-container special case, else access wording.
pub fn throw_error_default_ce(ce_is_null: bool) -> bool {
    ce_is_null
}
pub fn throw_error_suppressed(is_unwind_sentinel: bool) -> bool {
    is_unwind_sentinel
}
pub fn throw_error_throws(has_frame: bool,
    in_compilation: bool) -> bool {
    has_frame && !in_compilation
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IllegalOffset { Isset, UnsetString, Unset, Access }
pub fn illegal_offset_kind(bp_type: i32,
    container_is_string: bool) -> IllegalOffset {
    match bp_type {
        3 => IllegalOffset::Isset,
        5 if container_is_string => IllegalOffset::UnsetString,
        5 => IllegalOffset::Unset,
        _ => IllegalOffset::Access,
    }
}
pub fn illegal_offset_isset_format() -> &'static [u8] {
    b"Cannot access offset of type %s in isset or empty\0"
}
pub fn illegal_offset_unset_string_literal() -> &'static [u8] {
    b"Cannot unset string offsets\0"
}
pub fn illegal_offset_unset_format() -> &'static [u8] {
    b"Cannot unset offset of type %s on %s\0"
}
pub fn illegal_offset_access_format() -> &'static [u8] {
    b"Cannot access offset of type %s on %s\0"
}


/// zend_user_exception_handler / zend_execute_script
/// decisions: unwind-exit skips the user handler; a
/// successful handler call releases any new exception
/// and the old one, a failed call restores the old
/// exception; the stacked handler is restored only when
/// the slot is IS_UNDEF (0) and a stack entry exists.
/// Script execution records included files, handles
/// delayed OOM in any non-NONE state, and reports an
/// unhandled exception after the user handler chance.
pub fn user_exception_handler_skip(is_unwind: bool) -> bool {
    is_unwind
}
pub fn user_exception_handler_release_new(
    has_exception: bool) -> bool {
    has_exception
}
pub fn user_exception_handler_restore_stack(
    handler_type: i32, has_stack_entry: bool) -> bool {
    handler_type == 0 && has_stack_entry
}
pub fn execute_script_record_included(
    has_opened_path: bool) -> bool {
    has_opened_path
}
pub fn execute_script_handle_oom(oom_state: i32) -> bool {
    oom_state != 0
}
pub fn execute_script_user_handler(has_exception: bool,
    handler_type: i32) -> bool {
    has_exception && handler_type != 0
}
pub fn execute_script_report(has_exception: bool) -> bool {
    has_exception
}
pub fn execute_script_require_failed(type_: i32) -> bool {
    type_ == 8
}


/// zend.c lifecycle decisions: zenderror throws only
/// with no pending exception; bailout without an address
/// exits -1 with its format; extension version info
/// length is the 20-byte frame plus the four field
/// lengths, formatted "    with %s v%s, %s, by %s\n";
/// activation zeroes the map_ptr table only when
/// entries exist.
pub fn zenderror_throws(has_exception: bool) -> bool {
    !has_exception
}
pub fn bailout_without_address(has_address: bool) -> bool {
    !has_address
}
pub fn bailout_no_address_format() -> &'static [u8] {
    b"%s(%d) : Bailed out without a bailout address!\0"
}
pub fn bailout_exit_code() -> i32 { -1 }
pub fn version_info_length(name: usize, version: usize,
    copyright: usize, author: usize) -> u32 {
    (20usize.wrapping_add(name).wrapping_add(version)
        .wrapping_add(copyright).wrapping_add(author)) as u32
}
pub fn version_info_format() -> &'static [u8] {
    b"    with %s v%s, %s, by %s\n\0"
}
pub fn activate_clear_map_ptr(map_ptr_last: usize) -> bool {
    map_ptr_last != 0
}


/// zend_execute_API.c active-name decisions: class name
/// applies to user (2) and internal (1) functions, space
/// is "::" only with a scope; function name is the name,
/// "main" for a nameless user function, null otherwise;
/// frameless icall opcodes are 204..=207; member string
/// needs scope and name; arg name rejects a null function,
/// arg 0 and arg past num_args, and reads user arg_info
/// for user functions or the USER_ARG_INFO flag (1<<26).
pub fn active_class_applies(func_type: i32) -> bool {
    func_type == 2 || func_type == 1
}
pub fn active_class_space_literal(has_scope: bool)
    -> &'static [u8] {
    if has_scope { b"::\0" } else { b"\0" }
}
pub fn active_empty_literal() -> &'static [u8] { b"\0" }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActiveFunctionName { Name, Main, Null }
pub fn active_function_name_decision(func_type: i32,
    has_name: bool) -> ActiveFunctionName {
    match func_type {
        2 if has_name => ActiveFunctionName::Name,
        2 => ActiveFunctionName::Main,
        1 => ActiveFunctionName::Name,
        _ => ActiveFunctionName::Null,
    }
}
pub fn active_main_literal() -> &'static [u8] { b"main\0" }
pub fn frameless_icall_opcode(opcode: i32) -> bool {
    (204..=207).contains(&opcode)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FunctionOrMethodName { Member, Name, Main }
pub fn function_or_method_name_decision(has_scope: bool,
    has_name: bool) -> FunctionOrMethodName {
    if has_scope && has_name {
        FunctionOrMethodName::Member
    } else if has_name {
        FunctionOrMethodName::Name
    } else {
        FunctionOrMethodName::Main
    }
}
pub fn arg_name_rejected(func_is_null: bool, arg_num: u32,
    num_args: u32) -> bool {
    func_is_null || arg_num == 0 || num_args < arg_num
}
pub fn arg_name_user_info(func_type: i32, fn_flags: u32)
    -> bool {
    func_type == 2 || fn_flags & (1 << 26) != 0
}


/// zend_execute_API.c executed-location decisions: the
/// frame walk skips null funcs and internal (1) frames;
/// a lineno override applies unless it is -1; the
/// pre-exception opline is used only with a pending
/// exception on HANDLE_EXCEPTION (149) at lineno 0;
/// scope returns at the first frame whose func is
/// non-internal or carries a scope.
pub fn executed_no_file_literal() -> &'static [u8] {
    b"[no active file]\0"
}
pub fn executed_frame_skip(func_is_null: bool,
    func_type: i32) -> bool {
    func_is_null || func_type == 1
}
pub fn lineno_override_applies(lineno_override: i64)
    -> bool {
    lineno_override != -1
}
pub fn lineno_use_before_exception(has_exception: bool,
    opcode: i32, lineno: u32, has_before: bool) -> bool {
    has_exception && opcode == 149 && lineno == 0
        && has_before
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExecutedScope { Null, Return, Walk }
pub fn executed_scope_decision(ex_is_null: bool,
    func_is_null: bool, func_type: i32, has_scope: bool)
    -> ExecutedScope {
    if ex_is_null {
        ExecutedScope::Null
    } else if !func_is_null
        && (func_type != 1 || has_scope) {
        ExecutedScope::Return
    } else {
        ExecutedScope::Walk
    }
}
pub fn is_executing_decision(has_current: bool) -> bool {
    has_current
}


/// zend_execute_API.c class lookup decisions: the
/// valid-chars table admits digits, letters, underscore,
/// backslash and bytes >= 0x80; the ce cache is usable
/// when (refcount - 1) / ptr_size is below map_ptr_last;
/// a leading backslash is stripped, a lone backslash or
/// empty name fails; unlinked classes need the allow
/// flag (0x400) or nearly-linked allow (0x800) plus the
/// nearly-linked ce flag (1<<20); the cache is stored
/// outside compilation or for immutable (1<<7) classes;
/// autoload is skipped for NO_AUTOLOAD (0x80) or while
/// compiling, and invalid names never autoload.
pub fn class_name_char_valid(c: u8) -> bool {
    const VALID: [u32; 8] = [
        0, 0x3ff0000, 0x97fffffe, 0x7fffffe,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
    ];
    VALID[(c as usize) / 32] >> (c as usize & 31) & 1 != 0
}
pub fn lookup_cache_usable(has_cache: bool, refcount: u32,
    ptr_size: usize, map_ptr_last: usize) -> bool {
    has_cache
        && (refcount.wrapping_sub(1) as usize) / ptr_size
            < map_ptr_last
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LookupName {
    Key, Empty, BackslashOnly, StripBackslash, Tolower,
}
pub fn lookup_name_decision(has_key: bool, len: usize,
    first_byte: u8) -> LookupName {
    if has_key {
        LookupName::Key
    } else if len == 0 {
        LookupName::Empty
    } else if first_byte == b'\\' {
        if len == 1 {
            LookupName::BackslashOnly
        } else {
            LookupName::StripBackslash
        }
    } else {
        LookupName::Tolower
    }
}
pub fn lookup_unlinked_allowed(flags: u32, ce_flags: u32)
    -> bool {
    flags & 0x400 != 0
        || flags & 0x800 != 0 && ce_flags & (1 << 20) != 0
}
pub fn lookup_ce_cache_store(ce_cache: u32,
    in_compilation: bool, ce_flags: u32) -> bool {
    ce_cache != 0
        && (!in_compilation || ce_flags & (1 << 7) != 0)
}
pub fn lookup_no_autoload(flags: u32, compiling: bool)
    -> bool {
    flags & 0x80 != 0 || compiling
}
pub fn lookup_invalid_name_rejected(has_key: bool,
    has_cache: bool, valid: bool) -> bool {
    !has_key && !has_cache && !valid
}


/// zend_execute_API.c class fetch decisions: sub-type is
/// the low nibble; silent fetch (0x100) reports nothing;
/// a pending exception reports uncaught only without
/// the exception flag (0x200); not-found wording picks
/// interface (5), trait (6) or class.
pub fn fetch_class_sub_type(fetch_type: u32) -> u32 {
    fetch_type & 0xf
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FetchErrorReport {
    Silent, Uncaught, Pending, Throw,
}
pub fn fetch_error_report(fetch_type: u32,
    has_exception: bool) -> FetchErrorReport {
    if fetch_type & 0x100 != 0 {
        FetchErrorReport::Silent
    } else if has_exception {
        if fetch_type & 0x200 == 0 {
            FetchErrorReport::Uncaught
        } else {
            FetchErrorReport::Pending
        }
    } else {
        FetchErrorReport::Throw
    }
}
pub fn fetch_not_found_format(fetch_type: u32)
    -> &'static [u8] {
    match fetch_type & 0xf {
        5 => b"Interface \"%s\" not found\0",
        6 => b"Trait \"%s\" not found\0",
        _ => b"Class \"%s\" not found\0",
    }
}
pub fn fetch_during_literal() -> &'static [u8] {
    b"During class fetch\0"
}
pub fn fetch_self_no_scope_literal() -> &'static [u8] {
    b"Cannot access \"self\" when no class scope is active\0"
}
pub fn fetch_parent_no_scope_literal() -> &'static [u8] {
    b"Cannot access \"parent\" when no class scope is active\0"
}
pub fn fetch_parent_no_parent_literal() -> &'static [u8] {
    b"Cannot access \"parent\" when current class scope has no parent\0"
}
pub fn fetch_static_no_scope_literal() -> &'static [u8] {
    b"Cannot access \"static\" when no class scope is active\0"
}


/// zend_execute_API.c symbol-table decisions: the
/// HAS_SYMBOL_TABLE call flag is 1<<20; compiled vars
/// exist iff last_var is nonzero; attach copies through
/// an indirect (12) entry, copies a plain entry, or
/// creates an undef entry; detach deletes undef (0)
/// vars and updates the rest; set_local_var walks to
/// the first user frame, scans compiled vars only
/// without a symbol table, and forces a rebuild only
/// when asked.
pub fn symtable_present(type_info: u32) -> bool {
    type_info & (1 << 20) != 0
}
pub fn symtable_flag_bit() -> u32 { 1 << 20 }
pub fn compiled_vars_present(last_var: i32) -> bool {
    last_var != 0
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttachVar { Indirect, Plain, Create }
pub fn attach_var_decision(found: bool, zv_type: i32)
    -> AttachVar {
    if !found {
        AttachVar::Create
    } else if zv_type == 12 {
        AttachVar::Indirect
    } else {
        AttachVar::Plain
    }
}
pub fn detach_var_delete(var_type: i32) -> bool {
    var_type == 0
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SetLocalVar { Scan, ForceRebuild, UpdateInd, Fail }
pub fn set_local_var_decision(has_frame: bool,
    has_symtable: bool, force: bool) -> SetLocalVar {
    if !has_frame {
        SetLocalVar::Fail
    } else if has_symtable {
        SetLocalVar::UpdateInd
    } else if force {
        SetLocalVar::ForceRebuild
    } else {
        SetLocalVar::Scan
    }
}
pub fn set_local_var_name_match(hash_equal: bool,
    content_equal: bool) -> bool {
    hash_equal && content_equal
}


/// zend_execute_API.c called-scope/eval/timeout
/// decisions: the scope walk returns the object ce for
/// an object This (8), the stored ce next, null at a
/// user or scoped frame, else walks; eval wraps code in
/// "return ...;" only when a retval is wanted and
/// handles exceptions only when asked and pending;
/// timeout wording pluralises except at one second.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CalledScopePick { ObjectCe, Ce, Null, Walk }
pub fn called_scope_decision(this_type: i32, has_ce: bool,
    func_is_null: bool, func_type: i32, has_scope: bool)
    -> CalledScopePick {
    if this_type == 8 {
        CalledScopePick::ObjectCe
    } else if has_ce {
        CalledScopePick::Ce
    } else if !func_is_null
        && (func_type != 1 || has_scope) {
        CalledScopePick::Null
    } else {
        CalledScopePick::Walk
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThisObjectPick { Object, Null, Walk }
pub fn this_object_decision(this_type: i32,
    func_is_null: bool, func_type: i32, has_scope: bool)
    -> ThisObjectPick {
    if this_type == 8 {
        ThisObjectPick::Object
    } else if !func_is_null
        && (func_type != 1 || has_scope) {
        ThisObjectPick::Null
    } else {
        ThisObjectPick::Walk
    }
}
pub fn eval_wrap_return(retval_is_null: bool) -> bool {
    !retval_is_null
}
pub fn eval_return_prefix() -> &'static [u8] {
    b"return \0"
}
pub fn eval_return_suffix() -> &'static [u8] { b";\0" }
pub fn eval_handle_exception(handle: bool,
    has_exception: bool) -> bool {
    handle && has_exception
}
pub fn timeout_format() -> &'static [u8] {
    b"Maximum execution time of %ld second%s exceeded\0"
}
pub fn timeout_plural_literal(seconds: i64)
    -> &'static [u8] {
    if seconds == 1 { b"\0" } else { b"s\0" }
}
pub fn timeout_unknown_literal() -> &'static [u8] {
    b"Unknown\0"
}


/// zend_execute_API.c zend_call_function head decisions:
/// inactive executor fails; a nonzero delayed-OOM state
/// is handled first; a pending exception short-circuits;
/// the callable check runs when the cache or its handler
/// is missing; static (1<<4) or object-less calls pass
/// the called scope, others the object; deprecated
/// functions carry 1<<11.
pub fn call_inactive(active: bool) -> bool { !active }
pub fn delayed_oom_pending(state: u32) -> bool {
    state != 0
}
pub fn call_pending_exception(has_exception: bool)
    -> bool {
    has_exception
}
pub fn call_cache_missing(cache_is_null: bool,
    handler_is_null: bool) -> bool {
    cache_is_null || handler_is_null
}
pub fn invalid_callback_format() -> &'static [u8] {
    b"Invalid callback %s, %s\0"
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CallObject { CalledScope, Object }
pub fn call_object_decision(fn_flags: u32,
    object_is_null: bool) -> CallObject {
    if fn_flags & (1 << 4) != 0 || object_is_null {
        CallObject::CalledScope
    } else {
        CallObject::Object
    }
}
pub fn call_deprecated(fn_flags: u32) -> bool {
    fn_flags & (1 << 11) != 0
}


/// zend_execute_API.c cleanup/dtor decisions: persistent
/// constants (flag bit 0 in the low byte), internal
/// functions and classes (type 1) survive the
/// non-persistent sweep; observer fcall-end fires only
/// for the observed frame; zval dtors run only for
/// refcounted type flags reaching zero; rethrow swaps
/// the opline unless already HANDLE_EXCEPTION (149).
pub fn clean_constant_keep(constant_flags: u32) -> i32 {
    if constant_flags & 0xff & 1 != 0 { 0 } else { 1 }
}
pub fn clean_function_keep(func_type: i32) -> i32 {
    if func_type == 1 { 0 } else { 1 }
}
pub fn clean_class_keep(ce_type: i32) -> i32 {
    if ce_type == 1 { 0 } else { 1 }
}
pub fn observer_fcall_end_applies(same_frame: bool)
    -> bool {
    same_frame
}
pub fn zval_dtor_candidate(type_flags: i32) -> bool {
    type_flags != 0
}
pub fn zval_dtor_run(type_flags: i32, refcount: u32)
    -> bool {
    type_flags != 0 && refcount == 0
}
pub fn rethrow_swap_opline(opcode: i32) -> bool {
    opcode != 149
}


/// zend_execute_API.c destructor/shutdown decisions:
/// indirect (12) zvals deref before destruction; the
/// destructor sweep removes only objects (8) at
/// refcount one; throw-or-error throws when the fetch
/// exception flag (0x200) is set, else fatals, both
/// through "%s"; the shutdown loop repeats while the
/// symbol count keeps changing.
pub fn dtor_deref_indirect(zv_type: i32) -> bool {
    zv_type == 12
}
pub fn call_destructor_apply(zv_type: i32,
    refcount: u32) -> i32 {
    if zv_type == 8 && refcount == 1 { 1 } else { 0 }
}
pub fn throw_or_error_throws(fetch_type: i32) -> bool {
    fetch_type & 0x200 != 0
}
pub fn percent_s_format() -> &'static [u8] { b"%s\0" }
pub fn shutdown_destructors_repeat(before: u32,
    after: u32) -> bool {
    before != after
}


/// zend_execute_API.c zval_update_constant decisions:
/// only constant-AST zvals (11) update; a plain constant
/// AST (65) resolves by name, anything else evaluates;
/// refcounted results addref when not persistent-flagged
/// (1<<7) or objects (gc type 8), else copy-ctor; an AST
/// is refcounted unless immutable (1<<6).
pub fn constant_ast_applies(zv_type: i32) -> bool {
    zv_type == 11
}
pub fn constant_ast_plain(kind: i32) -> bool {
    kind == 65
}
pub fn constant_copy_addref(type_info: u32,
    gc_flags: u32, gc_type: i32) -> bool {
    type_info & 0xff00 != 0
        && (gc_flags & (1 << 7) == 0 || gc_type == 8)
}
pub fn constant_copy_ctor(type_info: u32,
    gc_flags: u32, gc_type: i32) -> bool {
    type_info & 0xff00 != 0
        && !(gc_flags & (1 << 7) == 0 || gc_type == 8)
}
pub fn ast_refcounted(gc_flags: u32) -> bool {
    gc_flags & (1 << 6) == 0
}
pub fn constant_eval_failed(result: i32) -> bool {
    result != 0
}


/// zend_execute_API.c known-call decisions: FAILURE is
/// -1; the couldn't-execute message joins scope and
/// method with "::" only when scoped; method-if-exists
/// probes callability with flag 1<<1 and builds the
/// method zval as interned string (6) or refcounted
/// string (6 | 1<<8) by the immutable gc flag (1<<6).
pub fn known_call_failed(result: i32) -> bool {
    result == -1
}
pub fn couldnt_execute_format() -> &'static [u8] {
    b"Couldn't execute method %s%s%s\0"
}
pub fn known_scope_separator(has_scope: bool)
    -> &'static [u8] {
    if has_scope { b"::\0" } else { b"\0" }
}
pub fn method_if_exists_flags() -> u32 { 1 << 1 }
pub fn method_string_type_info(gc_flags: u32) -> u32 {
    if gc_flags & (1 << 6) != 0 { 6 } else { 6 | (1 << 8) }
}


/// zend_execute_API.c executor shutdown decisions: fast
/// shutdown needs the zend allocator and no full tables
/// cleanup; values cleanup runs only when not fast, and
/// full cleanup only when requested; resource shutdown
/// sets EG flag 1<<2; persistent table entries end at
/// the recorded count and compaction moves only when
/// source and destination differ.
pub fn fast_shutdown_decision(is_zend_mm: bool,
    full_tables_cleanup: bool) -> bool {
    is_zend_mm && !full_tables_cleanup
}
pub fn shutdown_values_applies(fast_shutdown: bool)
    -> bool {
    !fast_shutdown
}
pub fn eg_flags_resource_shutdown(flags: u8) -> u8 {
    flags | (1 << 2)
}
pub fn persistent_boundary(idx: u32, count: u32) -> bool {
    idx == count
}
pub fn table_compact_move(j: u32, i: u32) -> bool {
    j != i
}


/// zend_execute_API.c VM stack/release decisions: a
/// call frame extends the stack when used exceeds the
/// remaining space; used slots are frame slot plus args
/// plus temporaries, plus compiled vars beyond the
/// passed args for user functions; allocated frames
/// carry 1<<18; object/array release destroys at
/// refcount zero unless immutable (1<<6), and possible
/// GC roots have no type/flag bits outside the mask.
pub fn vm_stack_extend_needed(used: u32, avail: u32)
    -> bool {
    used > avail
}
pub fn vm_calc_used_slots(frame_slot: u32, num_args: u32,
    t: u32, func_type: i32, last_var: u32,
    op_num_args: u32) -> u32 {
    let mut used = frame_slot
        .wrapping_add(num_args)
        .wrapping_add(t);
    if func_type != 1 {
        used = used.wrapping_add(
            last_var.wrapping_sub(
                if op_num_args < num_args {
                    op_num_args
                } else {
                    num_args
                },
            ),
        );
    }
    used
}
pub fn vm_free_args_applies(num_args: u32) -> bool {
    num_args > 0
}
pub fn vm_frame_allocated(call_info: u32) -> bool {
    call_info & (1 << 18) != 0
}
pub fn vm_extend_frame_fits(avail: u32,
    additional: u32) -> bool {
    avail > additional
}
pub fn active_function_internal(func_type: i32) -> bool {
    func_type == 1
}
pub fn object_release_destroy(refcount: u32) -> bool {
    refcount == 0
}
pub fn gc_possible_root_applies(type_info: u32) -> bool {
    type_info & (0xfffffc00 | (1 << 4)) == 0
}
pub fn array_release_applies(gc_flags: u32) -> bool {
    gc_flags & (1 << 6) == 0
}
pub fn hash_release_persistent(gc_flags: u32) -> bool {
    gc_flags & (1 << 7) != 0
}


/// zend_execute.c copy/assign decisions: reference
/// unwrap keys on IS_REFERENCE (10; the operand-type
/// macro arm is dead in this translation unit, kept
/// as-is); the IS_CONST addref arm is likewise dead,
/// const/CV operands addref when type flags are set
/// (mask 0xff00); a released reference frees at
/// refcount zero; assign goes through the typed-ref
/// path when the reference has typed sources.
pub fn ztype_is_reference(ztype: i32) -> bool {
    ztype == 10
}
pub fn copy_dead_const_branch() -> bool {
    false
}
pub fn copy_addref_const_cv(value_type: i32) -> bool {
    value_type & (1 | 8) != 0
}
pub fn type_info_has_flags(type_info: u32) -> bool {
    type_info & 0xff00 != 0
}
pub fn copy_ref_release_applies(ref_present: bool)
    -> bool {
    ref_present
}
pub fn refcount_reached_zero(refcount: u32) -> bool {
    refcount == 0
}
pub fn assign_has_type_flags(type_flags: i32) -> bool {
    type_flags != 0
}
pub fn assign_typed_ref_applies(sources_present: bool)
    -> bool {
    sources_present
}


/// zend_execute.c cast decisions: (object) takes the
/// array path for IS_ARRAY (7), scalar path otherwise
/// except IS_NULL (1), warning on NaN double (5);
/// immutable arrays (flag 1<<6) duplicate; (array)
/// takes the scalar wrap for const operands,
/// non-objects and Closures, empty array for null,
/// the std-properties fast path when the handler set
/// is the standard one and lazy state allows, else
/// get_properties_for with the symtable conversion
/// flag from defaults/handlers/flag 1<<5.
pub fn cast_object_array_path(ztype: i32) -> bool {
    ztype == 7
}
pub fn cast_scalar_path(ztype: i32) -> bool {
    ztype != 1
}
pub fn cast_nan_warning(ztype: i32, is_nan: bool)
    -> bool {
    ztype == 5 && is_nan
}
pub fn cast_array_immutable_dup(gc_flags: u32) -> bool {
    gc_flags & (1 << 6) != 0
}
pub fn cast_array_wrap_path(op1_type: i32, ztype: i32,
    is_closure: bool) -> bool {
    op1_type == 1 || ztype != 8 || is_closure
}
pub fn cast_array_std_fast(properties_present: bool,
    has_get_properties_for: bool,
    std_get_properties: bool, lazy_proxy: bool,
    lazy_initialized: bool) -> bool {
    !properties_present && !has_get_properties_for
        && std_get_properties
        && (!lazy_proxy || !lazy_initialized)
}
pub fn cast_array_symtable_convert(
    default_properties: bool, non_std_handlers: bool,
    gc_flags: u32) -> bool {
    default_properties || non_std_handlers
        || gc_flags & (1 << 5) != 0
}
pub fn cast_addref_const(op1_type: i32) -> bool {
    op1_type == 1
}


/// zend_execute.c VM stack/access decisions: extra
/// args free under call flag 1<<19, count is passed
/// minus declared; a stack extend page is one page
/// when the request fits page minus header, else the
/// request plus header rounded up to page size;
/// ctor-failed sets flag bit 1<<8; a method is
/// inaccessible when not public (1<<0), scope differs
/// and it is private (1<<2) or protected check fails;
/// stack overflow is position at or below the limit.
pub fn vm_extra_args_applies(call_info: u32) -> bool {
    call_info & (1 << 19) != 0
}
pub fn vm_extra_args_count(num_args: u32,
    declared: u32) -> u32 {
    num_args.wrapping_sub(declared)
}
pub fn vm_extend_page_size(size: usize,
    page_size: usize, header_bytes: usize) -> usize {
    if size < page_size.wrapping_sub(header_bytes) {
        page_size
    } else {
        size.wrapping_add(header_bytes)
            .wrapping_add(page_size.wrapping_sub(1))
            & !page_size.wrapping_sub(1)
    }
}
pub fn object_ctor_failed_type_info(type_info: u32)
    -> u32 {
    type_info | (1 << 8)
}
pub fn method_accessible_denied(fn_flags: u32,
    same_scope: bool, protected_ok: bool) -> bool {
    fn_flags & (1 << 0) == 0 && !same_scope
        && (fn_flags & (1 << 2) != 0 || !protected_ok)
}
pub fn call_stack_overflowed(position: usize,
    limit: usize) -> bool {
    position <= limit
}


/// zend_execute.c operand-fetch decisions: undef is
/// type 0, indirect is type 12; CV lookup by BP_VAR
/// kind (R=0, W=1, RW=2, IS=3, UNSET=5) warns and
/// returns uninitialized for R/UNSET, silently
/// uninitialized for IS, warns then nulls for RW,
/// nulls for W; operand dispatch keys on IS_CONST=1,
/// IS_TMP_VAR=2, IS_VAR=4, IS_CV=8.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CvLookup {
    WarnUninitialized,
    SilentUninitialized,
    WarnThenNull,
    Null,
    Keep,
}
pub fn ztype_is_undef(ztype: i32) -> bool {
    ztype == 0
}
pub fn ztype_is_indirect(ztype: i32) -> bool {
    ztype == 12
}
pub fn cv_lookup_dispatch(bp_var: i32) -> CvLookup {
    match bp_var {
        0 | 5 => CvLookup::WarnUninitialized,
        3 => CvLookup::SilentUninitialized,
        2 => CvLookup::WarnThenNull,
        1 => CvLookup::Null,
        _ => CvLookup::Keep,
    }
}
pub fn cv_write_kind(bp_var: i32) -> bool {
    bp_var == 1
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OperandFetch {
    Tmp,
    Var,
    VarDeref,
    Const,
    Cv,
    Null,
}
pub fn operand_fetch_dispatch(op_type: i32,
    deref: bool) -> OperandFetch {
    if op_type & (2 | 4) != 0 {
        if op_type == 2 {
            OperandFetch::Tmp
        } else if deref {
            OperandFetch::VarDeref
        } else {
            OperandFetch::Var
        }
    } else if op_type == 1 {
        OperandFetch::Const
    } else if op_type == 8 {
        OperandFetch::Cv
    } else {
        OperandFetch::Null
    }
}
pub fn operand_is_cv(op_type: i32) -> bool {
    op_type == 8
}


/// zend_execute.c reference-assign/error decisions:
/// a fresh reference wraps non-reference values (type
/// 10), self-assign of a reference is a no-op; strict
/// types is fn flag 1<<31; cannot-pass-by-reference
/// names the parameter in parentheses when known;
/// non-object property errors split by opcode
/// (inc/dec obj 132-135, fetch-obj-w/rw/func-arg
/// and assign-obj-ref 85/88/94/32, else assign) and
/// null the result slot when result_type is set; arg
/// type errors add the caller location for user
/// callers (func type != 1).
pub fn assign_ref_create(ztype: i32) -> bool {
    ztype != 10
}
pub fn assign_ref_self(same_ptr: bool) -> bool {
    same_ptr
}
pub fn strict_types_flag(fn_flags: u32) -> bool {
    fn_flags & (1 << 31) != 0
}
pub fn wrong_assign_exception_pending(present: bool) -> bool {
    present
}
pub fn cannot_pass_fragments(param_present: bool)
    -> (&'static [u8], &'static [u8]) {
    if param_present {
        (b" ($\0", b")\0")
    } else {
        (b"\0", b"\0")
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NonObjectError {
    IncDec,
    Modify,
    Assign,
}
pub fn non_object_error_kind(opcode: i32)
    -> NonObjectError {
    match opcode {
        132 | 133 | 134 | 135 => NonObjectError::IncDec,
        85 | 88 | 94 | 32 => NonObjectError::Modify,
        _ => NonObjectError::Assign,
    }
}
pub fn non_object_result_null(result_type: i32)
    -> bool {
    result_type != 0
}
pub fn verify_arg_caller_user(ptr_present: bool,
    func_present: bool, func_type: i32) -> bool {
    ptr_present && func_present && func_type != 1
}
pub fn verify_error_has_scope(scope_present: bool)
    -> bool {
    scope_present
}
pub fn verify_error_given_none(value_present: bool)
    -> bool {
    !value_present
}


/// zend_execute.c scalar-hint decisions: type mask
/// bits are 1<<type (long 16, double 32, string 64,
/// bool 12); weak hints try long (numeric strings
/// split long/double when both allowed), then double,
/// string, bool; strict hints only widen long to
/// double; weak null passes for internal args when
/// any scalar bit is set; unhandled match falls back
/// to the type name when args are ignored, a string
/// value meets a zero limit, or appending fails;
/// asymmetric visibility wording keys on private(set)
/// 1<<12 then readonly 1<<7.
pub fn weak_hint_long(mask: u32) -> bool {
    mask & 16 != 0
}
pub fn weak_hint_numeric_string(mask: u32, ztype: i32)
    -> bool {
    mask & 32 != 0 && ztype == 6
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeakNumeric {
    Long,
    Double,
    None,
}
pub fn weak_numeric_result(ztype: i32) -> WeakNumeric {
    match ztype {
        4 => WeakNumeric::Long,
        5 => WeakNumeric::Double,
        _ => WeakNumeric::None,
    }
}
pub fn weak_hint_double(mask: u32) -> bool {
    mask & 32 != 0
}
pub fn weak_hint_string(mask: u32) -> bool {
    mask & 64 != 0
}
pub fn weak_hint_bool(mask: u32) -> bool {
    mask & 12 == 12
}
pub fn weak_hint_bool_type_info(bval: bool) -> u32 {
    if bval { 3 } else { 2 }
}
pub fn strict_hint_reject(mask: u32, ztype: i32)
    -> bool {
    mask & 32 == 0 || ztype != 4
}
pub fn weak_null_internal(is_internal: bool,
    mask: u32) -> bool {
    is_internal && mask & (8 | 4 | 16 | 32 | 64) != 0
}
pub fn match_unhandled_type_only(ignore_args: bool,
    ztype: i32, max_len: i64, append_failed: bool)
    -> bool {
    ignore_args || (ztype == 6 && max_len == 0)
        || append_failed
}
pub fn asymmetric_visibility_literal(flags: u32)
    -> &'static [u8] {
    if flags & (1 << 12) != 0 {
        b"private(set)\0"
    } else if flags & (1 << 7) != 0 {
        b"protected(set) readonly\0"
    } else {
        b"protected(set)\0"
    }
}
pub fn asymmetric_scope_literal(scope_present: bool)
    -> &'static [u8] {
    if scope_present {
        b"scope \0"
    } else {
        b"global scope\0"
    }
}


/// zend_execute.c class-type check decisions: type
/// mask kind bits list 1<<22, literal name 1<<23,
/// name 1<<24, intersection 1<<19; may-be mask is
/// the low 18 bits, static is 1<<15; a property type
/// matches directly when the value type bit is set,
/// class types only for objects (8); intersection
/// members must all match, union members any.
pub fn type_mask_is_list(mask: u32) -> bool {
    mask & (1 << 22) != 0
}
pub fn type_mask_is_intersection(mask: u32) -> bool {
    mask & (1 << 19) != 0
}
pub fn type_mask_is_name(mask: u32) -> bool {
    mask & (1 << 24) != 0
}
pub fn type_mask_has_kind(mask: u32) -> bool {
    mask & ((1 << 22) | (1 << 24) | (1 << 23)) != 0
}
pub fn type_mask_may_be_static(mask: u32) -> bool {
    mask & ((1 << 18) - 1) & (1 << 15) != 0
}
pub fn type_mask_direct_match(mask: u32, ztype: i32)
    -> bool {
    mask & (1u32 << ztype) != 0
}
pub fn class_type_check_applies(mask: u32, ztype: i32)
    -> bool {
    type_mask_has_kind(mask) && ztype == 8
}
pub fn intersection_member_ok(ce_present: bool,
    instanceof: bool) -> bool {
    ce_present && instanceof
}
pub fn union_member_ok(ce_present: bool,
    instanceof: bool) -> bool {
    ce_present && instanceof
}
pub fn static_type_match(mask: u32, same_scope: bool)
    -> bool {
    type_mask_may_be_static(mask) && same_scope
}
pub fn resolve_class_name_kind(len_eq_self: bool,
    eq_self: bool, len_eq_parent: bool,
    eq_parent: bool) -> u8 {
    if len_eq_self && eq_self {
        0
    } else if len_eq_parent && eq_parent {
        1
    } else {
        2
    }
}


/// zend_execute.c typed-prop/check-type decisions:
/// the assign guard covers readonly 1<<7 and the
/// set-visibility mask 1<<10|1<<11|1<<12; readonly
/// denies unless reinitable (extra bit 1<<1), which
/// a successful assign clears; callable is mask bit
/// 1<<12 with suppress-deprecations flag 1<<1 for
/// internal calls; static hint is bit 1<<15; typed
/// reference sources and internal return types reject
/// the scalar fallback; recv args check when the low
/// 25 mask bits are set.
pub fn typed_prop_guard(flags: u32) -> bool {
    flags & ((1 << 7) | (1 << 10) | (1 << 11)
        | (1 << 12)) != 0
}
pub fn readonly_assign_denied(flags: u32, extra: u32)
    -> bool {
    flags & (1 << 7) != 0 && extra & (1 << 1) == 0
}
pub fn ppp_set_denied(flags: u32, has_access: bool)
    -> bool {
    flags & ((1 << 10) | (1 << 11) | (1 << 12)) != 0
        && !has_access
}
pub fn prop_reinitable_clear(extra: u32) -> u32 {
    extra & !(1 << 1)
}
pub fn instanceof_static_applies(ztype: i32,
    scope_present: bool) -> bool {
    ztype == 8 && scope_present
}
pub fn callable_hint(mask: u32) -> bool {
    mask & (1 << 12) != 0
}
pub fn callable_suppress_flags(is_internal: bool)
    -> u32 {
    if is_internal { 1 << 1 } else { 0 }
}
pub fn static_hint(mask: u32) -> bool {
    mask & (1 << 15) != 0
}
pub fn ref_typed_sources_reject(ref_present: bool,
    sources_present: bool) -> bool {
    ref_present && sources_present
}
pub fn internal_return_reject(is_internal: bool,
    is_return: bool) -> bool {
    is_internal && is_return
}
pub fn recv_arg_type_check(mask: u32) -> bool {
    mask & ((1 << 25) - 1) != 0
}


/// zend_execute.c missing-arg/class-const decisions:
/// scope separator and exactly/at-least wording,
/// never-returning method/function wording; class
/// constant types match directly, or via static/kind
/// class check for objects.
pub fn missing_arg_scope_separator(scope_present: bool)
    -> &'static [u8] {
    if scope_present {
        b"::\0"
    } else {
        b"\0"
    }
}
pub fn missing_arg_expected_literal(required: u32,
    num_args: u32) -> &'static [u8] {
    if required == num_args {
        b"exactly\0"
    } else {
        b"at least\0"
    }
}
pub fn never_error_kind_literal(scope_present: bool)
    -> &'static [u8] {
    if scope_present {
        b"method\0"
    } else {
        b"function\0"
    }
}
pub fn class_const_class_check_applies(mask: u32,
    ztype: i32) -> bool {
    (type_mask_may_be_static(mask)
        || type_mask_has_kind(mask))
        && ztype == 8
}


/// zend_execute.c dim/frameless/binary-op decisions:
/// result copies key on a used result_type; frameless
/// icall arg count is opcode minus 204, copying args
/// 2/1/0 for counts 3/2/1; binary op index is the
/// extended opcode minus ZEND_ADD (1); concat fast
/// path is extended value 8 on a string (6); the
/// op-data tmp/var operand frees after obj-dim ops.
pub fn result_type_used(result_type: i32) -> bool {
    result_type != 0
}
pub fn frameless_icall_num_args(opcode: i32) -> u8 {
    (opcode - 204) as u8
}
pub fn frameless_copy_args(num_args: u8)
    -> (bool, bool, bool) {
    (num_args == 3, num_args >= 2, num_args >= 1)
}
pub fn binary_op_index(extended_value: u32) -> usize {
    (extended_value as usize).wrapping_sub(1)
}
pub fn concat_fast_path(extended_value: u32,
    ztype: i32) -> bool {
    extended_value == 8 && ztype == 6
}
pub fn op_data_tmp_var_free(op_type: i32) -> bool {
    op_type & (2 | 4) != 0
}
pub fn binary_op_succeeded(result: i32) -> bool {
    result == 0
}


/// zend_execute.c string-offset/deprecation decisions:
/// offset dispatch by type (long 4 direct, string 6
/// numeric, double 5 cast-warn, undef 0 warn-then-cast,
/// null/false/true 1/2/3 cast, reference 10 unwrap,
/// else illegal); trailing numeric data warns except
/// on unset (BP_VAR_UNSET=5); deprecation suffix
/// fragments key on since/message presence.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StringOffset {
    Long,
    NumericString,
    DoubleCast,
    UndefCast,
    ScalarCast,
    Unwrap,
    Illegal,
}
pub fn string_offset_dispatch(ztype: i32)
    -> StringOffset {
    match ztype {
        4 => StringOffset::Long,
        6 => StringOffset::NumericString,
        5 => StringOffset::DoubleCast,
        0 => StringOffset::UndefCast,
        1 | 2 | 3 => StringOffset::ScalarCast,
        10 => StringOffset::Unwrap,
        _ => StringOffset::Illegal,
    }
}
pub fn string_offset_trailing_warn(trailing: bool,
    bp_var: i32) -> bool {
    trailing && bp_var != 5
}
pub fn deprecation_suffix_fragments(since_len: usize,
    message_len: usize)
    -> (&'static [u8], &'static [u8]) {
    (
        if since_len > 0 { b" since \0" } else { b"\0" },
        if message_len > 0 { b", \0" } else { b"\0" },
    )
}
pub fn attribute_suffix_applies(attributes_present: bool,
    attribute_present: bool, argc: u32) -> bool {
    attributes_present && attribute_present && argc > 0
}


/// zend_execute.c deprecation/nodiscard decisions:
/// internal code reports E_DEPRECATED (1<<13) /
/// E_WARNING (1<<1), user code the E_USER_ variants
/// (1<<14 / 1<<9); suffix lookup failure (-1) aborts;
/// class-constant wording splits enum cases (flag
/// 1<<6); user constants carry 0x7fffff above byte 1.
pub fn deprecated_error_code(internal: bool) -> i32 {
    if internal { 1 << 13 } else { 1 << 14 }
}
pub fn nodiscard_error_code(internal: bool) -> i32 {
    if internal { 1 << 1 } else { 1 << 9 }
}
pub fn suffix_lookup_failed(result: i32) -> bool {
    result == -1
}
pub fn deprecated_const_kind_literal(flags: u32)
    -> &'static [u8] {
    if flags & (1 << 6) != 0 {
        b"Enum case\0"
    } else {
        b"Constant\0"
    }
}
pub fn user_constant_deprecated(flags: u32) -> bool {
    flags >> 8 == 0x7fffff
}


/// zend_execute.c assign-string-offset decisions:
/// in-place edit needs type flags and refcount 1;
/// long dims (4) skip the offset check; offsets below
/// -len are illegal, negative offsets wrap by len;
/// non-string values (6) convert; assigned length 0
/// errors, 1 is exact, more warns first-byte-only;
/// offsets at or past len extend.
pub fn string_offset_inplace(type_flags: i32,
    refcount: u32) -> bool {
    type_flags != 0 && refcount == 1
}
pub fn string_offset_dim_long(ztype: i32) -> bool {
    ztype == 4
}
pub fn string_offset_illegal(offset: i64, len: usize)
    -> bool {
    offset < -(len as i64)
}
pub fn string_offset_normalize(offset: i64, len: usize)
    -> i64 {
    if offset < 0 {
        offset + len as i64
    } else {
        offset
    }
}
pub fn string_offset_value_convert(ztype: i32) -> bool {
    ztype != 6
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StringAssignLen {
    Empty,
    One,
    Multi,
}
pub fn string_assign_len_kind(len: usize)
    -> StringAssignLen {
    match len {
        0 => StringAssignLen::Empty,
        1 => StringAssignLen::One,
        _ => StringAssignLen::Multi,
    }
}
pub fn string_offset_extends(offset: i64, len: usize)
    -> bool {
    offset as usize >= len
}


/// zend_execute.c inc/dec property decisions: even
/// opcodes increment, odd decrement; overflow errors
/// clamp to i64 max/min with ref/prop wording; a
/// typed property not accepting double lacks the
/// MAY_BE_DOUBLE bit (1<<5); reference source lists
/// tag list pointers with bit 0; double results
/// (type 5) need the type re-check.
pub fn incdec_is_increment(opcode: i32) -> bool {
    opcode & 1 == 0
}
pub fn incdec_clamp_value(increment: bool) -> i64 {
    if increment { i64::MAX } else { i64::MIN }
}
pub fn incdec_ref_error_literal(increment: bool)
    -> &'static [u8] {
    if increment {
        b"Cannot increment a reference held by property %s::$%s of type %s past its maximal value\0"
    } else {
        b"Cannot decrement a reference held by property %s::$%s of type %s past its minimal value\0"
    }
}
pub fn incdec_prop_error_literal(increment: bool)
    -> &'static [u8] {
    if increment {
        b"Cannot increment property %s::$%s of type %s past its maximal value\0"
    } else {
        b"Cannot decrement property %s::$%s of type %s past its minimal value\0"
    }
}
pub fn prop_not_accepting_double(type_mask: u32) -> bool {
    type_mask & (1 << 5) == 0
}
pub fn source_list_is_list(list: usize) -> bool {
    list & 1 != 0
}
pub fn incdec_result_double(ztype: i32) -> bool {
    ztype == 5
}
pub fn incdec_result_long(ztype: i32) -> bool {
    ztype == 4
}


/// zend_execute.c overloaded-property decisions:
/// extension handlers dispatch only when registered;
/// target symbol table picks the active table only
/// for the global scope marker handled by the caller.
pub fn extension_handler_registered(present: bool)
    -> bool {
    present
}
pub fn overloaded_result_is_rv(same: bool) -> bool {
    same
}


/// zend_execute.c undefined-access decisions: fetch
/// types with bits 1<<3|1<<1 target the global symbol
/// table, otherwise rebuild when the call lacks one
/// (1<<20); immutable arrays (gc flag 1<<6) skip the
/// copy-on-write check; error wording literals.
pub fn fetch_targets_global(fetch_type: i32) -> bool {
    fetch_type & ((1 << 3) | (1 << 1)) != 0
}
pub fn call_has_symbol_table(type_info: u32) -> bool {
    type_info & (1 << 20) != 0
}
pub fn array_not_immutable(gc_flags: u32) -> bool {
    gc_flags & (1 << 6) == 0
}
pub fn undefined_key_literal(string_key: bool)
    -> &'static [u8] {
    if string_key {
        b"Undefined array key \"%s\"\0"
    } else {
        b"Undefined array key %ld\0"
    }
}
pub fn param_must_be_ref_fragments(has_scope: bool,
    has_arg_name: bool) -> (&'static [u8], &'static [u8],
    &'static [u8]) {
    (
        if has_scope { b"::\0" } else { b"\0" },
        if has_arg_name { b" ($\0" } else { b"\0" },
        if has_arg_name { b")\0" } else { b"\0" },
    )
}
pub fn stack_size_error_literal() -> &'static [u8] {
    b"Maximum call stack size of %zu bytes (zend.max_allowed_stack_size - zend.reserved_stack_size) reached. Infinite recursion?\0"
}


/// zend_execute.c slow index conversion decisions:
/// dim types dispatch undef 0 / null 1 / false 2 /
/// true 3 / double 5 / resource 9, anything else is
/// an illegal offset; bool dims become 0/1; string
/// containers (6) with unused op2 (0) reject the
/// append form; null offset deprecation wording.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlowIndex {
    Undef,
    Null,
    False,
    True,
    Double,
    Resource,
    Illegal,
}
pub fn slow_index_dispatch(ztype: i32) -> SlowIndex {
    match ztype {
        0 => SlowIndex::Undef,
        1 => SlowIndex::Null,
        2 => SlowIndex::False,
        3 => SlowIndex::True,
        5 => SlowIndex::Double,
        9 => SlowIndex::Resource,
        _ => SlowIndex::Illegal,
    }
}
pub fn bool_offset_value(is_true: bool) -> i64 {
    if is_true { 1 } else { 0 }
}
pub fn dim_container_is_string(ztype: i32) -> bool {
    ztype == 6
}
pub fn op2_is_unused(op2_type: i32) -> bool {
    op2_type == 0
}
pub fn null_offset_literal() -> &'static [u8] {
    b"Using null as an array offset is deprecated, use an empty string instead\0"
}


/// zend_execute.c fetch-dimension decisions: long
/// dims (4) index directly, string dims (6) may be
/// numeric, references (10) unwrap, the rest convert
/// slowly; BP_VAR_W=1/RW=2 are write modes; packed
/// hashes carry flag 1<<2 and index within nNumUsed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DimFetch {
    Long,
    Str,
    Reference,
    Slow,
}
pub fn dim_fetch_dispatch(ztype: i32) -> DimFetch {
    match ztype {
        4 => DimFetch::Long,
        6 => DimFetch::Str,
        10 => DimFetch::Reference,
        _ => DimFetch::Slow,
    }
}
pub fn bp_write_mode(bp_type: i32) -> bool {
    bp_type == 1 || bp_type == 2
}
pub fn bp_not_write(bp_type: i32) -> bool {
    bp_type != 1
}
pub fn hash_is_packed(flags: u32) -> bool {
    flags & (1 << 2) != 0
}
pub fn packed_index_in_range(hval: u64, used: u32)
    -> bool {
    hval < used as u64
}
pub fn slow_index_is_string(t: u8) -> bool {
    t == 6
}
pub fn slow_index_is_long(t: u8) -> bool {
    t == 4
}


/// zend_execute.c zend_fetch_dimension_address
/// container dispatch: array (7) fetches directly,
/// reference (10) unwraps, empty types (<=2: undef,
/// null, false) auto-vivify except under unset (5),
/// string (6) and object (8) take their own paths.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DimContainer {
    Array,
    Reference,
    Empty,
    Str,
    Object,
    Other,
}
pub fn dim_container_dispatch(ztype: i32)
    -> DimContainer {
    match ztype {
        7 => DimContainer::Array,
        10 => DimContainer::Reference,
        6 => DimContainer::Str,
        8 => DimContainer::Object,
        t if t <= 2 => DimContainer::Empty,
        _ => DimContainer::Other,
    }
}
pub fn bp_not_unset(bp_type: i32) -> bool {
    bp_type != 5
}
pub fn bp_is_unset(bp_type: i32) -> bool {
    bp_type == 5
}
pub fn dim_type_is_undef(ztype: i32) -> bool {
    ztype == 0
}
pub fn dim_type_is_false(ztype: i32) -> bool {
    ztype == 2
}
pub fn dim_const_extra(dim_type: i32, extra: u32)
    -> bool {
    dim_type == 1 && extra == 1
}
pub fn dim_retval_not_reference(ztype: i32) -> bool {
    ztype != 10
}
pub fn dim_retval_not_object(ztype: i32) -> bool {
    ztype != 8
}


/// zend_execute.c zend_fetch_dimension_address_read
/// decisions: BP_VAR_IS=3 suppresses warnings and
/// yields null; string offsets accept long dims (4)
/// directly and cast double dims (5) silently;
/// interned strings need no refcount guard; type_info
/// low byte 10 is a reference, high flags mean the
/// value is refcounted; negative offsets count back.
pub fn bp_is_is(bp_type: i32) -> bool {
    bp_type == 3
}
pub fn bp_not_is(bp_type: i32) -> bool {
    bp_type != 3
}
pub fn dim_not_long(ztype: i32) -> bool {
    ztype != 4
}
pub fn dim_is_double(ztype: i32) -> bool {
    ztype == 5
}
pub fn str_not_interned(flags: u32, interned: u32)
    -> bool {
    flags & interned == 0
}
pub fn type_info_refcounted(type_info: u32) -> bool {
    type_info & 0xff00 != 0
}
pub fn type_info_is_reference(type_info: u32) -> bool {
    type_info & 0xff == 10
}
pub fn dim_offset_negative(offset: i64) -> bool {
    offset < 0
}
pub fn dim_offset_out_of_range(len: u64, offset: i64)
    -> bool {
    let need = if offset < 0 {
        (offset as u64).wrapping_neg()
    } else {
        (offset as u64).wrapping_add(1)
    };
    len < need
}
pub fn dim_list_scalar_warn(is_list: bool, ztype: i32)
    -> bool {
    is_list && ztype > 1
}


/// zend_execute.c zend_fetch_property_address
/// decisions: const prop names (op type 1) use the
/// cache slot, unused containers (0) skip the object
/// check, CV containers (8) warn on undefined; slot
/// offsets >= 16 are real property slots, 1..15 are
/// magic markers; guarded prop flags are bits
/// 7|10|11|12 with readonly at bit 7.
pub fn prop_op_is_const(op_type: u32) -> bool {
    op_type == 1
}
pub fn prop_op_not_const(op_type: u32) -> bool {
    op_type != 1
}
pub fn container_op_used(op_type: u32) -> bool {
    op_type != 0
}
pub fn container_op_is_cv(op_type: u32) -> bool {
    op_type == 8
}
pub fn prop_container_not_object(ztype: i32) -> bool {
    ztype != 8
}
pub fn prop_ref_to_object(outer: i32, inner: i32)
    -> bool {
    outer == 10 && inner == 8
}
pub fn prop_offset_is_slot(offset: i64) -> bool {
    offset >= 16
}
pub fn prop_offset_not_magic(offset: i64) -> bool {
    !(offset > 0 && offset < 16)
}
pub fn prop_flags_guarded(flags: u32) -> bool {
    flags & ((1 << 7) | (1 << 10) | (1 << 11)
        | (1 << 12)) != 0
}
pub fn prop_flags_readonly(flags: u32) -> bool {
    flags & (1 << 7) != 0
}
pub fn prop_fetch_flags(flags: u32) -> u32 {
    flags & 3
}
pub fn prop_refcount_shared(rc: u32) -> bool {
    rc > 1
}
pub fn prop_gc_not_immutable(flags: u32) -> bool {
    flags & (1 << 6) == 0
}
pub fn prop_ptr_single_ref(ztype: i32, rc: u32)
    -> bool {
    ztype == 10 && rc == 1
}


/// zend_execute.c static property fetch decisions:
/// op types const=1, tmp/var bits 2|4 need cleanup,
/// unused=0 resolves self/parent/static by fetch
/// class mask 0xf (self=1, parent=2); cacheable
/// only when ce_flags bit 1 is clear; typed props
/// carry type_mask bits below 1<<25.
pub fn op_is_const_i32(op_type: i32) -> bool {
    op_type == 1
}
pub fn op_not_const_i32(op_type: i32) -> bool {
    op_type != 1
}
pub fn op_is_tmp_or_var(op_type: i32) -> bool {
    op_type & ((1 << 1) | (1 << 2)) != 0
}
pub fn op_is_unused_i32(op_type: i32) -> bool {
    op_type == 0
}
pub fn fetch_class_self_or_parent(num: u32) -> bool {
    num & 0xf == 1 || num & 0xf == 2
}
pub fn static_prop_cacheable(ce_flags: u32) -> bool {
    ce_flags & (1 << 1) == 0
}
pub fn fetch_read_or_rw(fetch_type: i32) -> bool {
    fetch_type == 0 || fetch_type == 2
}
pub fn prop_type_mask_typed(type_mask: u32) -> bool {
    type_mask & ((1 << 25) - 1) != 0
}
pub fn fetch_obj_flags_i32(flags: i32) -> i32 {
    flags & 3
}
pub fn static_cache_slot(extended: u32) -> u32 {
    extended & !3
}
pub fn static_fetch_flags(extended: u32) -> u32 {
    extended & 3
}


/// zend_execute.c frame setup decisions: $this is an
/// object (8) or undefined; symtable cache is full at
/// ptr >= limit; delayed OOM pending when state != 0;
/// fn_flags bit 8 clear means no variadic-by-ref
/// opline skip, bit 18 clear allows extra-arg copy;
/// run_time_cache pointers with low bit set are map
/// indirections; user functions have type 2.
pub fn this_is_object(ztype: i32) -> bool {
    ztype == 8
}
pub fn symtable_cache_full(ptr: usize, limit: usize)
    -> bool {
    ptr >= limit
}
pub fn oom_state_pending(state: u32) -> bool {
    state != 0
}
pub fn fn_flag_bit_clear(flags: u32, bit: u32) -> bool {
    flags & (1 << bit) == 0
}
pub fn extra_args_present(num_args: u32, first: u32)
    -> bool {
    num_args > first
}
pub fn run_time_cache_is_map(ptr: usize) -> bool {
    ptr & 1 != 0
}
pub fn func_is_user(func_type: i32) -> bool {
    func_type == 2
}
pub fn cv_range_nonempty(first: u32, last: u32) -> bool {
    first < last
}
pub fn extra_args_delta(last_var: u32, t: u32,
    first: u32) -> u64 {
    last_var.wrapping_add(t).wrapping_sub(first) as u64
}


/// zend_execute.c execute_ex/zend_execute decisions:
/// handler return pointers with low bit set request
/// VM re-entry (interrupt check); top-code call info
/// is CODE(1<<16)|TOP(1<<17)|HAS_SYMBOL_TABLE(1<<20)
/// plus HAS_THIS when an object is present; observer
/// extension slot -1 means inactive.
pub fn vm_enter_bit_set(ptr: usize) -> bool {
    ptr & 1 != 0
}
pub fn vm_strip_enter_bit(ptr: usize) -> usize {
    ptr & !1
}
pub fn top_code_call_info(has_this: bool,
    has_this_bit: u32) -> u32 {
    let base = (1 << 16) | (1 << 17) | (1 << 20);
    if has_this {
        base | has_this_bit
    } else {
        base
    }
}
pub fn observer_extension_active(ext: i32) -> bool {
    ext != -1
}


/// zend_execute.c fetch_function/init_code decisions:
/// user functions (type 2) with a null run-time cache
/// need cache init on fetch; code frames attach a
/// symbol table when they declare variables; execute
/// data init dispatches on the HAS_SYMBOL_TABLE bit.
pub fn fetch_cache_init_needed(func_type: i32,
    cache_null: bool) -> bool {
    func_type == 2 && cache_null
}
pub fn code_attach_symtable(last_var: i32) -> bool {
    last_var != 0
}
pub fn init_dispatch_is_code(type_info: u32,
    symtable_bit: u32) -> bool {
    type_info & symtable_bit != 0
}


/// zend_execute.c unfinished-calls decisions: when
/// scanning backwards from a DO_* / SEND_* / NEW
/// opcode the scan steps back one opline first;
/// call-info and fn-flag bits gate GC buffer adds.
pub fn unfinished_step_back_opcode(opcode: i32,
    cleanup: bool) -> bool {
    matches!(opcode, 61 | 59 | 69 | 128 | 118 | 112
        | 113 | 68)
        || (cleanup && opcode == 209)
}
pub fn call_info_bit_set(type_info: u32,
    bit: u32) -> bool {
    type_info & bit != 0
}
pub fn fn_flag_bit_set(fn_flags: u32, bit: u32) -> bool {
    fn_flags & bit != 0
}


/// zend_execute.c live-vars / unfinished-execution
/// decisions: live ranges starting after the current
/// op are skipped; FREE_ON_RETURN on FE_FREE/FREE
/// defers cleanup past catch; opcode 149
/// (HANDLE_EXCEPTION) reads opline_before_exception.
pub fn live_range_starts_after(start: u32,
    op_num: u32) -> bool {
    start > op_num
}
pub fn free_on_return_gate(extended_value: u32,
    bit: u32, opcode: i32, fe_free: i32,
    free: i32) -> bool {
    extended_value & bit != 0
        && (opcode == fe_free || opcode == free)
}
pub fn opcode_is_handle_exception(opcode: i32) -> bool {
    opcode == 149
}
pub fn func_type_is_internal(func_type: i32,
    internal: i32) -> bool {
    func_type == internal
}


/// zend_execute.c dynamic-call decisions: callable
/// array elements unwrap references (type 10) and
/// must be string (6) / object (8) as appropriate;
/// a leading backslash is stripped from names.
pub fn zval_type_is_reference(zv_type: i32) -> bool {
    zv_type == 10
}
pub fn zval_type_not_string(zv_type: i32) -> bool {
    zv_type != 6
}
pub fn zval_type_not_object(zv_type: i32) -> bool {
    zv_type != 8
}
pub fn name_has_leading_backslash(first: i32) -> bool {
    first == 92
}


/// zend_execute.c named-argument decisions: offset
/// -1 (u32::MAX) is unknown; offset == num_args goes
/// to extra_named_params (variadic); offset beyond
/// current args extends the frame; a non-UNDEF slot
/// means the named parameter overwrites.
pub fn named_arg_unknown(offset: u32) -> bool {
    offset == u32::MAX
}
pub fn named_arg_is_extra(offset: u32,
    num_args: u32) -> bool {
    offset == num_args
}
pub fn named_arg_extends_frame(offset: u32,
    current_num_args: u32) -> bool {
    offset >= current_num_args
}
pub fn arg_slot_occupied(zv_type: i32) -> bool {
    zv_type != 0
}
pub fn arg_offset_cacheable(func_type: i32,
    user_type: i32, refcount_null: bool,
    fn_flags: u32, closure_bit: u32) -> bool {
    func_type == user_type
        && (refcount_null || fn_flags & closure_bit == 0)
}


/// zend_execute.c undef-args decisions: opcode 64
/// (RECV_INIT) carries a default value; constant-AST
/// defaults need update; internal required args
/// below required_num_args error when undef.
pub fn opcode_is_recv_init(opcode: i32) -> bool {
    opcode == 64
}
pub fn default_is_constant_ast(type_info: u32,
    type_mask: u32, ast_type: u32) -> bool {
    type_info & type_mask == ast_type
}
pub fn undef_arg_required(index: u32,
    required_num_args: u32) -> bool {
    index < required_num_args
}
pub fn result_is_failure(ret: i32,
    failure: i32) -> bool {
    ret == failure
}


/// zend_execute.c VM call-handler decisions: frames
/// with HAS_EXTRA_NAMED_PARAMS (1<<27) or
/// ALLOCATED (1<<18) free via the ex path; user-call
/// handlers return opline with the VM enter bit set;
/// observer handlers branch on result_type unused.
pub fn call_frame_needs_free_ex(call_info: u32) -> bool {
    call_info & ((1 << 27) | (1 << 18)) != 0
}
pub fn vm_set_enter_bit(ptr: usize) -> usize {
    // ZEND_VM_ENTER_BIT (1) | ZEND_VM_ENTER_CHECK_BIT (2), main R605
    ptr | 3
}
pub fn result_type_is_used(result_type: i32,
    unused: i32) -> bool {
    result_type != unused
}


/// zend_execute.c DO_FCALL_BY_NAME handler decisions:
/// the deprecated/nodiscard warning block runs when
/// fn_flags carries DEPRECATED (1<<11) or the
/// handler's no_discard mask; the exception path
/// undefs the result slot only for VAR/TMP_VAR
/// results; type 2 functions enter the VM as user
/// code, others run as internal handlers.
pub fn do_fcall_warn_needed(fn_flags: u32,
    no_discard: u32) -> bool {
    fn_flags & ((1 << 11) | no_discard) != 0
}
pub fn result_type_is_var_tmp(result_type: i32,
    is_var: i32, is_tmp_var: i32) -> bool {
    result_type & (is_var | is_tmp_var) != 0
}
pub fn func_type_is_user(func_type: i32) -> bool {
    func_type == 2
}


/// zend_execute.c DO_FCALL handler decisions: on the
/// warning-exception path a call frame carrying
/// RELEASE_THIS (1<<22) releases its object before
/// the result slot is undefed.
pub fn call_info_release_this(call_info: u32) -> bool {
    call_info & (1 << 22) != 0
}


/// zend_execute.c INIT_FCALL* handler decisions: on a
/// run-time-cache miss a user function (type 2) whose
/// run_time_cache slot is still null gets it
/// initialised; the slot pointer's low bit tags a
/// map_ptr_base-relative offset instead of a direct
/// pointer.
pub fn init_fcall_needs_rtc(func_type: i32,
    rtc_is_null: bool) -> bool {
    func_type == 2 && rtc_is_null
}
pub fn ptr_is_map_tagged(ptr: usize) -> bool {
    ptr & 1 != 0
}


/// zend_execute.c INIT_DYNAMIC_CALL handler dispatch:
/// the callable zval type selects the init path --
/// string (6), object (8), array (7), reference (10,
/// unwrap and retry) or undef (0, CV only); anything
/// else is not callable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynamicCallKind {
    String,
    Object,
    Array,
    Reference,
    Undef,
    NotCallable,
}
pub fn dynamic_call_kind(zval_type: i32)
    -> DynamicCallKind {
    match zval_type {
        6 => DynamicCallKind::String,
        8 => DynamicCallKind::Object,
        7 => DynamicCallKind::Array,
        10 => DynamicCallKind::Reference,
        0 => DynamicCallKind::Undef,
        _ => DynamicCallKind::NotCallable,
    }
}


/// zend_execute.c INIT_METHOD_CALL handler decisions:
/// the resolved method is stored in the run-time
/// cache only when fn_flags carries neither
/// CALL_VIA_TRAMPOLINE (1<<18) nor
/// CALL_VIA_HANDLER (1<<19); a STATIC method
/// (1<<4) drops $this from the call frame.
pub fn method_call_cacheable(fn_flags: u32) -> bool {
    fn_flags & ((1 << 18) | (1 << 19)) == 0
}
pub fn fn_is_static(fn_flags: u32) -> bool {
    fn_flags & (1 << 4) != 0
}


/// zend_execute.c INIT_STATIC_METHOD_CALL handler
/// decisions: the resolved method is cached only
/// when it is not trampoline/handler-called and its
/// scope is not a trait (ce_flags 1<<1).
pub fn static_method_cacheable(fn_flags: u32,
    scope_ce_flags: u32) -> bool {
    method_call_cacheable(fn_flags)
        && scope_ce_flags & (1 << 1) == 0
}


/// zend_execute.c INIT_USER_CALL handler decisions:
/// CLOSURE (1<<22) functions addref the closure
/// object and mark the frame, FAKE_CLOSURE (1<<23)
/// adds the fake mark; other callables with an
/// object release $this after the call.
pub fn fn_is_closure(fn_flags: u32) -> bool {
    fn_flags & (1 << 22) != 0
}
pub fn fn_is_fake_closure(fn_flags: u32) -> bool {
    fn_flags & (1 << 23) != 0
}


/// zend_execute.c SEND_VAL/SEND_VAL_EX handler
/// decisions: the first 13 arguments carry their
/// by-ref bit in quick_arg_flags at position
/// (arg_num + 3) * 2, later arguments fall back to
/// zend_check_arg_send_type; a copied zval addrefs
/// when its type_info has refcounted flags (0xff00).
pub fn quick_arg_by_ref(quick_arg_flags: u32,
    arg_num: u32) -> Option<bool> {
    if arg_num <= 12 {
        Some(quick_arg_flags
            >> arg_num.wrapping_add(3).wrapping_mul(2)
            & 1 != 0)
    } else {
        None
    }
}
pub fn zval_type_info_addref(type_info: u32) -> bool {
    type_info & 0xff00 != 0
}


/// zend_execute.c INIT_ARRAY handler decisions: the
/// preallocation size rides in extended_value above
/// ZEND_ARRAY_SIZE_SHIFT (2); NOT_PACKED (1<<1)
/// forces a mixed hash init.
pub fn init_array_size(extended_value: u32) -> u32 {
    extended_value >> 2
}
pub fn init_array_not_packed(extended_value: u32)
    -> bool {
    extended_value & (1 << 1) != 0
}


/// zend_execute.c ISSET_ISEMPTY handler decisions:
/// extended_value bit 0 (ZEND_ISEMPTY) clear means
/// isset semantics, set means empty semantics.
pub fn isset_mode(extended_value: u32) -> bool {
    extended_value & 1 == 0
}


/// zend_execute.c YIELD handler decisions: yielding
/// in a forced-closed generator (flags 0x2) goes to
/// the closed-generator helper; a by-reference
/// generator (fn_flags 1<<12) notices when a
/// non-variable is yielded by reference.
pub fn generator_forced_close(flags: i32) -> bool {
    flags & 0x2 != 0
}
pub fn fn_returns_by_ref(fn_flags: u32) -> bool {
    fn_flags & (1 << 12) != 0
}


/// zend_execute.c FETCH_CLASS_CONSTANT handler
/// decisions: a class constant is deprecated when
/// constant_flags carries DEPRECATED (1<<11); the
/// warning fires once per fetch unless the
/// CONST_RECURSIVE guard (1<<4) is already set.
pub fn class_const_is_deprecated(constant_flags: u32)
    -> bool {
    constant_flags & (1 << 11) != 0
}
pub fn class_const_deprecated_warn(constant_flags: u32)
    -> bool {
    class_const_is_deprecated(constant_flags)
        && constant_flags & (1 << 4) == 0
}


/// zend_execute.c ADD_ARRAY_ELEMENT handler
/// decisions: extended_value bit 0 marks a
/// by-reference element, wrapping the value in a
/// reference before insertion.
pub fn add_array_element_by_ref(extended_value: u32)
    -> bool {
    extended_value & 1 != 0
}


/// zend_execute.c DECLARE_ANON_CLASS / TICKS handler
/// decisions: an anonymous class links on first use
/// while ce_flags lacks LINKED (1<<3); the ticks
/// callback fires when the counter reaches the
/// opline's extended_value period.
pub fn ce_needs_link(ce_flags: u32) -> bool {
    ce_flags & (1 << 3) == 0
}
pub fn ticks_due(ticks_count: u32,
    period: u32) -> bool {
    ticks_count >= period
}


/// zend_execute.c RECV handler decisions: receiving
/// past the passed argument count goes to the
/// missing-arg helper; a parameter whose type bit
/// is absent from the opline type mask goes to the
/// verify-recv-arg-type helper.
pub fn recv_arg_missing(arg_num: u32,
    num_args: u32) -> bool {
    arg_num > num_args
}
pub fn recv_type_mask_miss(mask: u32,
    zval_type: i32) -> bool {
    mask & (1u32 << zval_type) == 0
}


/// zend_execute.c operand-type decisions: TMP_VAR
/// (1<<1) and VAR (1<<2) operands are freed after
/// use, CONST/CV/UNUSED are not.
pub fn operand_is_tmp_or_var(op_type: i32) -> bool {
    op_type & ((1 << 1) | (1 << 2)) != 0
}


/// zend_execute.c operand-type decisions: VAR (1<<2)
/// and CV (1<<3) operands may hold references that
/// need unwrapping before use.
pub fn operand_is_var_or_cv(op_type: i32) -> bool {
    op_type & ((1 << 2) | (1 << 3)) != 0
}


/// After zend_gc_delref, the refcounted header is released
/// exactly when the returned refcount reached zero.
pub fn gc_ref_reached_zero(refcount_after_delref: u32) -> bool {
    refcount_after_delref == 0
}

/// IS_STR_INTERNED test on extracted GC flags (flag value
/// passed in from the call site).
pub fn str_gc_is_interned(gc_flags: u32, interned_flag: u32) -> bool {
    gc_flags & interned_flag != 0
}

/// EG(exception) pending test: a non-null exception pointer
/// means an exception is in flight (null-ness passed in).
pub fn exception_is_pending(exception_is_null: bool) -> bool {
    !exception_is_null
}

/// Z_TYPE_FLAGS(zval) != 0: the value carries refcounted
/// type flags and needs dtor handling.
pub fn zval_type_flags_nonzero(type_flags: i32) -> bool {
    type_flags != 0
}

/// Boolean handler result: nonzero maps to IS_TRUE, zero to
/// IS_FALSE at the call sites.
pub fn bool_result_is_true(result: i32) -> bool {
    result != 0
}

/// Null-pointer absence test in the c2rust cast shape
/// (is_null passed in as bool).
pub fn ptr_is_absent(is_null: bool) -> bool {
    is_null
}

/// Non-null pointer presence test (is_null passed in).
pub fn ptr_is_present(is_null: bool) -> bool {
    !is_null
}

/// Zero test for a scalar value (the c2rust `expr == 0`
/// shape; Default is the zero value for numeric types,
/// including -0.0 == 0.0 for floats).
pub fn value_is_zero<T: Default + PartialEq>(value: T) -> bool {
    value == T::default()
}

/// Nonzero test for a scalar value (`expr != 0` shape).
pub fn value_is_nonzero<T: Default + PartialEq>(value: T) -> bool {
    value != T::default()
}

/// Flag-mask clear test (`expr & MASK == 0` shape).
pub fn flags_are_clear<T>(value: T, mask: T) -> bool
where T: core::ops::BitAnd<Output = T> + Default + PartialEq {
    value & mask == T::default()
}

/// Flag-mask any-set test (`expr & MASK != 0` shape).
pub fn flags_any_set<T>(value: T, mask: T) -> bool
where T: core::ops::BitAnd<Output = T> + Default + PartialEq {
    value & mask != T::default()
}

/// Positive test for a scalar value (`expr > 0` shape;
/// NaN compares false, as the original).
pub fn value_is_positive<T: Default + PartialOrd>(value: T) -> bool {
    value > T::default()
}

/// Negative test for a scalar value (`expr < 0` shape).
pub fn value_is_negative<T: Default + PartialOrd>(value: T) -> bool {
    value < T::default()
}

/// Non-negative test for a scalar value (`expr >= 0` shape).
pub fn value_is_nonnegative<T: Default + PartialOrd>(value: T) -> bool {
    value >= T::default()
}

/// Non-positive test for a scalar value (`expr <= 0` shape).
pub fn value_is_nonpositive<T: Default + PartialOrd>(value: T) -> bool {
    value <= T::default()
}

/// One test for a scalar value (`expr == 1` shape).
pub fn value_is_one<T: PartialEq + TryFrom<u8>>(value: T) -> bool {
    match T::try_from(1u8) {
        Ok(one) => value == one,
        Err(_) => false,
    }
}

/// Not-one test for a scalar value (`expr != 1` shape).
pub fn value_is_not_one<T: PartialEq + TryFrom<u8>>(value: T) -> bool {
    match T::try_from(1u8) {
        Ok(one) => value != one,
        Err(_) => true,
    }
}

/// Minus-one test for a scalar value (`expr == -1` shape;
/// unsigned types never match, as the original cast compare).
pub fn value_is_minus_one<T: PartialEq + TryFrom<i8>>(value: T) -> bool {
    match T::try_from(-1i8) {
        Ok(minus_one) => value == minus_one,
        Err(_) => false,
    }
}

/// Not-minus-one test for a scalar value (`expr != -1` shape).
pub fn value_is_not_minus_one<T: PartialEq + TryFrom<i8>>(value: T) -> bool {
    match T::try_from(-1i8) {
        Ok(minus_one) => value != minus_one,
        Err(_) => true,
    }
}

/// Bool true test (`expr == true` shape).
pub fn bool_is_true(value: bool) -> bool {
    value
}

/// Bool false test (`expr == false` shape).
pub fn bool_is_false(value: bool) -> bool {
    !value
}

/// Mutable-array test: IS_ARRAY_IMMUTABLE flag absent from
/// extracted GC flags (flag passed in).
pub fn array_gc_is_mutable(gc_flags: u32, immutable_flag: u32) -> bool {
    gc_flags & immutable_flag == 0
}

/// Declared property offset test: anything but the dynamic
/// property offset sentinel (passed in).
pub fn prop_offset_is_declared(prop_offset: usize, dynamic_offset: usize) -> bool {
    prop_offset != dynamic_offset
}

/// strict_types fn flag test (bit 31 of fn_flags).
pub fn fn_strict_types(fn_flags: u32) -> bool {
    fn_flags & (1 << 31) != 0
}

/// Dynamic properties allowed test (bit 15 of ce_flags).
pub fn ce_allows_dynamic_properties(ce_flags: u32) -> bool {
    ce_flags & (1 << 15) != 0
}

/// ISSET_ISEMPTY extended_value flag bit (bit 0), as value.
pub fn isempty_flag_value(extended_value: u32) -> u32 {
    extended_value & 1
}

/// FETCH_CLASS operand kind tests (low nibble of op1.num).
pub fn fetch_class_is_parent(op1_num: u32) -> bool {
    op1_num & 0xf == 2
}
pub fn fetch_class_is_self(op1_num: u32) -> bool {
    op1_num & 0xf == 1
}

/// Private visibility test (bit 2 of acc flags).
pub fn acc_is_private(flags: u32) -> bool {
    flags & (1 << 2) != 0
}

/// Copyable concat string properties: bit 9 kept only when
/// both operands carry it.
pub fn concat_copyable_properties(flags1: u32, flags2: u32) -> u32 {
    flags1 & flags2 & (1 << 9)
}

/// Class/function/call flag tests.
pub fn ce_is_enum(ce_flags: u32) -> bool { ce_flags & (1 << 28) != 0 }
pub fn fn_is_deprecated(fn_flags: u32) -> bool { fn_flags & (1 << 11) != 0 }

/// Fetch-global / acc flag tests.
pub fn fetch_global_flag(extended_value: u32) -> bool { extended_value & (1 << 1) != 0 }
pub fn fetch_global_lock_flag(extended_value: u32) -> bool { extended_value & (1 << 3) != 0 }
pub fn ce_constants_updated(ce_flags: u32) -> bool { ce_flags & (1 << 12) != 0 }
pub fn acc_is_public(flags: u32) -> bool { flags & 1 != 0 }
pub fn fn_call_via_trampoline(fn_flags: u32) -> bool { fn_flags & (1 << 18) != 0 }

/// Generator/yield extended_value kind tests (exact values).
pub fn extended_returns_function(extended_value: u32) -> bool { extended_value == 1 }
pub fn extended_returns_value(extended_value: u32) -> bool { extended_value == 2 }

/// Exact type-info mask tests (only-long / only-double).
pub fn info_is_may_be_long(info: u32) -> bool { info == (1 << 4) }
pub fn info_is_may_be_double(info: u32) -> bool { info == (1 << 5) }

/// Z_TYPE_FLAGS_MASK bits present in type_info (0xff00).
pub fn type_info_flags_nonzero(type_info: u32) -> bool {
    type_info & 0xff00 != 0
}

/// Typed property mask carries a real type (low 25 bits).
pub fn prop_type_mask_has_type(type_mask: u32) -> bool {
    type_mask & ((1 << 25) - 1) != 0
}

/// Call-info / extended_value flag tests.
pub fn call_info_release_this_flag(call_info: u32) -> bool { call_info & (1 << 21) != 0 }
pub fn call_info_is_closure(call_info: u32) -> bool { call_info & (1 << 22) != 0 }
pub fn call_info_has_extra_named(call_info: u32) -> bool { call_info & (1 << 27) != 0 }
pub fn jmp_null_bp_var_is_flag(extended_value: u32) -> bool { extended_value & 4 != 0 }
pub fn short_circuiting_chain_value(extended_value: u32) -> u32 { extended_value & 3 }

/// BP_VAR fetch-mode tests.
pub fn bp_var_is_r(type_0: i32) -> bool { type_0 == 0 }
pub fn bp_var_is_w(type_0: i32) -> bool { type_0 == 1 }
pub fn bp_var_is_rw(type_0: i32) -> bool { type_0 == 2 }
pub fn bp_var_is_is(type_0: i32) -> bool { type_0 == 3 }
pub fn bp_var_is_unset(type_0: i32) -> bool { type_0 == 5 }

/// ZEND_EXTRA_VALUE marker / user class type tests.
pub fn extra_is_extra_value(extra: u32) -> bool { extra == 1 }
pub fn ce_is_user_class(type_0: i32) -> bool { type_0 == 2 }

/// Zval type tag tests.
pub fn zval_type_is_null(t: i32) -> bool { t == 1 }
pub fn zval_type_is_false(t: i32) -> bool { t == 2 }
pub fn zval_type_is_true(t: i32) -> bool { t == 3 }
pub fn zval_type_is_long(t: i32) -> bool { t == 4 }
pub fn zval_type_is_double(t: i32) -> bool { t == 5 }
pub fn zval_type_is_string(t: i32) -> bool { t == 6 }
pub fn zval_type_is_array(t: i32) -> bool { t == 7 }
pub fn zval_type_is_object(t: i32) -> bool { t == 8 }
pub fn zval_type_is_resource(t: i32) -> bool { t == 9 }

/// IS_STATIC (15) type tag test.
pub fn zval_type_is_static(t: i32) -> bool { t == 15 }

/// C boolean flag (false_0/true_0 params) is set.
pub fn c_bool_is_true(flag: i32) -> bool { flag != 0 }

/// String length is zero (empty string).
pub fn len_is_zero(len: usize) -> bool { len == 0 }

/// zval type_info word is zero (undef slot).
pub fn type_info_is_zero(type_info: u32) -> bool { type_info == 0 }

/// zval type_info word is nonzero (defined slot).
pub fn type_info_is_nonzero(type_info: u32) -> bool { type_info != 0 }

/// CONST (1<<0) or CV (1<<3) operand.
pub fn operand_is_const_or_cv(op_type: i32) -> bool {
    op_type & ((1 << 0) | (1 << 3)) != 0
}

/// Handler result code is zero.
pub fn result_is_zero(result: i32) -> bool { result == 0 }

/// Operand value_type word is nonzero.
pub fn value_type_nonzero(value_type: u32) -> bool { value_type != 0 }

/// Opline extended_value is nonzero.
pub fn extended_value_nonzero(extended_value: u32) -> bool { extended_value != 0 }

/// Nesting/error level is zero.
pub fn level_is_zero(level: i32) -> bool { level == 0 }

/// do_exit flag is clear.
pub fn do_exit_is_zero(do_exit: i32) -> bool { do_exit == 0 }
/// no_discard flag is set.
pub fn fn_flags_has_no_discard(fn_flags: u32, no_discard: u32) -> bool { fn_flags & no_discard != 0 }

/// Original value type word is zero.
pub fn orig_val_type_is_zero(orig_val_type: u32) -> bool { orig_val_type == 0 }
/// Short-circuiting type word is zero.
pub fn short_circuiting_type_is_zero(t: u32) -> bool { t == 0 }

/// Overflow flag is set.
pub fn overflow_nonzero(overflow: i64) -> bool { overflow != 0 }
/// Count is nonzero.
pub fn count_nonzero(count: u32) -> bool { count != 0 }

/// Argument count is nonzero.
pub fn num_args_nonzero(num_args: u32) -> bool { num_args != 0 }
/// Flags word is nonzero.
pub fn flags_word_nonzero(flags: u32) -> bool { flags != 0 }

/// Return code is zero.
pub fn ret_is_zero(ret: i32) -> bool { ret == 0 }

/// Argument number is zero.
pub fn arg_num_is_zero(arg_num: u32) -> bool { arg_num == 0 }
/// Passed-args count is nonzero.
pub fn passed_args_nonzero(passed_args: u32) -> bool { passed_args != 0 }

/// Fetch-flags word (i32) is nonzero.
pub fn flags_i32_nonzero(flags: i32) -> bool { flags != 0 }

/// Zval type-flags word is present (counted / collectable family).
pub fn zval_type_flags_present(type_flags: i32) -> bool { type_flags != 0 }

/// Call-info bit is clear.
pub fn call_info_bit_clear(call_info: u32, bit: u32) -> bool { call_info & bit == 0 }
/// Call-info type mask is IS_OBJECT (8).
pub fn call_info_type_is_object(call_info: u32, type_mask: u32) -> bool { call_info & type_mask == 8 }

/// Fn-flags bit is clear.
pub fn fn_flag_mask_clear(fn_flags: u32, bit: u32) -> bool { fn_flags & bit == 0 }
/// Type-mask bit is set.
pub fn type_mask_bit_set(type_mask: u32, bit: u32) -> bool { type_mask & bit != 0 }
/// Type-mask bit is clear.
pub fn type_mask_bit_clear(type_mask: u32, bit: u32) -> bool { type_mask & bit == 0 }

/// Operand type is IS_CONST or IS_TMP_VAR.
pub fn operand_is_const_or_tmp(op_type: i32) -> bool { op_type & ((1 << 0) | (1 << 1)) != 0 }

/// Property offset is negative (dynamic / magic path).
pub fn prop_offset_is_negative(offset: i64) -> bool { offset < 0 }

/// Property offset is in the magic range (0, 16).
pub fn prop_offset_is_magic(offset: i64) -> bool { offset > 0 && offset < 16 }

/// Result code is negative.
pub fn result_i32_negative(result: i32) -> bool { result < 0 }
/// Result code is positive.
pub fn result_i32_positive(result: i32) -> bool { result > 0 }
/// Return code is negative.
pub fn ret_i32_negative(ret: i32) -> bool { ret < 0 }
/// Long value is negative.
pub fn lval_negative(lval: i64) -> bool { lval < 0 }
/// Length is negative.
pub fn len_negative(len: i64) -> bool { len < 0 }
/// Length is positive.
pub fn len_positive(len: i64) -> bool { len > 0 }
/// Last-var count is positive.
pub fn last_var_positive(last_var: i32) -> bool { last_var > 0 }
/// Count is positive.
pub fn count_u32_positive(count: u32) -> bool { count > 0 }

/// Class-entry flags bit is set.
pub fn ce_flags_bit_set(ce_flags: u32, bit: u32) -> bool { ce_flags & bit != 0 }
/// Property flags bit is set.
pub fn prop_flags_bit_set(flags: u32, bit: u32) -> bool { flags & bit != 0 }
/// Property flags mask is clear.
pub fn prop_flags_mask_clear(flags: u32, mask: u32) -> bool { flags & mask == 0 }
/// Extended value is IS_ARRAY (7).
pub fn extended_value_is_array(extended_value: u32) -> bool { extended_value == 7 }
/// Extended value is not MAY_BE_RESOURCE.
pub fn extended_value_not_resource(extended_value: u32, may_be_resource: u32) -> bool { extended_value != may_be_resource }
/// Extended value is zero.
pub fn extended_value_is_zero(extended_value: u32) -> bool { extended_value == 0 }

/// Argument number is within the fast-path bound (12).
pub fn arg_num_within_fast(arg_num: u32) -> bool { arg_num <= 12 }
/// Argument number is within the argument count.
pub fn arg_num_within_count(arg_num: u32, arg_count: u32) -> bool { arg_num <= arg_count }
/// Opcode equals the given opcode.
pub fn opcode_matches(opcode: i32, expected: i32) -> bool { opcode == expected }

/// Operand type has the IS_VAR bit.
pub fn operand_has_var_bit(op_type: i32) -> bool { op_type & (1 << 2) != 0 }
/// Operand type has the IS_CV bit.
pub fn operand_has_cv_bit(op_type: i32) -> bool { op_type & (1 << 3) != 0 }
/// Operand type has the IS_CONST bit.
pub fn operand_has_const_bit(op_type: i32) -> bool { op_type & (1 << 0) != 0 }

/// Type-info top bit (call frame marker) is set.
pub fn type_info_top_bit_set(type_info: u32) -> bool { type_info & (1 << 31) != 0 }
/// GC type-info is not immutable.
pub fn gc_type_not_immutable(type_info: u32) -> bool { type_info & (1 << 6) == 0 }

/// Type-info is exactly IS_LONG (4, no flags).
pub fn type_info_is_exact_long(type_info: u32) -> bool { type_info == 4 }
/// Type-info is exactly IS_DOUBLE (5, no flags).
pub fn type_info_is_exact_double(type_info: u32) -> bool { type_info == 5 }

/// Zval type is not IS_UNDEF (0).
pub fn ztype_not_undef(ztype: i32) -> bool { ztype != 0 }
/// Zval type is not IS_OBJECT (8).
pub fn zval_type_not_object_i32(t: i32) -> bool { t != 8 }
/// Zval type is not IS_ARRAY (7).
pub fn zval_type_not_array(t: i32) -> bool { t != 7 }
/// Zval type is not IS_LONG (4).
pub fn zval_type_not_long(t: i32) -> bool { t != 4 }
/// Zval type is not IS_STRING (6).
pub fn zval_type_not_string_i32(t: i32) -> bool { t != 6 }

/// Zval type is IS_CONSTANT_AST (11).
pub fn zval_type_is_constant_ast(t: i32) -> bool { t == 11 }
/// Zval type is _IS_ERROR (15).
pub fn zval_type_is_error(t: i32) -> bool { t == 15 }

/// Operand type is IS_CV (1<<3).
pub fn operand_type_is_cv(t: i32) -> bool { t == 8 }
/// Operand type is IS_UNUSED (0).
pub fn operand_type_is_unused(t: i32) -> bool { t == 0 }
/// Operand type is IS_VAR (1<<2).
pub fn operand_type_is_var(t: i32) -> bool { t == 4 }
/// Operand type is not IS_CONST (1<<0).
pub fn operand_type_not_const(t: i32) -> bool { t != 1 }
/// Operand type is not IS_UNUSED (0).
pub fn operand_type_not_unused(t: i32) -> bool { t != 0 }
/// Result type is IS_SMART_BRANCH_JMPZ|IS_TMP_VAR ((1<<4)|(1<<1)).
pub fn result_type_is_smart_jmpz_tmp(t: i32) -> bool { t == 18 }
/// Result type is IS_SMART_BRANCH_JMPNZ|IS_TMP_VAR ((1<<5)|(1<<1)).
pub fn result_type_is_smart_jmpnz_tmp(t: i32) -> bool { t == 34 }

/// C bool flag is false (zero).
pub fn c_bool_is_false(flag: i32) -> bool { flag == 0 }

/// GC delref result reaches zero (u32 refcount).
pub fn gc_delref_reaches_zero(rc: u32) -> bool { rc == 0 }
/// GC refcount is zero (u32).
pub fn gc_refcount_is_zero(rc: u32) -> bool { rc == 0 }

/// Zval type is not IS_REFERENCE (10).
pub fn zval_type_not_reference(t: i32) -> bool { t != 10 }
/// Zval type is not IS_NULL (1).
pub fn zval_type_not_null(t: i32) -> bool { t != 1 }
/// Zval type is not IS_INDIRECT (12).
pub fn zval_type_not_indirect(t: i32) -> bool { t != 12 }

/// Refcount is exactly one (u32).
pub fn refcount_is_one(rc: u32) -> bool { rc == 1 }

/// Safe wrapper over a zval/GC `type_info` word (type-layer pilot,
/// round 70). Layout mirrors zend_types.h: low byte is the zval
/// type tag (Z_TYPE_MASK 0xff), type flags sit above
/// Z_TYPE_FLAGS_SHIFT (8); for GC headers the low nibble is the
/// GC type (GC_TYPE_MASK 0xf) and GC flags occupy 0x3f0.
/// The raw word stays in the adapter layer; only bit decoding
/// lives here, in the forbid(unsafe_code) core.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TypeInfo(pub u32);

/// Zval type tag decoded from `TypeInfo` (IS_* values).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ZvalKind {
    Undef, Null, False, True, Long, Double, String, Array,
    Object, Resource, Reference, ConstantAst, Indirect,
    Ptr, Error, Other(u8),
}

impl TypeInfo {
    pub const fn new(bits: u32) -> Self { TypeInfo(bits) }
    pub const fn bits(self) -> u32 { self.0 }
    /// Z_TYPE: low byte.
    pub const fn type_tag(self) -> u8 { (self.0 & 0xff) as u8 }
    /// Z_TYPE_FLAGS: bits above the tag byte.
    pub const fn type_flags(self) -> u32 { self.0 >> 8 }
    /// GC_TYPE: low nibble of a GC header word.
    pub const fn gc_type(self) -> u8 { (self.0 & 0xf) as u8 }
    /// GC flags field (GC_FLAGS_MASK 0x3f0, shift 0).
    pub const fn gc_flags(self) -> u32 { self.0 & 0x3f0 }
    pub const fn kind(self) -> ZvalKind {
        match self.type_tag() {
            0 => ZvalKind::Undef, 1 => ZvalKind::Null,
            2 => ZvalKind::False, 3 => ZvalKind::True,
            4 => ZvalKind::Long, 5 => ZvalKind::Double,
            6 => ZvalKind::String, 7 => ZvalKind::Array,
            8 => ZvalKind::Object, 9 => ZvalKind::Resource,
            10 => ZvalKind::Reference, 11 => ZvalKind::ConstantAst,
            12 => ZvalKind::Indirect, 13 => ZvalKind::Ptr,
            15 => ZvalKind::Error, t => ZvalKind::Other(t),
        }
    }
    /// IS_TYPE_REFCOUNTED type-flag bit.
    pub const fn is_refcounted(self) -> bool { self.type_flags() & 1 != 0 }
    /// IS_TYPE_COLLECTABLE type-flag bit.
    pub const fn is_collectable(self) -> bool { self.type_flags() & 2 != 0 }
    /// IS_TYPE_COPYABLE type-flag bit.
    pub const fn is_copyable(self) -> bool { self.type_flags() & 4 != 0 }
    pub const fn with_type_tag(self, tag: u8) -> Self {
        TypeInfo((self.0 & !0xff) | tag as u32)
    }
    pub const fn with_gc_flags_cleared(self, mask: u32) -> Self {
        TypeInfo(self.0 & !(mask & 0x3f0))
    }
    pub const fn with_gc_flags_set(self, mask: u32) -> Self {
        TypeInfo(self.0 | (mask & 0x3f0))
    }
    /// Unmasked bit set/clear for GC header words whose flag
    /// values are already shifted (GC_FLAGS_SHIFT is 0 in the
    /// translated headers); exact `|=` / `&= !` semantics.
    pub const fn with_bits_set(self, mask: u32) -> Self {
        TypeInfo(self.0 | mask)
    }
    pub const fn with_bits_cleared(self, mask: u32) -> Self {
        TypeInfo(self.0 & !mask)
    }
}

/// Safe wrapper over a zval `u1.v.type_flags` byte (type-layer
/// round 71): IS_TYPE_REFCOUNTED=1, IS_TYPE_COLLECTABLE=2,
/// IS_TYPE_COPYABLE=4 above the type tag byte. The raw byte
/// stays in the adapter layer; only bit decoding lives here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TypeFlags(pub u8);

impl TypeFlags {
    pub const fn new(bits: u8) -> Self { TypeFlags(bits) }
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn is_nonzero(self) -> bool { self.0 != 0 }
    pub const fn is_zero(self) -> bool { self.0 == 0 }
    pub const fn is_refcounted(self) -> bool { self.0 & 1 != 0 }
    pub const fn is_collectable(self) -> bool { self.0 & 2 != 0 }
    pub const fn is_copyable(self) -> bool { self.0 & 4 != 0 }
    pub const fn any_set(self, mask: u8) -> bool { self.0 & mask != 0 }
    pub const fn are_clear(self, mask: u8) -> bool { self.0 & mask == 0 }
}

#[cfg(test)]
mod tests {
    use super::{copy_ctor_decision, add_ref_decision, add_ref_inner_needs_addref, internal_dtor_is_string, CopyCtorDecision, AddRefDecision, instanceof_mode, interface_scan_contains, parent_walk_step, InstanceofMode, ParentWalkStep, string_compare_decision, StringCompareDecision, compare_objects_decision, compare_symbol_tables_equal, CompareObjectsDecision, add_array_decision, scalar_to_array_nan_warning, AddArrayDecision, get_string_decision, get_string_array_is_null, get_string_object_is_null, GetStringDecision, object_do_operation_applies, binop_do_operation_decision, BinopDoOperation, bitwise_both_long, is_reference_type,long_operand_decision, LongOperandDecision,try_get_long_decision, try_get_long_trailing_copy, TryGetLongDecision,get_long_decision, get_double_decision, get_long_string_decision, get_number_cast_usable, GetNumberDecision, GetLongStringDecision,
        compare_bool_result_type, compare_double_double, compare_double_long, compare_fast_decision, compare_long_double,
        compare_long_long, compare_slow_decision, convert_decision, identical_bool_result_type, identical_decision, is_true_value, legacy_type_known_id, not_identical_fast_decision, not_operand_decision, not_result_type, concat_operand_decision, concat_result_decision, concat_overflow, ConcatOperandDecision, ConcatResultDecision, scalar_to_number_decision, ScalarToNumberDecision, increment_decision, decrement_decision, inc_dec_string_decision, IncDecDecision, IncDecStringDecision, xor_operand_decision, xor_result_type,
        type_name_by_const, CompareBoolOp, CompareFastDecision, CompareSlowDecision, ConvertDecision, IdenticalDecision, BoolOperandDecision, IsTrueDecision, IsTrueInput, NotIdenticalDecision,
    };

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

    #[test]
    fn is_true_vectors() {
        use IsTrueDecision::*;
        assert_eq!(is_true_value(IsTrueInput::True), Bool(true));
        assert_eq!(is_true_value(IsTrueInput::Long(0)), Bool(false));
        assert_eq!(is_true_value(IsTrueInput::Long(-1)), Bool(true));
        assert_eq!(is_true_value(IsTrueInput::Double(0.0)), Bool(false));
        assert_eq!(is_true_value(IsTrueInput::Double(-0.0)), Bool(false));
        assert_eq!(is_true_value(IsTrueInput::Double(0.5)), Bool(true));
        assert_eq!(is_true_value(IsTrueInput::Double(f64::NAN)), NanBool(true));
        assert_eq!(is_true_value(IsTrueInput::Str { len: 0, first: 0 }), Bool(false));
        assert_eq!(is_true_value(IsTrueInput::Str { len: 1, first: b'0' }), Bool(false));
        assert_eq!(is_true_value(IsTrueInput::Str { len: 1, first: b'1' }), Bool(true));
        assert_eq!(is_true_value(IsTrueInput::Str { len: 2, first: b'0' }), Bool(true));
        assert_eq!(is_true_value(IsTrueInput::Array(0)), Bool(false));
        assert_eq!(is_true_value(IsTrueInput::Array(3)), Bool(true));
        assert_eq!(is_true_value(IsTrueInput::Object), Object);
        assert_eq!(is_true_value(IsTrueInput::Resource(0)), Bool(false));
        assert_eq!(is_true_value(IsTrueInput::Resource(5)), Bool(true));
        assert_eq!(is_true_value(IsTrueInput::Reference), Reference);
        assert_eq!(is_true_value(IsTrueInput::Other), Bool(false));
    }
    #[test]
    fn compare_fast_vectors() {
        use CompareFastDecision::*;
        assert_eq!(compare_fast_decision(4, 4), LongLong);
        assert_eq!(compare_fast_decision(5, 4), DoubleLong);
        assert_eq!(compare_fast_decision(4, 5), LongDouble);
        assert_eq!(compare_fast_decision(5, 5), DoubleDouble);
        assert_eq!(compare_fast_decision(7, 7), Arrays);
        assert_eq!(compare_fast_decision(1, 1), Const(0));
        assert_eq!(compare_fast_decision(1, 2), Const(0));
        assert_eq!(compare_fast_decision(2, 1), Const(0));
        assert_eq!(compare_fast_decision(2, 2), Const(0));
        assert_eq!(compare_fast_decision(3, 3), Const(0));
        assert_eq!(compare_fast_decision(1, 3), Const(-1));
        assert_eq!(compare_fast_decision(3, 1), Const(1));
        assert_eq!(compare_fast_decision(6, 6), StringString);
        assert_eq!(compare_fast_decision(1, 6), NullString);
        assert_eq!(compare_fast_decision(6, 1), StringNull);
        assert_eq!(compare_fast_decision(4, 6), LongString);
        assert_eq!(compare_fast_decision(6, 4), StringLong);
        assert_eq!(compare_fast_decision(5, 6), DoubleString);
        assert_eq!(compare_fast_decision(6, 5), StringDouble);
        assert_eq!(compare_fast_decision(8, 1), Const(1));
        assert_eq!(compare_fast_decision(1, 8), Const(-1));
        assert_eq!(compare_fast_decision(2, 3), Slow);
        assert_eq!(compare_fast_decision(3, 2), Slow);
        assert_eq!(compare_fast_decision(7, 4), Slow);
        assert_eq!(compare_fast_decision(8, 8), Slow);
        assert_eq!(compare_fast_decision(10, 4), Slow);
        assert_eq!(compare_long_long(1, 2), -1);
        assert_eq!(compare_long_long(2, 2), 0);
        assert_eq!(compare_long_long(i64::MAX, i64::MIN), 1);
        assert_eq!(compare_double_long(1.5, 1), 1);
        assert_eq!(compare_double_long(1.0, 1), 0);
        assert_eq!(compare_double_long(f64::NAN, 1), 1);
        assert_eq!(compare_long_double(1, 1.5), -1);
        assert_eq!(compare_long_double(1, f64::NAN), 1);
        assert_eq!(compare_double_double(f64::NAN, f64::NAN), 1);
        assert_eq!(compare_double_double(-0.0, 0.0), 0);
        assert_eq!(compare_double_double(f64::INFINITY, 1e308), 1);
    }
    #[test]
    fn compare_slow_vectors() {
        use CompareSlowDecision::*;
        // NaN present.
        assert_eq!(compare_slow_decision(1, 5, false, true), Const(-1));
        assert_eq!(compare_slow_decision(2, 5, false, true), Const(-1));
        assert_eq!(compare_slow_decision(3, 5, false, true), Const(0));
        assert_eq!(compare_slow_decision(5, 3, false, true), Const(0));
        assert_eq!(compare_slow_decision(5, 1, false, true), Const(1));
        assert_eq!(compare_slow_decision(5, 2, false, true), Const(1));
        assert_eq!(compare_slow_decision(4, 5, false, true), ConvertOp1);
        assert_eq!(compare_slow_decision(5, 6, false, true), ConvertOp2);
        assert_eq!(compare_slow_decision(6, 5, false, true), ConvertOp1);
        // No NaN: bool/null arms.
        assert_eq!(compare_slow_decision(1, 4, false, false), Op1BelowTrue);
        assert_eq!(compare_slow_decision(2, 6, false, false), Op1BelowTrue);
        assert_eq!(compare_slow_decision(3, 4, false, false), Op1True);
        assert_eq!(compare_slow_decision(4, 1, false, false), Op2BelowTrue);
        assert_eq!(compare_slow_decision(6, 2, false, false), Op2BelowTrue);
        assert_eq!(compare_slow_decision(4, 3, false, false), Op2True);
        assert_eq!(compare_slow_decision(7, 4, false, false), ConvertBoth);
        assert_eq!(compare_slow_decision(4, 7, false, false), ConvertBoth);
        assert_eq!(compare_slow_decision(9, 4, false, false), ConvertBoth);
        // Already converted.
        assert_eq!(compare_slow_decision(7, 4, true, false), Const(1));
        assert_eq!(compare_slow_decision(4, 7, true, false), Const(-1));
        assert_eq!(compare_slow_decision(4, 4, true, false), Unreachable);
    }
    #[test]
    fn convert_vectors() {
        use ConvertDecision::*;
        for target in [4, 5] {
            assert_eq!(convert_decision(target, 1), Const(0));
            assert_eq!(convert_decision(target, 2), Const(0));
            assert_eq!(convert_decision(target, 3), Const(1));
            assert_eq!(convert_decision(target, 9), Resource);
            assert_eq!(convert_decision(target, 6), FromString);
            assert_eq!(convert_decision(target, 7), Array);
            assert_eq!(convert_decision(target, 8), Object);
            assert_eq!(convert_decision(target, 10), Reference);
            assert_eq!(convert_decision(target, 0), Unreachable);
        }
        assert_eq!(convert_decision(4, 4), Keep);
        assert_eq!(convert_decision(4, 5), FromDouble);
        assert_eq!(convert_decision(5, 4), FromLong);
        assert_eq!(convert_decision(5, 5), Keep);
        assert_eq!(convert_decision(18, 2), Keep);
        assert_eq!(convert_decision(18, 3), Keep);
        assert_eq!(convert_decision(18, 1), Const(0));
        for src in [9, 4, 5, 6, 7] {
            assert_eq!(convert_decision(18, src), BoolScalar);
        }
        assert_eq!(convert_decision(18, 8), Object);
        assert_eq!(convert_decision(18, 10), Reference);
        assert_eq!(convert_decision(18, 0), Unreachable);
    }
    #[test]
    fn convert_string_array_object_vectors() {
        use ConvertDecision::*;
        assert_eq!(convert_decision(6, 0), EmptyString);
        assert_eq!(convert_decision(6, 1), EmptyString);
        assert_eq!(convert_decision(6, 2), EmptyString);
        assert_eq!(convert_decision(6, 3), OneString);
        assert_eq!(convert_decision(6, 6), Keep);
        assert_eq!(convert_decision(6, 9), ResourceString);
        assert_eq!(convert_decision(6, 4), LongString);
        assert_eq!(convert_decision(6, 5), DoubleString);
        assert_eq!(convert_decision(6, 7), ArrayString);
        assert_eq!(convert_decision(6, 8), Object);
        assert_eq!(convert_decision(6, 10), Reference);
        assert_eq!(convert_decision(7, 7), Keep);
        assert_eq!(convert_decision(7, 8), ObjectToArray);
        assert_eq!(convert_decision(7, 1), NullArray);
        assert_eq!(convert_decision(7, 10), Reference);
        assert_eq!(convert_decision(7, 4), ScalarToArray);
        assert_eq!(convert_decision(7, 0), ScalarToArray);
        assert_eq!(convert_decision(8, 7), ArrayToObject);
        assert_eq!(convert_decision(8, 8), Keep);
        assert_eq!(convert_decision(8, 1), NullObject);
        assert_eq!(convert_decision(8, 10), Reference);
        assert_eq!(convert_decision(8, 5), ScalarToObject);
        assert_eq!(convert_decision(8, 6), ScalarToObject);
    }
    #[test]
    fn not_identical_vectors() {
        use NotIdenticalDecision::*;
        assert_eq!(not_identical_fast_decision(4, 5), NotIdentical);
        assert_eq!(not_identical_fast_decision(2, 3), NotIdentical);
        assert_eq!(not_identical_fast_decision(0, 0), Identical);
        assert_eq!(not_identical_fast_decision(1, 1), Identical);
        assert_eq!(not_identical_fast_decision(2, 2), Identical);
        assert_eq!(not_identical_fast_decision(3, 3), Identical);
        assert_eq!(not_identical_fast_decision(4, 4), Defer);
        assert_eq!(not_identical_fast_decision(6, 6), Defer);
        assert_eq!(not_identical_fast_decision(10, 10), Defer);
    }

    #[test]
    fn bool_operand_vectors() {
        use BoolOperandDecision::*;
        assert_eq!(xor_operand_decision(2), False);
        assert_eq!(xor_operand_decision(3), True);
        assert_eq!(xor_operand_decision(10), DerefReference);
        assert_eq!(xor_operand_decision(8), DoOperationOrIsTrue);
        for t in [0, 1, 4, 5, 6, 7, 9] {
            assert_eq!(xor_operand_decision(t), IsTrue);
        }
        for t in [0, 1, 2] {
            assert_eq!(not_operand_decision(t), False);
        }
        assert_eq!(not_operand_decision(3), True);
        assert_eq!(not_operand_decision(10), DerefReference);
        assert_eq!(not_operand_decision(8), DoOperationOrIsTrue);
        for t in [4, 5, 6, 7, 9] {
            assert_eq!(not_operand_decision(t), IsTrue);
        }
        assert_eq!(xor_result_type(true, false), 3);
        assert_eq!(xor_result_type(false, true), 3);
        assert_eq!(xor_result_type(true, true), 2);
        assert_eq!(xor_result_type(false, false), 2);
        assert_eq!(not_result_type(true), 2);
        assert_eq!(not_result_type(false), 3);
    }

    #[test]
    fn compare_bool_vectors() {
        assert_eq!(compare_bool_result_type(CompareBoolOp::Equal, 0), 3);
        assert_eq!(compare_bool_result_type(CompareBoolOp::Equal, -1), 2);
        assert_eq!(compare_bool_result_type(CompareBoolOp::NotEqual, 1), 3);
        assert_eq!(compare_bool_result_type(CompareBoolOp::Smaller, -5), 3);
        assert_eq!(compare_bool_result_type(CompareBoolOp::Smaller, 0), 2);
        assert_eq!(compare_bool_result_type(CompareBoolOp::SmallerOrEqual, 0), 3);
        assert_eq!(compare_bool_result_type(CompareBoolOp::SmallerOrEqual, 2), 2);
        assert_eq!(identical_bool_result_type(true, false), 3);
        assert_eq!(identical_bool_result_type(true, true), 2);
        assert_eq!(identical_bool_result_type(false, true), 3);
    }

    #[test]
    fn inc_dec_vectors() {
        use IncDecDecision::*;
        assert_eq!(increment_decision(4), Long);
        assert_eq!(increment_decision(5), Double);
        assert_eq!(increment_decision(1), NullIncrement);
        assert_eq!(increment_decision(6), String);
        assert_eq!(increment_decision(2), BoolWarn);
        assert_eq!(increment_decision(3), BoolWarn);
        assert_eq!(increment_decision(10), DerefReference);
        assert_eq!(increment_decision(8), Object);
        for t in [0, 7, 9] {
            assert_eq!(increment_decision(t), TypeError);
            assert_eq!(decrement_decision(t, false), TypeError);
        }
        assert_eq!(decrement_decision(4, false), Long);
        assert_eq!(decrement_decision(5, false), Double);
        assert_eq!(decrement_decision(6, false), String);
        assert_eq!(decrement_decision(6, true), EmptyStringDecrement);
        assert_eq!(decrement_decision(1, false), NullWarn);
        assert_eq!(decrement_decision(2, false), BoolWarn);
        assert_eq!(decrement_decision(10, false), DerefReference);
        assert_eq!(decrement_decision(8, false), Object);
        assert_eq!(inc_dec_string_decision(4), IncDecStringDecision::Long);
        assert_eq!(inc_dec_string_decision(5), IncDecStringDecision::Double);
        assert_eq!(inc_dec_string_decision(0), IncDecStringDecision::NonNumeric);
        assert_eq!(inc_dec_string_decision(6), IncDecStringDecision::NonNumeric);
    }

    #[test]
    fn scalar_to_number_vectors() {
        use ScalarToNumberDecision::*;
        for mode in [0, 1, 2] {
            assert_eq!(scalar_to_number_decision(1, mode), ConstZero);
            assert_eq!(scalar_to_number_decision(2, mode), ConstZero);
            assert_eq!(scalar_to_number_decision(3, mode), ConstOne);
            assert_eq!(scalar_to_number_decision(6, mode), FromString);
            assert_eq!(scalar_to_number_decision(8, mode), Object);
            assert_eq!(scalar_to_number_decision(4, mode), Keep);
            assert_eq!(scalar_to_number_decision(5, mode), Keep);
        }
        assert_eq!(scalar_to_number_decision(9, 0), Resource);
        assert_eq!(scalar_to_number_decision(9, 1), Resource);
        assert_eq!(scalar_to_number_decision(9, 2), Fail);
        assert_eq!(scalar_to_number_decision(7, 0), Keep);
        assert_eq!(scalar_to_number_decision(7, 1), Keep);
        assert_eq!(scalar_to_number_decision(7, 2), Fail);
        assert_eq!(scalar_to_number_decision(10, 0), UnwrapReference);
        assert_eq!(scalar_to_number_decision(10, 1), Keep);
        assert_eq!(scalar_to_number_decision(10, 2), Keep);
    }
    #[test]
    fn concat_vectors() {
        use ConcatOperandDecision::*;
        assert_eq!(concat_operand_decision(6, -1), DirectString);
        assert_eq!(concat_operand_decision(10, 6), RefString);
        assert_eq!(concat_operand_decision(10, 4), RefConvert);
        assert_eq!(concat_operand_decision(10, 10), RefConvert);
        for t in [0, 1, 2, 3, 4, 5, 7, 8, 9] {
            assert_eq!(concat_operand_decision(t, -1), Convert);
        }
        assert_eq!(concat_result_decision(0, 0), ConcatResultDecision::UseOp2);
        assert_eq!(concat_result_decision(0, 5), ConcatResultDecision::UseOp2);
        assert_eq!(concat_result_decision(5, 0), ConcatResultDecision::UseOp1);
        assert_eq!(concat_result_decision(5, 5), ConcatResultDecision::Allocate);
        assert!(!concat_overflow(0, 0));
        assert!(!concat_overflow(u64::MAX - 32, 0));
        assert!(concat_overflow(u64::MAX - 31, 0));
        assert!(concat_overflow(u64::MAX, 1));
        assert!(!concat_overflow(1 << 40, 1 << 40));
    }
    #[test]
    fn get_number_vectors() {
        use GetNumberDecision::*;
        assert_eq!(get_long_decision(0), Zero);
        assert_eq!(get_double_decision(0), Unreachable);
        for t in [1, 2] {
            assert_eq!(get_long_decision(t), Zero);
            assert_eq!(get_double_decision(t), Zero);
        }
        assert_eq!(get_long_decision(3), One);
        assert_eq!(get_double_decision(3), One);
        assert_eq!(get_long_decision(9), ResourceHandle);
        assert_eq!(get_double_decision(9), ResourceHandle);
        assert_eq!(get_long_decision(4), LongValue);
        assert_eq!(get_double_decision(4), LongValue);
        assert_eq!(get_long_decision(5), DoubleValue);
        assert_eq!(get_double_decision(5), DoubleValue);
        assert_eq!(get_long_decision(6), StringValue);
        assert_eq!(get_double_decision(6), StringValue);
        assert_eq!(get_long_decision(7), ArrayCount);
        assert_eq!(get_double_decision(7), ArrayCount);
        assert_eq!(get_long_decision(8), ObjectCast);
        assert_eq!(get_double_decision(8), ObjectCast);
        assert_eq!(get_long_decision(10), Reference);
        assert_eq!(get_double_decision(10), Reference);
        for t in [-1, 11, 18] {
            assert_eq!(get_long_decision(t), Unreachable);
            assert_eq!(get_double_decision(t), Unreachable);
        }
        assert_eq!(get_long_string_decision(0), GetLongStringDecision::Zero);
        assert_eq!(get_long_string_decision(4), GetLongStringDecision::LongValue);
        assert_eq!(get_long_string_decision(5), GetLongStringDecision::DoubleCap);
        assert!(get_number_cast_usable(4, 4));
        assert!(get_number_cast_usable(5, 5));
        assert!(!get_number_cast_usable(5, 4));
        assert!(!get_number_cast_usable(0, 4));
    }
    #[test]
    fn try_get_long_vectors() {
        use TryGetLongDecision::*;
        assert_eq!(try_get_long_decision(1), Zero);
        assert_eq!(try_get_long_decision(2), Zero);
        assert_eq!(try_get_long_decision(3), One);
        assert_eq!(try_get_long_decision(5), DoubleValue);
        assert_eq!(try_get_long_decision(6), StringValue);
        assert_eq!(try_get_long_decision(8), ObjectCast);
        assert_eq!(try_get_long_decision(9), Fail);
        assert_eq!(try_get_long_decision(7), Fail);
        assert_eq!(try_get_long_decision(10), Reference);
        for t in [0, 4, -1, 11] {
            assert_eq!(try_get_long_decision(t), Unreachable);
        }
        assert!(try_get_long_trailing_copy(true, 5));
        assert!(try_get_long_trailing_copy(true, 0));
        assert!(!try_get_long_trailing_copy(true, 4));
        assert!(!try_get_long_trailing_copy(false, 5));
    }
    #[test]
    fn long_operand_vectors() {
        use LongOperandDecision::*;
        assert_eq!(long_operand_decision(4, -1), Direct);
        assert_eq!(long_operand_decision(4, 6), Direct);
        assert_eq!(long_operand_decision(10, 4), UnwrapDirect);
        for (t, inner) in [(10, 6), (10, 10), (10, -1), (6, -1), (8, -1), (1, -1), (5, -1)] {
            assert_eq!(long_operand_decision(t, inner), Slow);
        }
    }
    #[test]
    fn bitwise_entry_vectors() {
        assert!(bitwise_both_long(4, 4));
        for (a, b) in [(4, 6), (6, 4), (10, 4), (6, 6)] {
            assert!(!bitwise_both_long(a, b));
        }
        assert!(is_reference_type(10));
        for t in [4, 6, 8, 0] {
            assert!(!is_reference_type(t));
        }
    }

    #[test]
    fn binop_do_operation_vectors() {
        use BinopDoOperation::*;
        // op1 object with handler wins, op2 handler not consulted
        assert_eq!(binop_do_operation_decision(8, 8, &|w| w == 0), Op1);
        assert_eq!(binop_do_operation_decision(8, 4, &|_| true), Op1);
        // op1 object without handler -> op2 considered
        assert_eq!(binop_do_operation_decision(8, 8, &|w| w == 1), Op2);
        // op1 non-object -> op2 object with handler
        assert_eq!(binop_do_operation_decision(4, 8, &|w| w == 1), Op2);
        // neither
        assert_eq!(binop_do_operation_decision(8, 8, &|_| false), None);
        assert_eq!(binop_do_operation_decision(4, 6, &|_| true), None);
        // handler predicate only consulted for objects
        let calls = std::cell::Cell::new(0);
        assert_eq!(binop_do_operation_decision(4, 6, &|_| { calls.set(calls.get()+1); true }), None);
        assert_eq!(calls.get(), 0);
        let calls = std::cell::Cell::new(0);
        assert_eq!(binop_do_operation_decision(8, 8, &|_| { calls.set(calls.get()+1); true }), Op1);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn object_do_operation_vectors() {
        assert!(object_do_operation_applies(8, &|| true));
        assert!(!object_do_operation_applies(8, &|| false));
        for t in [0, 1, 4, 6, 7, 10] {
            let calls = std::cell::Cell::new(0);
            assert!(!object_do_operation_applies(t, &|| { calls.set(calls.get()+1); true }));
            assert_eq!(calls.get(), 0);
        }
    }

    #[test]
    fn get_string_vectors() {
        use GetStringDecision::*;
        assert_eq!(get_string_decision(0), Empty);
        assert_eq!(get_string_decision(1), Empty);
        assert_eq!(get_string_decision(2), Empty);
        assert_eq!(get_string_decision(3), One);
        assert_eq!(get_string_decision(9), Resource);
        assert_eq!(get_string_decision(4), Long);
        assert_eq!(get_string_decision(5), Double);
        assert_eq!(get_string_decision(7), Array);
        assert_eq!(get_string_decision(8), Object);
        assert_eq!(get_string_decision(10), DerefReference);
        assert_eq!(get_string_decision(6), Str);
        for t in [11, 12, -1, 99] { assert_eq!(get_string_decision(t), Unreachable); }
        assert!(get_string_array_is_null(true, true));
        assert!(!get_string_array_is_null(true, false));
        assert!(!get_string_array_is_null(false, true));
        assert!(get_string_object_is_null(true));
        assert!(!get_string_object_is_null(false));
    }

    #[test]
    fn add_array_vectors() {
        use AddArrayDecision::*;
        assert_eq!(add_array_decision(true, true, &|| 5), Noop);
        assert_eq!(add_array_decision(false, true, &|| 5), DupToResult);
        assert_eq!(add_array_decision(false, false, &|| 1), DupToResult);
        assert_eq!(add_array_decision(true, false, &|| 2), DupInPlace);
        assert_eq!(add_array_decision(true, false, &|| 1), MergeOnly);
        assert_eq!(add_array_decision(true, false, &|| 0), MergeOnly);
        let calls = std::cell::Cell::new(0);
        assert_eq!(add_array_decision(false, false, &|| { calls.set(calls.get()+1); 9 }), DupToResult);
        assert_eq!(calls.get(), 0);
        assert!(scalar_to_array_nan_warning(5, &|| true));
        assert!(!scalar_to_array_nan_warning(5, &|| false));
        let calls = std::cell::Cell::new(0);
        assert!(!scalar_to_array_nan_warning(4, &|| { calls.set(calls.get()+1); true }));
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn compare_objects_vectors() {
        use CompareObjectsDecision::*;
        // same pointer: handler never consulted
        assert_eq!(compare_objects_decision(true, &|| panic!("consulted")), Equal);
        assert_eq!(compare_objects_decision(false, &|| false), NoHandler);
        assert_eq!(compare_objects_decision(false, &|| true), CallHandler);
        assert!(compare_symbol_tables_equal(true));
        assert!(!compare_symbol_tables_equal(false));
    }

    #[test]
    fn string_compare_vectors() {
        use StringCompareDecision::*;
        assert_eq!(string_compare_decision(6, 6, &|| true), SameString);
        assert_eq!(string_compare_decision(6, 6, &|| false), DirectStrings);
        assert_eq!(string_compare_decision(6, 4, &|| panic!("consulted")), TmpStrings);
        assert_eq!(string_compare_decision(4, 6, &|| panic!("consulted")), TmpStrings);
        assert_eq!(string_compare_decision(7, 8, &|| panic!("consulted")), TmpStrings);
    }

    #[test]
    fn instanceof_vectors() {
        use InstanceofMode::*;
        use ParentWalkStep::*;
        assert_eq!(instanceof_mode(1), InterfaceScan);
        assert_eq!(instanceof_mode(1 | 0x400), InterfaceScan);
        assert_eq!(instanceof_mode(0), ParentWalk);
        assert_eq!(instanceof_mode(0x400), ParentWalk);
        assert!(!interface_scan_contains(0, &|_| panic!("consulted")));
        assert!(interface_scan_contains(3, &|i| i == 2));
        assert!(!interface_scan_contains(3, &|_| false));
        assert_eq!(parent_walk_step(true, false), Match);
        assert_eq!(parent_walk_step(true, true), Match);
        assert_eq!(parent_walk_step(false, true), End);
        assert_eq!(parent_walk_step(false, false), Continue);
    }

    #[test]
    fn variables_vectors() {
        use CopyCtorDecision::*;
        use AddRefDecision::*;
        assert_eq!(copy_ctor_decision(7), Array);
        assert_eq!(copy_ctor_decision(6), String);
        assert_eq!(copy_ctor_decision(4), Unreachable);
        assert_eq!(add_ref_decision(false, 10, &|| panic!("consulted")), Noop);
        assert_eq!(add_ref_decision(true, 10, &|| 1), UnwrapReference);
        assert_eq!(add_ref_decision(true, 10, &|| 2), AddRef);
        assert_eq!(add_ref_decision(true, 7, &|| panic!("consulted")), AddRef);
        assert!(add_ref_inner_needs_addref(0x100, 0xff00));
        assert!(!add_ref_inner_needs_addref(0x7, 0xff00));
        assert!(internal_dtor_is_string(6));
        assert!(!internal_dtor_is_string(7));
    }

    #[test]
    fn value_name_vectors() {
        use super::{value_name_unwrap_reference, value_name_decision, value_name_null_literal, value_name_false_literal, value_name_true_literal};
        use super::ValueNameDecision::*;
        assert!(value_name_unwrap_reference(10));
        assert!(!value_name_unwrap_reference(8));
        assert_eq!(value_name_decision(0, true), Null);
        assert_eq!(value_name_decision(0, false), Null);
        assert_eq!(value_name_decision(8, true), ClassName);
        assert_eq!(value_name_decision(2, true), FalseLiteral);
        assert_eq!(value_name_decision(3, true), TrueLiteral);
        assert_eq!(value_name_decision(2, false), ByConst);
        assert_eq!(value_name_decision(3, false), ByConst);
        assert_eq!(value_name_decision(4, true), ByConst);
        assert_eq!(value_name_null_literal(), b"null\0");
        assert_eq!(value_name_false_literal(), b"false\0");
        assert_eq!(value_name_true_literal(), b"true\0");
    }

    #[test]
    fn wrong_count_vectors() {
        use super::{wrong_count_qualifier, wrong_count_bound, wrong_count_plural, wrong_count_format, wrong_none_format};
        assert_eq!(wrong_count_qualifier(1, 1, 0), b"exactly\0");
        assert_eq!(wrong_count_qualifier(1, 1, 2), b"exactly\0");
        assert_eq!(wrong_count_qualifier(2, 3, 1), b"at least\0");
        assert_eq!(wrong_count_qualifier(2, 3, 4), b"at most\0");
        assert_eq!(wrong_count_bound(2, 1, 3), 2);
        assert_eq!(wrong_count_bound(2, 4, 3), 3);
        assert_eq!(wrong_count_bound(1, 0, 1), 1);
        assert_eq!(wrong_count_plural(1), b"\0");
        assert_eq!(wrong_count_plural(0), b"s\0");
        assert_eq!(wrong_count_plural(2), b"s\0");
        assert_eq!(wrong_count_format(), b"%s() expects %s %d argument%s, %d given\0");
        assert_eq!(wrong_none_format(), b"%s() expects exactly 0 arguments, %d given\0");
    }

    #[test]
    fn conversion_error_vectors() {
        use super::{incompatible_double_to_long_format, incompatible_string_to_long_format, oob_double_to_long_format, oob_string_to_long_format, nan_coerced_format};
        assert_eq!(incompatible_double_to_long_format(), b"Implicit conversion from float %.*H to int loses precision\0");
        assert_eq!(incompatible_string_to_long_format(), b"Implicit conversion from float-string \"%s\" to int loses precision\0");
        assert_eq!(oob_double_to_long_format(), b"The float %.*H is not representable as an int, cast occurred\0");
        assert_eq!(oob_string_to_long_format(), b"The float-string \"%s\" is not representable as an int, cast occurred\0");
        assert_eq!(nan_coerced_format(), b"unexpected NAN value was coerced to %s\0");
    }

    #[test]
    fn wrong_parameter_dispatch_vectors() {
        use super::{wrong_parameter_dispatch, WrongParameterDispatch::*};
        assert_eq!(wrong_parameter_dispatch(1), Some(Failure));
        assert_eq!(wrong_parameter_dispatch(2), Some(Callback));
        assert_eq!(wrong_parameter_dispatch(3), Some(Class));
        assert_eq!(wrong_parameter_dispatch(4), Some(ClassOrNull));
        assert_eq!(wrong_parameter_dispatch(5), Some(ClassOrString));
        assert_eq!(wrong_parameter_dispatch(6), Some(ClassOrStringOrNull));
        assert_eq!(wrong_parameter_dispatch(7), Some(ClassOrLong));
        assert_eq!(wrong_parameter_dispatch(8), Some(ClassOrLongOrNull));
        assert_eq!(wrong_parameter_dispatch(9), Some(WrongArg));
        assert_eq!(wrong_parameter_dispatch(10), None);
        assert_eq!(wrong_parameter_dispatch(11), Some(UnexpectedExtraNamed));
        assert_eq!(wrong_parameter_dispatch(12), Some(CallbackOrNull));
        assert_eq!(wrong_parameter_dispatch(0), None);
        assert_eq!(wrong_parameter_dispatch(-1), None);
    }

    #[test]
    fn expected_type_error_vectors() {
        use super::{expected_type_error_str, wrong_type_is_path_null_bytes};
        assert_eq!(expected_type_error_str(0), Some(&b"of type int\0"[..]));
        assert_eq!(expected_type_error_str(10), Some(&b"of type Traversable|array\0"[..]));
        assert_eq!(expected_type_error_str(16), Some(&b"of type string\0"[..]));
        assert_eq!(expected_type_error_str(33), Some(&b"of type object|string|null\0"[..]));
        assert_eq!(expected_type_error_str(34), None);
        assert_eq!(expected_type_error_str(35), None);
        assert!(wrong_type_is_path_null_bytes(16, 6));
        assert!(wrong_type_is_path_null_bytes(17, 6));
        assert!(!wrong_type_is_path_null_bytes(16, 4));
        assert!(!wrong_type_is_path_null_bytes(4, 6));
    }

    #[test]
    fn wrong_class_format_vectors() {
        use super::*;
        assert_eq!(wrong_class_format(), b"must be of type %s, %s given\0");
        assert_eq!(wrong_class_or_null_format(), b"must be of type ?%s, %s given\0");
        assert_eq!(wrong_class_or_long_format(), b"must be of type %s|int, %s given\0");
        assert_eq!(wrong_class_or_long_or_null_format(), b"must be of type %s|int|null, %s given\0");
        assert_eq!(wrong_class_or_string_format(), b"must be of type %s|string, %s given\0");
        assert_eq!(wrong_class_or_string_or_null_format(), b"must be of type %s|string|null, %s given\0");
        assert_eq!(wrong_callback_format(), b"must be a valid callback, %s\0");
        assert_eq!(wrong_callback_or_null_format(), b"must be a valid callback or null, %s\0");
        assert_eq!(unexpected_extra_named_format(), b"%s%s%s() does not accept unknown named parameters\0");
        assert_eq!(must_not_be_empty_format(), b"must not be empty\0");
    }

    #[test]
    fn argument_error_vectors() {
        use super::{argument_error_format, argument_name_open, argument_name_close, argument_name_empty};
        assert_eq!(argument_error_format(), b"%s(): Argument #%d%s%s%s %s\0");
        assert_eq!(argument_name_open(true), b" ($\0");
        assert_eq!(argument_name_open(false), b"\0");
        assert_eq!(argument_name_close(true), b")\0");
        assert_eq!(argument_name_close(false), b"\0");
        assert_eq!(argument_name_empty(), b"\0");
    }

    #[test]
    fn wrong_string_offset_vectors() {
        use super::{wrong_string_offset_message, wrong_param_count_format, wrong_property_read_format};
        assert_eq!(wrong_string_offset_message(27, 0), Some(&b"Cannot use assign-op operators with string offsets\0"[..]));
        assert_eq!(wrong_string_offset_message(155, 0), Some(&b"Cannot create references to/from string offsets\0"[..]));
        for op in [84, 87, 93, 96] {
            assert_eq!(wrong_string_offset_message(op, 1), Some(&b"Cannot create references to/from string offsets\0"[..]));
            assert_eq!(wrong_string_offset_message(op, 2), Some(&b"Cannot use string offset as an array\0"[..]));
            assert_eq!(wrong_string_offset_message(op, 3), Some(&b"Cannot use string offset as an object\0"[..]));
            assert_eq!(wrong_string_offset_message(op, 4), Some(&b"Cannot increment/decrement string offsets\0"[..]));
            assert_eq!(wrong_string_offset_message(op, 0), None);
            assert_eq!(wrong_string_offset_message(op, 5), None);
        }
        assert_eq!(wrong_string_offset_message(1, 1), None);
        assert_eq!(wrong_param_count_format(), b"Wrong parameter count for %s%s%s()\0");
        assert_eq!(wrong_property_read_format(), b"Attempt to read property \"%s\" on %s\0");
    }

    #[test]
    fn parse_arg_scalar_vectors() {
        use super::{parse_arg_bool_decision, parse_arg_long_decision, parse_arg_double_decision, ParseBoolDecision, ParseScalarDecision};
        assert_eq!(parse_arg_bool_decision(3, false, false), ParseBoolDecision::True);
        assert_eq!(parse_arg_bool_decision(2, true, true), ParseBoolDecision::False);
        assert_eq!(parse_arg_bool_decision(1, true, false), ParseBoolDecision::Null);
        assert_eq!(parse_arg_bool_decision(1, false, false), ParseBoolDecision::Slow);
        assert_eq!(parse_arg_bool_decision(1, false, true), ParseBoolDecision::FramelessSlow);
        assert_eq!(parse_arg_bool_decision(4, true, false), ParseBoolDecision::Slow);
        assert_eq!(parse_arg_long_decision(4, false, false), ParseScalarDecision::Direct);
        assert_eq!(parse_arg_long_decision(5, true, false), ParseScalarDecision::Slow);
        assert_eq!(parse_arg_long_decision(5, true, true), ParseScalarDecision::FramelessSlow);
        assert_eq!(parse_arg_long_decision(1, true, true), ParseScalarDecision::Null);
        assert_eq!(parse_arg_long_decision(1, false, false), ParseScalarDecision::Slow);
        assert_eq!(parse_arg_double_decision(5, false), ParseScalarDecision::Direct);
        assert_eq!(parse_arg_double_decision(4, true), ParseScalarDecision::Slow);
        assert_eq!(parse_arg_double_decision(1, true), ParseScalarDecision::Null);
        assert_eq!(parse_arg_double_decision(1, false), ParseScalarDecision::Slow);
    }

    #[test]
    fn parse_arg_number_str_vectors() {
        use super::{parse_arg_number_decision, parse_arg_str_decision, parse_arg_string_is_null, parse_arg_path_rejected, ParseScalarDecision};
        assert_eq!(parse_arg_number_decision(4, false), ParseScalarDecision::Direct);
        assert_eq!(parse_arg_number_decision(5, false), ParseScalarDecision::Direct);
        assert_eq!(parse_arg_number_decision(6, true), ParseScalarDecision::Slow);
        assert_eq!(parse_arg_number_decision(1, true), ParseScalarDecision::Null);
        assert_eq!(parse_arg_number_decision(1, false), ParseScalarDecision::Slow);
        assert_eq!(parse_arg_str_decision(6, false, false), ParseScalarDecision::Direct);
        assert_eq!(parse_arg_str_decision(1, true, true), ParseScalarDecision::Null);
        assert_eq!(parse_arg_str_decision(4, true, false), ParseScalarDecision::Slow);
        assert_eq!(parse_arg_str_decision(4, true, true), ParseScalarDecision::FramelessSlow);
        assert!(parse_arg_string_is_null(true, true));
        assert!(!parse_arg_string_is_null(false, true));
        assert!(!parse_arg_string_is_null(true, false));
        assert!(parse_arg_path_rejected(false, true, false));
        assert!(parse_arg_path_rejected(true, false, true));
        assert!(!parse_arg_path_rejected(true, true, true));
        assert!(!parse_arg_path_rejected(true, false, false));
    }

    #[test]
    fn parse_arg_container_vectors() {
        use super::{parse_arg_array_decision, parse_arg_array_ht_decision, parse_arg_ht_separate, parse_arg_ht_delref, parse_arg_object_decision, parse_arg_resource_decision, parse_arg_deref_is_null, ParseContainerDecision as D};
        assert_eq!(parse_arg_array_decision(7, false, false), D::Direct);
        assert_eq!(parse_arg_array_decision(8, false, true), D::Direct);
        assert_eq!(parse_arg_array_decision(8, false, false), D::Fail);
        assert_eq!(parse_arg_array_decision(1, true, false), D::Null);
        assert_eq!(parse_arg_array_decision(1, false, false), D::Fail);
        assert_eq!(parse_arg_array_ht_decision(7, false, true), D::Direct);
        assert_eq!(parse_arg_array_ht_decision(8, false, true), D::ObjectProperties);
        assert_eq!(parse_arg_array_ht_decision(8, false, false), D::Fail);
        assert_eq!(parse_arg_array_ht_decision(1, true, false), D::Null);
        assert!(parse_arg_ht_separate(true, true, 2));
        assert!(!parse_arg_ht_separate(true, true, 1));
        assert!(!parse_arg_ht_separate(false, true, 2));
        assert!(!parse_arg_ht_separate(true, false, 2));
        assert!(parse_arg_ht_delref(0));
        assert!(!parse_arg_ht_delref(1 << 6));
        assert_eq!(parse_arg_object_decision(8, false, true, false), D::Direct);
        assert_eq!(parse_arg_object_decision(8, false, false, true), D::Direct);
        assert_eq!(parse_arg_object_decision(8, false, false, false), D::Fail);
        assert_eq!(parse_arg_object_decision(1, true, false, false), D::Null);
        assert_eq!(parse_arg_object_decision(7, true, true, true), D::Fail);
        assert_eq!(parse_arg_resource_decision(9, false), D::Direct);
        assert_eq!(parse_arg_resource_decision(1, true), D::Null);
        assert_eq!(parse_arg_resource_decision(8, true), D::Fail);
        assert!(parse_arg_deref_is_null(1, true));
        assert!(!parse_arg_deref_is_null(1, false));
        assert!(!parse_arg_deref_is_null(7, true));
    }

    #[test]
    fn parse_arg_weak_vectors() {
        use super::{parse_strict_types, parse_arg_bool_weak_convertible, parse_null_deprecated_needed, parse_arg_long_double_rejected, parse_arg_long_weak_decision, parse_arg_double_weak_decision, numeric_str_long_decision, numeric_str_double_decision, ParseWeakDecision as W, NumericStrDecision as N};
        assert!(parse_strict_types(1 << 31));
        assert!(!parse_strict_types((1 << 31) - 1));
        assert!(parse_arg_bool_weak_convertible(6));
        assert!(parse_arg_bool_weak_convertible(0));
        assert!(!parse_arg_bool_weak_convertible(7));
        assert!(parse_null_deprecated_needed(1));
        assert!(!parse_null_deprecated_needed(2));
        assert!(parse_arg_long_double_rejected(f64::NAN));
        assert!(parse_arg_long_double_rejected(9223372036854775807i64 as f64));
        assert!(!parse_arg_long_double_rejected(9223372036854774784.0));
        assert!(!parse_arg_long_double_rejected(i64::MIN as f64));
        assert!(parse_arg_long_double_rejected(-9223372036854777856.0));
        assert_eq!(parse_arg_long_weak_decision(5), W::Double);
        assert_eq!(parse_arg_long_weak_decision(6), W::String);
        assert_eq!(parse_arg_long_weak_decision(0), W::Zero);
        assert_eq!(parse_arg_long_weak_decision(2), W::Zero);
        assert_eq!(parse_arg_long_weak_decision(3), W::One);
        assert_eq!(parse_arg_long_weak_decision(4), W::Fail);
        assert_eq!(parse_arg_double_weak_decision(4), W::Long);
        assert_eq!(parse_arg_double_weak_decision(5), W::Fail);
        assert_eq!(parse_arg_double_weak_decision(1), W::Zero);
        assert_eq!(numeric_str_long_decision(4), N::Already);
        assert_eq!(numeric_str_long_decision(5), N::Convert);
        assert_eq!(numeric_str_long_decision(0), N::Fail);
        assert_eq!(numeric_str_double_decision(5), N::Already);
        assert_eq!(numeric_str_double_decision(4), N::Convert);
        assert_eq!(numeric_str_double_decision(0), N::Fail);
    }

    #[test]
    fn parse_arg_str_number_slow_vectors() {
        use super::{parse_arg_str_weak_decision, parse_arg_number_slow_decision, parse_arg_number_or_str_decision, parse_cast_object_ok, ParseStrWeakDecision as S, ParseNumberSlowDecision as N};
        assert_eq!(parse_arg_str_weak_decision(0), S::Convert);
        assert_eq!(parse_arg_str_weak_decision(5), S::Convert);
        assert_eq!(parse_arg_str_weak_decision(6), S::Fail);
        assert_eq!(parse_arg_str_weak_decision(7), S::Fail);
        assert_eq!(parse_arg_str_weak_decision(8), S::ObjectCast);
        assert_eq!(parse_arg_number_slow_decision(6), N::String);
        assert_eq!(parse_arg_number_slow_decision(1), N::Zero);
        assert_eq!(parse_arg_number_slow_decision(3), N::One);
        assert_eq!(parse_arg_number_slow_decision(4), N::Fail);
        assert_eq!(parse_arg_number_slow_decision(8), N::Fail);
        assert_eq!(parse_arg_number_or_str_decision(2), N::Zero);
        assert_eq!(parse_arg_number_or_str_decision(3), N::One);
        assert_eq!(parse_arg_number_or_str_decision(6), N::Fail);
        assert_eq!(parse_arg_number_or_str_decision(8), N::ObjectCast);
        assert!(parse_cast_object_ok(0, 0));
        assert!(!parse_cast_object_ok(-1, 0));
    }

    #[test]
    fn parse_spec_scan_vectors() {
        use super::{parse_spec_scan_decision, parse_spec_counts_finalize, SpecScanDecision as D};
        for c in [108,100,115,98,114,97,111,79,122,90,67,104,102,70,65,72,112,83,80,76,110] {
            assert_eq!(parse_spec_scan_decision(c), D::Arg);
        }
        assert_eq!(parse_spec_scan_decision(124), D::Optional);
        assert_eq!(parse_spec_scan_decision(47), D::Modifier);
        assert_eq!(parse_spec_scan_decision(33), D::Modifier);
        assert_eq!(parse_spec_scan_decision(42), D::Varargs);
        assert_eq!(parse_spec_scan_decision(43), D::VarargsPlus);
        assert_eq!(parse_spec_scan_decision(0), D::Bad);
        assert_eq!(parse_spec_scan_decision(120), D::Bad);
        assert_eq!(parse_spec_counts_finalize(false, false, 0, 3, 0), (3, 3, 0));
        assert_eq!(parse_spec_counts_finalize(true, false, 1, 3, 0), (1, 3, 0));
        assert_eq!(parse_spec_counts_finalize(false, true, 0, 2, 2), (2, u32::MAX, 0));
        assert_eq!(parse_spec_counts_finalize(true, true, 1, 4, 3), (1, u32::MAX, 1));
    }

    #[test]
    fn parse_arg_count_vectors() {
        use super::{parse_arg_count_decision, parse_arg_count_error_parts, ArgCountDecision as D};
        assert_eq!(parse_arg_count_decision(2, 1, 3), D::Ok);
        assert_eq!(parse_arg_count_decision(0, 1, 3), D::TooFew);
        assert_eq!(parse_arg_count_decision(4, 1, 3), D::TooMany);
        assert_eq!(parse_arg_count_decision(1, 1, 1), D::Ok);
        assert_eq!(parse_arg_count_error_parts(0, 1, 1), (&b"exactly\0"[..], 1, &b"\0"[..]));
        assert_eq!(parse_arg_count_error_parts(0, 2, 3), (&b"at least\0"[..], 2, &b"s\0"[..]));
        assert_eq!(parse_arg_count_error_parts(5, 1, 3), (&b"at most\0"[..], 3, &b"s\0"[..]));
        assert_eq!(parse_arg_count_error_parts(5, 0, 1), (&b"at most\0"[..], 1, &b"\0"[..]));
    }

    #[test]
    fn parse_spec_modifier_vectors() {
        use super::{parse_spec_modifier_decision, parse_arg_separate_dup, SpecModifierDecision as D};
        assert_eq!(parse_spec_modifier_decision(47), D::Separate);
        assert_eq!(parse_spec_modifier_decision(33), D::CheckNull);
        assert_eq!(parse_spec_modifier_decision(108), D::Break);
        assert_eq!(parse_spec_modifier_decision(0), D::Break);
        assert!(parse_arg_separate_dup(7, 2));
        assert!(!parse_arg_separate_dup(7, 1));
        assert!(!parse_arg_separate_dup(6, 5));
    }

    #[test]
    fn parse_arg_expected_vectors() {
        use super::{parse_arg_expected, parse_arg_or_null_suffix, parse_arg_path_null_bytes};
        assert_eq!(parse_arg_expected(108, true), b"?int\0");
        assert_eq!(parse_arg_expected(108, false), b"int\0");
        assert_eq!(parse_arg_expected(110, true), b"int|float|null\0");
        assert_eq!(parse_arg_expected(80, false), b"string\0");
        assert_eq!(parse_arg_expected(114, true), b"resource or null\0");
        assert_eq!(parse_arg_expected(72, true), b"?array\0");
        assert_eq!(parse_arg_expected(79, false), b"object\0");
        assert_eq!(parse_arg_expected(102, true), b"a valid callback or null\0");
        assert_eq!(parse_arg_expected(90, false), b"unknown\0");
        assert_eq!(parse_arg_expected(122, true), b"unknown\0");
        assert_eq!(parse_arg_or_null_suffix(true), b" or null\0");
        assert_eq!(parse_arg_or_null_suffix(false), b"\0");
        assert!(parse_arg_path_null_bytes(6));
        assert!(!parse_arg_path_null_bytes(4));
    }
    #[test]
    fn parse_arg_wrapper_vectors() {
        use super::{parse_arg_wrapper_decision as d, parse_arg_error_kind, ParseArgWrapperDecision as D, ParseArgErrorKind as K};
        assert_eq!(d(false, false, false, false, false), D::Success);
        assert_eq!(d(false, true, true, true, true), D::Success);
        assert_eq!(d(true, true, false, false, true), D::FailureException);
        assert_eq!(d(true, false, false, false, true), D::ReportError);
        assert_eq!(d(true, false, false, true, true), D::ReportError);
        assert_eq!(d(true, false, false, false, false), D::ReportExpected);
        assert_eq!(d(true, false, true, false, true), D::FailureFreeError);
        assert_eq!(d(true, false, false, true, false), D::FailureSilent);
        assert_eq!(d(true, false, true, false, false), D::FailureSilent);
        assert_eq!(parse_arg_error_kind(true), K::Value);
        assert_eq!(parse_arg_error_kind(false), K::Type);
    }

    #[test]
    fn parse_va_loop_vectors() {
        use super::*;
        assert!(parse_loop_is_optional(124) && !parse_loop_is_optional(42));
        assert!(parse_loop_is_varargs(42) && parse_loop_is_varargs(43));
        assert!(!parse_loop_is_varargs(124) && !parse_loop_is_varargs(108));
        assert_eq!(parse_varargs_count(2, 1), 2);
        assert_eq!(parse_varargs_count(0, 1), 0);
        assert_eq!(parse_varargs_count(0, 2), u32::MAX);
        assert!(parse_varargs_fill(1) && !parse_varargs_fill(0));
        assert_eq!(parse_varargs_num_args(2, 2), 1);
        assert_eq!(parse_varargs_num_args(0, 1), 0);
        assert!(parse_failure_clears_varargs(true, true));
        assert!(!parse_failure_clears_varargs(true, false));
        assert!(!parse_failure_clears_varargs(false, true));
        assert!(parse_frame_args_exceeded(3, 2) && !parse_frame_args_exceeded(2, 2));
        assert!(parse_count_error_report(false) && !parse_count_error_report(true));
        assert!(parse_varargs_duplicate(true) && !parse_varargs_duplicate(false));
        assert!(parse_varargs_plus_counts(43) && !parse_varargs_plus_counts(42));
    }

    #[test]
    fn parse_method_params_vectors() {
        use super::{parse_method_params_decision as d, parse_method_params_ex_decision as dx, parse_method_ce_error, parse_method_ex_error_report, MethodParamsDecision as D};
        assert_eq!(d(true, false, 8), D::Method);
        assert_eq!(d(false, false, 8), D::Plain);
        assert_eq!(d(true, true, 8), D::Plain);
        assert_eq!(d(true, false, 6), D::Plain);
        assert_eq!(dx(false), D::Method);
        assert_eq!(dx(true), D::Plain);
        assert!(parse_method_ce_error(false, false));
        assert!(!parse_method_ce_error(true, false));
        assert!(!parse_method_ce_error(false, true));
        assert!(parse_method_ex_error_report(false));
        assert!(!parse_method_ex_error_report(true));
    }

    #[test]
    fn parse_arg_class_vectors() {
        use super::*;
        assert!(parse_arg_class_null_ok(true, 1));
        assert!(!parse_arg_class_null_ok(false, 1));
        assert!(!parse_arg_class_null_ok(true, 6));
        assert!(parse_arg_class_base_error(false, true, true));
        assert!(parse_arg_class_base_error(false, false, false));
        assert!(!parse_arg_class_base_error(false, false, true));
        assert!(!parse_arg_class_base_error(true, true, false));
        assert!(parse_arg_class_valid_error(true) && !parse_arg_class_valid_error(false));
        assert_eq!(null_arg_offset(1, 3), 0);
        assert_eq!(null_arg_offset(3, 3), 2);
        assert_eq!(null_arg_offset(9, 3), 3);
        assert_eq!(null_arg_offset(0, 3), 3);
        assert_eq!(null_arg_name_open(true), &b" ($\0"[..]);
        assert_eq!(null_arg_name_open(false), &b"\0"[..]);
        assert_eq!(null_arg_name_close(true), &b")\0"[..]);
        assert!(null_arg_use_fallback_type(true) && !null_arg_use_fallback_type(false));
        assert!(null_arg_deprecated_result(true) && !null_arg_deprecated_result(false));
        assert_eq!(parse_debug_separator(true), &b"::\0"[..]);
        assert_eq!(parse_debug_separator(false), &b"\0"[..]);
    }

    #[test]
    fn parse_strict_slow_vectors() {
        use super::{parse_strict_slow_reject as r, parse_exception_pending, parse_str_or_long_decision as d, StrOrLongDecision as D};
        assert!(r(true, true, true));
        assert!(!r(false, true, true) && !r(true, false, true) && !r(true, true, false));
        assert!(parse_exception_pending(false) && !parse_exception_pending(true));
        assert_eq!(d(true, true), D::Long);
        assert_eq!(d(false, true), D::Str);
        assert_eq!(d(false, false), D::Fail);
    }

    #[test]
    fn trigger_error_vectors() {
        use super::{trigger_error_decision as d, TriggerErrorDecision as D, strncmp_length_rejected};
        assert_eq!(d(256), D::DeprecatedUserError);
        assert_eq!(d(512), D::Raise);
        assert_eq!(d(1024), D::Raise);
        assert_eq!(d(16384), D::Raise);
        assert_eq!(d(1), D::Reject);
        assert_eq!(d(0), D::Reject);
        assert_eq!(d(-256), D::Reject);
        assert!(strncmp_length_rejected(-1));
        assert!(!strncmp_length_rejected(0));
    }

    #[test]
    fn func_args_vectors() {
        use super::{func_global_scope_rejected as g, func_arg_offset_negative as n,
            func_arg_offset_out_of_range as o, func_arg_extra_slot as e, func_args_has_extra as h};
        assert!(g(true, true));
        assert!(!g(false, true) && !g(true, false));
        assert!(n(-1) && !n(0));
        assert!(o(2, 2) && o(3, 2) && !o(1, 2) && o(0, 0));
        assert!(e(2, 2, 3));
        assert!(!e(1, 2, 3) && !e(2, 2, 2));
        assert!(h(3, 2) && !h(2, 2));
    }

    #[test]
    fn define_vectors() {
        use super::{define_class_constant_rejected as r, define_case_insensitive_warns as w,
            define_array_decision as d, DefineArrayDecision as D,
            define_result_is_true, defined_result_is_true};
        assert!(r(true) && !r(false));
        assert!(w(true) && !w(false));
        assert_eq!(d(true, true), D::ValidateAndCopy);
        assert_eq!(d(true, false), D::PlainCopy);
        assert_eq!(d(false, true), D::PlainCopy);
        assert!(define_result_is_true(true) && !define_result_is_true(false));
        assert!(defined_result_is_true(true) && !defined_result_is_true(false));
    }

    #[test]
    fn class_exists_vectors() {
        use super::{class_exists_flags_match as m, class_exists_lookup as l,
            ClassExistsLookup as L, name_leading_backslash as b, exists_result_is_true};
        assert!(m(0b101, 0b101, 0b010));
        assert!(!m(0b100, 0b101, 0));
        assert!(!m(0b111, 0b101, 0b010));
        assert!(m(0, 0, 0));
        assert_eq!(l(true), L::Autoload);
        assert_eq!(l(false), L::HashOnly);
        assert!(b('\\' as i32) && !b('A' as i32) && !b(0));
        assert!(exists_result_is_true(true) && !exists_result_is_true(false));
    }

    #[test]
    fn get_class_vectors() {
        use super::{get_class_decision as d, GetClassDecision as D,
            get_called_class_rejected as r, get_parent_deprecated as dep,
            get_parent_has_parent as h, extension_lookup as e, ExtensionLookup as E};
        assert_eq!(d(true, false), D::Object);
        assert_eq!(d(false, true), D::ScopeDeprecated);
        assert_eq!(d(false, false), D::NoScope);
        assert!(r(false) && !r(true));
        assert!(dep(false) && !dep(true));
        assert!(h(true, true) && !h(true, false) && !h(false, true));
        assert_eq!(e(1), E::Named);
        assert_eq!(e(-1), E::Named);
        assert_eq!(e(0), E::Core);
    }

    #[test]
    fn is_a_vectors() {
        use super::{is_a_subject as s, IsASubject as S, is_a_same_name_shortcut as sc,
            is_a_target as t, IsATarget as T};
        assert_eq!(s(true, 6), S::LookupClassName);
        assert_eq!(s(false, 6), S::Reject);
        assert_eq!(s(true, 8), S::ObjectClass);
        assert_eq!(s(false, 8), S::ObjectClass);
        assert_eq!(s(true, 4), S::Reject);
        assert!(sc(false, true));
        assert!(!sc(true, true));
        assert!(!sc(false, false));
        assert_eq!(t(false, false, false), T::UnknownClass);
        assert_eq!(t(true, false, true), T::UnknownClass);
        assert_eq!(t(true, true, true), T::SameClassSubclass);
        assert_eq!(t(false, true, true), T::InstanceofWalk);
        assert_eq!(t(true, true, false), T::InstanceofWalk);
    }

    #[test]
    fn property_method_exists_vectors() {
        use super::{obj_or_class_subject as s, ObjOrClassSubject as S,
            property_exists_declared as pd, property_exists_handler_applies as ha,
            method_exists_declared as md, method_exists_trampoline as tr,
            method_exists_closure_invoke as ci};
        assert_eq!(s(8), S::ObjectClass);
        assert_eq!(s(6), S::LookupClassName);
        assert_eq!(s(4), S::TypeError);
        assert!(pd(true, 0, false));
        assert!(pd(true, 4, true));
        assert!(!pd(true, 4, false));
        assert!(!pd(false, 0, true));
        assert!(ha(8));
        assert!(!ha(6));
        assert!(md(true, 4, false));
        assert!(md(false, 0, false));
        assert!(md(false, 4, true));
        assert!(!md(false, 4, false));
        assert!(tr(1 << 18));
        assert!(!tr(4));
        assert!(ci(true, true));
        assert!(!ci(true, false));
        assert!(!ci(false, true));
    }

    #[test]
    fn class_alias_vectors() {
        use super::{class_alias_fetch_flags as f, class_alias_outcome as o,
            ClassAliasOutcome as O};
        assert_eq!(f(true), 0);
        assert_eq!(f(false), 0x80);
        assert_eq!(o(true, true), O::Registered);
        assert_eq!(o(true, false), O::Redeclaration);
        assert_eq!(o(false, true), O::NotFound);
        assert_eq!(o(false, false), O::NotFound);
    }

    #[test]
    fn handler_vectors() {
        use super::{handler_previous_returned as pr, handler_callback_clears as cc,
            handler_restore_decision as rd, HandlerRestore as R,
            handler_none_args_rejected as na};
        assert!(!pr(0));
        assert!(pr(6));
        assert!(pr(8));
        assert!(cc(0));
        assert!(!cc(16));
        assert_eq!(rd(true), R::Clear);
        assert_eq!(rd(false), R::PopStack);
        assert!(!na(0));
        assert!(na(1));
    }

    #[test]
    fn exists_kind_vectors() {
        use super::{exists_kind_flags as f, ExistsKind as K};
        assert_eq!(f(K::Class), (8, 3));
        assert_eq!(f(K::Interface), (9, 0));
        assert_eq!(f(K::Trait), (2, 0));
        assert_eq!(f(K::Enum), (1 << 28, 0));
    }

    #[test]
    fn special_const_vectors() {
        use super::{special_const_kind as k, SpecialConst as S,
            special_const_len_gate as g, is_halt_offset_name as h,
            const_module_matches as m, const_is_persistent as pe};
        assert_eq!(k(b"null"), S::Null);
        assert_eq!(k(b"NULL"), S::Null);
        assert_eq!(k(b"NuLl"), S::Null);
        assert_eq!(k(b"true"), S::True);
        assert_eq!(k(b"TRUE"), S::True);
        assert_eq!(k(b"false"), S::False);
        assert_eq!(k(b"FALSE"), S::False);
        assert_eq!(k(b"falseX"), S::False);
        assert_eq!(k(b"nul"), S::None);
        assert_eq!(k(b"nullx"), S::None);
        assert_eq!(k(b"tru"), S::None);
        assert_eq!(k(b""), S::None);
        assert!(g(4) && g(5) && !g(3) && !g(6));
        assert!(h(b"__COMPILER_HALT_OFFSET__"));
        assert!(!h(b"__compiler_halt_offset__"));
        assert!(!h(b"__COMPILER_HALT_OFFSET__x"));
        assert!(m(0x7fffff << 8 | 1, 0x7fffff));
        assert!(!m(3 << 8 | 1, 4));
        assert!(m(0, 0));
        assert!(pe(1) && pe(0x101) && !pe(0) && !pe(0x100) && !pe(2));
    }

    #[test]
    fn const_register_vectors() {
        use super::{const_flags_pack as pack, const_flags_persistent_arg as pa,
            const_bool_type as bt, const_access_decision as acc, ConstAccess as A,
            const_is_user as user, const_deprecated_decision as dep,
            ConstDeprecated as D, const_set_deprecated as sd,
            const_attribute_flags as af};
        assert_eq!(pack(1, 5), 0x501);
        assert_eq!(pack(0x1ff, 0), 0xff);
        assert_eq!(pack(0, 0x7fffff), 0x7fffff00);
        assert!(pa(1) && pa(5) && !pa(0) && !pa(2));
        assert_eq!(bt(true), 3);
        assert_eq!(bt(false), 2);
        assert_eq!(acc(1), A::Public);
        assert_eq!(acc(5), A::Public);
        assert_eq!(acc(4), A::Private);
        assert_eq!(acc(2), A::Protected);
        assert_eq!(acc(0), A::Protected);
        assert!(user(0x7fffff00 | 1));
        assert!(!user(0x100));
        assert_eq!(dep(0, 4), D::Notice);
        assert_eq!(dep(0x100, 4), D::NoNotice);
        assert_eq!(dep(0, 0), D::NoNotice);
        assert_eq!(dep(0, 4 | 16), D::RecursiveSkip);
        assert_eq!(dep(0, 0x104), D::Notice);
        assert_eq!(sd(0x501), 0x505);
        assert_eq!(sd(0), 4);
        assert_eq!(af(0x7fffff00), 0);
        assert_eq!(af(0x100), 1);
    }

    #[test]
    fn declared_defined_vectors() {
        use super::{declared_kind_flags as f, DeclaredKind as K,
            declared_class_included as inc, declared_name_is_ce as ce,
            defined_functions_deprecated_arg as dep,
            defined_func_bucket as b, DefinedFuncBucket as B,
            defined_functions_internal_literal as lit,
            defined_vars_empty as empty};
        assert_eq!(f(K::Traits), 10);
        assert_eq!(f(K::Classes), 8);
        assert_eq!(f(K::Interfaces), 9);
        assert!(inc(8, 8, true));
        assert!(inc(8 | 2 | 16, 10, true));
        assert!(!inc(8 | 2, 8, true));
        assert!(!inc(2, 10, true));
        assert!(!inc(8, 8, false));
        assert!(ce(13) && !ce(6));
        assert!(dep(1) && !dep(0) && !dep(2));
        assert_eq!(b(true, 1), B::Internal);
        assert_eq!(b(true, 2), B::User);
        assert_eq!(b(true, 3), B::Skip);
        assert_eq!(b(false, 1), B::Skip);
        assert_eq!(lit(), b"internal");
        assert!(empty(true) && !empty(false));
    }

    #[test]
    fn resource_vectors() {
        use super::{resource_type_is_unknown as unk,
            resource_unknown_literal as ulit, resources_mode as mode,
            ResourcesMode as M, resource_included as inc,
            resource_named_id_invalid as inv,
            resource_invalid_type_literal as ilit};
        assert!(unk(true) && !unk(false));
        assert_eq!(ulit(), b"Unknown");
        assert_eq!(mode(true, false), M::All);
        assert_eq!(mode(true, true), M::All);
        assert_eq!(mode(false, true), M::UnknownOnly);
        assert_eq!(mode(false, false), M::Named);
        assert!(inc(M::All, true, -1, 0));
        assert!(!inc(M::All, false, 1, 0));
        assert!(inc(M::UnknownOnly, true, 0, 0));
        assert!(inc(M::UnknownOnly, true, -3, 0));
        assert!(!inc(M::UnknownOnly, true, 1, 0));
        assert!(inc(M::Named, true, 7, 7));
        assert!(!inc(M::Named, true, 7, 8));
        assert!(!inc(M::Named, false, 7, 7));
        assert!(inv(0) && inv(-1) && !inv(1));
        assert_eq!(ilit(), b"must be a valid resource type");
    }

    #[test]
    fn defined_constants_vectors() {
        use super::{const_category_slot as slot, defined_const_named as named,
            loaded_extensions_mode as mode, LoadedExtensionsMode as M,
            extension_loaded_type as lt, extension_funcs_decision as fd,
            ExtensionFuncsDecision as F};
        assert_eq!(slot(0x7fffff00 | 1, 72), Some(72));
        assert_eq!(slot(5 << 8, 72), Some(5));
        assert_eq!(slot(0, 72), Some(0));
        assert_eq!(slot(73 << 8, 72), None);
        assert_eq!(slot(72 << 8, 72), Some(72));
        assert!(named(false) && !named(true));
        assert_eq!(mode(true), M::ZendExtensions);
        assert_eq!(mode(false), M::Modules);
        assert_eq!(lt(true), 3);
        assert_eq!(lt(false), 2);
        assert_eq!(fd(true, true), F::NotFound);
        assert_eq!(fd(true, false), F::NotFound);
        assert_eq!(fd(false, false), F::Array);
        assert_eq!(fd(false, true), F::NoFunctions);
    }

    #[test]
    fn class_const_name_vectors() {
        use super::{class_const_name_kind as kind, ClassConstName as K,
            class_const_scope_decision as scope, ClassConstScope as S,
            class_const_no_scope_self_literal as l1,
            class_const_no_scope_parent_literal as l2,
            class_const_no_parent_literal as l3,
            class_const_no_scope_static_literal as l4};
        use std::cell::Cell;
        let calls = Cell::new(0);
        assert_eq!(kind(4, || 0, || { calls.set(1); 0 }, || 0), K::SelfScope);
        assert_eq!(calls.get(), 0);
        assert_eq!(kind(4, || 1, || 0, || 0), K::Fetch);
        assert_eq!(kind(6, || 0, || 0, || 1), K::ParentScope);
        assert_eq!(kind(6, || 0, || 1, || 0), K::StaticScope);
        assert_eq!(kind(6, || 0, || 1, || 1), K::Fetch);
        assert_eq!(kind(5, || 0, || 0, || 0), K::Fetch);
        assert_eq!(scope(K::SelfScope, true, false, false), S::UseScope);
        assert_eq!(scope(K::SelfScope, false, true, true), S::NoScopeSelf);
        assert_eq!(scope(K::ParentScope, false, true, false), S::NoScopeParent);
        assert_eq!(scope(K::ParentScope, true, false, false), S::NoParent);
        assert_eq!(scope(K::ParentScope, true, true, false), S::UseParent);
        assert_eq!(scope(K::StaticScope, false, false, true), S::UseCalled);
        assert_eq!(scope(K::StaticScope, true, true, false), S::NoCalledScope);
        assert_eq!(l1(), b"Cannot access \"self\" when no class scope is active\0");
        assert_eq!(l2(), b"Cannot access \"parent\" when no class scope is active\0");
        assert_eq!(l3(), b"Cannot access \"parent\" when current class scope has no parent\0");
        assert_eq!(l4(), b"Cannot access \"static\" when no class scope is active\0");
    }

    #[test]
    fn class_const_outcome_vectors() {
        use super::{class_const_outcome as o, ClassConstOutcome as O,
            ce_is_trait, class_const_undefined_format as fu,
            class_const_access_format as fa,
            class_const_trait_format as ft};
        assert_eq!(o(true, false, false, 0), O::UndefinedThrow);
        assert_eq!(o(true, true, true, 0x100), O::UndefinedSilent);
        assert_eq!(o(false, false, true, 0), O::AccessThrow);
        assert_eq!(o(false, false, false, 0x100), O::AccessSilent);
        assert_eq!(o(false, true, true, 0), O::TraitThrow);
        assert_eq!(o(false, true, true, 0x100), O::TraitSilent);
        assert_eq!(o(false, true, false, 0), O::Proceed);
        assert_eq!(o(false, true, false, 0x100), O::Proceed);
        assert!(ce_is_trait(2) && ce_is_trait(3) && !ce_is_trait(1) && !ce_is_trait(0));
        assert_eq!(fu(), b"Undefined constant %s::%s\0");
        assert_eq!(fa(), b"Cannot access %s constant %s::%s\0");
        assert_eq!(ft(), b"Cannot access trait constant %s::%s directly\0");
    }

    #[test]
    fn class_const_deprecated_vectors() {
        use super::{class_const_deprecated_decision as d,
            ClassConstDeprecated as D,
            class_const_deprecated_toggles_recursive as t,
            class_const_deprecated_aborts as a};
        assert_eq!(d(1 << 11, 0), D::Notice);
        assert_eq!(d(1 << 11, 0x100), D::Skip);
        assert_eq!(d((1 << 11) | 0x10, 0), D::Skip);
        assert_eq!(d(0, 0), D::Skip);
        assert_eq!(d(0x10, 0), D::Skip);
        assert!(t(2) && !t(1) && !t(0));
        assert!(a(true) && !a(false));
    }

    #[test]
    fn class_const_ast_vectors() {
        use super::{class_const_ast_decision as d, ClassConstAst as A,
            class_const_ast_update_failed as f,
            class_const_self_referencing_format as fmt};
        assert_eq!(d(true, 11, 0x80), A::NotAst);
        assert_eq!(d(false, 4, 0x80), A::NotAst);
        assert_eq!(d(false, 11, 0x80), A::SelfReferencing);
        assert_eq!(d(false, 11, 0), A::Update);
        assert_eq!(d(false, 11, 0x7f), A::Update);
        assert!(!f(0) && f(-1) && f(1));
        assert_eq!(fmt(), b"Cannot declare self-referencing constant %s::%s\0");
    }

    #[test]
    fn const_name_parse_vectors() {
        use super::{const_name_strip_leading_backslash as strip,
            const_name_split as split, ConstNameSplit as S,
            const_class_split_lens as cl, const_namespace_lens as ns,
            const_unqualified_fallback as fb, const_plain_lookup as pl,
            ConstPlainLookup as P, const_undefined_throws as th,
            const_undefined_format as fmt};
        assert!(strip('\\' as i32) && !strip('A' as i32) && !strip(0));
        assert_eq!(split(true, true, true, true), S::ClassConst);
        assert_eq!(split(true, false, true, true), S::Namespaced);
        assert_eq!(split(true, true, false, false), S::Plain);
        assert_eq!(split(false, false, false, true), S::Namespaced);
        assert_eq!(split(false, false, false, false), S::Plain);
        assert_eq!(cl(5, 9), (4, 3));
        assert_eq!(cl(1, 4), (0, 2));
        assert_eq!(ns(3, 7), (3, 3, 7, false));
        assert_eq!(ns(0, 40000).3, true);
        assert_eq!(ns(0, 32768), (0, 32767, 32768, true));
        assert_eq!(ns(0, 32767).3, false);
        assert!(fb(true, 0x800) && !fb(true, 0) && !fb(false, 0x800));
        assert_eq!(pl(false), P::ByPtr);
        assert_eq!(pl(true), P::ByStr);
        assert!(th(true, 0) && !th(true, 0x100) && !th(false, 0));
        assert_eq!(fmt(), b"Undefined constant \"%s\"\0");
    }


    #[test]
    fn const_register_reject_vectors() {
        use super::{const_register_pre_rejected as rej,
            const_already_defined_format as fmt,
            const_register_dtor_value as dtor,
            const_string_type_info as ti, const_is_persistent as pers};
        assert!(rej(true, true, false));
        assert!(rej(true, false, false));
        assert!(rej(false, false, true));
        assert!(!rej(false, true, true));
        assert!(!rej(false, false, false));
        assert!(!rej(false, true, false));
        assert_eq!(fmt(), b"Constant %s already defined, this will be an error in PHP 9\0");
        assert!(dtor(false) && !dtor(true));
        assert_eq!(ti(64), 6);
        assert_eq!(ti(64 | 128), 6);
        assert_eq!(ti(0), 262);
        assert_eq!(ti(128), 262);
        assert!(pers(1) && pers(0x101) && !pers(0) && !pers(0x100));
    }

    #[test]
    fn attribute_validate_vectors() {
        use super::{attribute_flags_default as def, attribute_flags_type_ok as tok,
            attribute_flags_valid as valid, attribute_flags_type_format as tf,
            attribute_flags_invalid_literal as inv,
            allow_dynamic_properties_decision as adp, AllowDynDecision as AD,
            allow_dynamic_properties_format as adf,
            allow_dynamic_properties_flag as adflag,
            validate_attribute_decision as va, ValidateAttrDecision as VA,
            validate_attribute_format as vaf,
            validate_deprecated_decision as vd, ValidateDeprecatedDecision as VD,
            validate_deprecated_format as vdf, deprecated_ce_flag as dflag,
            nodiscard_rejected as ndr, nodiscard_format as ndf, nodiscard_flag as ndflag};
        assert_eq!(def(), 127);
        assert!(tok(4) && !tok(6) && !tok(0));
        assert!(valid(0) && valid(255) && valid(128) && !valid(256) && !valid(0x8000));
        assert!(tf().starts_with(b"Attribute::__construct()"));
        assert_eq!(inv(), b"Invalid attribute flags specified\0");
        assert_eq!(adp(2), AD::Trait);
        assert_eq!(adp(2 | 1), AD::Trait);
        assert_eq!(adp(1), AD::Interface);
        assert_eq!(adp(1 << 16), AD::ReadonlyClass);
        assert_eq!(adp(1 << 28), AD::Enum);
        assert_eq!(adp(0), AD::Allow);
        assert_eq!(adp(1 << 15), AD::Allow);
        assert!(adf(AD::Trait).unwrap().ends_with(b"to trait %s\0"));
        assert!(adf(AD::Allow).is_none());
        assert_eq!(adflag(), 1 << 15);
        assert_eq!(va(2), VA::Trait);
        assert_eq!(va(1), VA::Interface);
        assert_eq!(va(1 << 28), VA::Enum);
        assert_eq!(va(1 << 6), VA::AbstractClass);
        assert_eq!(va((1 << 28) | (1 << 6)), VA::Enum);
        assert_eq!(va(0), VA::Allow);
        assert!(vaf(VA::AbstractClass).unwrap().ends_with(b"abstract class %s\0"));
        assert!(vaf(VA::Allow).is_none());
        assert_eq!(vd(2, 0), VD::NotClassTarget);
        assert_eq!(vd(1, 0), VD::Reject);
        assert_eq!(vd(1, 1), VD::Reject);
        assert_eq!(vd(1, 2), VD::MarkDeprecated);
        assert!(vdf().ends_with(b"to %s %s\0"));
        assert_eq!(dflag(), 1 << 11);
        assert!(ndr(true) && !ndr(false));
        assert!(ndf().ends_with(b"property hooks\0"));
        assert_eq!(ndflag(), 1 << 29);
    }

    #[test]
    fn attribute_get_vectors() {
        use super::{attribute_match as m, attribute_value_in_range as r,
            attribute_value_copy_decision as c, AttributeValueCopy as C,
            attribute_value_is_constant_ast as ast,
            attribute_object_fn_flags as ff, attribute_arg_is_named as named};
        assert!(m(0, 0, true) && m(3, 3, true));
        assert!(!m(0, 1, true) && !m(0, 0, false));
        assert!(r(0, 1) && r(2, 3) && !r(3, 3) && !r(0, 0));
        assert_eq!(c(6, 128, 6), C::Plain);
        assert_eq!(c(6 | (1 << 8), 0, 6), C::AddRef);
        assert_eq!(c(6 | (1 << 8), 128, 8), C::AddRef);
        assert_eq!(c(6 | (1 << 8), 128, 6), C::CopyCtor);
        assert_eq!(c(6 | (1 << 8), 128 | 64, 7), C::CopyCtor);
        assert!(ast(11) && !ast(6) && !ast(0));
        assert_eq!(ff(0), 1 << 18);
        assert_eq!(ff(2), (1 << 31) | (1 << 18));
        assert_eq!(ff(1), 1 << 18);
        assert_eq!(ff(3), (1 << 31) | (1 << 18));
        assert!(named(false) && !named(true));
    }

    #[test]
    fn attribute_target_vectors() {
        use super::{attribute_target_name as name, attribute_target_flag_set as set,
            attribute_target_separator as sep, attribute_target_needs_separator as need,
            attribute_repeated_candidate as rep, attribute_persistent as pers};
        assert_eq!(name(0), Some(&b"class\0"[..]));
        assert_eq!(name(1), Some(&b"function\0"[..]));
        assert_eq!(name(2), Some(&b"method\0"[..]));
        assert_eq!(name(3), Some(&b"property\0"[..]));
        assert_eq!(name(4), Some(&b"class constant\0"[..]));
        assert_eq!(name(5), Some(&b"parameter\0"[..]));
        assert_eq!(name(6), Some(&b"constant\0"[..]));
        assert_eq!(name(7), None);
        assert!(set(127, 0) && set(127, 6) && !set(127, 7));
        assert!(set(1, 0) && !set(1, 1) && set(64, 6));
        assert_eq!(sep(), b", \0");
        assert!(!need(0) && need(5));
        assert!(rep(false, 10, 10, true));
        assert!(!rep(true, 10, 10, true));
        assert!(!rep(false, 10, 11, true));
        assert!(!rep(false, 10, 10, false));
        assert!(pers(1) && pers(3) && !pers(0) && !pers(2));
    }

    #[test]
    fn attribute_add_vectors() {
        use super::{attribute_name_copy as copy, attribute_alloc_size as sz,
            attribute_class_flags as cf, internal_attribute_ce_ok as ok,
            internal_attribute_only_internal_format as f1,
            internal_attribute_not_marked_format as f2};
        assert!(copy(true, 128) && copy(false, 0));
        assert!(!copy(true, 0) && !copy(false, 128));
        assert!(copy(true, 128 | 64) && !copy(false, 128 | 64));
        assert_eq!(sz(64, 32, 0), 32);
        assert_eq!(sz(64, 32, 1), 64);
        assert_eq!(sz(64, 32, 3), 128);
        assert_eq!(cf(1), 1);
        assert_eq!(cf(2), 0);
        assert_eq!(cf(0), 1);
        assert!(ok(1) && !ok(2) && !ok(0));
        assert!(f1().starts_with(b"Only internal classes"));
        assert!(f2().starts_with(b"Classes must be first marked"));
    }

    #[test]
    fn class_vars_vectors() {
        use super::{class_var_included as inc, class_var_source as src,
            ClassVarSource as S, class_var_is_undef as undef,
            class_var_is_constant_ast as ast, object_vars_fast_path as fast,
            object_vars_always_duplicate as dup, mangled_vars_duplicate as mdup};
        assert!(inc(1, false, false));
        assert!(inc(2, true, false) && !inc(2, false, true));
        assert!(inc(4, false, true) && !inc(4, true, false));
        assert!(!inc(1 << 9, true, true));
        assert!(!inc(2 | (1 << 9), true, true));
        assert_eq!(src(true, 16), S::Static);
        assert_eq!(src(true, 0), S::Skip);
        assert_eq!(src(false, 0), S::Instance);
        assert_eq!(src(false, 16), S::Skip);
        assert!(undef(0) && !undef(1));
        assert!(ast(11) && ast(11 | (1 << 8)) && !ast(6));
        assert!(fast(0, true, 0) && !fast(1, true, 0));
        assert!(!fast(0, false, 0) && !fast(0, true, 32));
        assert!(dup(false) && !dup(true));
        assert!(mdup(1, true, 0) && mdup(0, false, 0) && mdup(0, true, 32));
        assert!(!mdup(0, true, 0));
    }

    #[test]
    fn object_vars_vectors() {
        use super::{object_var_entry as e, ObjectVarEntry as E,
            object_var_indirect_undef as iu, object_var_access_skipped as acc,
            object_var_unwrap_reference as ur, object_var_virtual_skipped as vs,
            object_var_key as k, ObjectVarKey as K, included_file_included as inc};
        assert_eq!(e(12), E::Indirect);
        assert_eq!(e(13), E::Ptr);
        assert_eq!(e(4), E::Dynamic);
        assert!(iu(0) && !iu(6));
        assert!(acc(true, -1) && !acc(true, 0) && !acc(false, -1));
        assert!(ur(10, 1) && !ur(10, 2) && !ur(4, 1));
        assert!(vs(1 << 9, false) && !vs(1 << 9, true) && !vs(1, false));
        assert_eq!(k(false, true, 0), K::Index);
        assert_eq!(k(true, false, 0), K::Unmangle);
        assert_eq!(k(true, true, 0), K::Symtable);
        assert_eq!(k(true, false, b'x'), K::Symtable);
        assert!(inc(true) && !inc(false));
    }

    #[test]
    fn backtrace_vectors() {
        use super::{backtrace_provide_object as po, backtrace_ignore_args as ia,
            backtrace_collect_args as ca, backtrace_frame_within_limit as wl,
            backtrace_frameless_num_args as fl, backtrace_fake_frame as ff};
        assert!(po(1) && po(3) && !po(0) && !po(2));
        assert!(ia(2) && ia(3) && !ia(1));
        assert!(ca(0) && ca(1) && !ca(2));
        assert!(wl(0, 100) && wl(2, 1) && !wl(2, 2) && !wl(-1, 0));
        assert_eq!(fl(204), Some(0));
        assert_eq!(fl(207), Some(3));
        assert_eq!(fl(203), None);
        assert_eq!(fl(208), None);
        assert!(ff(1 << 17, false, true, 73));
        assert!(!ff((1 << 16) | (1 << 17), false, true, 73));
        assert!(!ff(1 << 17, true, true, 73));
        assert!(!ff(1 << 17, false, false, 73));
        assert!(!ff(1 << 17, false, true, 72));
    }

    #[test]
    fn backtrace_args_vectors() {
        use super::{backtrace_args_named_path as np, backtrace_first_extra_arg as fe,
            sensitive_parameter_name as sn, sensitive_parameter_name_len as sl,
            backtrace_sensitive_check_applies as sca, backtrace_sensitive_index as si,
            backtrace_extra_named_applies as ena, backtrace_arg_unwrap_reference as ur};
        assert!(np(2, 0, 1 << 20));
        assert!(!np(1, 0, 1 << 20) && !np(2, 1 << 18, 1 << 20) && !np(2, 0, 0));
        assert_eq!(fe(1, 3), 1);
        assert_eq!(fe(5, 3), 3);
        assert_eq!(sn(), b"sensitiveparameter\0");
        assert_eq!(sl(), 18);
        assert!(sca(0, 2, 0) && !sca(2, 2, 0) && sca(5, 2, 1 << 14));
        assert_eq!(si(1, 2), 1);
        assert_eq!(si(5, 2), 2);
        assert!(ena(1 << 27, 1 << 14) && !ena(0, 1 << 14) && !ena(1 << 27, 0));
        assert!(ur(10) && !ur(4));
    }

    #[test]
    fn backtrace_frame_vectors() {
        use super::{backtrace_frame_named as named, backtrace_call_kind as ck,
            BacktraceCallKind as CK, backtrace_class_name_source as cns,
            BacktraceClassName as CN, backtrace_args_applies as aa,
            backtrace_include_kind as ik, BacktraceIncludeKind as IK,
            backtrace_include_builds_filename as bf};
        assert!(named(false, true) && !named(true, true) && !named(false, false));
        assert_eq!(ck(8, false), CK::ObjectMethod);
        assert_eq!(ck(8, true), CK::ObjectMethod);
        assert_eq!(ck(0, true), CK::StaticMethod);
        assert_eq!(ck(0, false), CK::PlainFunction);
        assert_eq!(cns(true, false), CN::Scope);
        assert_eq!(cns(false, true), CN::StdHandler);
        assert_eq!(cns(false, false), CN::CustomHandler);
        assert!(aa(0, 2) && !aa(2, 2) && !aa(0, 4));
        assert_eq!(ik(1), IK::Eval);
        assert_eq!(ik(2), IK::Include);
        assert_eq!(ik(4), IK::IncludeOnce);
        assert_eq!(ik(8), IK::Require);
        assert_eq!(ik(16), IK::RequireOnce);
        assert_eq!(ik(0), IK::Unknown);
        assert!(bf(IK::Include) && bf(IK::RequireOnce));
        assert!(!bf(IK::Eval) && !bf(IK::Unknown));
    }

    #[test]
    fn trace_string_vectors() {
        use super::{trace_field_is_string as fs, trace_line_is_int as li,
            trace_args_is_array as aa, trace_frame_is_array as fa,
            trace_arg_kind as k, TraceArgKind as K};
        assert!(fs(6) && !fs(4));
        assert!(li(4) && !li(6));
        assert!(aa(7) && fa(7) && !aa(8));
        assert_eq!(k(9), K::Resource);
        assert_eq!(k(7), K::Array);
        assert_eq!(k(8), K::Object);
        assert_eq!(k(4), K::Other);
        assert_eq!(super::trace_unknown_file_literal(), b"[unknown file]: \0");
        assert_eq!(super::trace_internal_function_literal(), b"[internal function]: \0");
        assert_eq!(super::trace_main_literal(), b" {main}\0");
        assert_eq!(super::trace_frame_not_array_format(), b"Expected array for frame %lu\0");
    }

    #[test]
    fn exception_tostring_vectors() {
        use super::{exception_trace_usable as tu, exception_trace_is_string as ts,
            exception_called_in_applies as ci, exception_tostring_format as fmt,
            exception_next_separator as ns};
        assert!(tu(6, 3) && !tu(6, 0) && !tu(4, 3));
        assert!(ts(6) && !ts(0));
        assert!(ci(true, false, true) && ci(false, true, true));
        assert!(!ci(false, false, true) && !ci(true, false, false));
        assert_eq!(super::exception_called_in_needle(), b", called in \0");
        assert_eq!(super::exception_main_trace_literal(), b"#0 {main}\n\0");
        assert!(fmt(true).starts_with(b"%S: %S"));
        assert!(fmt(false).starts_with(b"%S in"));
        assert_eq!(ns(1), b"\n\nNext \0");
        assert_eq!(ns(0), b"\0");
    }

    #[test]
    fn exception_previous_vectors() {
        use super::{exception_set_previous_missing as miss,
            exception_set_previous_rejected as rej, exception_ancestor_is_object as ao,
            exception_previous_is_null as pn, exception_update_code as uc,
            error_exception_update_lineno as ul};
        assert!(miss(true, false) && miss(false, true) && !miss(false, false));
        assert!(rej(true, false, false, false, false));
        assert!(rej(false, false, false, false, true));
        assert!(!rej(false, false, false, false, false));
        assert!(ao(8) && !ao(1));
        assert!(pn(1) && !pn(8));
        assert!(uc(5) && !uc(0));
        assert!(ul(false) && !ul(true));
    }

    #[test]
    fn exception_error_vectors() {
        use super::{exception_error_kind as k, ExceptionErrorKind as K,
            exception_error_severity as sev, exception_severity_dont_bail as db,
            exception_file_usable as fu, throw_object_missing as tm,
            throw_object_not_throwable as tt};
        assert_eq!(k(true, false, true, false, false), K::ParseOrCompile);
        assert_eq!(k(false, false, true, false, false), K::Throwable);
        assert_eq!(k(false, false, false, true, false), K::SilentExit);
        assert_eq!(k(false, false, false, false, false), K::Uncaught);
        assert_eq!(sev(true), 4 | (1 << 15));
        assert_eq!(sev(false), 64 | (1 << 15));
        assert_eq!(db(1), 1 | (1 << 15));
        assert!(fu(true, 3) && !fu(true, 0) && !fu(false, 3));
        assert!(tm(true, 8) && tm(false, 4) && !tm(false, 8));
        assert!(tt(true, true) && tt(false, false) && !tt(false, true));
        assert_eq!(super::exception_uncaught_format(), b"Uncaught %S\n  thrown\0");
    }

    #[test]
    fn exception_wakeup_vectors() {
        use super::{exception_wakeup_unset_message as um,
            exception_wakeup_unset_code as uc};
        assert!(!um(6) && !um(1) && um(4) && um(7));
        assert!(!uc(4) && !uc(6) && !uc(1) && uc(5) && uc(7));
        assert_eq!(super::exception_clone_literal(),
            b"Cannot clone object using __clone()\0");
    }

    #[test]
    fn exception_construct_vectors() {
        use super::{exception_construct_spec as cs,
            error_exception_construct_spec as es,
            exception_construct_failed as f,
            error_exception_zero_lineno as z};
        assert_eq!(cs(), b"|SlO!\0");
        assert_eq!(es(), b"|SllS!l!O!\0");
        assert!(f(-1) && !f(0) && !f(1));
        assert!(z(true, true) && !z(true, false)
            && !z(false, true) && !z(false, false));
    }

    #[test]
    fn exception_getter_vectors() {
        use super::{exception_none_args_rejected as n,
            exception_unwrap_reference as u,
            exception_copy_addref as a};
        assert!(!n(0) && n(1) && n(3));
        assert!(u(10) && !u(8) && !u(1));
        assert!(a(0x100, 0xff00) && !a(0x08, 0xff00));
    }

    #[test]
    fn exception_previous_addref_vectors() {
        use super::{exception_previous_addref as p, PreviousAddref as P};
        assert_eq!(p(4, 0xff00), P::None);
        assert_eq!(p(0x100 | 8, 0xff00), P::Direct);
        assert_eq!(p(0x100 | 10, 0xff00), P::Unwrap);
        assert_eq!(p(10, 0xff00), P::None);
    }

    #[test]
    fn exception_save_restore_vectors() {
        use super::{exception_save_link as sl, exception_save_stash as ss,
            exception_restore_decision as r, ExceptionRestore as R,
            exception_clear_release_prev as cp,
            exception_clear_nothing as cn,
            handle_exception_set as h};
        assert!(sl(true) && !sl(false));
        assert!(ss(true) && !ss(false));
        assert_eq!(r(true, true), R::LinkPrevious);
        assert_eq!(r(true, false), R::PromotePrevious);
        assert_eq!(r(false, true), R::Nothing);
        assert!(cp(true) && !cp(false));
        assert!(cn(false) && !cn(true));
        assert!(h(true, false, false, false));
        assert!(h(false, false, true, false));
        assert!(h(false, false, false, true));
        assert!(!h(false, false, false, false));
    }

    #[test]
    fn throw_internal_vectors() {
        use super::{throw_internal_discard as d,
            throw_internal_return_after_link as r,
            throw_internal_silent_parse_error as s,
            throw_internal_user_handler as u,
            throw_no_stack_frame_literal as l};
        assert!(d(true, true) && !d(true, false) && !d(false, true));
        assert!(r(true) && !r(false));
        assert!(s(true, true, false) && s(true, false, true));
        assert!(!s(true, false, false) && !s(false, true, false));
        assert!(u(true, false, false));
        assert!(!u(false, false, false) && !u(true, true, false)
            && !u(true, false, true));
        assert_eq!(l(), b"Exception thrown without a stack frame\0");
    }

    #[test]
    fn exception_default_new_vectors() {
        use super::{exception_fetch_trace as f,
            exception_trace_options as o,
            exception_use_executed_location as u,
            exception_hooked_props as h,
            exception_scope_fallback as s,
            exception_pending_return as p};
        assert!(f(true) && !f(false));
        assert_eq!(o(true, 2), 2);
        assert_eq!(o(false, 2), 0);
        assert!(u(false, false) && u(false, true));
        assert!(u(true, true) && !u(true, false));
        assert!(h(1) && !h(0));
        assert!(s(true) && !s(false));
        assert!(p(true) && !p(false));
    }

    #[test]
    fn throw_zstr_vectors() {
        use super::{unwind_exit_name as un, graceful_exit_name as gn,
            throw_default_ce as dc, throw_update_message as um,
            throw_update_code as uc, throw_make_message as mm,
            throw_release_message as rm,
            throw_error_update_severity as us};
        assert_eq!(un(), b"UnwindExit\0");
        assert_eq!(gn(), b"GracefulExit\0");
        assert!(dc(true) && !dc(false));
        assert!(um(true) && !um(false));
        assert!(uc(1) && uc(-1) && !uc(0));
        assert!(mm(true) && !mm(false));
        assert!(rm(true) && !rm(false));
        assert!(us(true, true) && !us(true, false)
            && !us(false, true));
    }

    #[test]
    fn exception_chain_vectors() {
        use super::{exception_ancestor_cycle as c,
            exception_chain_continue as k};
        assert!(c(true) && !c(false));
        assert!(!k(true) && k(false));
    }

    #[test]
    fn exit_ce_vectors() {
        use super::{exception_uncaught_prefix_format as f,
            is_unwind_exit_ce as u, is_graceful_exit_ce as g};
        assert_eq!(f(), b"%s: Uncaught %s\0");
        assert!(u(true) && !u(false));
        assert!(g(true) && !g(false));
    }

    #[test]
    fn exception_error_gate_vectors() {
        use super::{exception_error_tostring_usable as u,
            exception_error_nested as n};
        assert!(u(false) && !u(true));
        assert!(n(true) && !n(false));
    }

    #[test]
    fn error_type_vectors() {
        use super::{error_type_masked as m, error_is_fatal as f,
            error_flush_recorded as fl, error_recorded_return as r};
        assert_eq!(m(1 | (1 << 15)), 1);
        assert_eq!(m(30719), 30719);
        assert_eq!(m(1 << 20), 0);
        assert!(f(1) && f(4) && f(16) && f(64) && f(256) && f(4096));
        assert!(!f(2) && !f(8) && !f(512) && !f(8192) && !f(0));
        assert!(fl(1, false, 2) && !fl(1, true, 2));
        assert!(!fl(2, false, 2) && !fl(1, false, 0));
        assert!(r(2, false) && r(1, true) && !r(1, false));
    }

    #[test]
    fn error_pending_vectors() {
        use super::{error_pending_exception as p,
            error_fatal_backtrace as b,
            error_backtrace_options as o};
        assert!(p(true, 0) && p(true, 1) && !p(true, 2));
        assert!(!p(false, 0));
        assert!(b(true, 1) && !b(true, 2) && !b(false, 1));
        assert_eq!(o(true), 2);
        assert_eq!(o(false), 0);
    }

    #[test]
    fn error_dispatch_vectors() {
        use super::{error_use_default_cb as d,
            error_bypasses_user_handler as b};
        assert!(d(0, 30719, 2, 0));
        assert!(d(6, 0, 2, 0));
        assert!(d(6, 30719, 2, 1));
        assert!(!d(6, 30719, 2, 0));
        assert!(!d(6, 2, 2, 0) && d(6, 8, 2, 0));
        for t in [1, 4, 16, 32, 64, 128] { assert!(b(t)); }
        for t in [2, 8, 256, 512, 1024, 4096, 8192, 16384] {
            assert!(!b(t));
        }
    }

    #[test]
    fn error_handler_outcome_vectors() {
        use super::{error_handler_fell_through as f,
            error_handler_failed_cb as c,
            error_restore_handler as r,
            error_parse_sets_exit as p, error_in_eval as e};
        assert!(f(2) && !f(3) && !f(0) && !f(6));
        assert!(c(false) && !c(true));
        assert!(r(0) && !r(6));
        assert!(p(4, false) && !p(4, true) && !p(1, false));
        assert!(e(true, true, 2, 73, 1));
        assert!(!e(true, true, 1, 73, 1));
        assert!(!e(true, true, 2, 73, 2));
        assert!(!e(false, true, 2, 73, 1));
        assert!(!e(true, false, 2, 73, 1));
        assert!(!e(true, true, 2, 72, 1));
    }

    #[test]
    fn error_location_vectors() {
        use super::{error_location as l, ErrorLocation as L,
            error_type_label as lab,
            error_display_suppressed as s};
        assert_eq!(l(16, true, true), L::None);
        assert_eq!(l(32, true, true), L::None);
        assert_eq!(l(2, true, true), L::Compiled);
        assert_eq!(l(2, false, true), L::Executed);
        assert_eq!(l(2, false, false), L::None);
        assert_eq!(l(16384, false, true), L::Executed);
        assert_eq!(l(999, true, true), L::None);
        assert_eq!(lab(1 | (1 << 15)), "Fatal error");
        assert_eq!(lab(4096), "Recoverable fatal error");
        assert_eq!(lab(512), "Warning");
        assert_eq!(lab(4), "Parse error");
        assert_eq!(lab(1024), "Notice");
        assert_eq!(lab(16384), "Deprecated");
        assert_eq!(lab(0), "Unknown error");
        assert!(s(0, 2) && !s(2, 2) && !s(0, 16) && !s(0, 32));
        assert!(s(8, 2) && s(0, 2 | (1 << 15)));
    }

    #[test]
    fn throw_error_dispatch_vectors() {
        use super::{throw_error_default_ce as d,
            throw_error_suppressed as s,
            throw_error_throws as t,
            illegal_offset_kind as k, IllegalOffset as K,
            illegal_offset_isset_format as fi,
            illegal_offset_unset_string_literal as fu,
            illegal_offset_unset_format as fun,
            illegal_offset_access_format as fa};
        assert!(d(true) && !d(false));
        assert!(s(true) && !s(false));
        assert!(t(true, false) && !t(true, true)
            && !t(false, false));
        assert_eq!(k(3, true), K::Isset);
        assert_eq!(k(5, true), K::UnsetString);
        assert_eq!(k(5, false), K::Unset);
        assert_eq!(k(0, true), K::Access);
        assert!(fi().starts_with(b"Cannot access offset"));
        assert_eq!(fu(), b"Cannot unset string offsets\0");
        assert!(fun().starts_with(b"Cannot unset offset"));
        assert!(fa().starts_with(b"Cannot access offset of type %s on"));
    }

    #[test]
    fn user_exception_handler_vectors() {
        use super::{user_exception_handler_skip as sk,
            user_exception_handler_release_new as rn,
            user_exception_handler_restore_stack as rs,
            execute_script_record_included as ri,
            execute_script_handle_oom as ho,
            execute_script_user_handler as uh,
            execute_script_report as rp,
            execute_script_require_failed as rf};
        assert!(sk(true) && !sk(false));
        assert!(rn(true) && !rn(false));
        assert!(rs(0, true) && !rs(0, false) && !rs(6, true));
        assert!(ri(true) && !ri(false));
        assert!(ho(1) && ho(2) && !ho(0));
        assert!(uh(true, 6) && !uh(true, 0) && !uh(false, 6));
        assert!(rp(true) && !rp(false));
        assert!(rf(8) && !rf(1) && !rf(0));
    }

    #[test]
    fn zend_lifecycle_vectors() {
        use super::{zenderror_throws as z,
            bailout_without_address as b,
            bailout_no_address_format as bf,
            bailout_exit_code as bc,
            version_info_length as vl,
            version_info_format as vf,
            activate_clear_map_ptr as a};
        assert!(z(false) && !z(true));
        assert!(b(false) && !b(true));
        assert!(bf().starts_with(b"%s(%d) : Bailed out"));
        assert_eq!(bc(), -1);
        assert_eq!(vl(4, 3, 2, 1), 30);
        assert_eq!(vl(0, 0, 0, 0), 20);
        assert_eq!(vf(), b"    with %s v%s, %s, by %s\n\0");
        assert!(a(1) && a(99) && !a(0));
    }

    #[test]
    fn active_name_vectors() {
        use super::{active_class_applies as ca,
            active_class_space_literal as sp,
            active_empty_literal as em,
            active_function_name_decision as fn_,
            ActiveFunctionName as AF,
            active_main_literal as mn,
            frameless_icall_opcode as fl,
            function_or_method_name_decision as fm,
            FunctionOrMethodName as FM,
            arg_name_rejected as ar,
            arg_name_user_info as au};
        assert!(ca(2) && ca(1) && !ca(0) && !ca(3));
        assert_eq!(sp(true), b"::\0");
        assert_eq!(sp(false), b"\0");
        assert_eq!(em(), b"\0");
        assert_eq!(fn_(2, true), AF::Name);
        assert_eq!(fn_(2, false), AF::Main);
        assert_eq!(fn_(1, false), AF::Name);
        assert_eq!(fn_(0, true), AF::Null);
        assert_eq!(mn(), b"main\0");
        assert!(fl(204) && fl(207) && !fl(203) && !fl(208));
        assert_eq!(fm(true, true), FM::Member);
        assert_eq!(fm(false, true), FM::Name);
        assert_eq!(fm(true, false), FM::Main);
        assert!(ar(true, 1, 1) && ar(false, 0, 1));
        assert!(ar(false, 2, 1) && !ar(false, 1, 1));
        assert!(au(2, 0) && au(1, 1 << 26) && !au(1, 0));
    }

    #[test]
    fn executed_location_vectors() {
        use super::{executed_no_file_literal as nf,
            executed_frame_skip as fs,
            lineno_override_applies as lo,
            lineno_use_before_exception as lb,
            executed_scope_decision as sd,
            ExecutedScope as ES,
            is_executing_decision as ie};
        assert_eq!(nf(), b"[no active file]\0");
        assert!(fs(true, 2) && fs(false, 1));
        assert!(!fs(false, 2) && !fs(false, 0));
        assert!(lo(0) && lo(42) && !lo(-1));
        assert!(lb(true, 149, 0, true));
        assert!(!lb(false, 149, 0, true));
        assert!(!lb(true, 148, 0, true));
        assert!(!lb(true, 149, 1, true));
        assert!(!lb(true, 149, 0, false));
        assert_eq!(sd(true, false, 2, true), ES::Null);
        assert_eq!(sd(false, false, 2, false), ES::Return);
        assert_eq!(sd(false, false, 1, true), ES::Return);
        assert_eq!(sd(false, false, 1, false), ES::Walk);
        assert_eq!(sd(false, true, 2, true), ES::Walk);
        assert!(ie(true) && !ie(false));
    }

    #[test]
    fn class_lookup_vectors() {
        use super::{class_name_char_valid as cv,
            lookup_cache_usable as cu,
            lookup_name_decision as nd, LookupName as LN,
            lookup_unlinked_allowed as ua,
            lookup_ce_cache_store as cs,
            lookup_no_autoload as na,
            lookup_invalid_name_rejected as ir};
        assert!(cv(b'A') && cv(b'z') && cv(b'0'));
        assert!(cv(b'_') && cv(b'\\') && cv(0x80));
        assert!(!cv(b'-') && !cv(b' ') && !cv(0));
        assert!(!cv(b'.') && !cv(b'/'));
        assert!(cu(true, 9, 8, 2) && !cu(true, 17, 8, 2));
        assert!(!cu(false, 9, 8, 2));
        assert_eq!(nd(true, 0, 0), LN::Key);
        assert_eq!(nd(false, 0, 0), LN::Empty);
        assert_eq!(nd(false, 1, b'\\'), LN::BackslashOnly);
        assert_eq!(nd(false, 3, b'\\'), LN::StripBackslash);
        assert_eq!(nd(false, 3, b'A'), LN::Tolower);
        assert!(ua(0x400, 0) && ua(0x800, 1 << 20));
        assert!(!ua(0x800, 0) && !ua(0, 1 << 20));
        assert!(cs(1, false, 0) && cs(1, true, 1 << 7));
        assert!(!cs(0, false, 0) && !cs(1, true, 0));
        assert!(na(0x80, false) && na(0, true));
        assert!(!na(0, false));
        assert!(ir(false, false, false));
        assert!(!ir(true, false, false));
        assert!(!ir(false, true, false));
        assert!(!ir(false, false, true));
    }

    #[test]
    fn class_fetch_vectors() {
        use super::{fetch_class_sub_type as st,
            fetch_error_report as er, FetchErrorReport as FR,
            fetch_not_found_format as nf,
            fetch_during_literal as du,
            fetch_self_no_scope_literal as se,
            fetch_parent_no_scope_literal as pa,
            fetch_parent_no_parent_literal as pp,
            fetch_static_no_scope_literal as sa};
        assert_eq!(st(0x105), 5);
        assert_eq!(st(0), 0);
        assert_eq!(er(0x100, true), FR::Silent);
        assert_eq!(er(0, true), FR::Uncaught);
        assert_eq!(er(0x200, true), FR::Pending);
        assert_eq!(er(0x200, false), FR::Throw);
        assert!(nf(5).starts_with(b"Interface"));
        assert!(nf(0x106).starts_with(b"Trait"));
        assert!(nf(0).starts_with(b"Class"));
        assert_eq!(du(), b"During class fetch\0");
        assert!(se().starts_with(b"Cannot access \"self\""));
        assert!(pa().starts_with(b"Cannot access \"parent\""));
        assert!(pp().ends_with(b"has no parent\0"));
        assert!(sa().starts_with(b"Cannot access \"static\""));
    }

    #[test]
    fn symbol_table_vectors() {
        use super::{symtable_present as sp,
            symtable_flag_bit as fb,
            compiled_vars_present as cv,
            attach_var_decision as av, AttachVar as AV,
            detach_var_delete as dd,
            set_local_var_decision as sl,
            SetLocalVar as SL,
            set_local_var_name_match as nm};
        assert!(sp(1 << 20) && !sp(0) && !sp(1 << 19));
        assert_eq!(fb(), 1 << 20);
        assert!(cv(1) && !cv(0));
        assert_eq!(av(false, 12), AV::Create);
        assert_eq!(av(true, 12), AV::Indirect);
        assert_eq!(av(true, 4), AV::Plain);
        assert!(dd(0) && !dd(4));
        assert_eq!(sl(false, true, true), SL::Fail);
        assert_eq!(sl(true, true, false), SL::UpdateInd);
        assert_eq!(sl(true, false, true), SL::ForceRebuild);
        assert_eq!(sl(true, false, false), SL::Scan);
        assert!(nm(true, true) && !nm(true, false));
        assert!(!nm(false, true));
    }

    #[test]
    fn called_scope_eval_vectors() {
        use super::{called_scope_decision as cs,
            CalledScopePick as CS, this_object_decision as to,
            ThisObjectPick as TO, eval_wrap_return as ew,
            eval_return_prefix as rp, eval_return_suffix as rs,
            eval_handle_exception as eh,
            timeout_format as tf, timeout_plural_literal as tp,
            timeout_unknown_literal as tu};
        assert_eq!(cs(8, false, true, 0, false), CS::ObjectCe);
        assert_eq!(cs(0, true, true, 0, false), CS::Ce);
        assert_eq!(cs(0, false, false, 2, false), CS::Null);
        assert_eq!(cs(0, false, false, 1, true), CS::Null);
        assert_eq!(cs(0, false, false, 1, false), CS::Walk);
        assert_eq!(cs(0, false, true, 0, false), CS::Walk);
        assert_eq!(to(8, true, 0, false), TO::Object);
        assert_eq!(to(0, false, 2, false), TO::Null);
        assert_eq!(to(0, false, 1, false), TO::Walk);
        assert!(ew(false) && !ew(true));
        assert_eq!(rp(), b"return \0");
        assert_eq!(rs(), b";\0");
        assert!(eh(true, true) && !eh(false, true));
        assert!(!eh(true, false));
        assert!(tf().starts_with(b"Maximum execution"));
        assert_eq!(tp(1), b"\0");
        assert_eq!(tp(2), b"s\0");
        assert_eq!(tu(), b"Unknown\0");
    }

    #[test]
    fn call_function_vectors() {
        use super::{call_inactive as ci,
            delayed_oom_pending as dp,
            call_pending_exception as pe,
            call_cache_missing as cm,
            invalid_callback_format as ic,
            call_object_decision as co, CallObject as CO,
            call_deprecated as cd};
        assert!(ci(false) && !ci(true));
        assert!(dp(1) && !dp(0));
        assert!(pe(true) && !pe(false));
        assert!(cm(true, false) && cm(false, true));
        assert!(!cm(false, false));
        assert_eq!(ic(), b"Invalid callback %s, %s\0");
        assert_eq!(co(1 << 4, false), CO::CalledScope);
        assert_eq!(co(0, true), CO::CalledScope);
        assert_eq!(co(0, false), CO::Object);
        assert!(cd(1 << 11) && !cd(0));
    }

    #[test]
    fn cleanup_dtor_vectors() {
        use super::{clean_constant_keep as ck,
            clean_function_keep as fk, clean_class_keep as lk,
            observer_fcall_end_applies as oe,
            zval_dtor_candidate as dc, zval_dtor_run as dr,
            rethrow_swap_opline as rs};
        assert_eq!(ck(1), 0);
        assert_eq!(ck(0x100), 1);
        assert_eq!(ck(0), 1);
        assert_eq!(fk(1), 0);
        assert_eq!(fk(2), 1);
        assert_eq!(lk(1), 0);
        assert_eq!(lk(2), 1);
        assert!(oe(true) && !oe(false));
        assert!(dc(1) && !dc(0));
        assert!(dr(1, 0) && !dr(1, 1) && !dr(0, 0));
        assert!(rs(148) && !rs(149));
    }

    #[test]
    fn destructor_shutdown_vectors() {
        use super::{dtor_deref_indirect as di,
            call_destructor_apply as ca,
            throw_or_error_throws as tt,
            percent_s_format as pf,
            shutdown_destructors_repeat as sr};
        assert!(di(12) && !di(8));
        assert_eq!(ca(8, 1), 1);
        assert_eq!(ca(8, 2), 0);
        assert_eq!(ca(4, 1), 0);
        assert!(tt(0x200) && !tt(0x100));
        assert_eq!(pf(), b"%s\0");
        assert!(sr(3, 2) && !sr(2, 2));
    }

    #[test]
    fn constant_update_vectors() {
        use super::{constant_ast_applies as ca,
            constant_ast_plain as cp,
            constant_copy_addref as ar,
            constant_copy_ctor as cc,
            ast_refcounted as rc,
            constant_eval_failed as ef};
        assert!(ca(11) && !ca(4));
        assert!(cp(65) && !cp(2));
        assert!(ar(0x100, 0, 7));
        assert!(ar(0x100, 1 << 7, 8));
        assert!(!ar(0x100, 1 << 7, 7));
        assert!(!ar(4, 0, 8));
        assert!(cc(0x100, 1 << 7, 7));
        assert!(!cc(0x100, 0, 7));
        assert!(rc(0) && !rc(1 << 6));
        assert!(ef(-1) && !ef(0));
    }

    #[test]
    fn known_call_vectors() {
        use super::{known_call_failed as kf,
            couldnt_execute_format as cf,
            known_scope_separator as ks,
            method_if_exists_flags as mf,
            method_string_type_info as mt};
        assert!(kf(-1) && !kf(0));
        assert!(cf().starts_with(b"Couldn't execute"));
        assert_eq!(ks(true), b"::\0");
        assert_eq!(ks(false), b"\0");
        assert_eq!(mf(), 2);
        assert_eq!(mt(1 << 6), 6);
        assert_eq!(mt(0), 262);
    }

    #[test]
    fn executor_shutdown_vectors() {
        use super::{fast_shutdown_decision as fs,
            shutdown_values_applies as sv,
            eg_flags_resource_shutdown as eg,
            persistent_boundary as pb,
            table_compact_move as tm};
        assert!(fs(true, false));
        assert!(!fs(true, true) && !fs(false, false));
        assert!(sv(false) && !sv(true));
        assert_eq!(eg(0), 4);
        assert_eq!(eg(1), 5);
        assert!(pb(3, 3) && !pb(2, 3));
        assert!(tm(2, 1) && !tm(1, 1));
    }

    #[test]
    fn vm_stack_vectors() {
        use super::{vm_stack_extend_needed as en,
            vm_calc_used_slots as cu,
            vm_free_args_applies as fa,
            vm_frame_allocated as al,
            vm_extend_frame_fits as ef,
            active_function_internal as ai,
            object_release_destroy as od,
            gc_possible_root_applies as gr,
            array_release_applies as ar,
            hash_release_persistent as hp};
        assert!(en(10, 9) && !en(9, 9));
        assert_eq!(cu(5, 2, 3, 1, 9, 1), 10);
        assert_eq!(cu(5, 2, 3, 2, 4, 1), 13);
        assert_eq!(cu(5, 1, 0, 2, 4, 3), 9);
        assert!(fa(1) && !fa(0));
        assert!(al(1 << 18) && !al(0));
        assert!(ef(3, 2) && !ef(2, 2));
        assert!(ai(1) && !ai(2));
        assert!(od(0) && !od(1));
        assert!(gr(7) && !gr(1 << 4) && !gr(0x400));
        assert!(ar(0) && !ar(1 << 6));
        assert!(hp(1 << 7) && !hp(0));
    }

    #[test]
    fn copy_assign_vectors() {
        use super::{ztype_is_reference as ir,
            copy_dead_const_branch as dc,
            copy_addref_const_cv as ac,
            type_info_has_flags as tf,
            copy_ref_release_applies as rr,
            refcount_reached_zero as rz,
            assign_has_type_flags as af,
            assign_typed_ref_applies as at};
        assert!(ir(10) && !ir(7));
        assert!(!dc());
        assert!(ac(1) && ac(8) && !ac(2) && !ac(4));
        assert!(tf(0x100) && !tf(7));
        assert!(rr(true) && !rr(false));
        assert!(rz(0) && !rz(1));
        assert!(af(1) && !af(0));
        assert!(at(true) && !at(false));
    }

    #[test]
    fn cast_vectors() {
        use super::{cast_object_array_path as oa,
            cast_scalar_path as sp,
            cast_nan_warning as nw,
            cast_array_immutable_dup as id,
            cast_array_wrap_path as wp,
            cast_array_std_fast as sf,
            cast_array_symtable_convert as sc,
            cast_addref_const as ac};
        assert!(oa(7) && !oa(8));
        assert!(sp(5) && !sp(1));
        assert!(nw(5, true) && !nw(5, false)
            && !nw(4, true));
        assert!(id(1 << 6) && !id(0));
        assert!(wp(1, 8, false) && wp(8, 7, false)
            && wp(8, 8, true) && !wp(8, 8, false));
        assert!(sf(false, false, true, false, false));
        assert!(sf(false, false, true, true, false));
        assert!(!sf(false, false, true, true, true));
        assert!(!sf(true, false, true, false, false));
        assert!(sc(true, false, 0) && sc(false, true, 0)
            && sc(false, false, 1 << 5)
            && !sc(false, false, 0));
        assert!(ac(1) && !ac(8));
    }

    #[test]
    fn vm_stack_access_vectors() {
        use super::{vm_extra_args_applies as ea,
            vm_extra_args_count as ec,
            vm_extend_page_size as ps,
            object_ctor_failed_type_info as cf,
            method_accessible_denied as md,
            call_stack_overflowed as so};
        assert!(ea(1 << 19) && !ea(1 << 18));
        assert_eq!(ec(5, 2), 3);
        assert_eq!(ps(100, 4096, 32), 4096);
        assert_eq!(ps(5000, 4096, 32), 8192);
        assert_eq!(cf(8), 8 | (1 << 8));
        assert!(!md(1, false, false));
        assert!(!md(2, true, false));
        assert!(md(4, false, true));
        assert!(md(2, false, false));
        assert!(!md(2, false, true));
        assert!(so(10, 10) && !so(11, 10));
    }

    #[test]
    fn operand_fetch_vectors() {
        use super::{ztype_is_undef as un,
            ztype_is_indirect as ind,
            cv_lookup_dispatch as cl, CvLookup,
            cv_write_kind as wk,
            operand_fetch_dispatch as of, OperandFetch,
            operand_is_cv as ic};
        assert!(un(0) && !un(1));
        assert!(ind(12) && !ind(10));
        assert_eq!(cl(0), CvLookup::WarnUninitialized);
        assert_eq!(cl(5), CvLookup::WarnUninitialized);
        assert_eq!(cl(3), CvLookup::SilentUninitialized);
        assert_eq!(cl(2), CvLookup::WarnThenNull);
        assert_eq!(cl(1), CvLookup::Null);
        assert_eq!(cl(4), CvLookup::Keep);
        assert!(wk(1) && !wk(0));
        assert_eq!(of(2, true), OperandFetch::Tmp);
        assert_eq!(of(4, true), OperandFetch::VarDeref);
        assert_eq!(of(4, false), OperandFetch::Var);
        assert_eq!(of(1, false), OperandFetch::Const);
        assert_eq!(of(8, false), OperandFetch::Cv);
        assert_eq!(of(0, false), OperandFetch::Null);
        assert!(ic(8) && !ic(4));
    }

    #[test]
    fn assign_ref_error_vectors() {
        use super::{assign_ref_create as cr,
            assign_ref_self as sf,
            strict_types_flag as st,
            wrong_assign_exception_pending as ep,
            cannot_pass_fragments as cf,
            non_object_error_kind as nk, NonObjectError,
            non_object_result_null as rn,
            verify_arg_caller_user as cu,
            verify_error_has_scope as hs,
            verify_error_given_none as gn};
        assert!(cr(7) && !cr(10));
        assert!(sf(true) && !sf(false));
        assert!(st(1 << 31) && !st(1));
        assert!(ep(true) && !ep(false));
        assert_eq!(cf(true), (&b" ($\0"[..], &b")\0"[..]));
        assert_eq!(cf(false), (&b"\0"[..], &b"\0"[..]));
        assert_eq!(nk(132), NonObjectError::IncDec);
        assert_eq!(nk(85), NonObjectError::Modify);
        assert_eq!(nk(135), NonObjectError::IncDec);
        assert_eq!(nk(32), NonObjectError::Modify);
        assert_eq!(nk(86), NonObjectError::Assign);
        assert!(rn(2) && !rn(0));
        assert!(cu(true, true, 2));
        assert!(!cu(true, true, 1));
        assert!(!cu(false, true, 2));
        assert!(hs(true) && !hs(false));
        assert!(gn(false) && !gn(true));
    }

    #[test]
    fn scalar_hint_vectors() {
        use super::{weak_hint_long as wl,
            weak_hint_numeric_string as wn,
            weak_numeric_result as wr, WeakNumeric,
            weak_hint_double as wd,
            weak_hint_string as ws,
            weak_hint_bool as wb,
            weak_hint_bool_type_info as wt,
            strict_hint_reject as sr,
            weak_null_internal as ni,
            match_unhandled_type_only as mt,
            asymmetric_visibility_literal as av,
            asymmetric_scope_literal as asl};
        assert!(wl(16) && !wl(32));
        assert!(wn(48, 6) && !wn(16, 6) && !wn(48, 4));
        assert_eq!(wr(4), WeakNumeric::Long);
        assert_eq!(wr(5), WeakNumeric::Double);
        assert_eq!(wr(6), WeakNumeric::None);
        assert!(wd(32) && ws(64) && !ws(32));
        assert!(wb(12) && !wb(4));
        assert_eq!(wt(true), 3);
        assert_eq!(wt(false), 2);
        assert!(sr(16, 4) && sr(32, 5) && !sr(32, 4));
        assert!(ni(true, 16) && !ni(true, 128)
            && !ni(false, 16));
        assert!(mt(true, 4, 5, false));
        assert!(mt(false, 6, 0, false));
        assert!(mt(false, 4, 5, true));
        assert!(!mt(false, 4, 5, false));
        assert_eq!(av(1 << 12), &b"private(set)\0"[..]);
        assert_eq!(av(1 << 7),
            &b"protected(set) readonly\0"[..]);
        assert_eq!(av(0), &b"protected(set)\0"[..]);
        assert_eq!(asl(true), &b"scope \0"[..]);
        assert_eq!(asl(false), &b"global scope\0"[..]);
    }

    #[test]
    fn class_type_check_vectors() {
        use super::{type_mask_is_list as li,
            type_mask_is_intersection as ii,
            type_mask_is_name as nm,
            type_mask_has_kind as hk,
            type_mask_may_be_static as ms,
            type_mask_direct_match as dm,
            class_type_check_applies as ca,
            intersection_member_ok as io,
            union_member_ok as uo,
            static_type_match as sm,
            resolve_class_name_kind as rk};
        assert!(li(1 << 22) && !li(1 << 24));
        assert!(ii(1 << 19) && !ii(1 << 22));
        assert!(nm(1 << 24) && !nm(1 << 23));
        assert!(hk(1 << 23) && !hk(16));
        assert!(ms(1 << 15) && !ms(1 << 16));
        assert!(dm(16, 4) && !dm(16, 5));
        assert!(ca(1 << 24, 8) && !ca(1 << 24, 7));
        assert!(io(true, true) && !io(false, true));
        assert!(uo(true, true) && !uo(true, false));
        assert!(sm(1 << 15, true));
        assert!(!sm(1 << 15, false));
        assert_eq!(rk(true, true, false, false), 0);
        assert_eq!(rk(false, false, true, true), 1);
        assert_eq!(rk(true, false, true, false), 2);
    }

    #[test]
    fn typed_prop_check_vectors() {
        use super::{typed_prop_guard as tg,
            readonly_assign_denied as rd,
            ppp_set_denied as pd,
            prop_reinitable_clear as pc,
            instanceof_static_applies as ia,
            callable_hint as ch,
            callable_suppress_flags as cf,
            static_hint as sh,
            ref_typed_sources_reject as rr,
            internal_return_reject as ir,
            recv_arg_type_check as rc};
        assert!(tg(1 << 7) && tg(1 << 11) && !tg(1));
        assert!(rd(1 << 7, 0) && !rd(1 << 7, 2));
        assert!(pd(1 << 12, false) && !pd(1 << 12, true));
        assert_eq!(pc(7), 5);
        assert!(ia(8, true) && !ia(7, true));
        assert!(ch(1 << 12) && !ch(1 << 15));
        assert_eq!(cf(true), 2);
        assert_eq!(cf(false), 0);
        assert!(sh(1 << 15) && !sh(1 << 12));
        assert!(rr(true, true) && !rr(true, false));
        assert!(ir(true, true) && !ir(true, false));
        assert!(rc(16) && !rc(1 << 25));
    }

    #[test]
    fn missing_arg_const_vectors() {
        use super::{missing_arg_scope_separator as ss,
            missing_arg_expected_literal as el,
            never_error_kind_literal as nk,
            class_const_class_check_applies as ca};
        assert_eq!(ss(true), &b"::\0"[..]);
        assert_eq!(ss(false), &b"\0"[..]);
        assert_eq!(el(2, 2), &b"exactly\0"[..]);
        assert_eq!(el(1, 3), &b"at least\0"[..]);
        assert_eq!(nk(true), &b"method\0"[..]);
        assert_eq!(nk(false), &b"function\0"[..]);
        assert!(ca(1 << 15, 8) && ca(1 << 24, 8));
        assert!(!ca(1 << 15, 7) && !ca(16, 8));
    }

    #[test]
    fn dim_frameless_vectors() {
        use super::{result_type_used as ru,
            frameless_icall_num_args as fn_,
            frameless_copy_args as fc,
            binary_op_index as bi,
            concat_fast_path as cf,
            op_data_tmp_var_free as of,
            binary_op_succeeded as bs};
        assert!(ru(2) && !ru(0));
        assert_eq!(fn_(204), 0);
        assert_eq!(fn_(207), 3);
        assert_eq!(fc(3), (true, true, true));
        assert_eq!(fc(2), (false, true, true));
        assert_eq!(fc(1), (false, false, true));
        assert_eq!(fc(0), (false, false, false));
        assert_eq!(bi(1), 0);
        assert_eq!(bi(8), 7);
        assert!(cf(8, 6) && !cf(8, 4) && !cf(1, 6));
        assert!(of(2) && of(4) && !of(8));
        assert!(bs(0) && !bs(-1));
    }

    #[test]
    fn string_offset_vectors() {
        use super::{string_offset_dispatch as sd,
            StringOffset,
            string_offset_trailing_warn as tw,
            deprecation_suffix_fragments as df,
            attribute_suffix_applies as aa};
        assert_eq!(sd(4), StringOffset::Long);
        assert_eq!(sd(6), StringOffset::NumericString);
        assert_eq!(sd(5), StringOffset::DoubleCast);
        assert_eq!(sd(0), StringOffset::UndefCast);
        assert_eq!(sd(2), StringOffset::ScalarCast);
        assert_eq!(sd(10), StringOffset::Unwrap);
        assert_eq!(sd(7), StringOffset::Illegal);
        assert!(tw(true, 0) && !tw(true, 5)
            && !tw(false, 0));
        assert_eq!(df(3, 4),
            (&b" since \0"[..], &b", \0"[..]));
        assert_eq!(df(0, 0), (&b"\0"[..], &b"\0"[..]));
        assert!(aa(true, true, 1));
        assert!(!aa(true, true, 0) && !aa(false, true, 1));
    }

    #[test]
    fn deprecation_code_vectors() {
        use super::{deprecated_error_code as dc,
            nodiscard_error_code as nc,
            suffix_lookup_failed as sf,
            deprecated_const_kind_literal as dk,
            user_constant_deprecated as uc};
        assert_eq!(dc(true), 8192);
        assert_eq!(dc(false), 16384);
        assert_eq!(nc(true), 2);
        assert_eq!(nc(false), 512);
        assert!(sf(-1) && !sf(0));
        assert_eq!(dk(1 << 6), &b"Enum case\0"[..]);
        assert_eq!(dk(0), &b"Constant\0"[..]);
        assert!(uc(0x7fffff << 8));
        assert!(!uc(0));
    }

    #[test]
    fn assign_string_offset_vectors() {
        use super::{string_offset_inplace as ip,
            string_offset_dim_long as dl,
            string_offset_illegal as il,
            string_offset_normalize as no,
            string_offset_value_convert as vc,
            string_assign_len_kind as lk, StringAssignLen,
            string_offset_extends as ex};
        assert!(ip(1, 1) && !ip(0, 1) && !ip(1, 2));
        assert!(dl(4) && !dl(6));
        assert!(il(-4, 3) && !il(-3, 3));
        assert_eq!(no(-1, 3), 2);
        assert_eq!(no(5, 3), 5);
        assert!(vc(4) && !vc(6));
        assert_eq!(lk(0), StringAssignLen::Empty);
        assert_eq!(lk(1), StringAssignLen::One);
        assert_eq!(lk(2), StringAssignLen::Multi);
        assert!(ex(3, 3) && !ex(2, 3));
    }

    #[test]
    fn incdec_prop_vectors() {
        use super::{incdec_is_increment as ii,
            incdec_clamp_value as cv,
            incdec_ref_error_literal as rl,
            incdec_prop_error_literal as pl,
            prop_not_accepting_double as nd,
            source_list_is_list as sl,
            incdec_result_double as rd,
            incdec_result_long as rg};
        assert!(ii(34) && !ii(35));
        assert_eq!(cv(true), i64::MAX);
        assert_eq!(cv(false), i64::MIN);
        assert!(rl(true).starts_with(b"Cannot increment"));
        assert!(rl(false).starts_with(b"Cannot decrement"));
        assert!(pl(true).starts_with(b"Cannot increment property"));
        assert!(nd(1 << 4) && !nd(1 << 5));
        assert!(sl(0x1001) && !sl(0x1000));
        assert!(rd(5) && rg(4) && !rd(4));
    }

    #[test]
    fn overloaded_prop_vectors() {
        use super::{extension_handler_registered as eh,
            overloaded_result_is_rv as rv};
        assert!(eh(true) && !eh(false));
        assert!(rv(true) && !rv(false));
    }

    #[test]
    fn undefined_access_vectors() {
        use super::{fetch_targets_global as fg,
            call_has_symbol_table as hs,
            array_not_immutable as ai,
            undefined_key_literal as uk,
            param_must_be_ref_fragments as pf,
            stack_size_error_literal as se};
        assert!(fg(1 << 3) && fg(1 << 1) && !fg(1));
        assert!(hs(1 << 20) && !hs(0));
        assert!(ai(0) && !ai(1 << 6));
        assert_eq!(uk(false), &b"Undefined array key %ld\0"[..]);
        assert!(uk(true).starts_with(b"Undefined array key \""));
        assert_eq!(pf(true, true).0, &b"::\0"[..]);
        assert_eq!(pf(false, false).1, &b"\0"[..]);
        assert!(se().starts_with(b"Maximum call stack"));
    }

    #[test]
    fn slow_index_vectors() {
        use super::{slow_index_dispatch as sd, SlowIndex,
            bool_offset_value as bv,
            dim_container_is_string as cs,
            op2_is_unused as ou, null_offset_literal as nl};
        assert_eq!(sd(0), SlowIndex::Undef);
        assert_eq!(sd(1), SlowIndex::Null);
        assert_eq!(sd(2), SlowIndex::False);
        assert_eq!(sd(3), SlowIndex::True);
        assert_eq!(sd(5), SlowIndex::Double);
        assert_eq!(sd(9), SlowIndex::Resource);
        assert_eq!(sd(7), SlowIndex::Illegal);
        assert_eq!(bv(true), 1);
        assert_eq!(bv(false), 0);
        assert!(cs(6) && ou(0) && !ou(1));
        assert!(nl().starts_with(b"Using null"));
    }

    #[test]
    fn dim_fetch_vectors() {
        use super::{dim_fetch_dispatch as dd, DimFetch,
            bp_write_mode as bw, bp_not_write as bn,
            hash_is_packed as hp,
            packed_index_in_range as pr,
            slow_index_is_string as ss,
            slow_index_is_long as sl};
        assert_eq!(dd(4), DimFetch::Long);
        assert_eq!(dd(6), DimFetch::Str);
        assert_eq!(dd(10), DimFetch::Reference);
        assert_eq!(dd(5), DimFetch::Slow);
        assert!(bw(1) && bw(2) && !bw(0));
        assert!(bn(0) && !bn(1));
        assert!(hp(1 << 2) && !hp(0));
        assert!(pr(2, 3) && !pr(3, 3));
        assert!(ss(6) && sl(4));
    }

    #[test]
    fn dim_container_vectors() {
        use super::{dim_container_dispatch as dd,
            DimContainer as D, bp_not_unset as nu,
            bp_is_unset as iu, dim_type_is_undef as un,
            dim_type_is_false as fa, dim_const_extra as ce,
            dim_retval_not_reference as nr,
            dim_retval_not_object as no};
        assert_eq!(dd(7), D::Array);
        assert_eq!(dd(10), D::Reference);
        assert_eq!(dd(6), D::Str);
        assert_eq!(dd(8), D::Object);
        assert_eq!(dd(0), D::Empty);
        assert_eq!(dd(1), D::Empty);
        assert_eq!(dd(2), D::Empty);
        assert_eq!(dd(4), D::Other);
        assert!(nu(1) && !nu(5) && iu(5) && !iu(0));
        assert!(un(0) && !un(1));
        assert!(fa(2) && !fa(3));
        assert!(ce(1, 1) && !ce(1, 0) && !ce(2, 1));
        assert!(nr(8) && !nr(10));
        assert!(no(7) && !no(8));
    }

    #[test]
    fn dim_read_vectors() {
        use super::{bp_is_is as ii, bp_not_is as ni,
            dim_not_long as nl, dim_is_double as id,
            str_not_interned as si,
            type_info_refcounted as rc,
            type_info_is_reference as ir,
            dim_offset_negative as on,
            dim_offset_out_of_range as oo,
            dim_list_scalar_warn as lw};
        assert!(ii(3) && !ii(0) && ni(0) && !ni(3));
        assert!(nl(6) && !nl(4));
        assert!(id(5) && !id(4));
        assert!(si(0, 64) && !si(64, 64));
        assert!(rc(0x100) && !rc(7));
        assert!(ir(10) && ir(0x10a) && !ir(7));
        assert!(on(-1) && !on(0));
        assert!(oo(3, 3) && !oo(3, 2));
        assert!(oo(3, -4) && !oo(3, -3));
        assert!(lw(true, 4) && !lw(true, 1));
        assert!(!lw(false, 4));
    }

    #[test]
    fn prop_fetch_vectors() {
        use super::{prop_op_is_const as ic,
            prop_op_not_const as nc, container_op_used as us,
            container_op_is_cv as cv,
            prop_container_not_object as no,
            prop_ref_to_object as ro,
            prop_offset_is_slot as sl,
            prop_offset_not_magic as nm,
            prop_flags_guarded as gd,
            prop_flags_readonly as rd,
            prop_fetch_flags as ff,
            prop_refcount_shared as sh,
            prop_gc_not_immutable as ni,
            prop_ptr_single_ref as sr};
        assert!(ic(1) && !ic(2) && nc(2) && !nc(1));
        assert!(us(8) && !us(0));
        assert!(cv(8) && !cv(1));
        assert!(no(7) && !no(8));
        assert!(ro(10, 8) && !ro(10, 7) && !ro(8, 8));
        assert!(sl(16) && !sl(15));
        assert!(nm(0) && nm(16) && !nm(1) && !nm(15));
        assert!(gd(1 << 7) && gd(1 << 12) && !gd(1 << 8));
        assert!(rd(1 << 7) && !rd(1 << 10));
        assert_eq!(ff(7), 3);
        assert_eq!(ff(4), 0);
        assert!(sh(2) && !sh(1));
        assert!(ni(0) && !ni(1 << 6));
        assert!(sr(10, 1) && !sr(10, 2) && !sr(8, 1));
    }

    #[test]
    fn static_prop_vectors() {
        use super::{op_is_const_i32 as ic,
            op_not_const_i32 as nc, op_is_tmp_or_var as tv,
            op_is_unused_i32 as un,
            fetch_class_self_or_parent as sp,
            static_prop_cacheable as ca,
            fetch_read_or_rw as rr,
            prop_type_mask_typed as tm,
            fetch_obj_flags_i32 as ff,
            static_cache_slot as cs,
            static_fetch_flags as sf};
        assert!(ic(1) && !ic(8) && nc(8) && !nc(1));
        assert!(tv(2) && tv(4) && !tv(1) && !tv(8));
        assert!(un(0) && !un(1));
        assert!(sp(1) && sp(2) && sp(0x21) && !sp(3));
        assert!(ca(0) && ca(1) && !ca(2));
        assert!(rr(0) && rr(2) && !rr(1) && !rr(5));
        assert!(tm(1) && tm(1 << 24) && !tm(1 << 25));
        assert_eq!(ff(7), 3);
        assert_eq!(cs(0xff), 0xfc);
        assert_eq!(sf(0xff), 3);
    }

    #[test]
    fn frame_setup_vectors() {
        use super::{this_is_object as to,
            symtable_cache_full as sf,
            oom_state_pending as op,
            fn_flag_bit_clear as fc,
            extra_args_present as ea,
            run_time_cache_is_map as rm,
            func_is_user as fu, cv_range_nonempty as cv,
            extra_args_delta as ed};
        assert!(to(8) && !to(1));
        assert!(sf(5, 5) && sf(6, 5) && !sf(4, 5));
        assert!(op(1) && !op(0));
        assert!(fc(0, 8) && !fc(1 << 8, 8));
        assert!(fc(1 << 8, 18));
        assert!(ea(3, 2) && !ea(2, 2));
        assert!(rm(0x101) && !rm(0x100));
        assert!(fu(2) && !fu(1));
        assert!(cv(1, 3) && !cv(3, 3));
        assert_eq!(ed(5, 2, 3), 4);
    }

    #[test]
    fn execute_ex_vectors() {
        use super::{vm_enter_bit_set as eb,
            vm_strip_enter_bit as sb,
            top_code_call_info as tc,
            observer_extension_active as oa};
        assert!(eb(0x101) && !eb(0x100));
        assert_eq!(sb(0x101), 0x100);
        assert_eq!(sb(0x100), 0x100);
        assert_eq!(tc(false, 0x808),
            (1 << 16) | (1 << 17) | (1 << 20));
        assert_eq!(tc(true, 0x808),
            (1 << 16) | (1 << 17) | (1 << 20) | 0x808);
        assert!(oa(0) && oa(3) && !oa(-1));
    }

    #[test]
    fn fetch_init_code_vectors() {
        use super::{fetch_cache_init_needed as fc,
            code_attach_symtable as ca,
            init_dispatch_is_code as id};
        assert!(fc(2, true) && !fc(2, false));
        assert!(!fc(1, true) && !fc(3, true));
        assert!(ca(1) && ca(-1) && !ca(0));
        assert!(id(1 << 20, 1 << 20));
        assert!(!id(1 << 16, 1 << 20));
        assert!(!id(0, 1 << 20));
    }

    #[test]
    fn unfinished_calls_vectors() {
        use super::{unfinished_step_back_opcode as sb,
            call_info_bit_set as ci,
            fn_flag_bit_set as ff};
        for op in [61, 59, 69, 128, 118, 112, 113, 68] {
            assert!(sb(op, false) && sb(op, true));
        }
        assert!(!sb(209, false) && sb(209, true));
        assert!(!sb(60, true) && !sb(0, false));
        assert!(ci(0x10, 0x10) && !ci(0x10, 0x20));
        assert!(ff(0x4, 0x4) && !ff(0, 0x4));
    }

    #[test]
    fn live_vars_vectors() {
        use super::{live_range_starts_after as lr,
            free_on_return_gate as fr,
            opcode_is_handle_exception as he,
            func_type_is_internal as fi};
        assert!(lr(5, 4) && !lr(4, 4) && !lr(3, 4));
        assert!(fr(1, 1, 10, 10, 11));
        assert!(fr(1, 1, 11, 10, 11));
        assert!(!fr(0, 1, 10, 10, 11));
        assert!(!fr(1, 1, 12, 10, 11));
        assert!(he(149) && !he(148));
        assert!(fi(1, 1) && !fi(2, 1));
    }

    #[test]
    fn dynamic_call_vectors() {
        use super::{zval_type_is_reference as rf,
            zval_type_not_string as ns,
            zval_type_not_object as no,
            name_has_leading_backslash as bs};
        assert!(rf(10) && !rf(6));
        assert!(ns(8) && !ns(6));
        assert!(no(6) && !no(8));
        assert!(bs(92) && !bs(97));
    }

    #[test]
    fn named_arg_vectors() {
        use super::{named_arg_unknown as un,
            named_arg_is_extra as ex,
            named_arg_extends_frame as ef,
            arg_slot_occupied as oc,
            arg_offset_cacheable as ac};
        assert!(un(u32::MAX) && !un(0));
        assert!(ex(2, 2) && !ex(1, 2));
        assert!(ef(2, 2) && ef(3, 2) && !ef(1, 2));
        assert!(oc(4) && !oc(0));
        assert!(ac(2, 2, true, 0x8, 0x8));
        assert!(ac(2, 2, false, 0, 0x8));
        assert!(!ac(2, 2, false, 0x8, 0x8));
        assert!(!ac(1, 2, true, 0, 0x8));
    }

    #[test]
    fn undef_args_vectors() {
        use super::{opcode_is_recv_init as ri,
            default_is_constant_ast as ca,
            undef_arg_required as ur,
            result_is_failure as rf};
        assert!(ri(64) && !ri(63));
        assert!(ca(0x1f, 0xf, 0xf));
        assert!(!ca(0x16, 0xf, 0xf));
        assert!(ur(0, 1) && !ur(1, 1));
        assert!(rf(-1, -1) && !rf(0, -1));
    }

    #[test]
    fn vm_call_handler_vectors() {
        use super::{call_frame_needs_free_ex as fe,
            vm_set_enter_bit as se,
            result_type_is_used as ru};
        assert!(fe(1 << 27) && fe(1 << 18));
        assert!(!fe(1 << 16) && !fe(0));
        assert_eq!(se(0x100), 0x103);
        assert_eq!(se(0x103), 0x103);
        assert!(ru(2, 0) && !ru(0, 0));
    }

    #[test]
    fn do_fcall_by_name_vectors() {
        use super::{do_fcall_warn_needed as wn,
            result_type_is_var_tmp as vt,
            func_type_is_user as fu};
        assert!(wn(1 << 11, 0) && wn(1 << 29, 1 << 29));
        assert!(!wn(1 << 29, 0) && !wn(0, 1 << 29));
        assert!(vt(4, 4, 8) && vt(8, 4, 8));
        assert!(!vt(2, 4, 8) && !vt(0, 4, 8));
        assert!(fu(2) && !fu(1) && !fu(3));
    }

    #[test]
    fn do_fcall_vectors() {
        use super::call_info_release_this as rt;
        assert!(rt(1 << 22) && rt((1 << 22) | 1));
        assert!(!rt(1 << 21) && !rt(0));
    }

    #[test]
    fn init_fcall_vectors() {
        use super::{init_fcall_needs_rtc as nr,
            ptr_is_map_tagged as mt};
        assert!(nr(2, true));
        assert!(!nr(2, false) && !nr(1, true));
        assert!(mt(1) && mt(0x101));
        assert!(!mt(0) && !mt(0x100));
    }

    #[test]
    fn init_dynamic_call_vectors() {
        use super::{dynamic_call_kind as dk,
            DynamicCallKind as K};
        assert_eq!(dk(6), K::String);
        assert_eq!(dk(8), K::Object);
        assert_eq!(dk(7), K::Array);
        assert_eq!(dk(10), K::Reference);
        assert_eq!(dk(0), K::Undef);
        assert_eq!(dk(4), K::NotCallable);
        assert_eq!(dk(1), K::NotCallable);
    }

    #[test]
    fn init_method_call_vectors() {
        use super::{method_call_cacheable as mc,
            fn_is_static as st};
        assert!(mc(0) && mc(1 << 4));
        assert!(!mc(1 << 18) && !mc(1 << 19));
        assert!(st(1 << 4) && !st(1 << 5) && !st(0));
    }

    #[test]
    fn init_static_method_call_vectors() {
        use super::static_method_cacheable as sc;
        assert!(sc(0, 0) && sc(1 << 4, 1 << 2));
        assert!(!sc(1 << 18, 0) && !sc(0, 1 << 1));
    }

    #[test]
    fn init_user_call_vectors() {
        use super::{fn_is_closure as cl,
            fn_is_fake_closure as fc};
        assert!(cl(1 << 22) && !cl(1 << 23));
        assert!(fc((1 << 22) | (1 << 23)));
        assert!(!fc(1 << 22) && !cl(0));
    }

    #[test]
    fn send_val_vectors() {
        use super::{quick_arg_by_ref as qb,
            zval_type_info_addref as za};
        assert_eq!(qb(1 << 6, 0), Some(true));
        assert_eq!(qb(0, 0), Some(false));
        assert_eq!(qb(1 << 30, 12), Some(true));
        assert_eq!(qb(u32::MAX, 13), None);
        assert!(za(0xff00) && za(0x100));
        assert!(!za(0xff) && !za(0));
    }

    #[test]
    fn init_array_vectors() {
        use super::{init_array_size as sz,
            init_array_not_packed as np};
        assert_eq!(sz(0), 0);
        assert_eq!(sz(5 << 2), 5);
        assert_eq!(sz((5 << 2) | 2), 5);
        assert!(np(2) && np(6));
        assert!(!np(0) && !np(4) && !np(1));
    }

    #[test]
    fn isset_isempty_vectors() {
        use super::isset_mode as im;
        assert!(im(0) && im(2) && im(4));
        assert!(!im(1) && !im(3));
    }

    #[test]
    fn yield_vectors() {
        use super::{generator_forced_close as fc,
            fn_returns_by_ref as rb};
        assert!(fc(0x2) && fc(0x3));
        assert!(!fc(0x1) && !fc(0));
        assert!(rb(1 << 12) && !rb(1 << 11) && !rb(0));
    }

    #[test]
    fn fetch_class_constant_vectors() {
        use super::{class_const_is_deprecated as cd,
            class_const_deprecated_warn as cw};
        assert!(cd(1 << 11) && !cd(1 << 4));
        assert!(cw(1 << 11));
        assert!(!cw((1 << 11) | (1 << 4)));
        assert!(!cw(0));
    }

    #[test]
    fn add_array_element_vectors() {
        use super::add_array_element_by_ref as br;
        assert!(br(1) && br(3));
        assert!(!br(0) && !br(2));
    }

    #[test]
    fn declare_ticks_vectors() {
        use super::{ce_needs_link as nl,
            ticks_due as td};
        assert!(nl(0) && nl(1 << 2));
        assert!(!nl(1 << 3));
        assert!(td(5, 5) && td(6, 5));
        assert!(!td(4, 5) && td(0, 0));
    }

    #[test]
    fn recv_vectors() {
        use super::{recv_arg_missing as rm,
            recv_type_mask_miss as tm};
        assert!(rm(3, 2) && !rm(2, 2) && !rm(1, 2));
        assert!(tm(1 << 4, 6) && !tm(1 << 4, 4));
        assert!(tm(0, 0));
    }

    #[test]
    fn operand_type_vectors() {
        use super::operand_is_tmp_or_var as ov;
        assert!(ov(2) && ov(4) && ov(6));
        assert!(!ov(0) && !ov(1) && !ov(8));
    }

    #[test]
    fn operand_var_cv_vectors() {
        use super::operand_is_var_or_cv as vc;
        assert!(vc(4) && vc(8) && vc(12));
        assert!(!vc(0) && !vc(1) && !vc(2));
    }

    #[test]
    fn type_info_has_flags_cases() {
        assert!(!crate::type_info_has_flags(0));
        assert!(!crate::type_info_has_flags(0x00ff));
        assert!(crate::type_info_has_flags(0xff00));
        assert!(crate::type_info_has_flags(0x0107));
    }

    #[test]
    fn type_info_flags_z3_cases() {
        assert!(!crate::type_info_has_flags(6));
        assert!(crate::type_info_has_flags(0x4006));
    }

    #[test]
    fn result_type_is_used_cases() {
        assert!(!crate::result_type_is_used(0, 0));
        assert!(crate::result_type_is_used(2, 0));
        assert!(crate::result_type_is_used(4, 0));
    }

    #[test]
    fn gc_ref_reached_zero_cases() {
        assert!(crate::gc_ref_reached_zero(0));
        assert!(!crate::gc_ref_reached_zero(1));
        assert!(!crate::gc_ref_reached_zero(u32::MAX));
    }

    #[test]
    fn str_gc_is_interned_cases() {
        assert!(!crate::str_gc_is_interned(0, 0x80));
        assert!(crate::str_gc_is_interned(0x80, 0x80));
        assert!(!crate::str_gc_is_interned(0x40, 0x80));
    }

    #[test]
    fn exception_is_pending_cases() {
        assert!(!crate::exception_is_pending(true));
        assert!(crate::exception_is_pending(false));
    }

    #[test]
    fn type_info_flags_variants_cases() {
        assert!(crate::type_info_has_flags(0x8006));
        assert!(!crate::type_info_has_flags(6));
    }

    #[test]
    fn str_gc_interned_variants_cases() {
        assert!(crate::str_gc_is_interned(0xff, 0x80));
        assert!(!crate::str_gc_is_interned(0x7f, 0x80));
    }

    #[test]
    fn zval_type_flags_nonzero_cases() {
        assert!(!crate::zval_type_flags_nonzero(0));
        assert!(crate::zval_type_flags_nonzero(0x100));
    }

    #[test]
    fn bool_result_is_true_cases() {
        assert!(!crate::bool_result_is_true(0));
        assert!(crate::bool_result_is_true(1));
        assert!(crate::bool_result_is_true(-1));
    }

    #[test]
    fn ptr_is_absent_cases() {
        assert!(crate::ptr_is_absent(true));
        assert!(!crate::ptr_is_absent(false));
    }

    #[test]
    fn ptr_is_present_cases() {
        assert!(crate::ptr_is_present(false));
        assert!(!crate::ptr_is_present(true));
    }

    #[test]
    fn value_is_zero_cases() {
        assert!(crate::value_is_zero(0i32));
        assert!(!crate::value_is_zero(1i32));
        assert!(crate::value_is_zero(0u64));
        assert!(!crate::value_is_zero(usize::MAX));
        assert!(crate::value_is_zero(-0.0f64));
        assert!(!crate::value_is_zero(0.5f64));
        assert!(crate::value_is_nonzero(-1i64));
        assert!(!crate::value_is_nonzero(0u32));
    }

    #[test]
    fn flags_mask_cases() {
        assert!(crate::flags_are_clear(0b1010u32, 0b0101));
        assert!(!crate::flags_are_clear(0b1010u32, 0b0010));
        assert!(crate::flags_any_set(0b1010u64, 0b1000));
        assert!(!crate::flags_any_set(0i32, -1));
        assert!(crate::flags_any_set(-1i64, 1));
    }

    #[test]
    fn value_sign_one_bool_cases() {
        assert!(crate::value_is_positive(1i32) && !crate::value_is_positive(0i32));
        assert!(!crate::value_is_positive(f64::NAN));
        assert!(crate::value_is_negative(-1i64) && !crate::value_is_negative(0u32));
        assert!(crate::value_is_nonnegative(0usize) && !crate::value_is_nonnegative(-0.5f64));
        assert!(crate::value_is_nonpositive(-0.0f64) && !crate::value_is_nonpositive(2i32));
        assert!(crate::value_is_one(1u64) && !crate::value_is_one(0i32));
        assert!(crate::value_is_one(1.0f64) && crate::value_is_not_one(2usize));
        assert!(crate::value_is_one(1i8) && crate::value_is_not_one(0i8));
        assert!(crate::value_is_minus_one(-1i32) && !crate::value_is_minus_one(0i32));
        assert!(crate::value_is_minus_one(-1.0f64) && crate::value_is_not_minus_one(1usize));
        assert!(crate::value_is_not_minus_one(0u64) && !crate::value_is_minus_one(0u64));
        assert!(crate::bool_is_true(true) && crate::bool_is_false(false));
        assert!(!crate::bool_is_true(false) && !crate::bool_is_false(true));
    }

    #[test]
    fn ptr_absence_variants_cases() {
        assert!(crate::ptr_is_absent(true) && crate::ptr_is_present(false));
    }

    #[test]
    fn ptr_presence_variants_cases() {
        assert!(crate::ptr_is_present(false) && !crate::ptr_is_present(true));
    }

    #[test]
    fn array_gc_is_mutable_cases() {
        assert!(crate::array_gc_is_mutable(0, 0x40));
        assert!(!crate::array_gc_is_mutable(0x40, 0x40));
    }

    #[test]
    fn ptr_obj_variants_cases() {
        assert!(crate::ptr_is_absent(true));
    }

    #[test]
    fn bool_result_variants_cases() {
        assert!(crate::bool_result_is_true(2));
    }

    #[test]
    fn type_info_flags_more_cases() {
        assert!(crate::type_info_has_flags(0x100));
    }

    #[test]
    fn ptr_result_variants_cases() {
        assert!(crate::ptr_is_absent(true));
    }

    #[test]
    fn ptr_double_wrap_cases() {
        assert!(crate::ptr_is_present(false));
    }

    #[test]
    fn prop_offset_is_declared_cases() {
        assert!(crate::prop_offset_is_declared(16, usize::MAX));
        assert!(!crate::prop_offset_is_declared(usize::MAX, usize::MAX));
    }

    #[test]
    fn fn_strict_types_cases() {
        assert!(crate::fn_strict_types(1 << 31));
        assert!(!crate::fn_strict_types(0));
        assert!(!crate::fn_strict_types((1 << 31) - 1));
    }

    #[test]
    fn ce_allows_dynamic_properties_cases() {
        assert!(crate::ce_allows_dynamic_properties(1 << 15));
        assert!(!crate::ce_allows_dynamic_properties(0));
    }

    #[test]
    fn isempty_flag_value_cases() {
        assert_eq!(crate::isempty_flag_value(1), 1);
        assert_eq!(crate::isempty_flag_value(0), 0);
        assert_eq!(crate::isempty_flag_value(3), 1);
        assert_eq!(crate::isempty_flag_value(2), 0);
    }

    #[test]
    fn fetch_class_kind_cases() {
        assert!(crate::fetch_class_is_parent(2));
        assert!(crate::fetch_class_is_parent(0x82));
        assert!(!crate::fetch_class_is_parent(1));
        assert!(crate::fetch_class_is_self(1));
        assert!(!crate::fetch_class_is_self(2));
        assert!(!crate::fetch_class_is_self(0));
    }

    #[test]
    fn acc_is_private_cases() {
        assert!(crate::acc_is_private(1 << 2));
        assert!(!crate::acc_is_private(1));
        assert!(!crate::acc_is_private(0));
    }

    #[test]
    fn concat_copyable_properties_cases() {
        assert_eq!(crate::concat_copyable_properties(1 << 9, 1 << 9), 1 << 9);
        assert_eq!(crate::concat_copyable_properties(1 << 9, 0), 0);
        assert_eq!(crate::concat_copyable_properties(0xffff, 0xffff), 1 << 9);
    }

    #[test]
    fn acc_flag_cases() {
        assert!(crate::ce_is_trait(1 << 1));
        assert!(!crate::ce_is_trait(1 << 28));
        assert!(crate::ce_is_enum(1 << 28));
        assert!(crate::fn_is_deprecated(1 << 11));
        assert!(!crate::fn_is_deprecated(0));
        assert!(crate::call_has_symbol_table(1 << 20));
        assert!(!crate::call_has_symbol_table(0));
    }

    #[test]
    fn fetch_global_flag_cases() {
        assert!(crate::fetch_global_flag(1 << 1));
        assert!(!crate::fetch_global_flag(1 << 3));
        assert!(crate::fetch_global_lock_flag(1 << 3));
        assert!(crate::ce_constants_updated(1 << 12));
        assert!(!crate::ce_constants_updated(0));
        assert!(crate::acc_is_public(1));
        assert!(!crate::acc_is_public(2));
        assert!(crate::fn_call_via_trampoline(1 << 18));
    }

    #[test]
    fn extended_returns_cases() {
        assert!(crate::extended_returns_function(1));
        assert!(!crate::extended_returns_function(3));
        assert!(crate::extended_returns_value(2));
        assert!(!crate::extended_returns_value(0));
    }

    #[test]
    fn info_may_be_cases() {
        assert!(crate::info_is_may_be_long(1 << 4));
        assert!(!crate::info_is_may_be_long((1 << 4) | (1 << 5)));
        assert!(crate::info_is_may_be_double(1 << 5));
        assert!(!crate::info_is_may_be_double(0));
    }

    #[test]
    fn type_info_flags_nonzero_cases() {
        assert!(crate::type_info_flags_nonzero(0xff00));
        assert!(crate::type_info_flags_nonzero(0x100));
        assert!(!crate::type_info_flags_nonzero(0xff));
        assert!(!crate::type_info_flags_nonzero(0));
    }

    #[test]
    fn prop_type_mask_has_type_cases() {
        assert!(crate::prop_type_mask_has_type(1 << 4));
        assert!(!crate::prop_type_mask_has_type(0));
        assert!(!crate::prop_type_mask_has_type(1 << 25));
    }

    #[test]
    fn call_info_flag_cases() {
        assert!(crate::call_info_release_this_flag(1 << 21));
        assert!(crate::call_info_is_closure(1 << 22));
        assert!(crate::call_info_has_extra_named(1 << 27));
        assert!(!crate::call_info_is_closure(0));
        assert!(crate::jmp_null_bp_var_is_flag(4));
        assert!(!crate::jmp_null_bp_var_is_flag(3));
        assert_eq!(crate::short_circuiting_chain_value(7), 3);
        assert_eq!(crate::short_circuiting_chain_value(4), 0);
    }

    #[test]
    fn bp_var_kind_cases() {
        assert!(crate::bp_var_is_r(0));
        assert!(crate::bp_var_is_w(1));
        assert!(crate::bp_var_is_rw(2));
        assert!(crate::bp_var_is_is(3));
        assert!(crate::bp_var_is_unset(5));
        assert!(!crate::bp_var_is_w(0));
    }

    #[test]
    fn extra_value_cases() {
        assert!(crate::extra_is_extra_value(1));
        assert!(!crate::extra_is_extra_value(0));
        assert!(crate::ce_is_user_class(2));
        assert!(!crate::ce_is_user_class(1));
    }

    #[test]
    fn zval_type_tag_cases() {
        assert!(crate::zval_type_is_null(1));
        assert!(crate::zval_type_is_false(2));
        assert!(crate::zval_type_is_true(3));
        assert!(crate::zval_type_is_long(4));
        assert!(crate::zval_type_is_double(5));
        assert!(crate::zval_type_is_string(6));
        assert!(crate::zval_type_is_array(7));
        assert!(crate::zval_type_is_object(8));
        assert!(crate::zval_type_is_resource(9));
        assert!(!crate::zval_type_is_object(7));
    }

    #[test]
    fn zval_type_is_static_cases() {
        assert!(crate::zval_type_is_static(15));
        assert!(!crate::zval_type_is_static(8));
    }

    #[test]
    fn c_bool_is_true_cases() {
        assert!(!crate::c_bool_is_true(0));
        assert!(crate::c_bool_is_true(1));
    }

    #[test]
    fn len_is_zero_cases() {
        assert!(crate::len_is_zero(0));
        assert!(!crate::len_is_zero(3));
    }

    #[test]
    fn type_info_is_zero_cases() {
        assert!(crate::type_info_is_zero(0));
        assert!(!crate::type_info_is_zero(6));
    }

    #[test]
    fn type_info_is_nonzero_cases() {
        assert!(!crate::type_info_is_nonzero(0));
        assert!(crate::type_info_is_nonzero(6));
    }

    #[test]
    fn operand_is_const_or_cv_cases() {
        assert!(crate::operand_is_const_or_cv(1));
        assert!(crate::operand_is_const_or_cv(8));
        assert!(!crate::operand_is_const_or_cv(2));
    }

    #[test]
    fn result_is_zero_cases() {
        assert!(crate::result_is_zero(0));
        assert!(!crate::result_is_zero(-1));
    }

    #[test]
    fn value_type_nonzero_cases() {
        assert!(!crate::value_type_nonzero(0));
        assert!(crate::value_type_nonzero(4));
    }

    #[test]
    fn extended_value_nonzero_cases() {
        assert!(!crate::extended_value_nonzero(0));
        assert!(crate::extended_value_nonzero(1));
    }

    #[test]
    fn level_is_zero_cases() {
        assert!(crate::level_is_zero(0));
        assert!(!crate::level_is_zero(2));
    }

    #[test]
    fn do_exit_no_discard_cases() {
        assert!(crate::do_exit_is_zero(0));
        assert!(!crate::do_exit_is_zero(1));
        assert!(crate::fn_flags_has_no_discard(8, 8));
        assert!(!crate::fn_flags_has_no_discard(0, 8));
    }

    #[test]
    fn orig_val_short_circuit_cases() {
        assert!(crate::orig_val_type_is_zero(0));
        assert!(!crate::orig_val_type_is_zero(6));
        assert!(crate::short_circuiting_type_is_zero(0));
        assert!(!crate::short_circuiting_type_is_zero(2));
    }

    #[test]
    fn overflow_count_cases() {
        assert!(crate::overflow_nonzero(1));
        assert!(!crate::overflow_nonzero(0));
        assert!(crate::count_nonzero(3));
        assert!(!crate::count_nonzero(0));
    }

    #[test]
    fn num_args_flags_cases() {
        assert!(crate::num_args_nonzero(2));
        assert!(!crate::num_args_nonzero(0));
        assert!(crate::flags_word_nonzero(8));
        assert!(!crate::flags_word_nonzero(0));
    }

    #[test]
    fn ret_is_zero_cases() {
        assert!(crate::ret_is_zero(0));
        assert!(!crate::ret_is_zero(-1));
    }

    #[test]
    fn arg_num_passed_args_cases() {
        assert!(crate::arg_num_is_zero(0));
        assert!(!crate::arg_num_is_zero(1));
        assert!(crate::passed_args_nonzero(2));
        assert!(!crate::passed_args_nonzero(0));
    }

    #[test]
    fn flags_i32_nonzero_cases() {
        assert!(crate::flags_i32_nonzero(3));
        assert!(!crate::flags_i32_nonzero(0));
    }

    #[test]
    fn zval_type_flags_present_cases() {
        assert!(crate::zval_type_flags_present(1));
        assert!(!crate::zval_type_flags_present(0));
    }

    #[test]
    fn call_info_clear_object_cases() {
        assert!(crate::call_info_bit_clear(0, 1 << 17));
        assert!(!crate::call_info_bit_clear(1 << 17, 1 << 17));
        assert!(crate::call_info_type_is_object(8, 0xff));
        assert!(!crate::call_info_type_is_object(6, 0xff));
    }

    #[test]
    fn fn_flag_type_mask_bit_cases() {
        assert!(crate::fn_flag_mask_clear(0, 4));
        assert!(!crate::fn_flag_mask_clear(4, 4));
        assert!(crate::type_mask_bit_set(8, 8));
        assert!(crate::type_mask_bit_clear(0, 8));
    }

    #[test]
    fn operand_is_const_or_tmp_cases() {
        assert!(crate::operand_is_const_or_tmp(1));
        assert!(crate::operand_is_const_or_tmp(2));
        assert!(!crate::operand_is_const_or_tmp(4));
        assert!(!crate::operand_is_const_or_tmp(8));
    }

    #[test]
    fn prop_offset_is_negative_cases() {
        assert!(crate::prop_offset_is_negative(-1));
        assert!(!crate::prop_offset_is_negative(0));
        assert!(!crate::prop_offset_is_negative(16));
    }

    #[test]
    fn prop_offset_is_magic_cases() {
        assert!(crate::prop_offset_is_magic(8));
        assert!(!crate::prop_offset_is_magic(0));
        assert!(!crate::prop_offset_is_magic(16));
    }

    #[test]
    fn sign_decision_cases() {
        assert!(crate::result_i32_negative(-1));
        assert!(crate::result_i32_positive(1));
        assert!(crate::ret_i32_negative(-2));
        assert!(crate::lval_negative(-3));
        assert!(crate::len_negative(-1));
        assert!(crate::len_positive(2));
        assert!(crate::last_var_positive(1));
        assert!(crate::count_u32_positive(1));
        assert!(!crate::count_u32_positive(0));
    }

    #[test]
    fn ce_prop_extended_cases() {
        assert!(crate::ce_flags_bit_set(2, 2));
        assert!(crate::prop_flags_bit_set(4, 4));
        assert!(crate::prop_flags_mask_clear(0, 7));
        assert!(crate::extended_value_is_array(7));
        assert!(!crate::extended_value_is_array(6));
        assert!(crate::extended_value_not_resource(7, 128));
        assert!(crate::extended_value_is_zero(0));
    }

    #[test]
    fn arg_num_opcode_cases() {
        assert!(crate::arg_num_within_fast(12));
        assert!(!crate::arg_num_within_fast(13));
        assert!(crate::arg_num_within_count(2, 2));
        assert!(!crate::arg_num_within_count(3, 2));
        assert!(crate::opcode_matches(64, 64));
        assert!(!crate::opcode_matches(63, 64));
    }

    #[test]
    fn operand_bit_cases() {
        assert!(crate::operand_has_var_bit(4));
        assert!(!crate::operand_has_var_bit(1));
        assert!(crate::operand_has_cv_bit(8));
        assert!(crate::operand_has_const_bit(1));
        assert!(!crate::operand_has_const_bit(2));
    }

    #[test]
    fn type_info_top_gc_cases() {
        assert!(crate::type_info_top_bit_set(1 << 31));
        assert!(!crate::type_info_top_bit_set(8));
        assert!(crate::gc_type_not_immutable(0));
        assert!(!crate::gc_type_not_immutable(1 << 6));
    }

    #[test]
    fn type_info_exact_cases() {
        assert!(crate::type_info_is_exact_long(4));
        assert!(!crate::type_info_is_exact_long(4 | 0x100));
        assert!(crate::type_info_is_exact_double(5));
        assert!(!crate::type_info_is_exact_double(4));
    }

    #[test]
    fn zval_type_not_cases() {
        assert!(crate::ztype_not_undef(4));
        assert!(!crate::ztype_not_undef(0));
        assert!(crate::zval_type_not_object_i32(7));
        assert!(crate::zval_type_not_array(8));
        assert!(crate::zval_type_not_long(5));
        assert!(crate::zval_type_not_string_i32(4));
    }

    #[test]
    fn zval_type_ast_error_cases() {
        assert!(crate::zval_type_is_constant_ast(11));
        assert!(!crate::zval_type_is_constant_ast(7));
        assert!(crate::zval_type_is_error(15));
        assert!(!crate::zval_type_is_error(0));
    }

    #[test]
    fn operand_type_cases() {
        assert!(crate::operand_type_is_cv(8)); assert!(!crate::operand_type_is_cv(4));
        assert!(crate::operand_type_is_unused(0)); assert!(!crate::operand_type_is_unused(1));
        assert!(crate::operand_type_is_var(4)); assert!(!crate::operand_type_is_var(2));
        assert!(crate::operand_type_not_const(8)); assert!(!crate::operand_type_not_const(1));
        assert!(crate::operand_type_not_unused(2)); assert!(!crate::operand_type_not_unused(0));
        assert!(crate::result_type_is_smart_jmpz_tmp(18)); assert!(!crate::result_type_is_smart_jmpz_tmp(34));
        assert!(crate::result_type_is_smart_jmpnz_tmp(34)); assert!(!crate::result_type_is_smart_jmpnz_tmp(18));
    }

    #[test]
    fn c_bool_is_false_cases() {
        assert!(crate::c_bool_is_false(0)); assert!(!crate::c_bool_is_false(1));
        assert!(crate::c_bool_is_true(1)); assert!(!crate::c_bool_is_true(0));
    }

    #[test]
    fn gc_zero_cases() {
        assert!(crate::gc_delref_reaches_zero(0)); assert!(!crate::gc_delref_reaches_zero(2));
        assert!(crate::gc_refcount_is_zero(0)); assert!(!crate::gc_refcount_is_zero(1));
    }

    #[test]
    fn zval_type_not_ref_null_cases() {
        assert!(crate::zval_type_not_reference(8)); assert!(!crate::zval_type_not_reference(10));
        assert!(crate::zval_type_not_null(4)); assert!(!crate::zval_type_not_null(1));
        assert!(crate::zval_type_not_indirect(8)); assert!(!crate::zval_type_not_indirect(12));
    }

    #[test]
    fn refcount_is_one_cases() {
        assert!(crate::refcount_is_one(1)); assert!(!crate::refcount_is_one(0)); assert!(!crate::refcount_is_one(2));
    }

    #[test]
    fn type_info_cases() {
        use crate::{TypeFlags, TypeInfo, ZvalKind};
        // IS_ARRAY_EX-style word: tag 7, refcounted flag above byte
        let ti = TypeInfo::new(7 | (1 << 8));
        assert_eq!(ti.type_tag(), 7);
        assert_eq!(ti.kind(), ZvalKind::Array);
        assert!(ti.is_refcounted() && !ti.is_collectable());
        // IS_OBJECT_EX: tag 8, refcounted+collectable
        let ti = TypeInfo::new(8 | (3 << 8));
        assert_eq!(ti.kind(), ZvalKind::Object);
        assert!(ti.is_refcounted() && ti.is_collectable() && !ti.is_copyable());
        // GC header: GC_STRING-ish, tag 6 + GC_NOT_COLLECTABLE 0x10
        let ti = TypeInfo::new(6 | 0x10);
        assert_eq!(ti.gc_type(), 6);
        assert_eq!(ti.gc_flags(), 0x10);
        assert_eq!(ti.with_gc_flags_cleared(0x10).bits(), 6);
        assert_eq!(TypeInfo::new(6).with_gc_flags_set(0x200).bits(), 6 | 0x200);
        assert_eq!(TypeInfo::new(0).kind(), ZvalKind::Undef);
        assert_eq!(TypeInfo::new(11).kind(), ZvalKind::ConstantAst);
        assert_eq!(TypeInfo::new(200).kind(), ZvalKind::Other(200));
        assert_eq!(TypeInfo::new(0x1234).with_type_tag(4).bits(), 0x1204);
        assert_eq!(TypeInfo::new(6).with_bits_set(0x200).bits(), 6 | 0x200);
        assert_eq!(TypeInfo::new(6 | 0x200).with_bits_cleared(0x200).bits(), 6);
        assert!(TypeFlags::new(3).is_refcounted());
        assert!(TypeFlags::new(3).is_collectable());
        assert!(!TypeFlags::new(3).is_copyable());
        assert!(TypeFlags::new(0).is_zero());
        assert!(TypeFlags::new(4).is_nonzero());
        assert!(TypeFlags::new(2).any_set(2));
        assert!(TypeFlags::new(1).are_clear(2));
    }
}
