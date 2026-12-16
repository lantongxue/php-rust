// Round 522 stage 5 arginfo: generated from upstream
// timezone/calendar/dateformat/common/php_intl arginfo
// headers (stub-generated), hand-checked against oracle --re.

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage5_common::{MAY_BE_ANY, MAY_BE_STATIC, MAY_BE_VOID};

pub static mut ARGINFO_CLASS_INTLCALENDAR___CONSTRUCT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_ADD: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_AFTER: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_BEFORE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_CLEAR: [zend_internal_arg_info; 2] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_CREATEINSTANCE: [zend_internal_arg_info; 3] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_EQUALS: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_FIELDDIFFERENCE: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_FROMDATETIME: [zend_internal_arg_info; 3] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, b"DateTime\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GET: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETACTUALMAXIMUM: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETACTUALMINIMUM: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETAVAILABLELOCALES: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETDAYOFWEEKTYPE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETERRORCODE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETERRORMESSAGE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETFIRSTDAYOFWEEK: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETGREATESTMINIMUM: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETKEYWORDVALUESFORLOCALE: [zend_internal_arg_info; 4] = [
    arg_info_obj(3usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"keyword\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"onlyCommon\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETLEASTMAXIMUM: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETLOCALE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETMAXIMUM: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETMINIMALDAYSINFIRSTWEEK: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETMINIMUM: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETNOW: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETREPEATEDWALLTIMEOPTION: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETSKIPPEDWALLTIMEOPTION: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETTIME: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETTIMEZONE: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETTYPE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_GETWEEKENDTRANSITION: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_INDAYLIGHTTIME: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_ISEQUIVALENTTO: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_ISLENIENT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_ISSET: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_ISWEEKEND: [zend_internal_arg_info; 2] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_ROLL: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_SET: [zend_internal_arg_info; 7] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_SETDATE: [zend_internal_arg_info; 4] = [
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_VOID, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_SETDATETIME: [zend_internal_arg_info; 7] = [
    arg_info(5usize as *const ::core::ffi::c_char, MAY_BE_VOID, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_SETFIRSTDAYOFWEEK: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_SETLENIENT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"lenient\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_SETMINIMALDAYSINFIRSTWEEK: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"days\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_SETREPEATEDWALLTIMEOPTION: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"option\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_SETSKIPPEDWALLTIMEOPTION: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"option\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_SETTIME: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_SETTIMEZONE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLCALENDAR_TODATETIME: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"DateTime\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER___CONSTRUCT: [zend_internal_arg_info; 7] = [
    arg_info(1usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"dateType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"timeType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_CREATE: [zend_internal_arg_info; 7] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"dateType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"timeType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_FORMAT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_FORMATOBJECT: [zend_internal_arg_info; 4] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"format\0".as_ptr() as *const ::core::ffi::c_char, 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_GETCALENDAR: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_GETCALENDAROBJECT: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_GETDATETYPE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_GETERRORCODE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_GETERRORMESSAGE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_GETLOCALE: [zend_internal_arg_info; 2] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"ULOC_ACTUAL_LOCALE\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_GETPATTERN: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMETYPE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMEZONE: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMEZONEID: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_ISLENIENT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_LOCALTIME: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_PARSE: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_DOUBLE | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_PARSETOCALENDAR: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_DOUBLE | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_SETCALENDAR: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_SETLENIENT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
    arg_info(b"lenient\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_SETPATTERN: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLDATEFORMATTER_SETTIMEZONE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLGREGORIANCALENDAR___CONSTRUCT: [zend_internal_arg_info; 7] = [
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timezoneOrYear\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"localeOrMonth\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"day\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLGREGORIANCALENDAR_CREATEFROMDATE: [zend_internal_arg_info; 4] = [
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_STATIC, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLGREGORIANCALENDAR_CREATEFROMDATETIME: [zend_internal_arg_info; 7] = [
    arg_info(5usize as *const ::core::ffi::c_char, MAY_BE_STATIC, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLGREGORIANCALENDAR_GETGREGORIANCHANGE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLGREGORIANCALENDAR_ISLEAPYEAR: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLGREGORIANCALENDAR_SETGREGORIANCHANGE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLITERATOR_CURRENT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ANY | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLITERATOR_KEY: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ANY | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLITERATOR_NEXT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLITERATOR_REWIND: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLITERATOR_VALID: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE___CONSTRUCT: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_COUNTEQUIVALENTIDS: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_CREATEDEFAULT: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_CREATEENUMERATION: [zend_internal_arg_info; 2] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"countryOrRawOffset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_CREATETIMEZONE: [zend_internal_arg_info; 2] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_CREATETIMEZONEIDENUMERATION: [zend_internal_arg_info; 4] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"region\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"rawOffset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_FROMDATETIMEZONE: [zend_internal_arg_info; 2] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETCANONICALID: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"isSystemId\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETDSTSAVINGS: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETDISPLAYNAME: [zend_internal_arg_info; 4] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"dst\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"false\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"style\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlTimeZone::DISPLAY_LONG\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETEQUIVALENTID: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETERRORCODE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETERRORMESSAGE: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETGMT: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETID: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETIDFORWINDOWSID: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"region\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETIANAID: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETOFFSET: [zend_internal_arg_info; 5] = [
    arg_info(4usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"local\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info(b"rawOffset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
    arg_info(b"dstOffset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETRAWOFFSET: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETREGION: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETTZDATAVERSION: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETUNKNOWN: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_GETWINDOWSID: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_HASSAMERULES: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_TODATETIMEZONE: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_CLASS_INTLTIMEZONE_USEDAYLIGHTTIME: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_CREATE: [zend_internal_arg_info; 7] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"dateType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"timeType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_DATEFMT_FORMAT: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_FORMAT_OBJECT: [zend_internal_arg_info; 4] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"format\0".as_ptr() as *const ::core::ffi::c_char, 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_DATEFMT_GET_CALENDAR: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_GET_CALENDAR_OBJECT: [zend_internal_arg_info; 2] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_NULL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_GET_DATETYPE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_GET_ERROR_CODE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_GET_ERROR_MESSAGE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_GET_LOCALE: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"ULOC_ACTUAL_LOCALE\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_DATEFMT_GET_PATTERN: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_GET_TIMETYPE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_GET_TIMEZONE: [zend_internal_arg_info; 2] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_GET_TIMEZONE_ID: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_IS_LENIENT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_LOCALTIME: [zend_internal_arg_info; 4] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_DATEFMT_PARSE: [zend_internal_arg_info; 4] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_DOUBLE | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_DATEFMT_SET_CALENDAR: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_SET_LENIENT: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_VOID, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"lenient\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_SET_PATTERN: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_DATEFMT_SET_TIMEZONE: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_ADD: [zend_internal_arg_info; 4] = [
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_AFTER: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_BEFORE: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_CLEAR: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_INTLCAL_CREATE_INSTANCE: [zend_internal_arg_info; 3] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_INTLCAL_EQUALS: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_FIELD_DIFFERENCE: [zend_internal_arg_info; 4] = [
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_FROM_DATE_TIME: [zend_internal_arg_info; 3] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info_obj(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, b"DateTime\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_INTLCAL_GET: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_ACTUAL_MAXIMUM: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_ACTUAL_MINIMUM: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_AVAILABLE_LOCALES: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_DAY_OF_WEEK_TYPE: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_ERROR_CODE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_ERROR_MESSAGE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_FIRST_DAY_OF_WEEK: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_GREATEST_MINIMUM: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_KEYWORD_VALUES_FOR_LOCALE: [zend_internal_arg_info; 4] = [
    arg_info_obj(3usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"keyword\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"onlyCommon\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_LEAST_MAXIMUM: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_LOCALE: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_MAXIMUM: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_MINIMAL_DAYS_IN_FIRST_WEEK: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_MINIMUM: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_NOW: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_REPEATED_WALL_TIME_OPTION: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_SKIPPED_WALL_TIME_OPTION: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_TIME: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_TIME_ZONE: [zend_internal_arg_info; 2] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_TYPE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_GET_WEEKEND_TRANSITION: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_IN_DAYLIGHT_TIME: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_IS_EQUIVALENT_TO: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_IS_LENIENT: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_IS_SET: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_IS_WEEKEND: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_INTLCAL_ROLL: [zend_internal_arg_info; 4] = [
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_SET: [zend_internal_arg_info; 8] = [
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_SET_FIRST_DAY_OF_WEEK: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_SET_LENIENT: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"lenient\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_SET_MINIMAL_DAYS_IN_FIRST_WEEK: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"days\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_SET_REPEATED_WALL_TIME_OPTION: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"option\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_SET_SKIPPED_WALL_TIME_OPTION: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"option\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_SET_TIME: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_SET_TIME_ZONE: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLCAL_TO_DATE_TIME: [zend_internal_arg_info; 2] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"DateTime\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLGREGCAL_CREATE_INSTANCE: [zend_internal_arg_info; 7] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlGregorianCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"timezoneOrYear\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"localeOrMonth\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"day\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLGREGCAL_GET_GREGORIAN_CHANGE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlGregorianCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLGREGCAL_IS_LEAP_YEAR: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlGregorianCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLGREGCAL_SET_GREGORIAN_CHANGE: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlGregorianCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_COUNT_EQUIVALENT_IDS: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_CREATE_DEFAULT: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_CREATE_ENUMERATION: [zend_internal_arg_info; 2] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"countryOrRawOffset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_INTLTZ_CREATE_TIME_ZONE: [zend_internal_arg_info; 2] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_CREATE_TIME_ZONE_ID_ENUMERATION: [zend_internal_arg_info; 4] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"region\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"rawOffset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_INTLTZ_FROM_DATE_TIME_ZONE: [zend_internal_arg_info; 2] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_CANONICAL_ID: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"isSystemId\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_INTLTZ_GET_DISPLAY_NAME: [zend_internal_arg_info; 5] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"dst\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"false\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"style\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlTimeZone::DISPLAY_LONG\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_INTLTZ_GET_DST_SAVINGS: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_EQUIVALENT_ID: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_ERROR_CODE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_ERROR_MESSAGE: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_GMT: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_IANA_ID: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_ID: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_ID_FOR_WINDOWS_ID: [zend_internal_arg_info; 3] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"region\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
];
pub static mut ARGINFO_INTLTZ_GET_OFFSET: [zend_internal_arg_info; 6] = [
    arg_info(5usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"local\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info(b"rawOffset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
    arg_info(b"dstOffset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_RAW_OFFSET: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_REGION: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_TZ_DATA_VERSION: [zend_internal_arg_info; 1] = [
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_UNKNOWN: [zend_internal_arg_info; 1] = [
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_GET_WINDOWS_ID: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_HAS_SAME_RULES: [zend_internal_arg_info; 3] = [
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_TO_DATE_TIME_ZONE: [zend_internal_arg_info; 2] = [
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];
pub static mut ARGINFO_INTLTZ_USE_DAYLIGHT_TIME: [zend_internal_arg_info; 2] = [
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
];

pub static mut CLASS_INTLTIMEZONE_METHODS: [zend_function_entry; 27] = [
    method_entry(b"__construct\0", Some(crate::ext_intl_stage5_handlers::zim_IntlTimeZone___construct), &raw const ARGINFO_CLASS_INTLTIMEZONE___CONSTRUCT as *const zend_internal_arg_info, 0, ZEND_ACC_PRIVATE),
    method_entry(b"countEquivalentIDs\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_count_equivalent_ids), &raw const ARGINFO_CLASS_INTLTIMEZONE_COUNTEQUIVALENTIDS as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createDefault\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_create_default), &raw const ARGINFO_CLASS_INTLTIMEZONE_CREATEDEFAULT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createEnumeration\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_create_enumeration), &raw const ARGINFO_CLASS_INTLTIMEZONE_CREATEENUMERATION as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createTimeZone\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_create_time_zone), &raw const ARGINFO_CLASS_INTLTIMEZONE_CREATETIMEZONE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createTimeZoneIDEnumeration\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_create_time_zone_id_enumeration), &raw const ARGINFO_CLASS_INTLTIMEZONE_CREATETIMEZONEIDENUMERATION as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"fromDateTimeZone\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_from_date_time_zone), &raw const ARGINFO_CLASS_INTLTIMEZONE_FROMDATETIMEZONE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getCanonicalID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_canonical_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETCANONICALID as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getDisplayName\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_display_name), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETDISPLAYNAME as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"getDSTSavings\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_dst_savings), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETDSTSAVINGS as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getEquivalentID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_equivalent_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETEQUIVALENTID as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_error_code), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETERRORCODE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_error_message), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETERRORMESSAGE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getGMT\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_gmt), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETGMT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getIanaID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_iana_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETIANAID as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETID as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getOffset\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_offset), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETOFFSET as *const zend_internal_arg_info, 4, ZEND_ACC_PUBLIC),
    method_entry(b"getRawOffset\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_raw_offset), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETRAWOFFSET as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getRegion\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_region), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETREGION as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getTZDataVersion\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_tz_data_version), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETTZDATAVERSION as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getUnknown\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_unknown), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETUNKNOWN as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getWindowsID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_windows_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETWINDOWSID as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getIDForWindowsID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_id_for_windows_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETIDFORWINDOWSID as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"hasSameRules\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_has_same_rules), &raw const ARGINFO_CLASS_INTLTIMEZONE_HASSAMERULES as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"toDateTimeZone\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_to_date_time_zone), &raw const ARGINFO_CLASS_INTLTIMEZONE_TODATETIMEZONE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"useDaylightTime\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_use_daylight_time), &raw const ARGINFO_CLASS_INTLTIMEZONE_USEDAYLIGHTTIME as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_INTLCALENDAR_METHODS: [zend_function_entry; 49] = [
    method_entry(b"__construct\0", Some(crate::ext_intl_stage5_handlers::zim_IntlCalendar___construct), &raw const ARGINFO_CLASS_INTLCALENDAR___CONSTRUCT as *const zend_internal_arg_info, 0, ZEND_ACC_PRIVATE),
    method_entry(b"createInstance\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_create_instance), &raw const ARGINFO_CLASS_INTLCALENDAR_CREATEINSTANCE as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"equals\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_equals), &raw const ARGINFO_CLASS_INTLCALENDAR_EQUALS as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"fieldDifference\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_field_difference), &raw const ARGINFO_CLASS_INTLCALENDAR_FIELDDIFFERENCE as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"add\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_add), &raw const ARGINFO_CLASS_INTLCALENDAR_ADD as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"after\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_after), &raw const ARGINFO_CLASS_INTLCALENDAR_AFTER as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"before\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_before), &raw const ARGINFO_CLASS_INTLCALENDAR_BEFORE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"clear\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_clear), &raw const ARGINFO_CLASS_INTLCALENDAR_CLEAR as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"fromDateTime\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_from_date_time), &raw const ARGINFO_CLASS_INTLCALENDAR_FROMDATETIME as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"get\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get), &raw const ARGINFO_CLASS_INTLCALENDAR_GET as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getActualMaximum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_actual_maximum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETACTUALMAXIMUM as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getActualMinimum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_actual_minimum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETACTUALMINIMUM as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getAvailableLocales\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_available_locales), &raw const ARGINFO_CLASS_INTLCALENDAR_GETAVAILABLELOCALES as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getDayOfWeekType\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_day_of_week_type), &raw const ARGINFO_CLASS_INTLCALENDAR_GETDAYOFWEEKTYPE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_error_code), &raw const ARGINFO_CLASS_INTLCALENDAR_GETERRORCODE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_error_message), &raw const ARGINFO_CLASS_INTLCALENDAR_GETERRORMESSAGE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getFirstDayOfWeek\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_first_day_of_week), &raw const ARGINFO_CLASS_INTLCALENDAR_GETFIRSTDAYOFWEEK as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getGreatestMinimum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_greatest_minimum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETGREATESTMINIMUM as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getKeywordValuesForLocale\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_keyword_values_for_locale), &raw const ARGINFO_CLASS_INTLCALENDAR_GETKEYWORDVALUESFORLOCALE as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getLeastMaximum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_least_maximum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETLEASTMAXIMUM as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getLocale\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_locale), &raw const ARGINFO_CLASS_INTLCALENDAR_GETLOCALE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getMaximum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_maximum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETMAXIMUM as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getMinimalDaysInFirstWeek\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_minimal_days_in_first_week), &raw const ARGINFO_CLASS_INTLCALENDAR_GETMINIMALDAYSINFIRSTWEEK as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"setMinimalDaysInFirstWeek\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_minimal_days_in_first_week), &raw const ARGINFO_CLASS_INTLCALENDAR_SETMINIMALDAYSINFIRSTWEEK as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getMinimum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_minimum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETMINIMUM as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getNow\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_now), &raw const ARGINFO_CLASS_INTLCALENDAR_GETNOW as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getRepeatedWallTimeOption\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_repeated_wall_time_option), &raw const ARGINFO_CLASS_INTLCALENDAR_GETREPEATEDWALLTIMEOPTION as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getSkippedWallTimeOption\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_skipped_wall_time_option), &raw const ARGINFO_CLASS_INTLCALENDAR_GETSKIPPEDWALLTIMEOPTION as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getTime\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_time), &raw const ARGINFO_CLASS_INTLCALENDAR_GETTIME as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getTimeZone\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_time_zone), &raw const ARGINFO_CLASS_INTLCALENDAR_GETTIMEZONE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getType\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_type), &raw const ARGINFO_CLASS_INTLCALENDAR_GETTYPE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getWeekendTransition\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_weekend_transition), &raw const ARGINFO_CLASS_INTLCALENDAR_GETWEEKENDTRANSITION as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"inDaylightTime\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_in_daylight_time), &raw const ARGINFO_CLASS_INTLCALENDAR_INDAYLIGHTTIME as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"isEquivalentTo\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_is_equivalent_to), &raw const ARGINFO_CLASS_INTLCALENDAR_ISEQUIVALENTTO as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"isLenient\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_is_lenient), &raw const ARGINFO_CLASS_INTLCALENDAR_ISLENIENT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"isWeekend\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_is_weekend), &raw const ARGINFO_CLASS_INTLCALENDAR_ISWEEKEND as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"roll\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_roll), &raw const ARGINFO_CLASS_INTLCALENDAR_ROLL as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"isSet\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_is_set), &raw const ARGINFO_CLASS_INTLCALENDAR_ISSET as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"set\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set), &raw const ARGINFO_CLASS_INTLCALENDAR_SET as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC),
    method_entry(b"setDate\0", Some(crate::ext_intl_stage5_handlers::zim_IntlCalendar_setDate), &raw const ARGINFO_CLASS_INTLCALENDAR_SETDATE as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"setDateTime\0", Some(crate::ext_intl_stage5_handlers::zim_IntlCalendar_setDateTime), &raw const ARGINFO_CLASS_INTLCALENDAR_SETDATETIME as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC),
    method_entry(b"setFirstDayOfWeek\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_first_day_of_week), &raw const ARGINFO_CLASS_INTLCALENDAR_SETFIRSTDAYOFWEEK as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setLenient\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_lenient), &raw const ARGINFO_CLASS_INTLCALENDAR_SETLENIENT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setRepeatedWallTimeOption\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_repeated_wall_time_option), &raw const ARGINFO_CLASS_INTLCALENDAR_SETREPEATEDWALLTIMEOPTION as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setSkippedWallTimeOption\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_skipped_wall_time_option), &raw const ARGINFO_CLASS_INTLCALENDAR_SETSKIPPEDWALLTIMEOPTION as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setTime\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_time), &raw const ARGINFO_CLASS_INTLCALENDAR_SETTIME as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setTimeZone\0", Some(crate::ext_intl_stage5_handlers::zim_IntlCalendar_setTimeZone), &raw const ARGINFO_CLASS_INTLCALENDAR_SETTIMEZONE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"toDateTime\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_to_date_time), &raw const ARGINFO_CLASS_INTLCALENDAR_TODATETIME as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_INTLGREGORIANCALENDAR_METHODS: [zend_function_entry; 7] = [
    method_entry(b"createFromDate\0", Some(crate::ext_intl_stage5_handlers::zim_IntlGregorianCalendar_createFromDate), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR_CREATEFROMDATE as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createFromDateTime\0", Some(crate::ext_intl_stage5_handlers::zim_IntlGregorianCalendar_createFromDateTime), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR_CREATEFROMDATETIME as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"__construct\0", Some(crate::ext_intl_stage5_handlers::zim_IntlGregorianCalendar___construct), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR___CONSTRUCT as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC),
    method_entry(b"setGregorianChange\0", Some(crate::ext_intl_stage5_handlers::zif_intlgregcal_set_gregorian_change), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR_SETGREGORIANCHANGE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getGregorianChange\0", Some(crate::ext_intl_stage5_handlers::zif_intlgregcal_get_gregorian_change), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR_GETGREGORIANCHANGE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"isLeapYear\0", Some(crate::ext_intl_stage5_handlers::zif_intlgregcal_is_leap_year), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR_ISLEAPYEAR as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_INTLDATEFORMATTER_METHODS: [zend_function_entry; 23] = [
    method_entry(b"__construct\0", Some(crate::ext_intl_stage5_handlers::zim_IntlDateFormatter___construct), &raw const ARGINFO_CLASS_INTLDATEFORMATTER___CONSTRUCT as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC),
    method_entry(b"create\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_create), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_CREATE as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getDateType\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_datetype), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETDATETYPE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getTimeType\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_timetype), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMETYPE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getCalendar\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_calendar), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETCALENDAR as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"setCalendar\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_set_calendar), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_SETCALENDAR as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getTimeZoneId\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_timezone_id), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMEZONEID as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getCalendarObject\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_calendar_object), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETCALENDAROBJECT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getTimeZone\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_timezone), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMEZONE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"setTimeZone\0", Some(crate::ext_intl_stage5_handlers::zim_IntlDateFormatter_setTimeZone), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_SETTIMEZONE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setPattern\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_set_pattern), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_SETPATTERN as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getPattern\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_pattern), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETPATTERN as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getLocale\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_locale), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETLOCALE as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setLenient\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_set_lenient), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_SETLENIENT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"isLenient\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_is_lenient), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_ISLENIENT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"format\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_format), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_FORMAT as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"formatObject\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_format_object), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_FORMATOBJECT as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"parse\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_parse), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_PARSE as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"parseToCalendar\0", Some(crate::ext_intl_stage5_handlers::zim_IntlDateFormatter_parseToCalendar), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_PARSETOCALENDAR as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"localtime\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_localtime), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_LOCALTIME as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_error_code), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETERRORCODE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_error_message), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETERRORMESSAGE as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

pub static mut CLASS_INTLITERATOR_METHODS: [zend_function_entry; 6] = [
    method_entry(b"current\0", Some(crate::ext_intl_stage5_handlers::zim_IntlIterator_current), &raw const ARGINFO_CLASS_INTLITERATOR_CURRENT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"key\0", Some(crate::ext_intl_stage5_handlers::zim_IntlIterator_key), &raw const ARGINFO_CLASS_INTLITERATOR_KEY as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"next\0", Some(crate::ext_intl_stage5_handlers::zim_IntlIterator_next), &raw const ARGINFO_CLASS_INTLITERATOR_NEXT as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"rewind\0", Some(crate::ext_intl_stage5_handlers::zim_IntlIterator_rewind), &raw const ARGINFO_CLASS_INTLITERATOR_REWIND as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"valid\0", Some(crate::ext_intl_stage5_handlers::zim_IntlIterator_valid), &raw const ARGINFO_CLASS_INTLITERATOR_VALID as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

