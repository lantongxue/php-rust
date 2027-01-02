use php_zend_core::zend_string::zend_string_init_interned;
use crate::ext_intl_locale_locale_methods::zif_locale_accept_from_http;
use crate::ext_intl_locale_locale_methods::zif_locale_add_likely_subtags;
use crate::ext_intl_locale_locale_methods::zif_locale_canonicalize;
use crate::ext_intl_locale_locale_methods::zif_locale_compose;
use crate::ext_intl_locale_locale_methods::zif_locale_filter_matches;
use crate::ext_intl_locale_locale_methods::zif_locale_get_all_variants;
use crate::ext_intl_locale_locale_methods::zif_locale_get_default;
use crate::ext_intl_locale_locale_methods::zif_locale_get_display_language;
use crate::ext_intl_locale_locale_methods::zif_locale_get_display_name;
use crate::ext_intl_locale_locale_methods::zif_locale_get_display_region;
use crate::ext_intl_locale_locale_methods::zif_locale_get_display_script;
use crate::ext_intl_locale_locale_methods::zif_locale_get_display_variant;
use crate::ext_intl_locale_locale_methods::zif_locale_get_keywords;
use crate::ext_intl_locale_locale_methods::zif_locale_get_primary_language;
use crate::ext_intl_locale_locale_methods::zif_locale_get_region;
use crate::ext_intl_locale_locale_methods::zif_locale_get_script;
use crate::ext_intl_locale_locale_methods::zif_locale_is_right_to_left;
use crate::ext_intl_locale_locale_methods::zif_locale_lookup;
use crate::ext_intl_locale_locale_methods::zif_locale_minimize_subtags;
use crate::ext_intl_locale_locale_methods::zif_locale_parse;
use crate::ext_intl_locale_locale_methods::zif_locale_set_default;
// Round 519 stage 2: hand translation of
// ext/intl/locale/locale_class.cpp + locale/locale_arginfo.h
// (generated from locale.stub.php; 21 static methods aliasing
// the locale_* functions, 10 typed constants). C++ has no
// c2rust path; user decision: translate C/C++ to Rust, bind
// ICU via its C API, never compile/link ext/intl C++ as-is.

use crate::ext_intl_stage2_common::*;

pub type zend_type = php_zend_layout::ZendTypeV2;
pub type zend_internal_arg_info = php_zend_layout::ZendInternalArgInfoV2<zend_type>;
pub type zif_handler = php_zend_layout::ZifHandler<zend_execute_data, zval>;
pub type zend_function_entry = php_zend_layout::ZendFunctionEntryV2<zif_handler, zend_internal_arg_info>;
// zend_class_entry is 520 bytes; named fields at measured
// offsets (name 8, default_object_handlers 360, create_object
// 384, info.internal.builtin_functions 504), as in the
// Normalizer class translation.
pub type zend_class_entry = php_zend_layout::ZendClassEntryV2<zend_string, zend_function_entry>;

unsafe extern "C" {
    safe fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        ce_flags: u32,
    ) -> *mut zend_class_entry;
    safe fn zend_declare_typed_class_constant(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        flags: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    );
    static std_object_handlers: ::core::ffi::c_void;
}

const MAY_BE_NULL: u32 = 1 << 1;
const MAY_BE_FALSE: u32 = 1 << 2;
const MAY_BE_TRUE: u32 = 1 << 3;
const MAY_BE_LONG: u32 = 1 << 4;
const MAY_BE_STRING: u32 = 1 << 6;
const MAY_BE_ARRAY: u32 = 1 << 7;
const TENTATIVE: u32 = 1 << 29;
const ZEND_ACC_PUBLIC: u32 = 1;
const ZEND_ACC_STATIC: u32 = 16;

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

static ARGINFO_GETDEFAULT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING | TENTATIVE, ::core::ptr::null()),
]);
static ARGINFO_SETDEFAULT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_GETPRIMARYLANGUAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_GETSCRIPT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_GETREGION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_GETKEYWORDS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_FALSE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_GETDISPLAYSCRIPT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"displayLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
static ARGINFO_GETDISPLAYREGION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"displayLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
static ARGINFO_GETDISPLAYNAME: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"displayLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
static ARGINFO_GETDISPLAYLANGUAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"displayLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
static ARGINFO_GETDISPLAYVARIANT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"displayLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
static ARGINFO_COMPOSELOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"subtags\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
]);
static ARGINFO_PARSELOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_GETALLVARIANTS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_FILTERMATCHES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_TRUE | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"languageTag\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"canonicalize\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_TRUE, b"false\0".as_ptr() as *const ::core::ffi::c_char),
]);
static ARGINFO_LOOKUP: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"languageTag\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"canonicalize\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_TRUE, b"false\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"defaultLocale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
static ARGINFO_CANONICALIZE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_NULL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_ACCEPTFROMHTTP: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"header\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_ISRIGHTTOLEFT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_FALSE | MAY_BE_TRUE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_ADDLIKELYSUBTAGS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
static ARGINFO_MINIMIZESUBTAGS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);

