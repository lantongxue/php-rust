// Round 523 stage 6: shared plumbing for ResourceBundle +
// IntlDatePatternGenerator + Spoofchecker + breakiterator
// family + UConverter + IntlChar hand translations. Upstream
// resourcebundle/*.c, spoofchecker/*.c and converter/*.c are
// C binding the ICU C API (ures_*/uspoof_*/ucnv_*);
// dateformat/datepatterngenerator_*.cpp,
// breakiterator/*.cpp and uchar/uchar.cpp are C++ binding ICU
// DateTimePatternGenerator / BreakIterator / uchar -- all
// translated to Rust binding the ICU 74 C API
// (udatpg_*/ubrk_*/utext_*/u_*); ext/intl C/C++ never
// compiled/linked as-is.

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;
use crate::ext_intl_stage5_common::*;

pub const MAY_BE_CALLABLE: u32 = 1 << 12;
pub const U_INVALID_STATE_ERROR: UErrorCode = 27;
pub const U_MISSING_RESOURCE_ERROR: UErrorCode = 2;
pub const U_USING_FALLBACK_WARNING: UErrorCode = -128;
pub const U_USING_DEFAULT_WARNING: UErrorCode = -127;
pub const U_AMBIGUOUS_ALIAS_WARNING: UErrorCode = -122;
pub const MAXPATHLEN: usize = 4096;

