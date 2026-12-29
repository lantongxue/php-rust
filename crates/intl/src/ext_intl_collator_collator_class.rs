// Round 520 stage 3: hand translation of
// ext/intl/collator/collator_class.c + collator_arginfo.h +
// the collator_* arginfo in php_intl_arginfo.h (replacing the
// stage-1 symbols-only version). Upstream is C binding ICU
// ucol_*; translated to Rust, ICU 74 C API bound, ext/intl
// C/C++ never compiled/linked as-is. ULOC_ACTUAL_LOCALE /
// ULOC_VALID_LOCALE global constants registered as before.

use crate::ext_intl_collator_methods::{
    collator_object_destroy, collator_object_init, zim_Collator___construct,
    zif_collator_asort, zif_collator_compare, zif_collator_create, zif_collator_get_attribute,
    zif_collator_get_error_code, zif_collator_get_error_message, zif_collator_get_locale,
    zif_collator_get_sort_key, zif_collator_get_strength, zif_collator_set_attribute,
    zif_collator_set_strength, zif_collator_sort, zif_collator_sort_with_sort_keys,
};
use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;

pub static mut Collator_ce_ptr: *mut zend_class_entry = ::core::ptr::null_mut();
static mut COLLATOR_HANDLERS: zend_object_handlers = zend_object_handlers {
    offset: 0,
    _pad: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    rest: [::core::ptr::null_mut(); 22],
};

unsafe extern "C" fn collator_objects_free(object: *mut ::core::ffi::c_void) {
    let co = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    zend_object_std_dtor(zo_ptr(co));
    collator_object_destroy(co);
}
unsafe extern "C" fn collator_object_create(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    let intern = zend_object_alloc(INTL_OBJECT_SIZE, ce);
    collator_object_init(intern);
    zend_object_std_init(zo_ptr(intern), ce);
    object_properties_init(zo_ptr(intern), ce);
    zo_ptr(intern)
}

// ---- arginfo (collator_arginfo.h, tentative returns) ----

pub static ARGINFO_CLASS_COLLATOR___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_COLLATOR_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(
        1usize as *const ::core::ffi::c_char,
        b"Collator\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_NULL | TENTATIVE,
        ::core::ptr::null(),
    ),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_COLLATOR_COMPARE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"string1\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"string2\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_COLLATOR_SORT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"array\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY | PASS_BY_REF, ::core::ptr::null()),
    arg_info(
        b"flags\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"Collator::SORT_REGULAR\0".as_ptr() as *const ::core::ffi::c_char,
    ),
]);
pub static ARGINFO_CLASS_COLLATOR_SORTWITHSORTKEYS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"array\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY | PASS_BY_REF, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_COLLATOR_GETATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_COLLATOR_SETATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL | TENTATIVE, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_COLLATOR_GETSTRENGTH: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([arg_info(
    0usize as *const ::core::ffi::c_char,
    MAY_BE_LONG | TENTATIVE,
    ::core::ptr::null(),
)]);
pub static ARGINFO_CLASS_COLLATOR_SETSTRENGTH: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_TRUE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"strength\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_COLLATOR_GETLOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_COLLATOR_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([arg_info(
    0usize as *const ::core::ffi::c_char,
    MAY_BE_LONG | MAY_BE_FALSE | TENTATIVE,
    ::core::ptr::null(),
)]);
pub static ARGINFO_CLASS_COLLATOR_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([arg_info(
    0usize as *const ::core::ffi::c_char,
    MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE,
    ::core::ptr::null(),
)]);
pub static ARGINFO_CLASS_COLLATOR_GETSORTKEY: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);

