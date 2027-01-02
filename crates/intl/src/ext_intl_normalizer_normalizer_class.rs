use php_zend_core::zend_string::zend_string_init_interned;
use crate::ext_intl_normalizer_normalizer_normalize::zif_normalizer_get_raw_decomposition;
use crate::ext_intl_normalizer_normalizer_normalize::zif_normalizer_is_normalized;
use crate::ext_intl_normalizer_normalizer_normalize::zif_normalizer_normalize;
// Round 518 stage 1: hand translation of
// ext/intl/normalizer/normalizer_class.cpp +
// normalizer/normalizer_arginfo.h (generated from
// normalizer.stub.php). C++ has no c2rust path; user decision:
// translate C/C++ to Rust, bind ICU via its C API, never
// compile/link ext/intl C++ as-is.

pub type zend_string = php_zend_layout::ZendStringV2;
pub type zend_execute_data = php_zend_layout::ZendExecuteDataV2;
pub type zend_value = php_zend_layout::ZendValueV2<zend_string>;
pub type zval = php_zend_layout::ZvalV2<zend_value>;
// zend_type: { void *ptr; uint32_t type_mask; } padded to 16.
pub type zend_type = php_zend_layout::ZendTypeV2;
pub type zend_internal_arg_info = php_zend_layout::ZendInternalArgInfoV2<zend_type>;
pub type zif_handler = php_zend_layout::ZifHandler<zend_execute_data, zval>;
pub type zend_function_entry = php_zend_layout::ZendFunctionEntryV2<zif_handler, zend_internal_arg_info>;
// zend_class_entry is 520 bytes; only the fields
// INIT_CLASS_ENTRY / register_class_Normalizer touch are named,
// at their measured offsets (name 8, default_object_handlers
// 360, create_object 384, info.internal.builtin_functions 504).
pub type zend_class_entry = php_zend_layout::ZendClassEntryV2<zend_string, zend_function_entry>;

unsafe extern "C" {
    // ext_intl_normalizer_normalizer_normalize.rs
    // zend_string_init_interned.get() is a function-pointer variable
    // in Zend (zend_string.h), not a function.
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

const MAY_BE_FALSE: u32 = 1 << 2;
const MAY_BE_TRUE: u32 = 1 << 3;
const MAY_BE_LONG: u32 = 1 << 4;
const MAY_BE_STRING: u32 = 1 << 6;
const MAY_BE_NULL: u32 = 1 << 1;
const TENTATIVE: u32 = 1 << 29; // _ZEND_IS_TENTATIVE_BIT
const ZEND_ACC_PUBLIC: u32 = 1;
const ZEND_ACC_STATIC: u32 = 16;
const IS_LONG: u32 = 4;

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
// arginfo_class_Normalizer_normalize:
// ZEND_BEGIN_ARG_WITH_TENTATIVE_RETURN_TYPE_MASK_EX(..., 0, 1,
// MAY_BE_STRING|MAY_BE_FALSE), string, form = Normalizer::FORM_C
static ARGINFO_NORMALIZE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(
        1usize as *const ::core::ffi::c_char,
        MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE,
        ::core::ptr::null(),
    ),
    arg_info(
        b"string\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_STRING,
        ::core::ptr::null(),
    ),
    arg_info(
        b"form\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"Normalizer::FORM_C\0".as_ptr() as *const ::core::ffi::c_char,
    ),
]);
// arginfo_class_Normalizer_isNormalized: tentative _IS_BOOL
static ARGINFO_IS_NORMALIZED: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(
        1usize as *const ::core::ffi::c_char,
        MAY_BE_FALSE | MAY_BE_TRUE | TENTATIVE,
        ::core::ptr::null(),
    ),
    arg_info(
        b"string\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_STRING,
        ::core::ptr::null(),
    ),
    arg_info(
        b"form\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"Normalizer::FORM_C\0".as_ptr() as *const ::core::ffi::c_char,
    ),
]);
// arginfo_class_Normalizer_getRawDecomposition: tentative ?string
static ARGINFO_GET_RAW_DECOMPOSITION: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(
        1usize as *const ::core::ffi::c_char,
        MAY_BE_STRING | MAY_BE_NULL | TENTATIVE,
        ::core::ptr::null(),
    ),
    arg_info(
        b"string\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_STRING,
        ::core::ptr::null(),
    ),
    arg_info(
        b"form\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"Normalizer::FORM_C\0".as_ptr() as *const ::core::ffi::c_char,
    ),
]);

static CLASS_NORMALIZER_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 4]> = php_zend_helpers::SyncStatic([
    zend_function_entry {
        fname: b"normalize\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_normalizer_normalize),
        arg_info: &raw const ARGINFO_NORMALIZE.0 as *const zend_internal_arg_info,
        num_args: 2,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"isNormalized\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_normalizer_is_normalized),
        arg_info: &raw const ARGINFO_IS_NORMALIZED.0 as *const zend_internal_arg_info,
        num_args: 2,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getRawDecomposition\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_normalizer_get_raw_decomposition),
        arg_info: &raw const ARGINFO_GET_RAW_DECOMPOSITION.0 as *const zend_internal_arg_info,
        num_args: 2,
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

pub static Normalizer_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());

fn register_class_normalizer() -> *mut zend_class_entry {
    unsafe {
    // INIT_CLASS_ENTRY(ce, "Normalizer", class_Normalizer_methods)
    let mut ce: zend_class_entry = ::core::mem::zeroed();
    ce.name = (*zend_string_init_interned.as_ptr()).expect("non-null function pointer")(
        b"Normalizer\0".as_ptr() as *const ::core::ffi::c_char,
        10,
        true,
    ) as *mut _;
    ce.default_object_handlers = &raw const std_object_handlers as *const _;
    ce.builtin_functions = &raw const CLASS_NORMALIZER_METHODS as *const zend_function_entry;
    let class_entry =
        zend_register_internal_class_with_flags(&raw mut ce, ::core::ptr::null_mut(), 0);

    // Typed int class constants (normalizer_arginfo.h order).
    let constants: [(&[u8], i64); 10] = [
        (b"FORM_D\0", 0x4),
        (b"NFD\0", 0x4),
        (b"FORM_KD\0", 0x8),
        (b"NFKD\0", 0x8),
        (b"FORM_C\0", 0x10),
        (b"NFC\0", 0x10),
        (b"FORM_KC\0", 0x20),
        (b"NFKC\0", 0x20),
        (b"FORM_KC_CF\0", 0x30),
        (b"NFKC_CF\0", 0x30),
    ];
    for (name, value) in constants {
        let mut const_value = zval {
            value: zend_value { lval: value },
            u1: IS_LONG,
            u2: 0,
        };
        let const_name = (*zend_string_init_interned.as_ptr()).expect("non-null function pointer")(
            name.as_ptr() as *const ::core::ffi::c_char,
            name.len() - 1,
            true,
        ) as *mut _;
        zend_declare_typed_class_constant(
            class_entry,
            const_name,
            &raw mut const_value,
            ZEND_ACC_PUBLIC as ::core::ffi::c_int,
            ::core::ptr::null_mut(),
            zend_type {
                ptr: ::core::ptr::null_mut(),
                type_mask: MAY_BE_LONG,
                _pad: 0,
            },
        );
        // zend_string_release(const_name): const_name is
        // interned, so upstream release is a no-op.
    }
    class_entry
    }
}

/// normalizer_register_Normalizer_class()
pub fn normalizer_register_Normalizer_class() {
    Normalizer_ce_ptr.set(register_class_normalizer());
    php_zend_helpers::ptr_mut(Normalizer_ce_ptr.get()).create_object = None;
    }
