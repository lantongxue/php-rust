// Round 522 stage 5 arginfo: generated from upstream
// timezone/calendar/dateformat/common/php_intl arginfo
// headers (stub-generated), hand-checked against oracle --re.

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage5_common::{MAY_BE_ANY, MAY_BE_STATIC, MAY_BE_VOID};

pub static ARGINFO_CLASS_INTLCALENDAR___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_ADD: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_AFTER: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_BEFORE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_CLEAR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_CREATEINSTANCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_EQUALS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_FIELDDIFFERENCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_FROMDATETIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, b"DateTime\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETACTUALMAXIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETACTUALMINIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETAVAILABLELOCALES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETDAYOFWEEKTYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETFIRSTDAYOFWEEK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETGREATESTMINIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETKEYWORDVALUESFORLOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info_obj(3usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"keyword\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"onlyCommon\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETLEASTMAXIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETLOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETMAXIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETMINIMALDAYSINFIRSTWEEK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETMINIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETNOW: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETREPEATEDWALLTIMEOPTION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETSKIPPEDWALLTIMEOPTION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETTIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETTIMEZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETTYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_GETWEEKENDTRANSITION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_INDAYLIGHTTIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_ISEQUIVALENTTO: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_ISLENIENT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_ISSET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_ISWEEKEND: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_ROLL: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_SET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 7]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_SETDATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_VOID, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_SETDATETIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 7]> = php_zend_helpers::SyncStatic([
    arg_info(5usize as *const ::core::ffi::c_char, MAY_BE_VOID, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_SETFIRSTDAYOFWEEK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_SETLENIENT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"lenient\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_SETMINIMALDAYSINFIRSTWEEK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"days\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_SETREPEATEDWALLTIMEOPTION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"option\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_SETSKIPPEDWALLTIMEOPTION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"option\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_SETTIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_SETTIMEZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLCALENDAR_TODATETIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"DateTime\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 7]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"dateType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"timeType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 7]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"dateType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"timeType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_FORMAT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_FORMATOBJECT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"format\0".as_ptr() as *const ::core::ffi::c_char, 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_GETCALENDAR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_GETCALENDAROBJECT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_GETDATETYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_GETLOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"ULOC_ACTUAL_LOCALE\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_GETPATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMETYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMEZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMEZONEID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_ISLENIENT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_LOCALTIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_PARSE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_DOUBLE | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_PARSETOCALENDAR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_DOUBLE | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_SETCALENDAR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_SETLENIENT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
    arg_info(b"lenient\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_SETPATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLDATEFORMATTER_SETTIMEZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLGREGORIANCALENDAR___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 7]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timezoneOrYear\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"localeOrMonth\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"day\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLGREGORIANCALENDAR_CREATEFROMDATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_STATIC, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLGREGORIANCALENDAR_CREATEFROMDATETIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 7]> = php_zend_helpers::SyncStatic([
    arg_info(5usize as *const ::core::ffi::c_char, MAY_BE_STATIC, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLGREGORIANCALENDAR_GETGREGORIANCHANGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLGREGORIANCALENDAR_ISLEAPYEAR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLGREGORIANCALENDAR_SETGREGORIANCHANGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLITERATOR_CURRENT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ANY | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLITERATOR_KEY: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ANY | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLITERATOR_NEXT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLITERATOR_REWIND: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_VOID | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLITERATOR_VALID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_COUNTEQUIVALENTIDS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_CREATEDEFAULT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_CREATEENUMERATION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"countryOrRawOffset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_CREATETIMEZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_CREATETIMEZONEIDENUMERATION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"region\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"rawOffset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_FROMDATETIMEZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETCANONICALID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"isSystemId\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETDSTSAVINGS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETDISPLAYNAME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"dst\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"false\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"style\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlTimeZone::DISPLAY_LONG\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETEQUIVALENTID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETGMT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETIDFORWINDOWSID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"region\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETIANAID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETOFFSET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(4usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"local\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info(b"rawOffset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
    arg_info(b"dstOffset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETRAWOFFSET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETREGION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETTZDATAVERSION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETUNKNOWN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0 | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_GETWINDOWSID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_HASSAMERULES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_TODATETIMEZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLTIMEZONE_USEDAYLIGHTTIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 7]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"dateType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"timeType\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlDateFormatter::FULL\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_DATEFMT_FORMAT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_FORMAT_OBJECT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"format\0".as_ptr() as *const ::core::ffi::c_char, 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_DATEFMT_GET_CALENDAR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_GET_CALENDAR_OBJECT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_NULL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_GET_DATETYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_GET_ERROR_CODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_GET_ERROR_MESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_GET_LOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"ULOC_ACTUAL_LOCALE\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_DATEFMT_GET_PATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_GET_TIMETYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_GET_TIMEZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_GET_TIMEZONE_ID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_IS_LENIENT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_LOCALTIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_DATEFMT_PARSE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_DOUBLE | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_DATEFMT_SET_CALENDAR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_SET_LENIENT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_VOID, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"lenient\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_SET_PATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_DATEFMT_SET_TIMEZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_ADD: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_AFTER: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_BEFORE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_CLEAR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_INTLCAL_CREATE_INSTANCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_INTLCAL_EQUALS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_FIELD_DIFFERENCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_FROM_DATE_TIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info_obj(b"datetime\0".as_ptr() as *const ::core::ffi::c_char, b"DateTime\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_INTLCAL_GET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_ACTUAL_MAXIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_ACTUAL_MINIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_AVAILABLE_LOCALES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_DAY_OF_WEEK_TYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_ERROR_CODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_ERROR_MESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_FIRST_DAY_OF_WEEK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_GREATEST_MINIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_KEYWORD_VALUES_FOR_LOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info_obj(3usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"keyword\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"onlyCommon\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_LEAST_MAXIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_LOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_MAXIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_MINIMAL_DAYS_IN_FIRST_WEEK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_MINIMUM: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_NOW: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_REPEATED_WALL_TIME_OPTION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_SKIPPED_WALL_TIME_OPTION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_TIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_TIME_ZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_TYPE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_GET_WEEKEND_TRANSITION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_IN_DAYLIGHT_TIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_IS_EQUIVALENT_TO: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_IS_LENIENT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_IS_SET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_IS_WEEKEND: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_INTLCAL_ROLL: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"field\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_SET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 8]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"month\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"dayOfMonth\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_SET_FIRST_DAY_OF_WEEK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"dayOfWeek\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_SET_LENIENT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"lenient\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_SET_MINIMAL_DAYS_IN_FIRST_WEEK: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"days\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_SET_REPEATED_WALL_TIME_OPTION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"option\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_SET_SKIPPED_WALL_TIME_OPTION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"option\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_SET_TIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_SET_TIME_ZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone|DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, ::core::ptr::null()),
]);
pub static ARGINFO_INTLCAL_TO_DATE_TIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"DateTime\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLGREGCAL_CREATE_INSTANCE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 7]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlGregorianCalendar\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"timezoneOrYear\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"localeOrMonth\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"day\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"hour\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"minute\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"second\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLGREGCAL_GET_GREGORIAN_CHANGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlGregorianCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLGREGCAL_IS_LEAP_YEAR: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlGregorianCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"year\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLGREGCAL_SET_GREGORIAN_CHANGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"calendar\0".as_ptr() as *const ::core::ffi::c_char, b"IntlGregorianCalendar\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_COUNT_EQUIVALENT_IDS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_CREATE_DEFAULT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_CREATE_ENUMERATION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"countryOrRawOffset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_INTLTZ_CREATE_TIME_ZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_CREATE_TIME_ZONE_ID_ENUMERATION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlIterator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"region\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"rawOffset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_INTLTZ_FROM_DATE_TIME_ZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_CANONICAL_ID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"isSystemId\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_INTLTZ_GET_DISPLAY_NAME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"dst\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, b"false\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"style\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlTimeZone::DISPLAY_LONG\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_INTLTZ_GET_DST_SAVINGS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_EQUIVALENT_ID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_ERROR_CODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_ERROR_MESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_GMT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_IANA_ID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_ID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_ID_FOR_WINDOWS_ID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"region\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_INTLTZ_GET_OFFSET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 6]> = php_zend_helpers::SyncStatic([
    arg_info(5usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"timestamp\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"local\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info(b"rawOffset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
    arg_info(b"dstOffset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF | 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_RAW_OFFSET: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_REGION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_TZ_DATA_VERSION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_UNKNOWN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info_obj(0usize as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_GET_WINDOWS_ID: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"timezoneId\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_HAS_SAME_RULES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info_obj(b"other\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_TO_DATE_TIME_ZONE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"DateTimeZone\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_INTLTZ_USE_DAYLIGHT_TIME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"timezone\0".as_ptr() as *const ::core::ffi::c_char, b"IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);

pub static CLASS_INTLTIMEZONE_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 27]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(crate::ext_intl_stage5_handlers::zim_IntlTimeZone___construct), &raw const ARGINFO_CLASS_INTLTIMEZONE___CONSTRUCT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PRIVATE),
    method_entry(b"countEquivalentIDs\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_count_equivalent_ids), &raw const ARGINFO_CLASS_INTLTIMEZONE_COUNTEQUIVALENTIDS.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createDefault\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_create_default), &raw const ARGINFO_CLASS_INTLTIMEZONE_CREATEDEFAULT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createEnumeration\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_create_enumeration), &raw const ARGINFO_CLASS_INTLTIMEZONE_CREATEENUMERATION.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createTimeZone\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_create_time_zone), &raw const ARGINFO_CLASS_INTLTIMEZONE_CREATETIMEZONE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createTimeZoneIDEnumeration\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_create_time_zone_id_enumeration), &raw const ARGINFO_CLASS_INTLTIMEZONE_CREATETIMEZONEIDENUMERATION.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"fromDateTimeZone\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_from_date_time_zone), &raw const ARGINFO_CLASS_INTLTIMEZONE_FROMDATETIMEZONE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getCanonicalID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_canonical_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETCANONICALID.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getDisplayName\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_display_name), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETDISPLAYNAME.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"getDSTSavings\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_dst_savings), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETDSTSAVINGS.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getEquivalentID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_equivalent_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETEQUIVALENTID.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_error_code), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETERRORCODE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_error_message), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETERRORMESSAGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getGMT\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_gmt), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETGMT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getIanaID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_iana_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETIANAID.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETID.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getOffset\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_offset), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETOFFSET.0 as *const zend_internal_arg_info, 4, ZEND_ACC_PUBLIC),
    method_entry(b"getRawOffset\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_raw_offset), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETRAWOFFSET.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getRegion\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_region), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETREGION.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getTZDataVersion\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_tz_data_version), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETTZDATAVERSION.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getUnknown\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_unknown), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETUNKNOWN.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getWindowsID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_windows_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETWINDOWSID.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getIDForWindowsID\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_get_id_for_windows_id), &raw const ARGINFO_CLASS_INTLTIMEZONE_GETIDFORWINDOWSID.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"hasSameRules\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_has_same_rules), &raw const ARGINFO_CLASS_INTLTIMEZONE_HASSAMERULES.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"toDateTimeZone\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_to_date_time_zone), &raw const ARGINFO_CLASS_INTLTIMEZONE_TODATETIMEZONE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"useDaylightTime\0", Some(crate::ext_intl_stage5_handlers::zif_intltz_use_daylight_time), &raw const ARGINFO_CLASS_INTLTIMEZONE_USEDAYLIGHTTIME.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_INTLCALENDAR_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 49]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(crate::ext_intl_stage5_handlers::zim_IntlCalendar___construct), &raw const ARGINFO_CLASS_INTLCALENDAR___CONSTRUCT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PRIVATE),
    method_entry(b"createInstance\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_create_instance), &raw const ARGINFO_CLASS_INTLCALENDAR_CREATEINSTANCE.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"equals\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_equals), &raw const ARGINFO_CLASS_INTLCALENDAR_EQUALS.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"fieldDifference\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_field_difference), &raw const ARGINFO_CLASS_INTLCALENDAR_FIELDDIFFERENCE.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"add\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_add), &raw const ARGINFO_CLASS_INTLCALENDAR_ADD.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"after\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_after), &raw const ARGINFO_CLASS_INTLCALENDAR_AFTER.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"before\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_before), &raw const ARGINFO_CLASS_INTLCALENDAR_BEFORE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"clear\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_clear), &raw const ARGINFO_CLASS_INTLCALENDAR_CLEAR.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"fromDateTime\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_from_date_time), &raw const ARGINFO_CLASS_INTLCALENDAR_FROMDATETIME.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"get\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get), &raw const ARGINFO_CLASS_INTLCALENDAR_GET.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getActualMaximum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_actual_maximum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETACTUALMAXIMUM.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getActualMinimum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_actual_minimum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETACTUALMINIMUM.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getAvailableLocales\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_available_locales), &raw const ARGINFO_CLASS_INTLCALENDAR_GETAVAILABLELOCALES.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getDayOfWeekType\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_day_of_week_type), &raw const ARGINFO_CLASS_INTLCALENDAR_GETDAYOFWEEKTYPE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_error_code), &raw const ARGINFO_CLASS_INTLCALENDAR_GETERRORCODE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_error_message), &raw const ARGINFO_CLASS_INTLCALENDAR_GETERRORMESSAGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getFirstDayOfWeek\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_first_day_of_week), &raw const ARGINFO_CLASS_INTLCALENDAR_GETFIRSTDAYOFWEEK.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getGreatestMinimum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_greatest_minimum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETGREATESTMINIMUM.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getKeywordValuesForLocale\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_keyword_values_for_locale), &raw const ARGINFO_CLASS_INTLCALENDAR_GETKEYWORDVALUESFORLOCALE.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getLeastMaximum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_least_maximum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETLEASTMAXIMUM.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getLocale\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_locale), &raw const ARGINFO_CLASS_INTLCALENDAR_GETLOCALE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getMaximum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_maximum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETMAXIMUM.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getMinimalDaysInFirstWeek\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_minimal_days_in_first_week), &raw const ARGINFO_CLASS_INTLCALENDAR_GETMINIMALDAYSINFIRSTWEEK.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"setMinimalDaysInFirstWeek\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_minimal_days_in_first_week), &raw const ARGINFO_CLASS_INTLCALENDAR_SETMINIMALDAYSINFIRSTWEEK.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getMinimum\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_minimum), &raw const ARGINFO_CLASS_INTLCALENDAR_GETMINIMUM.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getNow\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_now), &raw const ARGINFO_CLASS_INTLCALENDAR_GETNOW.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getRepeatedWallTimeOption\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_repeated_wall_time_option), &raw const ARGINFO_CLASS_INTLCALENDAR_GETREPEATEDWALLTIMEOPTION.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getSkippedWallTimeOption\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_skipped_wall_time_option), &raw const ARGINFO_CLASS_INTLCALENDAR_GETSKIPPEDWALLTIMEOPTION.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getTime\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_time), &raw const ARGINFO_CLASS_INTLCALENDAR_GETTIME.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getTimeZone\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_time_zone), &raw const ARGINFO_CLASS_INTLCALENDAR_GETTIMEZONE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getType\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_type), &raw const ARGINFO_CLASS_INTLCALENDAR_GETTYPE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getWeekendTransition\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_get_weekend_transition), &raw const ARGINFO_CLASS_INTLCALENDAR_GETWEEKENDTRANSITION.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"inDaylightTime\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_in_daylight_time), &raw const ARGINFO_CLASS_INTLCALENDAR_INDAYLIGHTTIME.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"isEquivalentTo\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_is_equivalent_to), &raw const ARGINFO_CLASS_INTLCALENDAR_ISEQUIVALENTTO.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"isLenient\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_is_lenient), &raw const ARGINFO_CLASS_INTLCALENDAR_ISLENIENT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"isWeekend\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_is_weekend), &raw const ARGINFO_CLASS_INTLCALENDAR_ISWEEKEND.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"roll\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_roll), &raw const ARGINFO_CLASS_INTLCALENDAR_ROLL.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"isSet\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_is_set), &raw const ARGINFO_CLASS_INTLCALENDAR_ISSET.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"set\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set), &raw const ARGINFO_CLASS_INTLCALENDAR_SET.0 as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC),
    method_entry(b"setDate\0", Some(crate::ext_intl_stage5_handlers::zim_IntlCalendar_setDate), &raw const ARGINFO_CLASS_INTLCALENDAR_SETDATE.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"setDateTime\0", Some(crate::ext_intl_stage5_handlers::zim_IntlCalendar_setDateTime), &raw const ARGINFO_CLASS_INTLCALENDAR_SETDATETIME.0 as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC),
    method_entry(b"setFirstDayOfWeek\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_first_day_of_week), &raw const ARGINFO_CLASS_INTLCALENDAR_SETFIRSTDAYOFWEEK.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setLenient\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_lenient), &raw const ARGINFO_CLASS_INTLCALENDAR_SETLENIENT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setRepeatedWallTimeOption\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_repeated_wall_time_option), &raw const ARGINFO_CLASS_INTLCALENDAR_SETREPEATEDWALLTIMEOPTION.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setSkippedWallTimeOption\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_skipped_wall_time_option), &raw const ARGINFO_CLASS_INTLCALENDAR_SETSKIPPEDWALLTIMEOPTION.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setTime\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_set_time), &raw const ARGINFO_CLASS_INTLCALENDAR_SETTIME.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setTimeZone\0", Some(crate::ext_intl_stage5_handlers::zim_IntlCalendar_setTimeZone), &raw const ARGINFO_CLASS_INTLCALENDAR_SETTIMEZONE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"toDateTime\0", Some(crate::ext_intl_stage5_handlers::zif_intlcal_to_date_time), &raw const ARGINFO_CLASS_INTLCALENDAR_TODATETIME.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_INTLGREGORIANCALENDAR_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 7]> = php_zend_helpers::SyncStatic([
    method_entry(b"createFromDate\0", Some(crate::ext_intl_stage5_handlers::zim_IntlGregorianCalendar_createFromDate), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR_CREATEFROMDATE.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"createFromDateTime\0", Some(crate::ext_intl_stage5_handlers::zim_IntlGregorianCalendar_createFromDateTime), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR_CREATEFROMDATETIME.0 as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"__construct\0", Some(crate::ext_intl_stage5_handlers::zim_IntlGregorianCalendar___construct), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR___CONSTRUCT.0 as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC),
    method_entry(b"setGregorianChange\0", Some(crate::ext_intl_stage5_handlers::zif_intlgregcal_set_gregorian_change), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR_SETGREGORIANCHANGE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getGregorianChange\0", Some(crate::ext_intl_stage5_handlers::zif_intlgregcal_get_gregorian_change), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR_GETGREGORIANCHANGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"isLeapYear\0", Some(crate::ext_intl_stage5_handlers::zif_intlgregcal_is_leap_year), &raw const ARGINFO_CLASS_INTLGREGORIANCALENDAR_ISLEAPYEAR.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_INTLDATEFORMATTER_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 23]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(crate::ext_intl_stage5_handlers::zim_IntlDateFormatter___construct), &raw const ARGINFO_CLASS_INTLDATEFORMATTER___CONSTRUCT.0 as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC),
    method_entry(b"create\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_create), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_CREATE.0 as *const zend_internal_arg_info, 6, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"getDateType\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_datetype), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETDATETYPE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getTimeType\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_timetype), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMETYPE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getCalendar\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_calendar), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETCALENDAR.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"setCalendar\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_set_calendar), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_SETCALENDAR.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getTimeZoneId\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_timezone_id), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMEZONEID.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getCalendarObject\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_calendar_object), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETCALENDAROBJECT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getTimeZone\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_timezone), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETTIMEZONE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"setTimeZone\0", Some(crate::ext_intl_stage5_handlers::zim_IntlDateFormatter_setTimeZone), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_SETTIMEZONE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setPattern\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_set_pattern), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_SETPATTERN.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getPattern\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_pattern), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETPATTERN.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getLocale\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_locale), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETLOCALE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setLenient\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_set_lenient), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_SETLENIENT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"isLenient\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_is_lenient), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_ISLENIENT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"format\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_format), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_FORMAT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"formatObject\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_format_object), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_FORMATOBJECT.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC|ZEND_ACC_STATIC),
    method_entry(b"parse\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_parse), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_PARSE.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"parseToCalendar\0", Some(crate::ext_intl_stage5_handlers::zim_IntlDateFormatter_parseToCalendar), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_PARSETOCALENDAR.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"localtime\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_localtime), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_LOCALTIME.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_error_code), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETERRORCODE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(crate::ext_intl_stage5_handlers::zif_datefmt_get_error_message), &raw const ARGINFO_CLASS_INTLDATEFORMATTER_GETERRORMESSAGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

pub static CLASS_INTLITERATOR_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 6]> = php_zend_helpers::SyncStatic([
    method_entry(b"current\0", Some(crate::ext_intl_stage5_handlers::zim_IntlIterator_current), &raw const ARGINFO_CLASS_INTLITERATOR_CURRENT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"key\0", Some(crate::ext_intl_stage5_handlers::zim_IntlIterator_key), &raw const ARGINFO_CLASS_INTLITERATOR_KEY.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"next\0", Some(crate::ext_intl_stage5_handlers::zim_IntlIterator_next), &raw const ARGINFO_CLASS_INTLITERATOR_NEXT.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"rewind\0", Some(crate::ext_intl_stage5_handlers::zim_IntlIterator_rewind), &raw const ARGINFO_CLASS_INTLITERATOR_REWIND.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"valid\0", Some(crate::ext_intl_stage5_handlers::zim_IntlIterator_valid), &raw const ARGINFO_CLASS_INTLITERATOR_VALID.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