static mut CLASS_COLLATOR_METHODS: [zend_function_entry; 15] = [
    method_entry(b"__construct\0", Some(zim_Collator___construct), &raw const ARGINFO_CLASS_COLLATOR___CONSTRUCT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"create\0", Some(zif_collator_create), &raw const ARGINFO_CLASS_COLLATOR_CREATE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC | ZEND_ACC_STATIC),
    method_entry(b"compare\0", Some(zif_collator_compare), &raw const ARGINFO_CLASS_COLLATOR_COMPARE.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"sort\0", Some(zif_collator_sort), &raw const ARGINFO_CLASS_COLLATOR_SORT.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"sortWithSortKeys\0", Some(zif_collator_sort_with_sort_keys), &raw const ARGINFO_CLASS_COLLATOR_SORTWITHSORTKEYS.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"asort\0", Some(zif_collator_asort), &raw const ARGINFO_CLASS_COLLATOR_SORT.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"getAttribute\0", Some(zif_collator_get_attribute), &raw const ARGINFO_CLASS_COLLATOR_GETATTRIBUTE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setAttribute\0", Some(zif_collator_set_attribute), &raw const ARGINFO_CLASS_COLLATOR_SETATTRIBUTE.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"getStrength\0", Some(zif_collator_get_strength), &raw const ARGINFO_CLASS_COLLATOR_GETSTRENGTH.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"setStrength\0", Some(zif_collator_set_strength), &raw const ARGINFO_CLASS_COLLATOR_SETSTRENGTH.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getLocale\0", Some(zif_collator_get_locale), &raw const ARGINFO_CLASS_COLLATOR_GETLOCALE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(zif_collator_get_error_code), &raw const ARGINFO_CLASS_COLLATOR_GETERRORCODE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(zif_collator_get_error_message), &raw const ARGINFO_CLASS_COLLATOR_GETERRORMESSAGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getSortKey\0", Some(zif_collator_get_sort_key), &raw const ARGINFO_CLASS_COLLATOR_GETSORTKEY.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry_end(),
];

// ---- procedural arginfo (php_intl_arginfo.h) ----

pub static ARGINFO_COLLATOR_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(1usize as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_COLLATOR_COMPARE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"string1\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"string2\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_COLLATOR_GET_ATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_COLLATOR_SET_ATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_COLLATOR_GET_STRENGTH: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_COLLATOR_SET_STRENGTH: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_TRUE, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"strength\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_COLLATOR_SORT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"array\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY | PASS_BY_REF, ::core::ptr::null()),
    arg_info(b"flags\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"Collator::SORT_REGULAR\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_COLLATOR_SORT_WITH_SORT_KEYS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"array\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY | PASS_BY_REF, ::core::ptr::null()),
]);
pub static ARGINFO_COLLATOR_GET_LOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_COLLATOR_GET_ERROR_CODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_COLLATOR_GET_ERROR_MESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_COLLATOR_GET_SORT_KEY: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"object\0".as_ptr() as *const ::core::ffi::c_char, b"Collator\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);

unsafe fn register_class_collator() -> *mut zend_class_entry {
    let class_entry = register_internal_class(
        b"Collator\0",
        &raw const CLASS_COLLATOR_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    // Typed int constants (collator_arginfo.h order, ICU values
    // measured from oracle --re intl).
    for (name, value) in [
        (&b"DEFAULT_VALUE\0"[..], -1i64),
        (b"PRIMARY\0", 0),
        (b"SECONDARY\0", 1),
        (b"TERTIARY\0", 2),
        (b"DEFAULT_STRENGTH\0", 2),
        (b"QUATERNARY\0", 3),
        (b"IDENTICAL\0", 15),
        (b"OFF\0", 16),
        (b"ON\0", 17),
        (b"SHIFTED\0", 20),
        (b"NON_IGNORABLE\0", 21),
        (b"LOWER_FIRST\0", 24),
        (b"UPPER_FIRST\0", 25),
        (b"FRENCH_COLLATION\0", 0),
        (b"ALTERNATE_HANDLING\0", 1),
        (b"CASE_FIRST\0", 2),
        (b"CASE_LEVEL\0", 3),
        (b"NORMALIZATION_MODE\0", 4),
        (b"STRENGTH\0", 5),
        (b"HIRAGANA_QUATERNARY_MODE\0", 6),
        (b"NUMERIC_COLLATION\0", 7),
        (b"SORT_REGULAR\0", 0),
        (b"SORT_STRING\0", 1),
        (b"SORT_NUMERIC\0", 2),
    ] {
        declare_long_const(class_entry, name, value);
    }
    class_entry
}

/// collator_register_Collator_symbols()
pub unsafe fn collator_register_Collator_symbols(module_number: ::core::ffi::c_int) {
    // register_collator_symbols(module_number)
    extern "C" {
        fn zend_register_long_constant(
            name: *const ::core::ffi::c_char,
            name_len: usize,
            lval: i64,
            flags: ::core::ffi::c_int,
            module_number: ::core::ffi::c_int,
        ) -> *mut ::core::ffi::c_void;
    }
    const CONST_PERSISTENT: ::core::ffi::c_int = 1 << 0;
    zend_register_long_constant(
        b"ULOC_ACTUAL_LOCALE\0".as_ptr() as *const ::core::ffi::c_char,
        18,
        0,
        CONST_PERSISTENT,
        module_number,
    );
    zend_register_long_constant(
        b"ULOC_VALID_LOCALE\0".as_ptr() as *const ::core::ffi::c_char,
        17,
        1,
        CONST_PERSISTENT,
        module_number,
    );
    Collator_ce_ptr = register_class_collator();
    (*Collator_ce_ptr).create_object = Some(php_zend_helpers::transmute_const(collator_object_create as *const ()));
    (*Collator_ce_ptr).default_object_handlers =
        &raw const COLLATOR_HANDLERS as *const ::core::ffi::c_void;
    ::core::ptr::copy_nonoverlapping(
        &raw const std_object_handlers as *const _,
        &raw mut COLLATOR_HANDLERS,
        1,
    );
    // Collator has no usable clone semantics
    COLLATOR_HANDLERS.offset = INTL_OBJECT_ZO_OFFSET as i32;
    COLLATOR_HANDLERS.clone_obj = None;
    COLLATOR_HANDLERS.free_obj = Some(php_zend_helpers::transmute_const(collator_objects_free as *const ()));
}
