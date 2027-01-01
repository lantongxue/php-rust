// Round 523 stage 6 arginfo: generated from upstream
// resourcebundle/breakiterator/converter/spoofchecker/
// datepatterngenerator/uchar/php_intl arginfo
// headers (stub-generated), hand-checked against oracle --re.

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage5_common::{MAY_BE_ANY, MAY_BE_STATIC, MAY_BE_VOID};
use crate::ext_intl_stage6_common::MAY_BE_CALLABLE;

pub static ARGINFO_CLASS_INTLBREAKITERATOR___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_CREATECHARACTERINSTANCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_CREATECODEPOINTINSTANCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlCodePointBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_CREATELINEINSTANCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_CREATESENTENCEINSTANCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_CREATETITLEINSTANCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_CREATEWORDINSTANCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_CURRENT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_FIRST: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_FOLLOWING: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_GETITERATOR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"Iterator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_GETLOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_GETPARTSITERATOR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlPartsIterator\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, b"IntlPartsIterator::KEY_SEQUENTIAL\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_GETTEXT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_ISBOUNDARY: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_LAST: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_NEXT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_PRECEDING: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_PREVIOUS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLBREAKITERATOR_SETTEXT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"text\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_CHARAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_CHARDIGITVALUE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_CHARDIRECTION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_CHARFROMNAME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"name\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::UNICODE_CHAR_NAME\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCHAR_CHARMIRROR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_CHARNAME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::UNICODE_CHAR_NAME\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCHAR_CHARTYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_CHR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_DIGIT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"base\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"10\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCHAR_ENUMCHARNAMES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"start\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"end\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"callback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_CALLABLE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::UNICODE_CHAR_NAME\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCHAR_ENUMCHARTYPES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
    arg_info(b"callback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_CALLABLE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_FOLDCASE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"options\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::FOLD_CASE_DEFAULT\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCHAR_FORDIGIT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"digit\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"base\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"10\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETBIDIPAIREDBRACKET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETBLOCKCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETCOMBININGCLASS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETFC_NFKC_CLOSURE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYMAXVALUE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYMINVALUE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYVALUE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETNUMERICVALUE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETPROPERTYENUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"alias\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETPROPERTYNAME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::LONG_PROPERTY_NAME\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETPROPERTYVALUEENUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"name\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETPROPERTYVALUENAME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::LONG_PROPERTY_NAME\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCHAR_GETUNICODEVERSION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_HASBINARYPROPERTY: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISIDIGNORABLE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISIDPART: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISIDSTART: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISISOCONTROL: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISJAVAIDPART: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISJAVAIDSTART: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISJAVASPACECHAR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISMIRRORED: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISUALPHABETIC: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISULOWERCASE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISUUPPERCASE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISUWHITESPACE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISWHITESPACE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISALNUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISALPHA: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISBASE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISBLANK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISCNTRL: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISDEFINED: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISDIGIT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISGRAPH: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISLOWER: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISPRINT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISPUNCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISSPACE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISTITLE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISUPPER: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ISXDIGIT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_ORD: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"character\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_TOLOWER: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_TOTITLE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCHAR_TOUPPER: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCODEPOINTBREAKITERATOR_GETLASTCODEPOINT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEPATTERNGENERATOR___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLDATEPATTERNGENERATOR_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlDatePatternGenerator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLDATEPATTERNGENERATOR_GETBESTPATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"skeleton\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLPARTSITERATOR_GETBREAKITERATOR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLPARTSITERATOR_GETRULESTATUS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"rules\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"compiled\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"false\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETBINARYRULES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULESTATUS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULESTATUSVEC: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_RESOURCEBUNDLE___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"fallback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"true\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_RESOURCEBUNDLE_COUNT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_RESOURCEBUNDLE_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info_obj(2usize as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"fallback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"true\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_RESOURCEBUNDLE_GET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_STRING | MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"index\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"fallback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"true\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_RESOURCEBUNDLE_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_RESOURCEBUNDLE_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_RESOURCEBUNDLE_GETITERATOR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"Iterator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_RESOURCEBUNDLE_GETLOCALES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_SPOOFCHECKER___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_SPOOFCHECKER_ARECONFUSABLE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"string1\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"string2\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"errorCode\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_SPOOFCHECKER_ISSUSPICIOUS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"errorCode\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_SPOOFCHECKER_SETALLOWEDCHARS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"patternOptions\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"0\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_SPOOFCHECKER_SETALLOWEDLOCALES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locales\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_SPOOFCHECKER_SETCHECKS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
    arg_info(b"checks\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_SPOOFCHECKER_SETRESTRICTIONLEVEL: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
    arg_info(b"level\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"destination_encoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"source_encoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_UCONVERTER_CONVERT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"str\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"reverse\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"false\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_UCONVERTER_FROMUCALLBACK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(4usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG | MAY_BE_ARRAY | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"reason\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"source\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
    arg_info(b"codePoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"error\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_GETALIASES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"name\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_GETAVAILABLE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_GETDESTINATIONENCODING: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_GETDESTINATIONTYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_GETSOURCEENCODING: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_GETSOURCETYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_GETSTANDARDS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_GETSUBSTCHARS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_REASONTEXT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
    arg_info(b"reason\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_SETDESTINATIONENCODING: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"encoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_SETSOURCEENCODING: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"encoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_SETSUBSTCHARS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"chars\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_TOUCALLBACK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(4usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG | MAY_BE_ARRAY | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"reason\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"source\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"codeUnits\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"error\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_UCONVERTER_TRANSCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"str\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"toEncoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"fromEncoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"options\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_RESOURCEBUNDLE_COUNT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_RESOURCEBUNDLE_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info_obj(2usize as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"fallback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"true\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_RESOURCEBUNDLE_GET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info_obj(2usize as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_STRING | MAY_BE_LONG | MAY_BE_NULL, ::core::ptr::null()),
    arg_info_obj(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"index\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"fallback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"true\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_RESOURCEBUNDLE_GET_ERROR_CODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_RESOURCEBUNDLE_GET_ERROR_MESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info_obj(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_RESOURCEBUNDLE_LOCALES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);

pub static CLASS_RESOURCEBUNDLE_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 9]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_handlers::zim_ResourceBundle___construct), &raw const ARGINFO_CLASS_RESOURCEBUNDLE___CONSTRUCT.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"create\0", Some(crate::ext_intl_stage6_handlers::zif_resourcebundle_create), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_CREATE.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"get\0", Some(crate::ext_intl_stage6_handlers::zim_ResourceBundle_get), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_GET.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"count\0", Some(crate::ext_intl_stage6_handlers::zif_resourcebundle_count), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_COUNT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getLocales\0", Some(crate::ext_intl_stage6_handlers::zif_resourcebundle_locales), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_GETLOCALES.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage6_handlers::zif_resourcebundle_get_error_code), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_GETERRORCODE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage6_handlers::zif_resourcebundle_get_error_message), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_GETERRORMESSAGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getIterator\0", Some(crate::ext_intl_stage6_handlers::zim_ResourceBundle_getIterator), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_GETITERATOR.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_INTLBREAKITERATOR_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 23]> = php_zend_helpers::SyncStatic([
    method_entry(b"createCharacterInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createCharacterInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATECHARACTERINSTANCE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createCodePointInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createCodePointInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATECODEPOINTINSTANCE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createLineInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createLineInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATELINEINSTANCE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createSentenceInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createSentenceInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATESENTENCEINSTANCE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createTitleInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createTitleInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATETITLEINSTANCE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createWordInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createWordInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATEWORDINSTANCE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator___construct), &raw const ARGINFO_CLASS_INTLBREAKITERATOR___CONSTRUCT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PRIVATE),
    method_entry(b"current\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_current), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CURRENT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"first\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_first), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_FIRST.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"following\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_following), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_FOLLOWING.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getErrorCode), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETERRORCODE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getErrorMessage), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETERRORMESSAGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getLocale\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getLocale), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETLOCALE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getPartsIterator\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getPartsIterator), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETPARTSITERATOR.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getText\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getText), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETTEXT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"isBoundary\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_isBoundary), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_ISBOUNDARY.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"last\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_last), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_LAST.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"next\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_next), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_NEXT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"preceding\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_preceding), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_PRECEDING.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"previous\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_previous), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_PREVIOUS.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"setText\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_setText), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_SETTEXT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getIterator\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getIterator), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETITERATOR.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_INTLRULEBASEDBREAKITERATOR_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 6]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlRuleBasedBreakIterator___construct), &raw const ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR___CONSTRUCT.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"getBinaryRules\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlRuleBasedBreakIterator_getBinaryRules), &raw const ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETBINARYRULES.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getRules\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlRuleBasedBreakIterator_getRules), &raw const ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULES.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getRuleStatus\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlRuleBasedBreakIterator_getRuleStatus), &raw const ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULESTATUS.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getRuleStatusVec\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlRuleBasedBreakIterator_getRuleStatusVec), &raw const ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULESTATUSVEC.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_INTLCODEPOINTBREAKITERATOR_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 2]> = php_zend_helpers::SyncStatic([
    method_entry(b"getLastCodePoint\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlCodePointBreakIterator_getLastCodePoint), &raw const ARGINFO_CLASS_INTLCODEPOINTBREAKITERATOR_GETLASTCODEPOINT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_INTLPARTSITERATOR_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 3]> = php_zend_helpers::SyncStatic([
    method_entry(b"getBreakIterator\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlPartsIterator_getBreakIterator), &raw const ARGINFO_CLASS_INTLPARTSITERATOR_GETBREAKITERATOR.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getRuleStatus\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlPartsIterator_getRuleStatus), &raw const ARGINFO_CLASS_INTLPARTSITERATOR_GETRULESTATUS.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_UCONVERTER_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 20]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_converter::zim_UConverter___construct), &raw const ARGINFO_CLASS_UCONVERTER___CONSTRUCT.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"convert\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_convert), &raw const ARGINFO_CLASS_UCONVERTER_CONVERT.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"fromUCallback\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_fromUCallback), &raw const ARGINFO_CLASS_UCONVERTER_FROMUCALLBACK.0 as *const zend_internal_arg_info, 4, ZEND_ACC_PUBLIC),
    method_entry(b"getAliases\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getAliases), &raw const ARGINFO_CLASS_UCONVERTER_GETALIASES.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getAvailable\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getAvailable), &raw const ARGINFO_CLASS_UCONVERTER_GETAVAILABLE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getDestinationEncoding\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getDestinationEncoding), &raw const ARGINFO_CLASS_UCONVERTER_GETDESTINATIONENCODING.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getDestinationType\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getDestinationType), &raw const ARGINFO_CLASS_UCONVERTER_GETDESTINATIONTYPE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getErrorCode), &raw const ARGINFO_CLASS_UCONVERTER_GETERRORCODE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getErrorMessage), &raw const ARGINFO_CLASS_UCONVERTER_GETERRORMESSAGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getSourceEncoding\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getSourceEncoding), &raw const ARGINFO_CLASS_UCONVERTER_GETSOURCEENCODING.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getSourceType\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getSourceType), &raw const ARGINFO_CLASS_UCONVERTER_GETSOURCETYPE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getStandards\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getStandards), &raw const ARGINFO_CLASS_UCONVERTER_GETSTANDARDS.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getSubstChars\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getSubstChars), &raw const ARGINFO_CLASS_UCONVERTER_GETSUBSTCHARS.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"reasonText\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_reasonText), &raw const ARGINFO_CLASS_UCONVERTER_REASONTEXT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"setDestinationEncoding\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_setDestinationEncoding), &raw const ARGINFO_CLASS_UCONVERTER_SETDESTINATIONENCODING.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setSourceEncoding\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_setSourceEncoding), &raw const ARGINFO_CLASS_UCONVERTER_SETSOURCEENCODING.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setSubstChars\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_setSubstChars), &raw const ARGINFO_CLASS_UCONVERTER_SETSUBSTCHARS.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"toUCallback\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_toUCallback), &raw const ARGINFO_CLASS_UCONVERTER_TOUCALLBACK.0 as *const zend_internal_arg_info, 4, ZEND_ACC_PUBLIC),
    method_entry(b"transcode\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_transcode), &raw const ARGINFO_CLASS_UCONVERTER_TRANSCODE.0 as *const zend_internal_arg_info, 4, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry_end(),
]);

pub static CLASS_SPOOFCHECKER_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 8]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker___construct), &raw const ARGINFO_CLASS_SPOOFCHECKER___CONSTRUCT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"isSuspicious\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_isSuspicious), &raw const ARGINFO_CLASS_SPOOFCHECKER_ISSUSPICIOUS.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"areConfusable\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_areConfusable), &raw const ARGINFO_CLASS_SPOOFCHECKER_ARECONFUSABLE.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"setAllowedLocales\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_setAllowedLocales), &raw const ARGINFO_CLASS_SPOOFCHECKER_SETALLOWEDLOCALES.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setChecks\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_setChecks), &raw const ARGINFO_CLASS_SPOOFCHECKER_SETCHECKS.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setRestrictionLevel\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_setRestrictionLevel), &raw const ARGINFO_CLASS_SPOOFCHECKER_SETRESTRICTIONLEVEL.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setAllowedChars\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_setAllowedChars), &raw const ARGINFO_CLASS_SPOOFCHECKER_SETALLOWEDCHARS.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_INTLDATEPATTERNGENERATOR_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 4]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_handlers::zim_IntlDatePatternGenerator___construct), &raw const ARGINFO_CLASS_INTLDATEPATTERNGENERATOR___CONSTRUCT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"create\0", Some(crate::ext_intl_stage6_handlers::zim_IntlDatePatternGenerator_create), &raw const ARGINFO_CLASS_INTLDATEPATTERNGENERATOR_CREATE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getBestPattern\0", Some(crate::ext_intl_stage6_handlers::zim_IntlDatePatternGenerator_getBestPattern), &raw const ARGINFO_CLASS_INTLDATEPATTERNGENERATOR_GETBESTPATTERN.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_INTLCHAR_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 60]> = php_zend_helpers::SyncStatic([
    method_entry(b"hasBinaryProperty\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_hasBinaryProperty), &raw const ARGINFO_CLASS_INTLCHAR_HASBINARYPROPERTY.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charAge\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charAge), &raw const ARGINFO_CLASS_INTLCHAR_CHARAGE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charDigitValue\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charDigitValue), &raw const ARGINFO_CLASS_INTLCHAR_CHARDIGITVALUE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charDirection\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charDirection), &raw const ARGINFO_CLASS_INTLCHAR_CHARDIRECTION.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charFromName\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charFromName), &raw const ARGINFO_CLASS_INTLCHAR_CHARFROMNAME.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charMirror\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charMirror), &raw const ARGINFO_CLASS_INTLCHAR_CHARMIRROR.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charName\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charName), &raw const ARGINFO_CLASS_INTLCHAR_CHARNAME.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charType\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charType), &raw const ARGINFO_CLASS_INTLCHAR_CHARTYPE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"chr\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_chr), &raw const ARGINFO_CLASS_INTLCHAR_CHR.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"digit\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_digit), &raw const ARGINFO_CLASS_INTLCHAR_DIGIT.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"enumCharNames\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_enumCharNames), &raw const ARGINFO_CLASS_INTLCHAR_ENUMCHARNAMES.0 as *const zend_internal_arg_info, 4, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"enumCharTypes\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_enumCharTypes), &raw const ARGINFO_CLASS_INTLCHAR_ENUMCHARTYPES.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"foldCase\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_foldCase), &raw const ARGINFO_CLASS_INTLCHAR_FOLDCASE.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"forDigit\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_forDigit), &raw const ARGINFO_CLASS_INTLCHAR_FORDIGIT.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getBidiPairedBracket\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getBidiPairedBracket), &raw const ARGINFO_CLASS_INTLCHAR_GETBIDIPAIREDBRACKET.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getBlockCode\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getBlockCode), &raw const ARGINFO_CLASS_INTLCHAR_GETBLOCKCODE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getCombiningClass\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getCombiningClass), &raw const ARGINFO_CLASS_INTLCHAR_GETCOMBININGCLASS.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getFC_NFKC_Closure\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getFC_NFKC_Closure), &raw const ARGINFO_CLASS_INTLCHAR_GETFC_NFKC_CLOSURE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getIntPropertyMaxValue\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getIntPropertyMaxValue), &raw const ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYMAXVALUE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getIntPropertyMinValue\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getIntPropertyMinValue), &raw const ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYMINVALUE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getIntPropertyValue\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getIntPropertyValue), &raw const ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYVALUE.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getNumericValue\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getNumericValue), &raw const ARGINFO_CLASS_INTLCHAR_GETNUMERICVALUE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getPropertyEnum\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getPropertyEnum), &raw const ARGINFO_CLASS_INTLCHAR_GETPROPERTYENUM.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getPropertyName\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getPropertyName), &raw const ARGINFO_CLASS_INTLCHAR_GETPROPERTYNAME.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getPropertyValueEnum\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getPropertyValueEnum), &raw const ARGINFO_CLASS_INTLCHAR_GETPROPERTYVALUEENUM.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getPropertyValueName\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getPropertyValueName), &raw const ARGINFO_CLASS_INTLCHAR_GETPROPERTYVALUENAME.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getUnicodeVersion\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getUnicodeVersion), &raw const ARGINFO_CLASS_INTLCHAR_GETUNICODEVERSION.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isalnum\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isalnum), &raw const ARGINFO_CLASS_INTLCHAR_ISALNUM.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isalpha\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isalpha), &raw const ARGINFO_CLASS_INTLCHAR_ISALPHA.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isbase\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isbase), &raw const ARGINFO_CLASS_INTLCHAR_ISBASE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isblank\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isblank), &raw const ARGINFO_CLASS_INTLCHAR_ISBLANK.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"iscntrl\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_iscntrl), &raw const ARGINFO_CLASS_INTLCHAR_ISCNTRL.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isdefined\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isdefined), &raw const ARGINFO_CLASS_INTLCHAR_ISDEFINED.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isdigit\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isdigit), &raw const ARGINFO_CLASS_INTLCHAR_ISDIGIT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isgraph\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isgraph), &raw const ARGINFO_CLASS_INTLCHAR_ISGRAPH.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isIDIgnorable\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isIDIgnorable), &raw const ARGINFO_CLASS_INTLCHAR_ISIDIGNORABLE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isIDPart\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isIDPart), &raw const ARGINFO_CLASS_INTLCHAR_ISIDPART.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isIDStart\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isIDStart), &raw const ARGINFO_CLASS_INTLCHAR_ISIDSTART.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isISOControl\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isISOControl), &raw const ARGINFO_CLASS_INTLCHAR_ISISOCONTROL.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isJavaIDPart\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isJavaIDPart), &raw const ARGINFO_CLASS_INTLCHAR_ISJAVAIDPART.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isJavaIDStart\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isJavaIDStart), &raw const ARGINFO_CLASS_INTLCHAR_ISJAVAIDSTART.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isJavaSpaceChar\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isJavaSpaceChar), &raw const ARGINFO_CLASS_INTLCHAR_ISJAVASPACECHAR.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"islower\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_islower), &raw const ARGINFO_CLASS_INTLCHAR_ISLOWER.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isMirrored\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isMirrored), &raw const ARGINFO_CLASS_INTLCHAR_ISMIRRORED.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isprint\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isprint), &raw const ARGINFO_CLASS_INTLCHAR_ISPRINT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"ispunct\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_ispunct), &raw const ARGINFO_CLASS_INTLCHAR_ISPUNCT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isspace\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isspace), &raw const ARGINFO_CLASS_INTLCHAR_ISSPACE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"istitle\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_istitle), &raw const ARGINFO_CLASS_INTLCHAR_ISTITLE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isUAlphabetic\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isUAlphabetic), &raw const ARGINFO_CLASS_INTLCHAR_ISUALPHABETIC.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isULowercase\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isULowercase), &raw const ARGINFO_CLASS_INTLCHAR_ISULOWERCASE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isupper\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isupper), &raw const ARGINFO_CLASS_INTLCHAR_ISUPPER.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isUUppercase\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isUUppercase), &raw const ARGINFO_CLASS_INTLCHAR_ISUUPPERCASE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isUWhiteSpace\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isUWhiteSpace), &raw const ARGINFO_CLASS_INTLCHAR_ISUWHITESPACE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isWhitespace\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isWhitespace), &raw const ARGINFO_CLASS_INTLCHAR_ISWHITESPACE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isxdigit\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isxdigit), &raw const ARGINFO_CLASS_INTLCHAR_ISXDIGIT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"ord\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_ord), &raw const ARGINFO_CLASS_INTLCHAR_ORD.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"tolower\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_tolower), &raw const ARGINFO_CLASS_INTLCHAR_TOLOWER.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"totitle\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_totitle), &raw const ARGINFO_CLASS_INTLCHAR_TOTITLE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"toupper\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_toupper), &raw const ARGINFO_CLASS_INTLCHAR_TOUPPER.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry_end(),
]);