#[repr(C)]
pub struct UResourceBundle {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UDateTimePatternGenerator {
    _private: [u8; 0],
}
#[repr(C)]
pub struct USpoofChecker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct USpoofCheckResult {
    _private: [u8; 0],
}
#[repr(C)]
pub struct USet {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UBreakIterator {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UText {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UConverter {
    _private: [u8; 0],
}

macro_rules! icu {
    ($name:ident, $link:literal, ($($arg:ident : $ty:ty),*) -> $ret:ty) => {
        #[link_name = $link]
        pub fn $name($($arg: $ty),*) -> $ret;
    };
    ($name:ident, $link:literal, ($($arg:ident : $ty:ty),*)) => {
        #[link_name = $link]
        pub fn $name($($arg: $ty),*);
    };
}

extern "C" {
    icu!(u_errorName, "u_errorName_74", (code: UErrorCode) -> *const ::core::ffi::c_char);

    // ures_*
    icu!(ures_open, "ures_open_74", (package: *const ::core::ffi::c_char, locale: *const ::core::ffi::c_char, status: *mut UErrorCode) -> *mut UResourceBundle);
    icu!(ures_openDirect, "ures_openDirect_74", (package: *const ::core::ffi::c_char, locale: *const ::core::ffi::c_char, status: *mut UErrorCode) -> *mut UResourceBundle);
    icu!(ures_close, "ures_close_74", (rb: *mut UResourceBundle));
    icu!(ures_getByKey, "ures_getByKey_74", (rb: *const UResourceBundle, key: *const ::core::ffi::c_char, fill_in: *mut UResourceBundle, status: *mut UErrorCode) -> *mut UResourceBundle);
    icu!(ures_getByIndex, "ures_getByIndex_74", (rb: *const UResourceBundle, index: i32, fill_in: *mut UResourceBundle, status: *mut UErrorCode) -> *mut UResourceBundle);
    icu!(ures_getType, "ures_getType_74", (rb: *const UResourceBundle) -> i32);
    icu!(ures_getSize, "ures_getSize_74", (rb: *const UResourceBundle) -> i32);
    icu!(ures_getKey, "ures_getKey_74", (rb: *const UResourceBundle) -> *const ::core::ffi::c_char);
    icu!(ures_getString, "ures_getString_74", (rb: *const UResourceBundle, len: *mut i32, status: *mut UErrorCode) -> *const u16);
    icu!(ures_getBinary, "ures_getBinary_74", (rb: *const UResourceBundle, len: *mut i32, status: *mut UErrorCode) -> *const u8);
    icu!(ures_getInt, "ures_getInt_74", (rb: *const UResourceBundle, status: *mut UErrorCode) -> i32);
    icu!(ures_getIntVector, "ures_getIntVector_74", (rb: *const UResourceBundle, len: *mut i32, status: *mut UErrorCode) -> *const i32);
    icu!(ures_getLocaleByType, "ures_getLocaleByType_74", (rb: *const UResourceBundle, type_: i32, status: *mut UErrorCode) -> *const ::core::ffi::c_char);
    icu!(ures_openAvailableLocales, "ures_openAvailableLocales_74", (package: *const ::core::ffi::c_char, status: *mut UErrorCode) -> *mut UEnumeration);
    icu!(uenum_reset, "uenum_reset_74", (en: *mut UEnumeration, status: *mut UErrorCode));

    // udatpg_*
    icu!(udatpg_open, "udatpg_open_74", (locale: *const ::core::ffi::c_char, status: *mut UErrorCode) -> *mut UDateTimePatternGenerator);
    icu!(udatpg_close, "udatpg_close_74", (dtpg: *mut UDateTimePatternGenerator));
    icu!(udatpg_clone, "udatpg_clone_74", (dtpg: *const UDateTimePatternGenerator, status: *mut UErrorCode) -> *mut UDateTimePatternGenerator);
    icu!(udatpg_getBestPattern, "udatpg_getBestPattern_74", (dtpg: *mut UDateTimePatternGenerator, skeleton: *const u16, length: i32, best_pattern: *mut u16, capacity: i32, status: *mut UErrorCode) -> i32);
    icu!(udatpg_getSkeleton, "udatpg_getSkeleton_74", (dtpg: *mut UDateTimePatternGenerator, pattern: *const u16, length: i32, skeleton: *mut u16, capacity: i32, status: *mut UErrorCode) -> i32);

    // uspoof_* / uset_*
    icu!(uspoof_open, "uspoof_open_74", (status: *mut UErrorCode) -> *mut USpoofChecker);
    icu!(uspoof_close, "uspoof_close_74", (sc: *mut USpoofChecker));
    icu!(uspoof_clone, "uspoof_clone_74", (sc: *const USpoofChecker, status: *mut UErrorCode) -> *mut USpoofChecker);
    icu!(uspoof_openCheckResult, "uspoof_openCheckResult_74", (status: *mut UErrorCode) -> *mut USpoofCheckResult);
    icu!(uspoof_closeCheckResult, "uspoof_closeCheckResult_74", (res: *mut USpoofCheckResult));
    icu!(uspoof_setRestrictionLevel, "uspoof_setRestrictionLevel_74", (sc: *mut USpoofChecker, level: i32));
    icu!(uspoof_check2UTF8, "uspoof_check2UTF8_74", (sc: *const USpoofChecker, text: *const ::core::ffi::c_char, length: i32, result: *mut USpoofCheckResult, status: *mut UErrorCode) -> i32);
    icu!(uspoof_getCheckResultChecks, "uspoof_getCheckResultChecks_74", (result: *const USpoofCheckResult, status: *mut UErrorCode) -> i32);
    icu!(uspoof_areConfusableUTF8, "uspoof_areConfusableUTF8_74", (sc: *const USpoofChecker, s1: *const ::core::ffi::c_char, length1: i32, s2: *const ::core::ffi::c_char, length2: i32, status: *mut UErrorCode) -> i32);
    icu!(uspoof_setAllowedLocales, "uspoof_setAllowedLocales_74", (sc: *mut USpoofChecker, locales: *const ::core::ffi::c_char, status: *mut UErrorCode));
    icu!(uspoof_setChecks, "uspoof_setChecks_74", (sc: *mut USpoofChecker, checks: i32, status: *mut UErrorCode));
    icu!(uspoof_setAllowedChars, "uspoof_setAllowedChars_74", (sc: *mut USpoofChecker, set: *const USet, status: *mut UErrorCode));
    icu!(uset_openEmpty, "uset_openEmpty_74", () -> *mut USet);
    icu!(uset_close, "uset_close_74", (set: *mut USet));
    icu!(uset_applyPattern, "uset_applyPattern_74", (set: *mut USet, pattern: *const u16, pattern_length: i32, options: u32, status: *mut UErrorCode));
    icu!(uset_compact, "uset_compact_74", (set: *mut USet));

    // ubrk_* / utext_*
    icu!(ubrk_open, "ubrk_open_74", (type_: i32, locale: *const ::core::ffi::c_char, text: *const u16, text_length: i32, status: *mut UErrorCode) -> *mut UBreakIterator);
    icu!(ubrk_openRules, "ubrk_openRules_74", (rules: *const u16, rules_length: i32, text: *const u16, text_length: i32, parse_error: *mut UParseError, status: *mut UErrorCode) -> *mut UBreakIterator);
    icu!(ubrk_openBinaryRules, "ubrk_openBinaryRules_74", (binary_rules: *const u8, rules_length: i32, text: *const u16, text_length: i32, status: *mut UErrorCode) -> *mut UBreakIterator);
    icu!(ubrk_close, "ubrk_close_74", (bi: *mut UBreakIterator));
    icu!(ubrk_clone, "ubrk_clone_74", (bi: *const UBreakIterator, status: *mut UErrorCode) -> *mut UBreakIterator);
    icu!(ubrk_setUText, "ubrk_setUText_74", (bi: *mut UBreakIterator, text: *mut UText, status: *mut UErrorCode));
    icu!(ubrk_current, "ubrk_current_74", (bi: *const UBreakIterator) -> i32);
    icu!(ubrk_next, "ubrk_next_74", (bi: *mut UBreakIterator) -> i32);
    icu!(ubrk_previous, "ubrk_previous_74", (bi: *mut UBreakIterator) -> i32);
    icu!(ubrk_first, "ubrk_first_74", (bi: *mut UBreakIterator) -> i32);
    icu!(ubrk_last, "ubrk_last_74", (bi: *mut UBreakIterator) -> i32);
    icu!(ubrk_following, "ubrk_following_74", (bi: *mut UBreakIterator, offset: i32) -> i32);
    icu!(ubrk_preceding, "ubrk_preceding_74", (bi: *mut UBreakIterator, offset: i32) -> i32);
    icu!(ubrk_isBoundary, "ubrk_isBoundary_74", (bi: *mut UBreakIterator, offset: i32) -> i8);
    icu!(ubrk_getRuleStatus, "ubrk_getRuleStatus_74", (bi: *mut UBreakIterator) -> i32);
    icu!(ubrk_getRuleStatusVec, "ubrk_getRuleStatusVec_74", (bi: *mut UBreakIterator, fill_in: *mut i32, capacity: i32, status: *mut UErrorCode) -> i32);
    icu!(ubrk_getBinaryRules, "ubrk_getBinaryRules_74", (bi: *const UBreakIterator, rules: *mut u8, rules_capacity: i32, status: *mut UErrorCode) -> i32);
    icu!(ubrk_getLocaleByType, "ubrk_getLocaleByType_74", (bi: *const UBreakIterator, type_: i32, status: *mut UErrorCode) -> *const ::core::ffi::c_char);

    icu!(utext_openUTF8, "utext_openUTF8_74", (ut: *mut UText, s: *const ::core::ffi::c_char, length: i64, status: *mut UErrorCode) -> *mut UText);
    icu!(utext_openUChars, "utext_openUChars_74", (ut: *mut UText, s: *const u16, length: i64, status: *mut UErrorCode) -> *mut UText);
    icu!(utext_close, "utext_close_74", (ut: *mut UText) -> *mut UText);
    icu!(utext_clone, "utext_clone_74", (dest: *mut UText, src: *const UText, deep: i8, read_only: i8, status: *mut UErrorCode) -> *mut UText);
    icu!(utext_nativeLength, "utext_nativeLength_74", (ut: *mut UText) -> i64);
    icu!(utext_getNativeIndex, "utext_getNativeIndex_74", (ut: *const UText) -> i64);
    icu!(utext_setNativeIndex, "utext_setNativeIndex_74", (ut: *mut UText, index: i64));
    icu!(utext_next32, "utext_next32_74", (ut: *mut UText) -> i32);
    icu!(utext_previous32, "utext_previous32_74", (ut: *mut UText) -> i32);
    icu!(utext_next32From, "utext_next32From_74", (ut: *mut UText, index: i64) -> i32);
    icu!(utext_previous32From, "utext_previous32From_74", (ut: *mut UText, index: i64) -> i32);
    icu!(utext_moveIndex32, "utext_moveIndex32_74", (ut: *mut UText, delta: i32) -> i8);
    icu!(utext_current32, "utext_current32_74", (ut: *mut UText) -> i32);
    icu!(utext_equals, "utext_equals_74", (a: *const UText, b: *const UText) -> i8);

    // ucnv_*
    icu!(ucnv_open, "ucnv_open_74", (name: *const ::core::ffi::c_char, status: *mut UErrorCode) -> *mut UConverter);
    icu!(ucnv_close, "ucnv_close_74", (cnv: *mut UConverter));
    icu!(ucnv_clone, "ucnv_clone_74", (cnv: *const UConverter, status: *mut UErrorCode) -> *mut UConverter);
    icu!(ucnv_getName, "ucnv_getName_74", (cnv: *const UConverter, status: *mut UErrorCode) -> *const ::core::ffi::c_char);
    icu!(ucnv_getType, "ucnv_getType_74", (cnv: *const UConverter) -> i32);
    icu!(ucnv_setSubstChars, "ucnv_setSubstChars_74", (cnv: *mut UConverter, chars: *const ::core::ffi::c_char, len: i8, status: *mut UErrorCode));
    icu!(ucnv_getSubstChars, "ucnv_getSubstChars_74", (cnv: *const UConverter, chars: *mut ::core::ffi::c_char, len: *mut i8, status: *mut UErrorCode));
    icu!(ucnv_toUChars, "ucnv_toUChars_74", (cnv: *mut UConverter, dest: *mut u16, dest_capacity: i32, src: *const ::core::ffi::c_char, src_length: i32, status: *mut UErrorCode) -> i32);
    icu!(ucnv_fromUChars, "ucnv_fromUChars_74", (cnv: *mut UConverter, dest: *mut ::core::ffi::c_char, dest_capacity: i32, src: *const u16, src_length: i32, status: *mut UErrorCode) -> i32);
    icu!(ucnv_countAvailable, "ucnv_countAvailable_74", () -> i32);
    icu!(ucnv_getAvailableName, "ucnv_getAvailableName_74", (index: i32) -> *const ::core::ffi::c_char);
    icu!(ucnv_countAliases, "ucnv_countAliases_74", (name: *const ::core::ffi::c_char, status: *mut UErrorCode) -> u16);
    icu!(ucnv_getAlias, "ucnv_getAlias_74", (name: *const ::core::ffi::c_char, index: u16, status: *mut UErrorCode) -> *const ::core::ffi::c_char);
    icu!(ucnv_countStandards, "ucnv_countStandards_74", () -> u16);
    icu!(ucnv_getStandard, "ucnv_getStandard_74", (index: u16, status: *mut UErrorCode) -> *const ::core::ffi::c_char);
    #[link_name = "ucnv_setToUCallBack_74"]
    pub fn ucnv_setToUCallBack(
        cnv: *mut UConverter,
        callback: Option<unsafe extern "C" fn(*const ::core::ffi::c_void, *mut UConverterToUnicodeArgs, *const ::core::ffi::c_char, i32, i32, *mut UErrorCode)>,
        context: *const ::core::ffi::c_void,
        old_callback: *mut ::core::ffi::c_void,
        old_context: *mut ::core::ffi::c_void,
        status: *mut UErrorCode,
    );
    #[link_name = "ucnv_setFromUCallBack_74"]
    pub fn ucnv_setFromUCallBack(
        cnv: *mut UConverter,
        callback: Option<unsafe extern "C" fn(*const ::core::ffi::c_void, *mut UConverterFromUnicodeArgs, *const u16, i32, i32, i32, *mut UErrorCode)>,
        context: *const ::core::ffi::c_void,
        old_callback: *mut ::core::ffi::c_void,
        old_context: *mut ::core::ffi::c_void,
        status: *mut UErrorCode,
    );

    // uchar (u_*)
    icu!(u_hasBinaryProperty, "u_hasBinaryProperty_74", (c: i32, property: i32) -> i8);
    icu!(u_getIntPropertyValue, "u_getIntPropertyValue_74", (c: i32, property: i32) -> i32);
    icu!(u_getIntPropertyMinValue, "u_getIntPropertyMinValue_74", (property: i32) -> i32);
    icu!(u_getIntPropertyMaxValue, "u_getIntPropertyMaxValue_74", (property: i32) -> i32);
    icu!(u_getNumericValue, "u_getNumericValue_74", (c: i32) -> f64);
    icu!(ublock_getCode, "ublock_getCode_74", (c: i32) -> i32);
    icu!(u_charName, "u_charName_74", (code: i32, name_choice: i32, buffer: *mut ::core::ffi::c_char, buffer_length: i32, status: *mut UErrorCode) -> i32);
    icu!(u_charFromName, "u_charFromName_74", (name_choice: i32, name: *const ::core::ffi::c_char, status: *mut UErrorCode) -> i32);
    icu!(u_getPropertyName, "u_getPropertyName_74", (property: i32, name_choice: i32) -> *const ::core::ffi::c_char);
    icu!(u_getPropertyEnum, "u_getPropertyEnum_74", (alias: *const ::core::ffi::c_char) -> i32);
    icu!(u_getPropertyValueName, "u_getPropertyValueName_74", (property: i32, value: i32, name_choice: i32) -> *const ::core::ffi::c_char);
    icu!(u_getPropertyValueEnum, "u_getPropertyValueEnum_74", (property: i32, alias: *const ::core::ffi::c_char) -> i32);
    icu!(u_foldCase, "u_foldCase_74", (c: i32, options: u32) -> i32);
    icu!(u_digit, "u_digit_74", (c: i32, radix: i8) -> i32);
    icu!(u_forDigit, "u_forDigit_74", (digit: i32, radix: i8) -> i32);
    icu!(u_charAge, "u_charAge_74", (c: i32, version: *mut u8));
    icu!(u_getUnicodeVersion, "u_getUnicodeVersion_74", (version: *mut u8));
    icu!(u_getFC_NFKC_Closure, "u_getFC_NFKC_Closure_74", (c: i32, dest: *mut u16, dest_capacity: i32, status: *mut UErrorCode) -> i32);
    icu!(u_enumCharTypes, "u_enumCharTypes_74", (fn_: *mut ::core::ffi::c_void, context: *mut ::core::ffi::c_void));
    icu!(u_isUAlphabetic, "u_isUAlphabetic_74", (c: i32) -> i8);
    icu!(u_isULowercase, "u_isULowercase_74", (c: i32) -> i8);
    icu!(u_isUUppercase, "u_isUUppercase_74", (c: i32) -> i8);
    icu!(u_isUWhiteSpace, "u_isUWhiteSpace_74", (c: i32) -> i8);
    icu!(u_islower, "u_islower_74", (c: i32) -> i8);
    icu!(u_isupper, "u_isupper_74", (c: i32) -> i8);
    icu!(u_istitle, "u_istitle_74", (c: i32) -> i8);
    icu!(u_isdigit, "u_isdigit_74", (c: i32) -> i8);
    icu!(u_isalpha, "u_isalpha_74", (c: i32) -> i8);
    icu!(u_isalnum, "u_isalnum_74", (c: i32) -> i8);
    icu!(u_isxdigit, "u_isxdigit_74", (c: i32) -> i8);
    icu!(u_ispunct, "u_ispunct_74", (c: i32) -> i8);
    icu!(u_isgraph, "u_isgraph_74", (c: i32) -> i8);
    icu!(u_isblank, "u_isblank_74", (c: i32) -> i8);
    icu!(u_isdefined, "u_isdefined_74", (c: i32) -> i8);
    icu!(u_isspace, "u_isspace_74", (c: i32) -> i8);
    icu!(u_isJavaSpaceChar, "u_isJavaSpaceChar_74", (c: i32) -> i8);
    icu!(u_isWhitespace, "u_isWhitespace_74", (c: i32) -> i8);
    icu!(u_iscntrl, "u_iscntrl_74", (c: i32) -> i8);
    icu!(u_isISOControl, "u_isISOControl_74", (c: i32) -> i8);
    icu!(u_isprint, "u_isprint_74", (c: i32) -> i8);
    icu!(u_isbase, "u_isbase_74", (c: i32) -> i8);
    icu!(u_isMirrored, "u_isMirrored_74", (c: i32) -> i8);
    icu!(u_isIDStart, "u_isIDStart_74", (c: i32) -> i8);
    icu!(u_isIDPart, "u_isIDPart_74", (c: i32) -> i8);
    icu!(u_isIDIgnorable, "u_isIDIgnorable_74", (c: i32) -> i8);
    icu!(u_isJavaIDStart, "u_isJavaIDStart_74", (c: i32) -> i8);
    icu!(u_isJavaIDPart, "u_isJavaIDPart_74", (c: i32) -> i8);
    icu!(u_charDirection, "u_charDirection_74", (c: i32) -> i32);
    icu!(u_charType, "u_charType_74", (c: i32) -> i32);
    icu!(u_getCombiningClass, "u_getCombiningClass_74", (c: i32) -> i32);
    icu!(u_charDigitValue, "u_charDigitValue_74", (c: i32) -> i32);
    icu!(u_charMirror, "u_charMirror_74", (c: i32) -> i32);
    icu!(u_tolower, "u_tolower_74", (c: i32) -> i32);
    icu!(u_toupper, "u_toupper_74", (c: i32) -> i32);
    icu!(u_totitle, "u_totitle_74", (c: i32) -> i32);
    icu!(u_getBidiPairedBracket, "u_getBidiPairedBracket_74", (c: i32) -> i32);
    icu!(u_enumCharNames, "u_enumCharNames_74", (start: i32, limit: i32, fn_: *mut ::core::ffi::c_void, context: *mut ::core::ffi::c_void, name_choice: i32, status: *mut UErrorCode));

    // Zend engine bits not yet declared in earlier stages
    pub fn zend_class_implements(
        class_entry: *mut zend_class_entry,
        num_interfaces: ::core::ffi::c_int,
        ...
    );
    pub static mut zend_ce_aggregate: *mut zend_class_entry;
    pub static mut zend_ce_countable: *mut zend_class_entry;
    pub fn zend_create_internal_iterator_zval(return_value: *mut zval, object: *mut zval);
    pub fn zend_illegal_container_offset(
        ce_name: *mut zend_string,
        offset: *mut zval,
        type_: ::core::ffi::c_int,
    );
    pub fn zend_value_error(format: *const ::core::ffi::c_char, ...);
    pub fn zend_parse_arg_str_or_long_slow(
        arg: *mut zval,
        dest_str: *mut *mut zend_string,
        dest_long: *mut i64,
        arg_num: u32,
    ) -> bool;
    pub fn zend_zval_value_name(zv: *mut zval) -> *const ::core::ffi::c_char;
    pub fn zend_call_function(
        fci: *mut zend_fcall_info,
        fcc: *mut zend_fcall_info_cache,
    ) -> i32;
    pub fn zend_release_fcall_info_cache(fcc: *mut zend_fcall_info_cache);
    pub fn add_next_index_long(arg: *mut zval, value: i64) -> i32;
    pub fn add_next_index_string(arg: *mut zval, value: *const ::core::ffi::c_char) -> i32;
    #[link_name = "_zend_new_array"]
    pub fn zend_new_array(size: u32) -> *mut zend_array;
    pub fn zend_string_concat3(
        s1: *const ::core::ffi::c_char,
        len1: usize,
        s2: *const ::core::ffi::c_char,
        len2: usize,
        s3: *const ::core::ffi::c_char,
        len3: usize,
    ) -> *mut zend_string;
    #[link_name = "zend_spprintf"]
    pub fn spprintf(
        buf: *mut *mut ::core::ffi::c_char,
        max_len: usize,
        format: *const ::core::ffi::c_char,
        ...
    ) -> i32;
    pub fn intl_errors_set_code(err: *mut intl_error_layout, code: UErrorCode);
    pub fn zend_error_noreturn(type_: i32, format: *const ::core::ffi::c_char, ...);
}


extern "C" {
    fn _femalloc(size: usize) -> *mut ::core::ffi::c_void;
    fn _safe_femalloc(nmemb: usize, size: usize, offset: usize) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(nmemb: usize, size: usize, offset: usize) -> *mut ::core::ffi::c_void;
}
/// safe_femalloc(nmemb, size, offset, fallible) inline
pub unsafe fn safe_femalloc(
    nmemb: usize,
    size: usize,
    offset: usize,
    fallible: bool,
) -> *mut ::core::ffi::c_void {
    if fallible {
        _safe_femalloc(nmemb, size, offset)
    } else {
        _safe_emalloc(nmemb, size, offset)
    }
}
/// zend_string_falloc(len, persistent=false, fallible) inline
pub unsafe fn zend_string_falloc(
    len: usize,
    _persistent: bool,
    fallible: bool,
) -> *mut zend_string {
    let size = (24 + len + 1 + 7) & !7usize;
    let ret = if fallible {
        _femalloc(size) as *mut zend_string
    } else {
        _emalloc(size) as *mut zend_string
    };
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        return ret;
    }
    *(ret as *mut u32) = 1;
    *((ret as *mut u8).add(4) as *mut u32) = IS_STRING | (1 << 4);
    *((ret as *mut u8).add(8) as *mut u64) = 0;
    zstr_set_len(ret, len);
    ret
}

/// UConverterToUnicodeArgs (unicode/ucnv.h)
#[repr(C)]
pub struct UConverterToUnicodeArgs {
    pub size: u16,
    pub flush: i8,
    pub _pad: [u8; 5],
    pub converter: *mut UConverter,
    pub source: *const ::core::ffi::c_char,
    pub source_limit: *const ::core::ffi::c_char,
    pub target: *mut u16,
    pub target_limit: *const u16,
    pub offsets: *mut i32,
}
#[repr(C)]
pub struct UConverterFromUnicodeArgs {
    pub size: u16,
    pub flush: i8,
    pub _pad: [u8; 5],
    pub converter: *mut UConverter,
    pub source: *const u16,
    pub source_limit: *const u16,
    pub target: *mut ::core::ffi::c_char,
    pub target_limit: *const ::core::ffi::c_char,
    pub offsets: *mut i32,
}

/// zend_fcall_info (64 bytes) / zend_fcall_info_cache (40).
#[repr(C)]
pub struct zend_fcall_info {
    pub size: usize,
    pub function_name: zval,
    pub retval: *mut zval,
    pub params: *mut zval,
    pub object: *mut ::core::ffi::c_void,
    pub param_count: u32,
    pub _pad: u32,
    pub named_params: *mut zend_array,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_fcall_info_cache {
    pub function_handler: *mut ::core::ffi::c_void,
    pub calling_scope: *mut zend_class_entry,
    pub called_scope: *mut zend_class_entry,
    pub object: *mut ::core::ffi::c_void,
    pub closure: *mut ::core::ffi::c_void,
}
pub unsafe fn empty_fci() -> zend_fcall_info {
    zend_fcall_info {
        size: 0,
        function_name: zval { value: zend_value { lval: 0 }, u1: IS_UNDEF, u2: 0 },
        retval: ::core::ptr::null_mut(),
        params: ::core::ptr::null_mut(),
        object: ::core::ptr::null_mut(),
        param_count: 0,
        _pad: 0,
        named_params: ::core::ptr::null_mut(),
    }
}
pub unsafe fn empty_fcc() -> zend_fcall_info_cache {
    zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut(),
        calling_scope: ::core::ptr::null_mut(),
        called_scope: ::core::ptr::null_mut(),
        object: ::core::ptr::null_mut(),
        closure: ::core::ptr::null_mut(),
    }
}

// ---- generic object plumbing ----

pub const fn handlers_box() -> zend_object_handlers {
    zend_object_handlers {
        offset: 0,
        _pad: 0,
        free_obj: None,
        dtor_obj: None,
        clone_obj: None,
        rest: [::core::ptr::null_mut(); 22],
    }
}

/// handlers.read_dimension (rest[3])
pub unsafe fn handler_set_read_dimension(
    handlers: *mut zend_object_handlers,
    f: unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut zval,
        i32,
        *mut zval,
    ) -> *mut zval,
) {
    (*handlers).rest[3] = f as *mut ::core::ffi::c_void;
}
/// handlers.count_elements (rest[15]; rest[14] is cast_object)
pub unsafe fn handler_set_count_elements(
    handlers: *mut zend_object_handlers,
    f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut i64) -> i32,
) {
    (*handlers).rest[15] = f as *mut ::core::ffi::c_void;
}
/// ce->get_iterator @392
pub unsafe fn ce_set_get_iterator(
    ce: *mut zend_class_entry,
    f: unsafe extern "C" fn(
        *mut zend_class_entry,
        *mut zval,
        i32,
    ) -> *mut ::core::ffi::c_void,
) {
    *((ce as *mut u8).add(392)
        as *mut Option<
            unsafe extern "C" fn(*mut zend_class_entry, *mut zval, i32) -> *mut ::core::ffi::c_void,
        >) = Some(f);
}

/// register_internal_class + parent + interfaces.
pub unsafe fn register_subclass(
    name: &[u8],
    methods: *const zend_function_entry,
    parent: *mut zend_class_entry,
    ce_flags: u32,
) -> *mut zend_class_entry {
    let mut ce: zend_class_entry = ::core::mem::zeroed();
    ce.name = interned(name);
    ce.default_object_handlers = &raw const std_object_handlers as *const ::core::ffi::c_void;
    ce.builtin_functions = methods;
    zend_register_internal_class_with_flags(&raw mut ce, parent, ce_flags)
}

pub unsafe fn declare_string_const(ce: *mut zend_class_entry, name: &[u8], value: &[u8]) {
    let s = interned(value);
    let mut const_value = zval {
        value: zend_value { str_0: s },
        u1: IS_STRING,
        u2: 0,
    };
    zend_declare_typed_class_constant(
        ce,
        interned(name),
        &raw mut const_value,
        ZEND_ACC_PUBLIC as ::core::ffi::c_int,
        ::core::ptr::null_mut(),
        zend_type {
            ptr: ::core::ptr::null_mut(),
            type_mask: MAY_BE_STRING,
            _pad: 0,
        },
    );
}
pub unsafe fn declare_double_const(ce: *mut zend_class_entry, name: &[u8], value: f64) {
    let mut const_value = zval {
        value: zend_value { lval: value.to_bits() as i64 },
        u1: IS_DOUBLE,
        u2: 0,
    };
    zend_declare_typed_class_constant(
        ce,
        interned(name),
        &raw mut const_value,
        ZEND_ACC_PUBLIC as ::core::ffi::c_int,
        ::core::ptr::null_mut(),
        zend_type {
            ptr: ::core::ptr::null_mut(),
            type_mask: MAY_BE_DOUBLE,
            _pad: 0,
        },
    );
}

/// INTL_G(use_exceptions)=true, error_level=0 guard for ctors;
/// returns (old_use_exceptions, old_error_level).
pub unsafe fn ctor_exceptions_on() -> (bool, i64) {
    let globals = &raw mut intl_globals as *mut u8;
    let old_use = *(globals.add(56) as *const bool);
    let old_level = *(globals.add(48) as *const i64);
    *(globals.add(56) as *mut bool) = true;
    *(globals.add(48) as *mut i64) = 0;
    (old_use, old_level)
}
pub unsafe fn ctor_exceptions_restore(old: (bool, i64)) {
    let globals = &raw mut intl_globals as *mut u8;
    *(globals.add(56) as *mut bool) = old.0;
    *(globals.add(48) as *mut i64) = old.1;
}

/// Z_PARAM_STR_OR_LONG over a parsed zval (spec "z"): returns
/// Some((str, long)) with str null for the long form; None
/// after throwing the ZPP type error.
pub unsafe fn parse_str_or_long(
    arg: *mut zval,
    arg_num: u32,
) -> Option<(*mut zend_string, i64)> {
    let arg = zval_deref(arg);
    match (*arg).u1 & 0xff {
        IS_STRING => Some(((*arg).value.str_0, 0)),
        IS_LONG => Some((::core::ptr::null_mut(), (*arg).value.lval)),
        _ => {
            let mut dest_str: *mut zend_string = ::core::ptr::null_mut();
            let mut dest_long: i64 = 0;
            if zend_parse_arg_str_or_long_slow(
                arg,
                &raw mut dest_str,
                &raw mut dest_long,
                arg_num,
            ) {
                Some((dest_str, dest_long))
            } else {
                if eg_exception().is_null() {
                    zend_argument_type_error(
                        arg_num,
                        b"must be of type string|int, %s given\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        zend_zval_value_name(arg),
                    );
                }
                None
            }
        }
    }
}

/// intl_check_locale_len failure path (INTL_CHECK_LOCALE_LEN):
/// sets global error; caller returns null/failure.
pub unsafe fn check_locale_len(locale_len: usize) -> bool {
    // intl_check_locale_len in stage2_common only reports.
    if locale_len > 156 {
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        spprintf(
            &raw mut msg,
            0,
            b"Locale string too long, should be no longer than %d characters\0".as_ptr()
                as *const ::core::ffi::c_char,
            156i32,
        );
        intl_error_set(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR, msg);
        _efree(msg as *mut ::core::ffi::c_void);
        return false;
    }
    true
}

/// Locale::createFromName(...).isBogus() measured on oracle:
/// bogus iff the language subtag (up to _/-/@) is at least
/// ULOC_LANG_CAPACITY (12) characters; single-char and
/// unknown languages are not bogus.
pub unsafe fn locale_is_bogus(locale: &[u8]) -> bool {
    let lang_end = locale
        .iter()
        .position(|&c| c == b'_' || c == b'-' || c == b'@')
        .unwrap_or(locale.len());
    lang_end >= 12
}

pub unsafe fn bytes_of(s: *const ::core::ffi::c_char, len: usize) -> Vec<u8> {
    if php_zend_type_core::ptr_is_absent(s.is_null()) {
        return Vec::new();
    }
    ::core::slice::from_raw_parts(s as *const u8, len).to_vec()
}
pub unsafe fn zstr_bytes(s: *mut zend_string) -> Vec<u8> {
    bytes_of(zstr_val(s), zstr_len(s))
}
/// NUL-terminated copy for ICU C-string APIs.
pub fn cstring(bytes: &[u8]) -> Vec<u8> {
    let mut v = bytes.to_vec();
    v.push(0);
    v
}
