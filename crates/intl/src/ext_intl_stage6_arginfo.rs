// Round 523 stage 6 arginfo: generated from upstream
// resourcebundle/breakiterator/converter/spoofchecker/
// datepatterngenerator/uchar/php_intl arginfo
// headers (stub-generated), hand-checked against oracle --re.

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage5_common::{MAY_BE_ANY, MAY_BE_STATIC, MAY_BE_VOID};
use crate::ext_intl_stage6_common::MAY_BE_CALLABLE;

pub static mut ARGINFO_CLASS_INTLBREAKITERATOR___CONSTRUCT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_CREATECHARACTERINSTANCE: [zend_internal_arg_info; 2] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_CREATECODEPOINTINSTANCE: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlCodePointBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_CREATELINEINSTANCE: [zend_internal_arg_info; 2] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_CREATESENTENCEINSTANCE: [zend_internal_arg_info; 2] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_CREATETITLEINSTANCE: [zend_internal_arg_info; 2] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_CREATEWORDINSTANCE: [zend_internal_arg_info; 2] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_CURRENT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_FIRST: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_FOLLOWING: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_GETERRORCODE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_GETERRORMESSAGE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_GETITERATOR: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"Iterator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_GETLOCALE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_GETPARTSITERATOR: [zend_internal_arg_info; 2] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlPartsIterator\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, b"IntlPartsIterator::KEY_SEQUENTIAL\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_GETTEXT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_ISBOUNDARY: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_LAST: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_NEXT: [zend_internal_arg_info; 2] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_PRECEDING: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_PREVIOUS: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLBREAKITERATOR_SETTEXT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"text\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_CHARAGE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_CHARDIGITVALUE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_CHARDIRECTION: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_CHARFROMNAME: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"name\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::UNICODE_CHAR_NAME\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCHAR_CHARMIRROR: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_CHARNAME: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::UNICODE_CHAR_NAME\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCHAR_CHARTYPE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_CHR: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_DIGIT: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"base\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"10\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ENUMCHARNAMES: [zend_internal_arg_info; 5] = [
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"start\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"end\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"callback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_CALLABLE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::UNICODE_CHAR_NAME\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ENUMCHARTYPES: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
    arg_info(b"callback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_CALLABLE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_FOLDCASE: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"options\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::FOLD_CASE_DEFAULT\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCHAR_FORDIGIT: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"digit\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"base\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"10\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETBIDIPAIREDBRACKET: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETBLOCKCODE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETCOMBININGCLASS: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETFC_NFKC_CLOSURE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYMAXVALUE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYMINVALUE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYVALUE: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETNUMERICVALUE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETPROPERTYENUM: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"alias\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETPROPERTYNAME: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::LONG_PROPERTY_NAME\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETPROPERTYVALUEENUM: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"name\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETPROPERTYVALUENAME: [zend_internal_arg_info; 4] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlChar::LONG_PROPERTY_NAME\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCHAR_GETUNICODEVERSION: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_HASBINARYPROPERTY: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"property\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISIDIGNORABLE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISIDPART: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISIDSTART: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISISOCONTROL: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISJAVAIDPART: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISJAVAIDSTART: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISJAVASPACECHAR: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISMIRRORED: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISUALPHABETIC: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISULOWERCASE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISUUPPERCASE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISUWHITESPACE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISWHITESPACE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISALNUM: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISALPHA: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISBASE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISBLANK: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISCNTRL: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISDEFINED: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISDIGIT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISGRAPH: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISLOWER: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISPRINT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISPUNCT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISSPACE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISTITLE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISUPPER: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ISXDIGIT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_ORD: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"character\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_TOLOWER: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_TOTITLE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCHAR_TOUPPER: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"codepoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCODEPOINTBREAKITERATOR_GETLASTCODEPOINT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEPATTERNGENERATOR___CONSTRUCT: [zend_internal_arg_info; 2] = [
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLDATEPATTERNGENERATOR_CREATE: [zend_internal_arg_info; 2] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlDatePatternGenerator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLDATEPATTERNGENERATOR_GETBESTPATTERN: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"skeleton\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLPARTSITERATOR_GETBREAKITERATOR: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlBreakIterator\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLPARTSITERATOR_GETRULESTATUS: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR___CONSTRUCT: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"rules\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"compiled\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"false\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETBINARYRULES: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULESTATUS: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULESTATUSVEC: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULES: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_RESOURCEBUNDLE___CONSTRUCT: [zend_internal_arg_info; 4] = [
    arg_info(2usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"fallback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"true\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_RESOURCEBUNDLE_COUNT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_RESOURCEBUNDLE_CREATE: [zend_internal_arg_info; 4] = [
    arg_info_obj(2usize as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"fallback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"true\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_RESOURCEBUNDLE_GET: [zend_internal_arg_info; 3] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_STRING | MAY_BE_LONG | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"index\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"fallback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"true\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_RESOURCEBUNDLE_GETERRORCODE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_RESOURCEBUNDLE_GETERRORMESSAGE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_RESOURCEBUNDLE_GETITERATOR: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"Iterator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_RESOURCEBUNDLE_GETLOCALES: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_SPOOFCHECKER___CONSTRUCT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_SPOOFCHECKER_ARECONFUSABLE: [zend_internal_arg_info; 4] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"string1\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"string2\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"errorCode\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_SPOOFCHECKER_ISSUSPICIOUS: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"errorCode\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_SPOOFCHECKER_SETALLOWEDCHARS: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"patternOptions\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"0\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_SPOOFCHECKER_SETALLOWEDLOCALES: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locales\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_SPOOFCHECKER_SETCHECKS: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
    arg_info(b"checks\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_SPOOFCHECKER_SETRESTRICTIONLEVEL: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
    arg_info(b"level\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER___CONSTRUCT: [zend_internal_arg_info; 3] = [
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"destination_encoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"source_encoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_UCONVERTER_CONVERT: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"str\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"reverse\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"false\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_UCONVERTER_FROMUCALLBACK: [zend_internal_arg_info; 5] = [
    arg_info(4usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG | MAY_BE_ARRAY | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"reason\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"source\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
    arg_info(b"codePoint\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"error\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_GETALIASES: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"name\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_GETAVAILABLE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_GETDESTINATIONENCODING: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_GETDESTINATIONTYPE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_GETERRORCODE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_GETERRORMESSAGE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_GETSOURCEENCODING: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_GETSOURCETYPE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_GETSTANDARDS: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_GETSUBSTCHARS: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_REASONTEXT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
    arg_info(b"reason\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_SETDESTINATIONENCODING: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"encoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_SETSOURCEENCODING: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"encoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_SETSUBSTCHARS: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"chars\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_TOUCALLBACK: [zend_internal_arg_info; 5] = [
    arg_info(4usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG | MAY_BE_ARRAY | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"reason\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"source\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"codeUnits\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"error\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_UCONVERTER_TRANSCODE: [zend_internal_arg_info; 5] = [
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"str\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"toEncoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"fromEncoding\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"options\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_RESOURCEBUNDLE_COUNT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_RESOURCEBUNDLE_CREATE: [zend_internal_arg_info; 4] = [
    arg_info_obj(2usize as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"fallback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"true\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_RESOURCEBUNDLE_GET: [zend_internal_arg_info; 4] = [
    arg_info_obj(2usize as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_STRING | MAY_BE_LONG | MAY_BE_NULL, ::core::ptr::null()),
    arg_info_obj(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"index\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"fallback\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"true\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_RESOURCEBUNDLE_GET_ERROR_CODE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_RESOURCEBUNDLE_GET_ERROR_MESSAGE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info_obj(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, b"ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_RESOURCEBUNDLE_LOCALES: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"bundle\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];

pub static mut CLASS_RESOURCEBUNDLE_METHODS: [zend_function_entry; 9] = [
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_handlers::zim_ResourceBundle___construct), &raw const ARGINFO_CLASS_RESOURCEBUNDLE___CONSTRUCT as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"create\0", Some(crate::ext_intl_stage6_handlers::zif_resourcebundle_create), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_CREATE as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"get\0", Some(crate::ext_intl_stage6_handlers::zim_ResourceBundle_get), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_GET as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"count\0", Some(crate::ext_intl_stage6_handlers::zif_resourcebundle_count), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_COUNT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getLocales\0", Some(crate::ext_intl_stage6_handlers::zif_resourcebundle_locales), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_GETLOCALES as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage6_handlers::zif_resourcebundle_get_error_code), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_GETERRORCODE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage6_handlers::zif_resourcebundle_get_error_message), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_GETERRORMESSAGE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getIterator\0", Some(crate::ext_intl_stage6_handlers::zim_ResourceBundle_getIterator), &raw const ARGINFO_CLASS_RESOURCEBUNDLE_GETITERATOR as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_INTLBREAKITERATOR_METHODS: [zend_function_entry; 23] = [
    method_entry(b"createCharacterInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createCharacterInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATECHARACTERINSTANCE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createCodePointInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createCodePointInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATECODEPOINTINSTANCE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createLineInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createLineInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATELINEINSTANCE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createSentenceInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createSentenceInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATESENTENCEINSTANCE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createTitleInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createTitleInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATETITLEINSTANCE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createWordInstance\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_createWordInstance), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CREATEWORDINSTANCE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator___construct), &raw const ARGINFO_CLASS_INTLBREAKITERATOR___CONSTRUCT as *const zend_internal_arg_info, 0, ZEND_ACC_PRIVATE),
    method_entry(b"current\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_current), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_CURRENT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"first\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_first), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_FIRST as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"following\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_following), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_FOLLOWING as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getErrorCode), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETERRORCODE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getErrorMessage), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETERRORMESSAGE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getLocale\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getLocale), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETLOCALE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getPartsIterator\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getPartsIterator), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETPARTSITERATOR as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getText\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getText), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETTEXT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"isBoundary\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_isBoundary), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_ISBOUNDARY as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"last\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_last), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_LAST as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"next\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_next), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_NEXT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"preceding\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_preceding), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_PRECEDING as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"previous\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_previous), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_PREVIOUS as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"setText\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_setText), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_SETTEXT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getIterator\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlBreakIterator_getIterator), &raw const ARGINFO_CLASS_INTLBREAKITERATOR_GETITERATOR as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_INTLRULEBASEDBREAKITERATOR_METHODS: [zend_function_entry; 6] = [
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlRuleBasedBreakIterator___construct), &raw const ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR___CONSTRUCT as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"getBinaryRules\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlRuleBasedBreakIterator_getBinaryRules), &raw const ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETBINARYRULES as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getRules\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlRuleBasedBreakIterator_getRules), &raw const ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULES as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getRuleStatus\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlRuleBasedBreakIterator_getRuleStatus), &raw const ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULESTATUS as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getRuleStatusVec\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlRuleBasedBreakIterator_getRuleStatusVec), &raw const ARGINFO_CLASS_INTLRULEBASEDBREAKITERATOR_GETRULESTATUSVEC as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_INTLCODEPOINTBREAKITERATOR_METHODS: [zend_function_entry; 2] = [
    method_entry(b"getLastCodePoint\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlCodePointBreakIterator_getLastCodePoint), &raw const ARGINFO_CLASS_INTLCODEPOINTBREAKITERATOR_GETLASTCODEPOINT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_INTLPARTSITERATOR_METHODS: [zend_function_entry; 3] = [
    method_entry(b"getBreakIterator\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlPartsIterator_getBreakIterator), &raw const ARGINFO_CLASS_INTLPARTSITERATOR_GETBREAKITERATOR as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getRuleStatus\0", Some(crate::ext_intl_stage6_breakiterator::zim_IntlPartsIterator_getRuleStatus), &raw const ARGINFO_CLASS_INTLPARTSITERATOR_GETRULESTATUS as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_UCONVERTER_METHODS: [zend_function_entry; 20] = [
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_converter::zim_UConverter___construct), &raw const ARGINFO_CLASS_UCONVERTER___CONSTRUCT as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"convert\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_convert), &raw const ARGINFO_CLASS_UCONVERTER_CONVERT as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"fromUCallback\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_fromUCallback), &raw const ARGINFO_CLASS_UCONVERTER_FROMUCALLBACK as *const zend_internal_arg_info, 4, ZEND_ACC_PUBLIC),
    method_entry(b"getAliases\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getAliases), &raw const ARGINFO_CLASS_UCONVERTER_GETALIASES as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getAvailable\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getAvailable), &raw const ARGINFO_CLASS_UCONVERTER_GETAVAILABLE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getDestinationEncoding\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getDestinationEncoding), &raw const ARGINFO_CLASS_UCONVERTER_GETDESTINATIONENCODING as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getDestinationType\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getDestinationType), &raw const ARGINFO_CLASS_UCONVERTER_GETDESTINATIONTYPE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getErrorCode), &raw const ARGINFO_CLASS_UCONVERTER_GETERRORCODE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getErrorMessage), &raw const ARGINFO_CLASS_UCONVERTER_GETERRORMESSAGE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getSourceEncoding\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getSourceEncoding), &raw const ARGINFO_CLASS_UCONVERTER_GETSOURCEENCODING as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getSourceType\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getSourceType), &raw const ARGINFO_CLASS_UCONVERTER_GETSOURCETYPE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getStandards\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getStandards), &raw const ARGINFO_CLASS_UCONVERTER_GETSTANDARDS as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getSubstChars\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_getSubstChars), &raw const ARGINFO_CLASS_UCONVERTER_GETSUBSTCHARS as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"reasonText\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_reasonText), &raw const ARGINFO_CLASS_UCONVERTER_REASONTEXT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"setDestinationEncoding\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_setDestinationEncoding), &raw const ARGINFO_CLASS_UCONVERTER_SETDESTINATIONENCODING as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setSourceEncoding\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_setSourceEncoding), &raw const ARGINFO_CLASS_UCONVERTER_SETSOURCEENCODING as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setSubstChars\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_setSubstChars), &raw const ARGINFO_CLASS_UCONVERTER_SETSUBSTCHARS as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"toUCallback\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_toUCallback), &raw const ARGINFO_CLASS_UCONVERTER_TOUCALLBACK as *const zend_internal_arg_info, 4, ZEND_ACC_PUBLIC),
    method_entry(b"transcode\0", Some(crate::ext_intl_stage6_converter::zim_UConverter_transcode), &raw const ARGINFO_CLASS_UCONVERTER_TRANSCODE as *const zend_internal_arg_info, 4, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry_end(),
];

pub static mut CLASS_SPOOFCHECKER_METHODS: [zend_function_entry; 8] = [
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker___construct), &raw const ARGINFO_CLASS_SPOOFCHECKER___CONSTRUCT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"isSuspicious\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_isSuspicious), &raw const ARGINFO_CLASS_SPOOFCHECKER_ISSUSPICIOUS as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"areConfusable\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_areConfusable), &raw const ARGINFO_CLASS_SPOOFCHECKER_ARECONFUSABLE as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"setAllowedLocales\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_setAllowedLocales), &raw const ARGINFO_CLASS_SPOOFCHECKER_SETALLOWEDLOCALES as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setChecks\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_setChecks), &raw const ARGINFO_CLASS_SPOOFCHECKER_SETCHECKS as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setRestrictionLevel\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_setRestrictionLevel), &raw const ARGINFO_CLASS_SPOOFCHECKER_SETRESTRICTIONLEVEL as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setAllowedChars\0", Some(crate::ext_intl_stage6_handlers::zim_Spoofchecker_setAllowedChars), &raw const ARGINFO_CLASS_SPOOFCHECKER_SETALLOWEDCHARS as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_INTLDATEPATTERNGENERATOR_METHODS: [zend_function_entry; 4] = [
    method_entry(b"__construct\0", Some(crate::ext_intl_stage6_handlers::zim_IntlDatePatternGenerator___construct), &raw const ARGINFO_CLASS_INTLDATEPATTERNGENERATOR___CONSTRUCT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"create\0", Some(crate::ext_intl_stage6_handlers::zim_IntlDatePatternGenerator_create), &raw const ARGINFO_CLASS_INTLDATEPATTERNGENERATOR_CREATE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getBestPattern\0", Some(crate::ext_intl_stage6_handlers::zim_IntlDatePatternGenerator_getBestPattern), &raw const ARGINFO_CLASS_INTLDATEPATTERNGENERATOR_GETBESTPATTERN as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_INTLCHAR_METHODS: [zend_function_entry; 60] = [
    method_entry(b"hasBinaryProperty\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_hasBinaryProperty), &raw const ARGINFO_CLASS_INTLCHAR_HASBINARYPROPERTY as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charAge\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charAge), &raw const ARGINFO_CLASS_INTLCHAR_CHARAGE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charDigitValue\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charDigitValue), &raw const ARGINFO_CLASS_INTLCHAR_CHARDIGITVALUE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charDirection\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charDirection), &raw const ARGINFO_CLASS_INTLCHAR_CHARDIRECTION as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charFromName\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charFromName), &raw const ARGINFO_CLASS_INTLCHAR_CHARFROMNAME as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charMirror\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charMirror), &raw const ARGINFO_CLASS_INTLCHAR_CHARMIRROR as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charName\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charName), &raw const ARGINFO_CLASS_INTLCHAR_CHARNAME as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"charType\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_charType), &raw const ARGINFO_CLASS_INTLCHAR_CHARTYPE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"chr\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_chr), &raw const ARGINFO_CLASS_INTLCHAR_CHR as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"digit\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_digit), &raw const ARGINFO_CLASS_INTLCHAR_DIGIT as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"enumCharNames\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_enumCharNames), &raw const ARGINFO_CLASS_INTLCHAR_ENUMCHARNAMES as *const zend_internal_arg_info, 4, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"enumCharTypes\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_enumCharTypes), &raw const ARGINFO_CLASS_INTLCHAR_ENUMCHARTYPES as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"foldCase\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_foldCase), &raw const ARGINFO_CLASS_INTLCHAR_FOLDCASE as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"forDigit\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_forDigit), &raw const ARGINFO_CLASS_INTLCHAR_FORDIGIT as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getBidiPairedBracket\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getBidiPairedBracket), &raw const ARGINFO_CLASS_INTLCHAR_GETBIDIPAIREDBRACKET as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getBlockCode\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getBlockCode), &raw const ARGINFO_CLASS_INTLCHAR_GETBLOCKCODE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getCombiningClass\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getCombiningClass), &raw const ARGINFO_CLASS_INTLCHAR_GETCOMBININGCLASS as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getFC_NFKC_Closure\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getFC_NFKC_Closure), &raw const ARGINFO_CLASS_INTLCHAR_GETFC_NFKC_CLOSURE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getIntPropertyMaxValue\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getIntPropertyMaxValue), &raw const ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYMAXVALUE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getIntPropertyMinValue\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getIntPropertyMinValue), &raw const ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYMINVALUE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getIntPropertyValue\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getIntPropertyValue), &raw const ARGINFO_CLASS_INTLCHAR_GETINTPROPERTYVALUE as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getNumericValue\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getNumericValue), &raw const ARGINFO_CLASS_INTLCHAR_GETNUMERICVALUE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getPropertyEnum\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getPropertyEnum), &raw const ARGINFO_CLASS_INTLCHAR_GETPROPERTYENUM as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getPropertyName\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getPropertyName), &raw const ARGINFO_CLASS_INTLCHAR_GETPROPERTYNAME as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getPropertyValueEnum\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getPropertyValueEnum), &raw const ARGINFO_CLASS_INTLCHAR_GETPROPERTYVALUEENUM as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getPropertyValueName\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getPropertyValueName), &raw const ARGINFO_CLASS_INTLCHAR_GETPROPERTYVALUENAME as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getUnicodeVersion\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_getUnicodeVersion), &raw const ARGINFO_CLASS_INTLCHAR_GETUNICODEVERSION as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isalnum\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isalnum), &raw const ARGINFO_CLASS_INTLCHAR_ISALNUM as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isalpha\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isalpha), &raw const ARGINFO_CLASS_INTLCHAR_ISALPHA as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isbase\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isbase), &raw const ARGINFO_CLASS_INTLCHAR_ISBASE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isblank\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isblank), &raw const ARGINFO_CLASS_INTLCHAR_ISBLANK as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"iscntrl\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_iscntrl), &raw const ARGINFO_CLASS_INTLCHAR_ISCNTRL as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isdefined\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isdefined), &raw const ARGINFO_CLASS_INTLCHAR_ISDEFINED as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isdigit\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isdigit), &raw const ARGINFO_CLASS_INTLCHAR_ISDIGIT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isgraph\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isgraph), &raw const ARGINFO_CLASS_INTLCHAR_ISGRAPH as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isIDIgnorable\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isIDIgnorable), &raw const ARGINFO_CLASS_INTLCHAR_ISIDIGNORABLE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isIDPart\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isIDPart), &raw const ARGINFO_CLASS_INTLCHAR_ISIDPART as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isIDStart\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isIDStart), &raw const ARGINFO_CLASS_INTLCHAR_ISIDSTART as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isISOControl\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isISOControl), &raw const ARGINFO_CLASS_INTLCHAR_ISISOCONTROL as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isJavaIDPart\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isJavaIDPart), &raw const ARGINFO_CLASS_INTLCHAR_ISJAVAIDPART as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isJavaIDStart\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isJavaIDStart), &raw const ARGINFO_CLASS_INTLCHAR_ISJAVAIDSTART as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isJavaSpaceChar\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isJavaSpaceChar), &raw const ARGINFO_CLASS_INTLCHAR_ISJAVASPACECHAR as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"islower\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_islower), &raw const ARGINFO_CLASS_INTLCHAR_ISLOWER as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isMirrored\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isMirrored), &raw const ARGINFO_CLASS_INTLCHAR_ISMIRRORED as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isprint\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isprint), &raw const ARGINFO_CLASS_INTLCHAR_ISPRINT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"ispunct\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_ispunct), &raw const ARGINFO_CLASS_INTLCHAR_ISPUNCT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isspace\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isspace), &raw const ARGINFO_CLASS_INTLCHAR_ISSPACE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"istitle\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_istitle), &raw const ARGINFO_CLASS_INTLCHAR_ISTITLE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isUAlphabetic\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isUAlphabetic), &raw const ARGINFO_CLASS_INTLCHAR_ISUALPHABETIC as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isULowercase\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isULowercase), &raw const ARGINFO_CLASS_INTLCHAR_ISULOWERCASE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isupper\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isupper), &raw const ARGINFO_CLASS_INTLCHAR_ISUPPER as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isUUppercase\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isUUppercase), &raw const ARGINFO_CLASS_INTLCHAR_ISUUPPERCASE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isUWhiteSpace\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isUWhiteSpace), &raw const ARGINFO_CLASS_INTLCHAR_ISUWHITESPACE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isWhitespace\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isWhitespace), &raw const ARGINFO_CLASS_INTLCHAR_ISWHITESPACE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"isxdigit\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_isxdigit), &raw const ARGINFO_CLASS_INTLCHAR_ISXDIGIT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"ord\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_ord), &raw const ARGINFO_CLASS_INTLCHAR_ORD as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"tolower\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_tolower), &raw const ARGINFO_CLASS_INTLCHAR_TOLOWER as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"totitle\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_totitle), &raw const ARGINFO_CLASS_INTLCHAR_TOTITLE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"toupper\0", Some(crate::ext_intl_stage6_uchar::zim_IntlChar_toupper), &raw const ARGINFO_CLASS_INTLCHAR_TOUPPER as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry_end(),
];

