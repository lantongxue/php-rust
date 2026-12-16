// Round 518 stage 1: hand translation of
// ext/intl/normalizer/normalizer_class.cpp +
// normalizer/normalizer_arginfo.h (generated from
// normalizer.stub.php). C++ has no c2rust path; user decision:
// translate C/C++ to Rust, bind ICU via its C API, never
// compile/link ext/intl C++ as-is.

#[repr(C)]
pub struct zend_string {
    _private: [u8; 0],
}
#[repr(C)]
pub struct zend_execute_data {
    _private: [u8; 0],
}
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
// zend_type: { void *ptr; uint32_t type_mask; } padded to 16.
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_type {
    pub ptr: *mut ::core::ffi::c_void,
    pub type_mask: u32,
    pub _pad: u32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_internal_arg_info {
    pub name: *const ::core::ffi::c_char,
    pub type_0: zend_type,
    pub default_value: *const ::core::ffi::c_char,
}
pub type zif_handler =
    Option<unsafe extern "C" fn(*mut zend_execute_data, *mut zval)>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zend_function_entry {
    pub fname: *const ::core::ffi::c_char,
    pub handler: zif_handler,
    pub arg_info: *const zend_internal_arg_info,
    pub num_args: u32,
    pub flags: u32,
    pub frameless_function_infos: *const ::core::ffi::c_void,
    pub doc_comment: *const ::core::ffi::c_char,
}
// zend_class_entry is 520 bytes; only the fields
// INIT_CLASS_ENTRY / register_class_Normalizer touch are named,
// at their measured offsets (name 8, default_object_handlers
// 360, create_object 384, info.internal.builtin_functions 504).
#[repr(C)]
pub struct zend_class_entry {
    pub type_0: ::core::ffi::c_char,
    pub _pad0: [u8; 7],
    pub name: *mut zend_string,
    pub _pad1: [u8; 360 - 16],
    pub default_object_handlers: *const ::core::ffi::c_void,
    pub _pad2: [u8; 384 - 368],
    pub create_object:
        Option<unsafe extern "C" fn(*mut zend_class_entry) -> *mut ::core::ffi::c_void>,
    pub _pad3: [u8; 504 - 392],
    pub builtin_functions: *const zend_function_entry,
    pub _pad4: [u8; 8],
}

extern "C" {
    // zend_string_init_interned is a function-pointer variable
    // in Zend (zend_string.h), not a function.
    static mut zend_string_init_interned: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            usize,
            bool,
        ) -> *mut zend_string,
    >;
    fn zend_register_internal_class_with_flags(
        class_entry: *mut zend_class_entry,
        parent_ce: *mut zend_class_entry,
        ce_flags: u32,
    ) -> *mut zend_class_entry;
    fn zend_declare_typed_class_constant(
        ce: *mut zend_class_entry,
        name: *mut zend_string,
        value: *mut zval,
        flags: ::core::ffi::c_int,
        doc_comment: *mut zend_string,
        type_0: zend_type,
    );
    static std_object_handlers: ::core::ffi::c_void;
    // ext_intl_normalizer_normalizer_normalize.rs
    fn zif_normalizer_normalize(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn zif_normalizer_is_normalized(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
    fn zif_normalizer_get_raw_decomposition(
        execute_data: *mut zend_execute_data,
        return_value: *mut zval,
    );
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
static mut ARGINFO_NORMALIZE: [zend_internal_arg_info; 3] = [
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
];
// arginfo_class_Normalizer_isNormalized: tentative _IS_BOOL
static mut ARGINFO_IS_NORMALIZED: [zend_internal_arg_info; 3] = [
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
];
// arginfo_class_Normalizer_getRawDecomposition: tentative ?string
static mut ARGINFO_GET_RAW_DECOMPOSITION: [zend_internal_arg_info; 3] = [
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
];

static mut CLASS_NORMALIZER_METHODS: [zend_function_entry; 4] = [
    zend_function_entry {
        fname: b"normalize\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_normalizer_normalize),
        arg_info: &raw const ARGINFO_NORMALIZE as *const zend_internal_arg_info,
        num_args: 2,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"isNormalized\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_normalizer_is_normalized),
        arg_info: &raw const ARGINFO_IS_NORMALIZED as *const zend_internal_arg_info,
        num_args: 2,
        flags: ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    },
    zend_function_entry {
        fname: b"getRawDecomposition\0".as_ptr() as *const ::core::ffi::c_char,
        handler: Some(zif_normalizer_get_raw_decomposition),
        arg_info: &raw const ARGINFO_GET_RAW_DECOMPOSITION as *const zend_internal_arg_info,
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
];

#[no_mangle]
pub static mut Normalizer_ce_ptr: *mut zend_class_entry = ::core::ptr::null_mut();

unsafe fn register_class_normalizer() -> *mut zend_class_entry {
    // INIT_CLASS_ENTRY(ce, "Normalizer", class_Normalizer_methods)
    let mut ce: zend_class_entry = ::core::mem::zeroed();
    ce.name = zend_string_init_interned.expect("non-null function pointer")(
        b"Normalizer\0".as_ptr() as *const ::core::ffi::c_char,
        10,
        true,
    );
    ce.default_object_handlers = &raw const std_object_handlers;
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
        let const_name = zend_string_init_interned.expect("non-null function pointer")(
            name.as_ptr() as *const ::core::ffi::c_char,
            name.len() - 1,
            true,
        );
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

/// normalizer_register_Normalizer_class()
#[no_mangle]
pub unsafe extern "C" fn normalizer_register_Normalizer_class() {
    Normalizer_ce_ptr = register_class_normalizer();
    (*Normalizer_ce_ptr).create_object = None;
}
