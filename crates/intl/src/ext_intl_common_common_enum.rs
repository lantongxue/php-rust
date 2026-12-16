// Round 518 stage 1: hand translation (ext/intl C++ has no c2rust
// path; user decision: translate C/C++ to Rust, bind ICU via its
// C API, never compile/link ext/intl C++ as-is).
// Upstream: ext/intl/common/common_enum.cpp
// intl_register_common_symbols() + common/common_arginfo.h
// register_common_symbols() (141 U_* error constants, values as
// probed on the --enable-intl oracle, tmp/r517/re-intl.txt).
// ABSENT in stage 1: IntlIterator class (its registrar, object
// handlers and iterator plumbing live in the same upstream TU and
// land in a later stage); only the constants register here.

#[repr(C)]
pub struct zend_string { _private: [u8; 0] }
#[repr(C)]
pub struct HashTable { _private: [u8; 0] }
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_value {
    pub lval: i64,
    pub str_0: *mut zend_string,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zval {
    pub value: zend_value,
    pub u1: u32,
    pub u2: u32,
}
#[repr(C)]
pub struct zend_constant {
    pub value: zval,
    pub name: *mut zend_string,
    pub filename: *mut zend_string,
    pub attributes: *mut HashTable,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_attribute_arg {
    pub name: *mut zend_string,
    pub value: zval,
}
#[repr(C)]
pub struct zend_attribute {
    pub name: *mut zend_string,
    pub lcname: *mut zend_string,
    pub validation_error: *mut zend_string,
    pub flags: u32,
    pub lineno: u32,
    pub offset: u32,
    pub argc: u32,
    pub args: [zend_attribute_arg; 1],
}
extern "C" {
    fn zend_register_long_constant(
        name: *const ::core::ffi::c_char,
        name_len: usize,
        lval: i64,
        flags: ::core::ffi::c_int,
        module_number: ::core::ffi::c_int,
    ) -> *mut zend_constant;
    fn zend_add_attribute(
        attributes: *mut *mut HashTable,
        name: *mut zend_string,
        argc: u32,
        flags: u32,
        offset: u32,
        lineno: u32,
    ) -> *mut zend_attribute;
    fn zend_string_init(
        str_0: *const ::core::ffi::c_char,
        len: usize,
        persistent: bool,
    ) -> *mut zend_string;
    static mut zend_known_strings: *mut *mut zend_string;
}
const CONST_PERSISTENT: ::core::ffi::c_int = 1 << 0;
const CONST_DEPRECATED: ::core::ffi::c_int = 1 << 2;
const IS_INTERNED_STRING_EX: u32 = 6; // IS_STRING
unsafe fn register_long(
    name: &'static [u8],
    value: i64,
    flags: ::core::ffi::c_int,
    module_number: ::core::ffi::c_int,
) -> *mut zend_constant {
    zend_register_long_constant(
        name.as_ptr() as *const ::core::ffi::c_char,
        name.len() - 1,
        value,
        flags,
        module_number,
    )
}

#[no_mangle]
pub unsafe extern "C" fn intl_register_common_symbols(module_number: ::core::ffi::c_int) {
    // ABSENT stage 1: IntlIterator class registration.
    register_long(b"U_USING_FALLBACK_WARNING\0", -128, CONST_PERSISTENT, module_number);
    register_long(b"U_ERROR_WARNING_START\0", -128, CONST_PERSISTENT, module_number);
    register_long(b"U_USING_DEFAULT_WARNING\0", -127, CONST_PERSISTENT, module_number);
    register_long(b"U_SAFECLONE_ALLOCATED_WARNING\0", -126, CONST_PERSISTENT, module_number);
    register_long(b"U_STATE_OLD_WARNING\0", -125, CONST_PERSISTENT, module_number);
    register_long(b"U_STRING_NOT_TERMINATED_WARNING\0", -124, CONST_PERSISTENT, module_number);
    register_long(b"U_SORT_KEY_TOO_SHORT_WARNING\0", -123, CONST_PERSISTENT, module_number);
    register_long(b"U_AMBIGUOUS_ALIAS_WARNING\0", -122, CONST_PERSISTENT, module_number);
    register_long(b"U_DIFFERENT_UCA_VERSION\0", -121, CONST_PERSISTENT, module_number);
    register_long(b"U_ERROR_WARNING_LIMIT\0", -119, CONST_PERSISTENT, module_number);
    register_long(b"U_ZERO_ERROR\0", 0, CONST_PERSISTENT, module_number);
    register_long(b"U_ILLEGAL_ARGUMENT_ERROR\0", 1, CONST_PERSISTENT, module_number);
    register_long(b"U_MISSING_RESOURCE_ERROR\0", 2, CONST_PERSISTENT, module_number);
    register_long(b"U_INVALID_FORMAT_ERROR\0", 3, CONST_PERSISTENT, module_number);
    register_long(b"U_FILE_ACCESS_ERROR\0", 4, CONST_PERSISTENT, module_number);
    register_long(b"U_INTERNAL_PROGRAM_ERROR\0", 5, CONST_PERSISTENT, module_number);
    register_long(b"U_MESSAGE_PARSE_ERROR\0", 6, CONST_PERSISTENT, module_number);
    register_long(b"U_MEMORY_ALLOCATION_ERROR\0", 7, CONST_PERSISTENT, module_number);
    register_long(b"U_INDEX_OUTOFBOUNDS_ERROR\0", 8, CONST_PERSISTENT, module_number);
    register_long(b"U_PARSE_ERROR\0", 9, CONST_PERSISTENT, module_number);
    register_long(b"U_INVALID_CHAR_FOUND\0", 10, CONST_PERSISTENT, module_number);
    register_long(b"U_TRUNCATED_CHAR_FOUND\0", 11, CONST_PERSISTENT, module_number);
    register_long(b"U_ILLEGAL_CHAR_FOUND\0", 12, CONST_PERSISTENT, module_number);
    register_long(b"U_INVALID_TABLE_FORMAT\0", 13, CONST_PERSISTENT, module_number);
    register_long(b"U_INVALID_TABLE_FILE\0", 14, CONST_PERSISTENT, module_number);
    register_long(b"U_BUFFER_OVERFLOW_ERROR\0", 15, CONST_PERSISTENT, module_number);
    register_long(b"U_UNSUPPORTED_ERROR\0", 16, CONST_PERSISTENT, module_number);
    register_long(b"U_RESOURCE_TYPE_MISMATCH\0", 17, CONST_PERSISTENT, module_number);
    register_long(b"U_ILLEGAL_ESCAPE_SEQUENCE\0", 18, CONST_PERSISTENT, module_number);
    register_long(b"U_UNSUPPORTED_ESCAPE_SEQUENCE\0", 19, CONST_PERSISTENT, module_number);
    register_long(b"U_NO_SPACE_AVAILABLE\0", 20, CONST_PERSISTENT, module_number);
    register_long(b"U_CE_NOT_FOUND_ERROR\0", 21, CONST_PERSISTENT, module_number);
    register_long(b"U_PRIMARY_TOO_LONG_ERROR\0", 22, CONST_PERSISTENT, module_number);
    register_long(b"U_STATE_TOO_OLD_ERROR\0", 23, CONST_PERSISTENT, module_number);
    register_long(b"U_TOO_MANY_ALIASES_ERROR\0", 24, CONST_PERSISTENT, module_number);
    register_long(b"U_ENUM_OUT_OF_SYNC_ERROR\0", 25, CONST_PERSISTENT, module_number);
    register_long(b"U_INVARIANT_CONVERSION_ERROR\0", 26, CONST_PERSISTENT, module_number);
    register_long(b"U_INVALID_STATE_ERROR\0", 27, CONST_PERSISTENT, module_number);
    register_long(b"U_COLLATOR_VERSION_MISMATCH\0", 28, CONST_PERSISTENT, module_number);
    register_long(b"U_USELESS_COLLATOR_ERROR\0", 29, CONST_PERSISTENT, module_number);
    register_long(b"U_NO_WRITE_PERMISSION\0", 30, CONST_PERSISTENT, module_number);
    register_long(b"U_STANDARD_ERROR_LIMIT\0", 32, CONST_PERSISTENT, module_number);
    register_long(b"U_BAD_VARIABLE_DEFINITION\0", 65536, CONST_PERSISTENT, module_number);
    register_long(b"U_PARSE_ERROR_START\0", 65536, CONST_PERSISTENT, module_number);
    register_long(b"U_MALFORMED_RULE\0", 65537, CONST_PERSISTENT, module_number);
    register_long(b"U_MALFORMED_SET\0", 65538, CONST_PERSISTENT, module_number);
    register_long(b"U_MALFORMED_SYMBOL_REFERENCE\0", 65539, CONST_PERSISTENT, module_number);
    register_long(b"U_MALFORMED_UNICODE_ESCAPE\0", 65540, CONST_PERSISTENT, module_number);
    register_long(b"U_MALFORMED_VARIABLE_DEFINITION\0", 65541, CONST_PERSISTENT, module_number);
    register_long(b"U_MALFORMED_VARIABLE_REFERENCE\0", 65542, CONST_PERSISTENT, module_number);
    register_long(b"U_MISMATCHED_SEGMENT_DELIMITERS\0", 65543, CONST_PERSISTENT, module_number);
    register_long(b"U_MISPLACED_ANCHOR_START\0", 65544, CONST_PERSISTENT, module_number);
    register_long(b"U_MISPLACED_CURSOR_OFFSET\0", 65545, CONST_PERSISTENT, module_number);
    register_long(b"U_MISPLACED_QUANTIFIER\0", 65546, CONST_PERSISTENT, module_number);
    register_long(b"U_MISSING_OPERATOR\0", 65547, CONST_PERSISTENT, module_number);
    register_long(b"U_MISSING_SEGMENT_CLOSE\0", 65548, CONST_PERSISTENT, module_number);
    register_long(b"U_MULTIPLE_ANTE_CONTEXTS\0", 65549, CONST_PERSISTENT, module_number);
    register_long(b"U_MULTIPLE_CURSORS\0", 65550, CONST_PERSISTENT, module_number);
    register_long(b"U_MULTIPLE_POST_CONTEXTS\0", 65551, CONST_PERSISTENT, module_number);
    register_long(b"U_TRAILING_BACKSLASH\0", 65552, CONST_PERSISTENT, module_number);
    register_long(b"U_UNDEFINED_SEGMENT_REFERENCE\0", 65553, CONST_PERSISTENT, module_number);
    register_long(b"U_UNDEFINED_VARIABLE\0", 65554, CONST_PERSISTENT, module_number);
    register_long(b"U_UNQUOTED_SPECIAL\0", 65555, CONST_PERSISTENT, module_number);
    register_long(b"U_UNTERMINATED_QUOTE\0", 65556, CONST_PERSISTENT, module_number);
    register_long(b"U_RULE_MASK_ERROR\0", 65557, CONST_PERSISTENT, module_number);
    register_long(b"U_MISPLACED_COMPOUND_FILTER\0", 65558, CONST_PERSISTENT, module_number);
    register_long(b"U_MULTIPLE_COMPOUND_FILTERS\0", 65559, CONST_PERSISTENT, module_number);
    register_long(b"U_INVALID_RBT_SYNTAX\0", 65560, CONST_PERSISTENT, module_number);
    register_long(b"U_INVALID_PROPERTY_PATTERN\0", 65561, CONST_PERSISTENT, module_number);
    register_long(b"U_MALFORMED_PRAGMA\0", 65562, CONST_PERSISTENT, module_number);
    register_long(b"U_UNCLOSED_SEGMENT\0", 65563, CONST_PERSISTENT, module_number);
    register_long(b"U_ILLEGAL_CHAR_IN_SEGMENT\0", 65564, CONST_PERSISTENT, module_number);
    register_long(b"U_VARIABLE_RANGE_EXHAUSTED\0", 65565, CONST_PERSISTENT, module_number);
    register_long(b"U_VARIABLE_RANGE_OVERLAP\0", 65566, CONST_PERSISTENT, module_number);
    register_long(b"U_ILLEGAL_CHARACTER\0", 65567, CONST_PERSISTENT, module_number);
    register_long(b"U_INTERNAL_TRANSLITERATOR_ERROR\0", 65568, CONST_PERSISTENT, module_number);
    register_long(b"U_INVALID_ID\0", 65569, CONST_PERSISTENT, module_number);
    register_long(b"U_INVALID_FUNCTION\0", 65570, CONST_PERSISTENT, module_number);
    register_long(b"U_PARSE_ERROR_LIMIT\0", 65571, CONST_PERSISTENT, module_number);
    register_long(b"U_UNEXPECTED_TOKEN\0", 65792, CONST_PERSISTENT, module_number);
    register_long(b"U_FMT_PARSE_ERROR_START\0", 65792, CONST_PERSISTENT, module_number);
    register_long(b"U_MULTIPLE_DECIMAL_SEPARATORS\0", 65793, CONST_PERSISTENT, module_number);
    let const_seperators = register_long(
        b"U_MULTIPLE_DECIMAL_SEPERATORS\0", 65793, CONST_PERSISTENT | CONST_DEPRECATED, module_number);
    register_long(b"U_MULTIPLE_EXPONENTIAL_SYMBOLS\0", 65794, CONST_PERSISTENT, module_number);
    register_long(b"U_MALFORMED_EXPONENTIAL_PATTERN\0", 65795, CONST_PERSISTENT, module_number);
    register_long(b"U_MULTIPLE_PERCENT_SYMBOLS\0", 65796, CONST_PERSISTENT, module_number);
    register_long(b"U_MULTIPLE_PERMILL_SYMBOLS\0", 65797, CONST_PERSISTENT, module_number);
    register_long(b"U_MULTIPLE_PAD_SPECIFIERS\0", 65798, CONST_PERSISTENT, module_number);
    register_long(b"U_PATTERN_SYNTAX_ERROR\0", 65799, CONST_PERSISTENT, module_number);
    register_long(b"U_ILLEGAL_PAD_POSITION\0", 65800, CONST_PERSISTENT, module_number);
    register_long(b"U_UNMATCHED_BRACES\0", 65801, CONST_PERSISTENT, module_number);
    register_long(b"U_UNSUPPORTED_PROPERTY\0", 65802, CONST_PERSISTENT, module_number);
    register_long(b"U_UNSUPPORTED_ATTRIBUTE\0", 65803, CONST_PERSISTENT, module_number);
    register_long(b"U_FMT_PARSE_ERROR_LIMIT\0", 65812, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_INTERNAL_ERROR\0", 66048, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_ERROR_START\0", 66048, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_HEX_DIGITS_EXPECTED\0", 66049, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_SEMICOLON_EXPECTED\0", 66050, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_RULE_SYNTAX\0", 66051, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_UNCLOSED_SET\0", 66052, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_ASSIGN_ERROR\0", 66053, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_VARIABLE_REDFINITION\0", 66054, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_MISMATCHED_PAREN\0", 66055, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_NEW_LINE_IN_QUOTED_STRING\0", 66056, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_UNDEFINED_VARIABLE\0", 66057, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_INIT_ERROR\0", 66058, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_RULE_EMPTY_SET\0", 66059, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_UNRECOGNIZED_OPTION\0", 66060, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_MALFORMED_RULE_TAG\0", 66061, CONST_PERSISTENT, module_number);
    register_long(b"U_BRK_ERROR_LIMIT\0", 66062, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_INTERNAL_ERROR\0", 66304, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_ERROR_START\0", 66304, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_RULE_SYNTAX\0", 66305, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_INVALID_STATE\0", 66306, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_BAD_ESCAPE_SEQUENCE\0", 66307, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_PROPERTY_SYNTAX\0", 66308, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_UNIMPLEMENTED\0", 66309, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_MISMATCHED_PAREN\0", 66310, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_NUMBER_TOO_BIG\0", 66311, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_BAD_INTERVAL\0", 66312, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_MAX_LT_MIN\0", 66313, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_INVALID_BACK_REF\0", 66314, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_INVALID_FLAG\0", 66315, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_LOOK_BEHIND_LIMIT\0", 66316, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_SET_CONTAINS_STRING\0", 66317, CONST_PERSISTENT, module_number);
    register_long(b"U_REGEX_ERROR_LIMIT\0", 66326, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_PROHIBITED_ERROR\0", 66560, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_ERROR_START\0", 66560, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_UNASSIGNED_ERROR\0", 66561, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_CHECK_BIDI_ERROR\0", 66562, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_STD3_ASCII_RULES_ERROR\0", 66563, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_ACE_PREFIX_ERROR\0", 66564, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_VERIFICATION_ERROR\0", 66565, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_LABEL_TOO_LONG_ERROR\0", 66566, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_ZERO_LENGTH_LABEL_ERROR\0", 66567, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_DOMAIN_NAME_TOO_LONG_ERROR\0", 66568, CONST_PERSISTENT, module_number);
    register_long(b"U_IDNA_ERROR_LIMIT\0", 66569, CONST_PERSISTENT, module_number);
    register_long(b"U_STRINGPREP_PROHIBITED_ERROR\0", 66560, CONST_PERSISTENT, module_number);
    register_long(b"U_STRINGPREP_UNASSIGNED_ERROR\0", 66561, CONST_PERSISTENT, module_number);
    register_long(b"U_STRINGPREP_CHECK_BIDI_ERROR\0", 66562, CONST_PERSISTENT, module_number);
    register_long(b"U_ERROR_LIMIT\0", 66818, CONST_PERSISTENT, module_number);
    // #[Deprecated(since: '8.3', message: 'use
    // U_MULTIPLE_DECIMAL_SEPARATORS instead')] on the misspelled
    // alias (common.stub.php), mirroring common_arginfo.h.
    // zend_add_global_constant_attribute() inlined: flags are
    // ZEND_ATTRIBUTE_PERSISTENT (1) for non-user constants.
    let attr = zend_add_attribute(
        &raw mut (*const_seperators).attributes,
        *zend_known_strings.offset(78), // ZEND_STR_DEPRECATED_CAPITALIZED
        2,
        1, // ZEND_ATTRIBUTE_PERSISTENT
        0,
        0,
    );
    (*attr).args[0].value.value.str_0 = *zend_known_strings.offset(85); // ZEND_STR_8_DOT_3
    (*attr).args[0].value.u1 = IS_INTERNED_STRING_EX;
    (*attr).args[0].name = *zend_known_strings.offset(79); // ZEND_STR_SINCE
    let msg = b"use U_MULTIPLE_DECIMAL_SEPARATORS instead\0";
    (*(&raw mut (*attr).args as *mut zend_attribute_arg).add(1)).value.value.str_0 =
        zend_string_init(msg.as_ptr() as *const ::core::ffi::c_char, msg.len() - 1, true);
    (*(&raw mut (*attr).args as *mut zend_attribute_arg).add(1)).value.u1 = IS_INTERNED_STRING_EX;
    (*(&raw mut (*attr).args as *mut zend_attribute_arg).add(1)).name = *zend_known_strings.offset(27); // ZEND_STR_MESSAGE
}
