// Round 519 stage 2: arginfo for the 34 grapheme/idn/locale
// functions, hand-translated from php_intl_arginfo.h
// (generated from php_intl.stub.php). By-ref params carry
// pass_by_ref << 25 (_ZEND_SEND_MODE_SHIFT).

pub type zend_type = php_zend_layout::ZendTypeV2;
pub type zend_internal_arg_info = php_zend_layout::ZendInternalArgInfoV2<zend_type>;

const MAY_BE_NULL: u32 = 1 << 1;
const MAY_BE_FALSE: u32 = 1 << 2;
const MAY_BE_TRUE: u32 = 1 << 3;
const MAY_BE_LONG: u32 = 1 << 4;
const MAY_BE_STRING: u32 = 1 << 6;
const MAY_BE_ARRAY: u32 = 1 << 7;
const PASS_BY_REF: u32 = 1 << 25;

const fn arg_info(
    name: *const ::core::ffi::c_char,
    type_mask: u32,
    default_value: *const ::core::ffi::c_char,
) -> zend_internal_arg_info {
    zend_internal_arg_info {
        name,
        type_0: zend_type {
            ptr: ::core::ptr::null_mut(),
            type_mask,
            _pad: 0,
        },
        default_value,
    }
}

pub static ARGINFO_GRAPHEME_STRLEN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_GRAPHEME_STRPOS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"haystack\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"needle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"0\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, b"\"\"\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_GRAPHEME_STRIPOS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"haystack\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"needle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"0\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, b"\"\"\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_GRAPHEME_STRRPOS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"haystack\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"needle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"0\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, b"\"\"\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_GRAPHEME_STRRIPOS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"haystack\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"needle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"0\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, b"\"\"\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_GRAPHEME_SUBSTR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"length\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, b"\"\"\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_GRAPHEME_STRSTR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"haystack\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"needle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"beforeNeedle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_TRUE, b"false\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, b"\"\"\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_GRAPHEME_STRISTR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"haystack\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"needle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"beforeNeedle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_TRUE, b"false\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, b"\"\"\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_GRAPHEME_STR_SPLIT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"length\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"1\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_GRAPHEME_LEVENSHTEIN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 7]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"string1\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"string2\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"insertion_cost\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"1\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"replacement_cost\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"1\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"deletion_cost\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"1\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, b"\"\"\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_GRAPHEME_EXTRACT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 6]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"haystack\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"size\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"GRAPHEME_EXTR_COUNT\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"0\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"next\0".as_ptr() as *const ::core::ffi::c_char, 0 | PASS_BY_REF, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_IDN_TO_ASCII: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"domain\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"flags\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IDNA_DEFAULT\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"variant\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"INTL_IDNA_VARIANT_UTS46\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"idna_info\0".as_ptr() as *const ::core::ffi::c_char, 0 | PASS_BY_REF, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_IDN_TO_UTF8: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"domain\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"flags\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IDNA_DEFAULT\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"variant\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"INTL_IDNA_VARIANT_UTS46\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"idna_info\0".as_ptr() as *const ::core::ffi::c_char, 0 | PASS_BY_REF, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_LOCALE_GET_DEFAULT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_SET_DEFAULT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_GET_PRIMARY_LANGUAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_GET_SCRIPT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_GET_REGION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_GET_KEYWORDS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_GET_DISPLAY_SCRIPT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"displayLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_LOCALE_GET_DISPLAY_REGION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"displayLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_LOCALE_GET_DISPLAY_NAME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"displayLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_LOCALE_GET_DISPLAY_LANGUAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"displayLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_LOCALE_GET_DISPLAY_VARIANT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"displayLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_LOCALE_COMPOSE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"subtags\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_PARSE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_GET_ALL_VARIANTS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_FILTER_MATCHES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_TRUE | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"languageTag\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"canonicalize\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_TRUE, b"false\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_LOCALE_CANONICALIZE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_LOOKUP: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"languageTag\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"canonicalize\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_TRUE, b"false\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"defaultLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_LOCALE_ACCEPT_FROM_HTTP: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"header\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_IS_RIGHT_TO_LEFT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_TRUE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_ADD_LIKELY_SUBTAGS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_LOCALE_MINIMIZE_SUBTAGS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