static CLASS_LOCALE_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 22]> = php_zend_helpers::SyncStatic([
    zend_function_entry {
        fname: b"getDefault\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_default),
        arg_info: &raw const ARGINFO_GETDEFAULT.0 as *const zend_internal_arg_info,
        num_args: 0,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"setDefault\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_set_default),
        arg_info: &raw const ARGINFO_SETDEFAULT.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getPrimaryLanguage\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_primary_language),
        arg_info: &raw const ARGINFO_GETPRIMARYLANGUAGE.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getScript\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_script),
        arg_info: &raw const ARGINFO_GETSCRIPT.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getRegion\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_region),
        arg_info: &raw const ARGINFO_GETREGION.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getKeywords\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_keywords),
        arg_info: &raw const ARGINFO_GETKEYWORDS.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getDisplayScript\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_display_script),
        arg_info: &raw const ARGINFO_GETDISPLAYSCRIPT.0 as *const zend_internal_arg_info,
        num_args: 2,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getDisplayRegion\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_display_region),
        arg_info: &raw const ARGINFO_GETDISPLAYREGION.0 as *const zend_internal_arg_info,
        num_args: 2,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getDisplayName\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_display_name),
        arg_info: &raw const ARGINFO_GETDISPLAYNAME.0 as *const zend_internal_arg_info,
        num_args: 2,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getDisplayLanguage\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_display_language),
        arg_info: &raw const ARGINFO_GETDISPLAYLANGUAGE.0 as *const zend_internal_arg_info,
        num_args: 2,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getDisplayVariant\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_display_variant),
        arg_info: &raw const ARGINFO_GETDISPLAYVARIANT.0 as *const zend_internal_arg_info,
        num_args: 2,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"composeLocale\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_compose),
        arg_info: &raw const ARGINFO_COMPOSELOCALE.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"parseLocale\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_parse),
        arg_info: &raw const ARGINFO_PARSELOCALE.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getAllVariants\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_get_all_variants),
        arg_info: &raw const ARGINFO_GETALLVARIANTS.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"filterMatches\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_filter_matches),
        arg_info: &raw const ARGINFO_FILTERMATCHES.0 as *const zend_internal_arg_info,
        num_args: 3,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"lookup\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_lookup),
        arg_info: &raw const ARGINFO_LOOKUP.0 as *const zend_internal_arg_info,
        num_args: 4,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"canonicalize\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_canonicalize),
        arg_info: &raw const ARGINFO_CANONICALIZE.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"acceptFromHttp\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_accept_from_http),
        arg_info: &raw const ARGINFO_ACCEPTFROMHTTP.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"isRightToLeft\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_is_right_to_left),
        arg_info: &raw const ARGINFO_ISRIGHTTOLEFT.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"addLikelySubtags\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_add_likely_subtags),
        arg_info: &raw const ARGINFO_ADDLIKELYSUBTAGS.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"minimizeSubtags\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_locale_minimize_subtags),
        arg_info: &raw const ARGINFO_MINIMIZESUBTAGS.0 as *const zend_internal_arg_info,
        num_args: 1,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: ::core::ptr::null(),
        handler: None,
        arg_info: ::core::ptr::null(),
        num_args: 0,
        flags: 0,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
]);

pub static Locale_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());

fn register_class_locale() -> *mut zend_class_entry {
    unsafe {
    let mut ce: zend_class_entry = ::core::mem::zeroed();
    ce.name = (*zend_string_init_interned.as_ptr()).expect("non-null function pointer")(
        b"Locale\0".as_ptr() as *const ::core::ffi::c_char,
        6,
        true,
    ) as *mut _;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.builtin_functions = &raw const CLASS_LOCALE_METHODS as *const zend_function_entry;
    let class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, ::core::ptr::null_mut(), 0);

    // Typed class constants (locale_arginfo.h order).
    let interned = (*zend_string_init_interned.as_ptr()).expect("non-null function pointer");
    let declare = |name: &[u8], mut value: zval, type_mask: u32| {
        let const_name = interned(
            name.as_ptr() as *const ::core::ffi::c_char,
            name.len() - 1,
            true,
        ) as *mut _;
        zend_declare_typed_class_constant(
            class_entry,
            const_name,
            &raw mut value,
            ZEND_ACC_PUBLIC as ::core::ffi::c_int,
            ::core::ptr::null_mut(),
            zend_type {
                ptr: ::core::ptr::null_mut(),
                type_mask,
                _pad: 0,
            },
        );
    };
    let long_val = |v: i64| zval {
        value: zend_value { lval: v },
        u1: IS_LONG,
        u2: 0,
    };
    declare(b"ACTUAL_LOCALE\0", long_val(0), MAY_BE_LONG);
    declare(b"VALID_LOCALE\0", long_val(1), MAY_BE_LONG);
    declare(
        b"DEFAULT_LOCALE\0",
        zval {
            value: zend_value { lval: 0 },
            u1: IS_NULL,
            u2: 0,
        },
        MAY_BE_NULL,
    );
    for (name, value) in [
        (&b"LANG_TAG\0"[..], &b"language\0"[..]),
        (&b"EXTLANG_TAG\0"[..], &b"extlang\0"[..]),
        (&b"SCRIPT_TAG\0"[..], &b"script\0"[..]),
        (&b"REGION_TAG\0"[..], &b"region\0"[..]),
        (&b"VARIANT_TAG\0"[..], &b"variant\0"[..]),
        (&b"GRANDFATHERED_LANG_TAG\0"[..], &b"grandfathered\0"[..]),
        (&b"PRIVATE_TAG\0"[..], &b"private\0"[..]),
    ] {
        let s = interned(
            value.as_ptr() as *const ::core::ffi::c_char,
            value.len() - 1,
            true,
        );
        declare(
            name,
            zval {
                value: zend_value { str_0: s as *mut _ },
                // interned string: IS_INTERNED_STRING_EX = IS_STRING
                u1: IS_STRING,
                u2: 0,
            },
            MAY_BE_STRING,
        );
    }
    class_entry
    }
}

/// locale_register_Locale_class()
pub fn locale_register_Locale_class() {
    Locale_ce_ptr.set(register_class_locale());
    php_zend_helpers::ptr_mut(Locale_ce_ptr.get()).create_object = None;
    }
