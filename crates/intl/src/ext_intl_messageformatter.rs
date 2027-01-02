// Round 521 stage 4: hand translation of ext/intl/msgformat/
// msgformat.cpp, msgformat_class.cpp, msgformat_data.cpp,
// msgformat_attr.cpp, msgformat_format.cpp, msgformat_parse.cpp,
// msgformat_helpers.cpp + common/common_date.cpp
// intl_zval_to_millis (DateTimeInterface + IntlCalendar
// branches; calendar landed in stage 5) + arginfo.
//
// Upstream is C++ binding ICU MessageFormat. Translated to
// Rust binding the ICU 74 C API: the object holds a real
// UMessageFormat (umsg_open/clone/applyPattern/getLocale, so
// pattern syntax errors, locale and clone/setPattern state
// semantics are ICU's own); formatting rewrites named/missing
// arguments to a compact numbered pattern (missing arguments
// become the quoted literal "{name}", as ICU leaves them) and
// calls umsg_vformat with a fabricated SysV va_list, because
// the C API supports only numbered arguments; parsing is
// translated from MessageFormat::parse semantics using
// unum_*/udat_* subformat parsers (umsg_vparse's string
// convention writes into a caller buffer of unknown size).
// Date/time subformats get the PHP default timezone frozen at
// first format (upstream adoptTimeZone on cached subformats,
// tz_set flag); the frozen zone name is kept in the arg_types
// field, which upstream uses as an arg-type cache (we
// recompute types from the pattern instead, re-deriving them
// per argument like upstream does for re-entrancy).
// ext/intl C/C++ is never compiled/linked as-is.
//
// MessageFormatter_object layout: err@0, umsgf@16,
// orig_format@24, orig_format_len@32, arg_types@40,
// tz_set@48, zo@56, sizeof 112.

use php_zend_core::zend_exceptions::zend_clear_exception;
use php_zend_helpers::decl7::{_is_numeric_string_ex};
use php_zend_helpers::decl5::{get_timezone_info};
use crate::ext_intl_intl_convert::intl_convert_utf16_offset_to_utf8;
use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;
use std::collections::BTreeMap;

#[repr(C)]
pub struct UMessageFormat {
    _private: [u8; 0],
}
#[repr(C)]
pub struct msg_object_layout {
    pub err: intl_error_layout,
    pub umsgf: *mut UMessageFormat,
    pub orig_format: *mut ::core::ffi::c_char,
    pub orig_format_len: u64,
    pub arg_types: *mut ::core::ffi::c_void, // frozen tz zend_string*
    pub tz_set: i32,
    pub _pad: i32,
    pub zo: [u8; 56],
}
pub const MSG_OBJECT_ZO_OFFSET: usize = 56;
pub const MSG_OBJECT_SIZE: usize = 112;
const U_PATTERN_SYNTAX_ERROR: UErrorCode = 65799;
const U_ARGUMENT_TYPE_MISMATCH: UErrorCode = 65804;
const U_MESSAGE_PARSE_ERROR: UErrorCode = 6;
const U_INVALID_FORMAT_ERROR: UErrorCode = 3;
const U_INVALID_STATE_ERROR: UErrorCode = 27;
const U_MEMORY_ALLOCATION_ERROR: UErrorCode = 7;

unsafe extern "C" {
    safe fn php_date_get_interface_ce() -> *mut zend_class_entry;
    #[link_name = "umsg_open_74"]
    fn umsg_open(
        pattern: *const u16,
        pattern_length: i32,
        locale: *const ::core::ffi::c_char,
        parse_error: *mut UParseError,
        status: *mut UErrorCode,
    ) -> *mut UMessageFormat;
    #[link_name = "umsg_close_74"]
    fn umsg_close(fmt: *mut UMessageFormat);
    #[link_name = "umsg_clone_74"]
    fn umsg_clone(fmt: *const UMessageFormat, status: *mut UErrorCode) -> *mut UMessageFormat;
    #[link_name = "umsg_applyPattern_74"]
    fn umsg_applyPattern(
        fmt: *mut UMessageFormat,
        pattern: *const u16,
        pattern_length: i32,
        parse_error: *mut UParseError,
        status: *mut UErrorCode,
    );
    #[link_name = "umsg_getLocale_74"]
    fn umsg_getLocale(fmt: *const UMessageFormat) -> *const ::core::ffi::c_char;
    #[link_name = "umsg_vformat_74"]
    fn umsg_vformat(
        fmt: *const UMessageFormat,
        result: *mut u16,
        result_length: i32,
        ap: *mut VaListTag,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_getDefaultTimeZone_74"]
    fn ucal_getDefaultTimeZone(result: *mut u16, capacity: i32, status: *mut UErrorCode) -> i32;
    #[link_name = "ucal_setDefaultTimeZone_74"]
    fn ucal_setDefaultTimeZone(zone_id: *const u16, status: *mut UErrorCode);
    safe fn instanceof_function_slow(
        instance_ce: *mut zend_class_entry,
        ce: *mut zend_class_entry,
    ) -> bool; // timelib_tzinfo*, name@0
    safe fn zend_call_known_function(
        fn_: *mut ::core::ffi::c_void,
        object: *mut ::core::ffi::c_void,
        called_scope: *mut zend_class_entry,
        retval: *mut zval,
        param_count: u32,
        params: *mut zval,
        named_params: *mut ::core::ffi::c_void,
    );
}

/// SysV x86_64 va_list fabrication for umsg_vformat: the C API
/// takes a va_list; Rust cannot build one portably, so we lay
/// out the register save area (6 gp slots, then 8 xmm slots)
/// plus an overflow area exactly as the ABI specifies.
#[repr(C)]
pub struct VaListTag {
    gp_offset: u32,
    fp_offset: u32,
    overflow_arg_area: *mut ::core::ffi::c_void,
    reg_save_area: *mut ::core::ffi::c_void,
}
enum VarArg {
    Gp(u64),
    Fp(f64),
}
struct FabricatedVaList {
    tag: VaListTag,
    reg_save: [u64; 6 + 16],
    overflow: Vec<u64>,
}
impl FabricatedVaList {
    fn new(args: &[VarArg]) -> Self {
        let mut reg_save = [0u64; 22];
        let mut overflow: Vec<u64> = Vec::new();
        let mut gp = 0usize;
        let mut fp = 0usize;
        for arg in args {
            match arg {
                VarArg::Gp(v) => {
                    if gp < 6 {
                        reg_save[gp] = *v;
                        gp += 1;
                    } else {
                        overflow.push(*v);
                    }
                }
                VarArg::Fp(v) => {
                    if fp < 8 {
                        reg_save[6 + fp * 2] = v.to_bits();
                        fp += 1;
                    } else {
                        overflow.push(v.to_bits());
                    }
                }
            }
        }
        let mut this = FabricatedVaList {
            tag: VaListTag {
                gp_offset: 0,
                fp_offset: 48,
                overflow_arg_area: ::core::ptr::null_mut(),
                reg_save_area: ::core::ptr::null_mut(),
            },
            reg_save,
            overflow,
        };
        this.tag.reg_save_area = this.reg_save.as_mut_ptr() as *mut ::core::ffi::c_void;
        this.tag.overflow_arg_area = if this.overflow.is_empty() {
            ::core::ptr::null_mut()
        } else {
            this.overflow.as_mut_ptr() as *mut ::core::ffi::c_void
        };
        this
    }
    fn as_mut_ptr(&mut self) -> *mut VaListTag {
        // Refresh pointers in case the struct moved.
        self.tag.reg_save_area = self.reg_save.as_mut_ptr() as *mut ::core::ffi::c_void;
        if !self.overflow.is_empty() {
            self.tag.overflow_arg_area = self.overflow.as_mut_ptr() as *mut ::core::ffi::c_void;
        }
        &raw mut self.tag
    }
}

pub static MessageFormatter_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
static MESSAGEFORMATTER_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(zend_object_handlers {
    offset: 0,
    _pad: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    rest: [::core::ptr::null_mut(); 22],
});

fn msg_fetch(object: *mut zval) -> *mut msg_object_layout {
    unsafe {
    ((*object).value.ptr as *mut u8).sub(MSG_OBJECT_ZO_OFFSET) as *mut msg_object_layout
    }
}
fn msg_as_intl(mfo: *mut msg_object_layout) -> *mut intl_object_layout {
    mfo as *mut intl_object_layout
}
fn msg_err_ptr(mfo: &mut msg_object_layout) -> *mut intl_error_layout {
    &raw mut (*mfo).err
}
fn msg_err_code(mfo: &mut msg_object_layout) -> UErrorCode {
    (*mfo).err.code
}
fn msg_err_code_ptr(mfo: &mut msg_object_layout) -> *mut UErrorCode {
    &raw mut (*mfo).err.code
}
/// MSG_FORMAT_METHOD_FETCH_OBJECT
fn msg_fetch_constructed(object: *mut zval) -> *mut msg_object_layout {
    unsafe {
    let mfo = msg_fetch(object);
    intl_error_reset(msg_err_ptr(&mut *(mfo)) as *mut intl_error);
    if php_zend_type_core::ptr_is_absent((*mfo).umsgf.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Found unconstructed MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    mfo
    }
}
fn msg_orig_pattern(mfo: *mut msg_object_layout) -> Vec<u8> {
    unsafe {
    if php_zend_type_core::ptr_is_absent((*mfo).orig_format.is_null()) {
        return Vec::new();
    }
    std::slice::from_raw_parts(
        (*mfo).orig_format as *const u8,
        (*mfo).orig_format_len as usize,
    )
    .to_vec()
    }
}
fn msg_frozen_tz(mfo: *mut msg_object_layout) -> Option<Vec<u8>> {
    unsafe {
    if php_zend_type_core::ptr_is_absent((*mfo).arg_types.is_null()) {
        None
    } else {
        let s = (*mfo).arg_types as *mut zend_string;
        Some(std::slice::from_raw_parts(zstr_val(s) as *const u8, zstr_len(s)).to_vec())
    }
    }
}

// ---- msgformat_data.cpp ----

fn msgformat_data_init(mfo: *mut msg_object_layout) {
    unsafe {
    (*mfo).umsgf = ::core::ptr::null_mut();
    (*mfo).orig_format = ::core::ptr::null_mut();
    (*mfo).orig_format_len = 0;
    (*mfo).arg_types = ::core::ptr::null_mut();
    (*mfo).tz_set = 0;
    intl_error_reset(msg_err_ptr(&mut *(mfo)) as *mut intl_error);
    }
}
fn msgformat_data_free(mfo: *mut msg_object_layout) {
    unsafe {
    if php_zend_type_core::ptr_is_present((*mfo).umsgf.is_null()) {
        umsg_close((*mfo).umsgf);
    }
    if php_zend_type_core::ptr_is_present((*mfo).orig_format.is_null()) {
        _efree((*mfo).orig_format as *mut ::core::ffi::c_void);
        (*mfo).orig_format = ::core::ptr::null_mut();
    }
    if php_zend_type_core::ptr_is_present((*mfo).arg_types.is_null()) {
        // Frozen timezone zend_string (arg_types repurposed).
        zend_string_release_ex((*mfo).arg_types as *mut zend_string, false);
        (*mfo).arg_types = ::core::ptr::null_mut();
    }
    (*mfo).umsgf = ::core::ptr::null_mut();
    (*mfo).tz_set = 0;
    intl_error_reset(msg_err_ptr(&mut *(mfo)) as *mut intl_error);
    }
}

// ---- msgformat_class.cpp ----

fn messageformatter_object_free(object: *mut ::core::ffi::c_void) {
    {
    let mfo = (object as *mut u8).wrapping_sub(MSG_OBJECT_ZO_OFFSET) as *mut msg_object_layout;
    zend_object_std_dtor(object);
    msgformat_data_free(mfo);
    }
}
fn msg_alloc_object(ce: *mut zend_class_entry) -> *mut msg_object_layout {
    {
    let intern = zend_object_alloc(MSG_OBJECT_SIZE, ce) as *mut msg_object_layout;
    msgformat_data_init(intern);
    let zo = (intern as *mut u8).wrapping_add(MSG_OBJECT_ZO_OFFSET) as *mut ::core::ffi::c_void;
    zend_object_std_init(zo, ce);
    object_properties_init(zo, ce);
    intern
    }
}
fn messageformatter_object_create(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    let intern = msg_alloc_object(ce);
    (intern as *mut u8).wrapping_add(MSG_OBJECT_ZO_OFFSET) as *mut ::core::ffi::c_void
    }
fn messageformatter_object_clone(
    object: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mfo = (object as *mut u8).sub(MSG_OBJECT_ZO_OFFSET) as *mut msg_object_layout;
    let ce = *((object as *const u8).add(16) as *const *mut zend_class_entry);
    let new_mfo = msg_alloc_object(ce);
    let new_zo = (new_mfo as *mut u8).add(MSG_OBJECT_ZO_OFFSET) as *mut ::core::ffi::c_void;
    zend_objects_clone_members(new_zo, object);
    if php_zend_type_core::ptr_is_present((*mfo).orig_format.is_null()) {
        (*new_mfo).orig_format = _estrndup((*mfo).orig_format, (*mfo).orig_format_len as usize);
        (*new_mfo).orig_format_len = (*mfo).orig_format_len;
    }
    (*new_mfo).tz_set = (*mfo).tz_set;
    if php_zend_type_core::ptr_is_present((*mfo).arg_types.is_null()) {
        (*new_mfo).arg_types = zstr_copy((*mfo).arg_types as *mut zend_string)
            as *mut ::core::ffi::c_void;
    }
    if php_zend_type_core::ptr_is_present((*mfo).umsgf.is_null()) {
        let mut error: UErrorCode = U_ZERO_ERROR;
        (*new_mfo).umsgf = umsg_clone((*mfo).umsgf, &raw mut error);
        if php_zend_type_core::value_is_positive(error) {
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Failed to clone MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot clone uninitialized MessageFormatter\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }
    new_zo
    }
}

// ---- msgformat.cpp ----

fn msgfmt_ctor(execute_data: *mut zend_execute_data, return_value: *mut zval) -> i32 {
    unsafe {
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut pattern_len: usize = 0;
    let mut spattern: *mut u16 = ::core::ptr::null_mut();
    let mut spattern_len: i32 = 0;
    let mut parse_error = UParseError { line: 0, offset: 0, pre_context: [0; 16], post_context: [0; 16] };
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"ss\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale,
        &raw mut locale_len,
        &raw mut pattern,
        &raw mut pattern_len,
    ) == FAILURE
    {
        return FAILURE;
    }
    if intl_check_locale_len(locale_len) {
        return FAILURE;
    }
    let mfo = msg_fetch(return_value);
    intl_error_reset(msg_err_ptr(&mut *(mfo)) as *mut intl_error);
    if php_zend_type_core::ptr_is_present(pattern.is_null()) && php_zend_type_core::value_is_positive(pattern_len) {
        intl_convert_utf8_to_utf16(&raw mut spattern, &raw mut spattern_len, pattern, pattern_len, msg_err_code_ptr(&mut *(mfo)));
        if ctor_check_status(msg_as_intl(mfo), b"error converting pattern to UTF-16\0") {
            return FAILURE;
        }
    }
    if php_zend_type_core::value_is_zero(locale_len) {
        locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    let umsgf = umsg_open(spattern, spattern_len, locale, &raw mut parse_error, msg_err_code_ptr(&mut *(mfo)));
    if php_zend_type_core::ptr_is_present(spattern.is_null()) {
        _efree(spattern as *mut ::core::ffi::c_void);
    }
    if msg_err_code(&mut *(mfo)) <= 0 {
        if php_zend_type_core::ptr_is_present((*mfo).orig_format.is_null()) {
            msgformat_data_free(mfo);
        }
        (*mfo).orig_format = _estrndup(pattern, pattern_len);
        (*mfo).orig_format_len = pattern_len as u64;
        (*mfo).tz_set = 0;
        (*mfo).umsgf = umsgf;
    } else if php_zend_type_core::ptr_is_present(umsgf.is_null()) {
        umsg_close(umsgf);
    }
    if msg_err_code(&mut *(mfo)) == U_PATTERN_SYNTAX_ERROR {
        let mut parse_error_str = intl_parse_error_to_string(&raw mut parse_error);
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        let detail = if php_zend_type_core::ptr_is_absent(parse_error_str.s.is_null()) {
            b"unknown parser error\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            zstr_val(parse_error_str.s)
        };
        zend_spprintf(&raw mut msg, 0, b"pattern syntax error (%s)\0".as_ptr() as *const ::core::ffi::c_char, detail);
        if php_zend_type_core::ptr_is_present(parse_error_str.s.is_null()) { zend_string_release_ex(parse_error_str.s, false); }
        intl_error_set_code(::core::ptr::null_mut(), msg_err_code(&mut *(mfo)));
        intl_errors_set_custom_msg(msg_err_ptr(&mut *(mfo)), msg);
        _efree(msg as *mut ::core::ffi::c_void);
        return FAILURE;
    }
    if ctor_check_status(msg_as_intl(mfo), b"message formatter creation failed\0") {
        return FAILURE;
    }
    SUCCESS
    }
}
#[no_mangle]

pub fn zif_msgfmt_create(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    object_init_ex(return_value, MessageFormatter_ce_ptr.get());
    if msgfmt_ctor(execute_data, return_value) == FAILURE {
        zval_ptr_dtor(return_value);
        retval_null(&mut *(return_value));
    }
    }
}

pub fn zim_MessageFormatter___construct(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let globals = intl_globals.as_ptr() as *mut u8;
    let old_use_exception = *globals.add(56);
    let old_error_level = *(globals.add(48) as *const i64);
    *globals.add(56) = 1;
    *(globals.add(48) as *mut i64) = 0;
    let this = this_ptr(execute_data);
    msgfmt_ctor(execute_data, this);
    *globals.add(56) = old_use_exception;
    *(globals.add(48) as *mut i64) = old_error_level;
    }
}
#[no_mangle]

pub fn zif_msgfmt_get_error_code(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"O\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, MessageFormatter_ce_ptr.get()) == FAILURE {
        return;
    }
    let mfo = msg_fetch(object);
    retval_long(&mut *(return_value), msg_err_code(&mut *(mfo)) as i64);
    }
}
#[no_mangle]

pub fn zif_msgfmt_get_error_message(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"O\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, MessageFormatter_ce_ptr.get()) == FAILURE {
        return;
    }
    let mfo = msg_fetch(object);
    let message = intl_error_get_message(msg_err_ptr(&mut *(mfo)));
    retval_str(return_value, message);
    }
}

// ---- msgformat_attr.cpp ----
#[no_mangle]

pub fn zif_msgfmt_get_pattern(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"O\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, MessageFormatter_ce_ptr.get()) == FAILURE {
        return;
    }
    let mfo = msg_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(mfo.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*mfo).orig_format.is_null()) {
        retval_stringl(return_value, (*mfo).orig_format, (*mfo).orig_format_len as usize);
    } else {
        retval_bool(&mut *(return_value), false);
    }
    }
}
#[no_mangle]

pub fn zif_msgfmt_set_pattern(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut value_len: usize = 0;
    let mut spattern_len: i32 = 0;
    let mut spattern: *mut u16 = ::core::ptr::null_mut();
    let mut spattern_error = UParseError { line: 0, offset: 0, pre_context: [0; 16], post_context: [0; 16] };
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"Os\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, MessageFormatter_ce_ptr.get(), &raw mut value, &raw mut value_len) == FAILURE {
        return;
    }
    let mfo = msg_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(mfo.is_null()) {
        return;
    }
    intl_convert_utf8_to_utf16(&raw mut spattern, &raw mut spattern_len, value, value_len, msg_err_code_ptr(&mut *(mfo)));
    if check_status(msg_as_intl(mfo), b"Error converting pattern to UTF-16\0", return_value) {
        return;
    }
    // Upstream clones the MessageFormat and applyPattern()s the
    // clone so a bad pattern preserves the old state; the C API
    // equivalent is umsg_clone + umsg_applyPattern on the clone.
    let mut clone_status: UErrorCode = U_ZERO_ERROR;
    let new_mf = umsg_clone((*mfo).umsgf, &raw mut clone_status);
    if php_zend_type_core::ptr_is_absent(new_mf.is_null()) || php_zend_type_core::value_is_positive(clone_status) {
        *msg_err_code_ptr(&mut *(mfo)) = U_MEMORY_ALLOCATION_ERROR;
    } else {
        umsg_applyPattern(new_mf, spattern, spattern_len, &raw mut spattern_error, msg_err_code_ptr(&mut *(mfo)));
    }
    if php_zend_type_core::ptr_is_present(spattern.is_null()) {
        _efree(spattern as *mut ::core::ffi::c_void);
    }
    if msg_err_code(&mut *(mfo)) > 0 {
        if php_zend_type_core::ptr_is_present(new_mf.is_null()) {
            umsg_close(new_mf);
        }
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        zend_spprintf(&raw mut msg, 0, b"Error setting symbol value at line %d, offset %d\0".as_ptr() as *const ::core::ffi::c_char, spattern_error.line, spattern_error.offset);
        intl_error_set_code(::core::ptr::null_mut(), msg_err_code(&mut *(mfo)));
        intl_errors_set_custom_msg(msg_err_ptr(&mut *(mfo)), msg);
        _efree(msg as *mut ::core::ffi::c_void);
        retval_bool(&mut *(return_value), false);
        return;
    }
    umsg_close((*mfo).umsgf);
    (*mfo).umsgf = new_mf;
    (*mfo).tz_set = 0;
    if php_zend_type_core::ptr_is_present((*mfo).orig_format.is_null()) {
        _efree((*mfo).orig_format as *mut ::core::ffi::c_void);
    }
    (*mfo).orig_format = _estrndup(value, value_len);
    (*mfo).orig_format_len = value_len as u64;
    if php_zend_type_core::ptr_is_present((*mfo).arg_types.is_null()) {
        zend_string_release_ex((*mfo).arg_types as *mut zend_string, false);
        (*mfo).arg_types = ::core::ptr::null_mut();
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_msgfmt_get_locale(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"O\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, MessageFormatter_ce_ptr.get()) == FAILURE {
        return;
    }
    let mfo = msg_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(mfo.is_null()) {
        return;
    }
    let loc = umsg_getLocale((*mfo).umsgf);
    retval_stringl(return_value, loc, libc_strlen(loc));
    }
}

// ---- msgformat_helpers.cpp: argument type derivation ----

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ArgType {
    Str,
    Double,
    Long,
    Int64,
    Date,
}

struct ArgOcc {
    name: Vec<u8>,
    name_end: usize,        // offset just past the name token
    type_name: Option<Vec<u8>>,
    style: Option<(usize, usize)>, // style byte range in pattern
    end: usize,             // offset just past the closing '}'
    arg_type: ArgType,
}

fn is_name_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$'
}
fn is_named(name: &[u8]) -> bool {
    !name.iter().all(|c| c.is_ascii_digit())
}
fn trim(p: &[u8]) -> &[u8] {
    let mut s = 0;
    let mut e = p.len();
    while s < e && (p[s] == b' ' || p[s] == b'\t' || p[s] == b'\n' || p[s] == b'\r') {
        s += 1;
    }
    while e > s && (p[e - 1] == b' ' || p[e - 1] == b'\t' || p[e - 1] == b'\n' || p[e - 1] == b'\r') {
        e -= 1;
    }
    &p[s..e]
}

/// Find the '}' matching the '{' at `start`, honoring ICU
/// apostrophe quoting (DOUBLE_OPTIONAL). Returns offset of '}'.
fn find_matching_brace(p: &[u8], start: usize, limit: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = start;
    while i < limit {
        match p[i] {
            b'\'' => {
                if i + 1 < limit && p[i + 1] == b'\'' {
                    i += 2;
                } else if i + 1 < limit && matches!(p[i + 1], b'{' | b'}' | b'#' | b'|') {
                    // Quoted literal until next single apostrophe.
                    i += 1;
                    while i < limit {
                        if p[i] == b'\'' {
                            if i + 1 < limit && p[i + 1] == b'\'' {
                                i += 2;
                            } else {
                                i += 1;
                                break;
                            }
                        } else {
                            i += 1;
                        }
                    }
                } else {
                    i += 1;
                }
            }
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                if php_zend_type_core::value_is_zero(depth) {
                    return Some(i);
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    None
}

/// Parse an argument occurrence starting at p[start] == '{'.
fn parse_arg(p: &[u8], start: usize, limit: usize) -> Option<ArgOcc> {
    let close = find_matching_brace(p, start, limit)?;
    let mut i = start + 1;
    while i < close && p[i] == b' ' {
        i += 1;
    }
    let name_start = i;
    while i < close && is_name_char(p[i]) {
        i += 1;
    }
    if i == name_start {
        return None;
    }
    let name = p[name_start..i].to_vec();
    let name_end = i;
    while i < close && p[i] == b' ' {
        i += 1;
    }
    let mut type_name = None;
    let mut style = None;
    if i < close && p[i] == b',' {
        i += 1;
        while i < close && p[i] == b' ' {
            i += 1;
        }
        let ts = i;
        while i < close && p[i].is_ascii_alphabetic() {
            i += 1;
        }
        type_name = Some(p[ts..i].to_vec());
        while i < close && p[i] == b' ' {
            i += 1;
        }
        if i < close && p[i] == b',' {
            style = Some((i + 1, close));
        }
    }
    let arg_type = arg_type_of(&name, type_name.as_deref(), style.map(|(s, e)| &p[s..e]));
    Some(ArgOcc {
        name,
        name_end,
        type_name,
        style,
        end: close + 1,
        arg_type,
    })
}

fn arg_type_of(name: &[u8], type_name: Option<&[u8]>, style: Option<&[u8]>) -> ArgType {
    match type_name {
        None => ArgType::Str,
        Some(b"number") => {
            if style.map(|s| trim(s) == b"integer").unwrap_or(false) {
                if is_named(name) {
                    ArgType::Int64
                } else {
                    ArgType::Long
                }
            } else {
                ArgType::Double
            }
        }
        Some(b"date") | Some(b"time") => ArgType::Date,
        Some(b"spellout") | Some(b"ordinal") | Some(b"duration") | Some(b"plural")
        | Some(b"choice") | Some(b"selectordinal") => ArgType::Double,
        _ => ArgType::Str, // select and (already rejected) others
    }
}

/// Split a plural/select/selectordinal style into its
/// submessage ranges: [offset:N] (selector {message})*
fn complex_submessages(p: &[u8], range: (usize, usize)) -> Vec<(usize, usize)> {
    let (mut i, end) = range;
    let mut out = Vec::new();
    while i < end {
        while i < end && p[i] == b' ' {
            i += 1;
        }
        if i >= end {
            break;
        }
        if p[i..end].starts_with(b"offset:") {
            while i < end && p[i] != b' ' && p[i] != b'{' {
                i += 1;
            }
            continue;
        }
        // Selector token up to '{' (may contain =<digits>, keyword).
        while i < end && p[i] != b'{' {
            i += 1;
        }
        if i >= end {
            break;
        }
        match find_matching_brace(p, i, end) {
            Some(close) => {
                out.push((i + 1, close));
                i = close + 1;
            }
            None => break,
        }
    }
    out
}

/// Split a choice style into (limit_text, message_range) parts.
fn choice_parts(p: &[u8], range: (usize, usize)) -> Vec<(Vec<u8>, (usize, usize))> {
    let (start, end) = range;
    let mut segments = Vec::new();
    let mut seg_start = start;
    let mut i = start;
    while i < end {
        match p[i] {
            b'\'' => {
                if i + 1 < end && p[i + 1] == b'\'' {
                    i += 2;
                } else if i + 1 < end && matches!(p[i + 1], b'{' | b'}' | b'#' | b'|') {
                    i += 1;
                    while i < end {
                        if p[i] == b'\'' {
                            if i + 1 < end && p[i + 1] == b'\'' {
                                i += 2;
                            } else {
                                i += 1;
                                break;
                            }
                        } else {
                            i += 1;
                        }
                    }
                } else {
                    i += 1;
                }
            }
            b'{' => {
                i = find_matching_brace(p, i, end).map(|c| c + 1).unwrap_or(end);
            }
            b'|' => {
                segments.push((seg_start, i));
                seg_start = i + 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    segments.push((seg_start, end));
    let mut out = Vec::new();
    for (s, e) in segments {
        // Limit: number then '#', '<' or the <= sign (U+2264).
        let mut j = s;
        let mut sep_end = None;
        while j < e {
            if p[j] == b'#' || p[j] == b'<' {
                sep_end = Some(j + 1);
                break;
            }
            if p[j..e].starts_with("≤".as_bytes()) {
                sep_end = Some(j + 3);
                break;
            }
            j += 1;
        }
        match sep_end {
            Some(se) => out.push((p[s..j].to_vec(), (se, e))),
            None => out.push((Vec::new(), (s, e))),
        }
    }
    out
}

/// Collect arg name -> type over a message range, recursing
/// into complex submessages. Returns true on a named-argument
/// type inconsistency.
fn collect_types(
    p: &[u8],
    range: (usize, usize),
    types: &mut BTreeMap<Vec<u8>, ArgType>,
) -> bool {
    let mut inconsistent = false;
    let (mut i, end) = range;
    while i < end {
        match p[i] {
            b'\'' => {
                if i + 1 < end && p[i + 1] == b'\'' {
                    i += 2;
                } else if i + 1 < end && matches!(p[i + 1], b'{' | b'}' | b'#' | b'|') {
                    i += 1;
                    while i < end {
                        if p[i] == b'\'' {
                            if i + 1 < end && p[i + 1] == b'\'' {
                                i += 2;
                            } else {
                                i += 1;
                                break;
                            }
                        } else {
                            i += 1;
                        }
                    }
                } else {
                    i += 1;
                }
            }
            b'{' => match parse_arg(p, i, end) {
                Some(occ) => {
                    match types.get(&occ.name) {
                        Some(&existing) if existing != occ.arg_type => {
                            if is_named(&occ.name) {
                                inconsistent = true;
                            }
                        }
                        Some(_) => {}
                        None => {
                            types.insert(occ.name.clone(), occ.arg_type);
                        }
                    }
                    if let (Some(t), Some(style)) = (&occ.type_name, occ.style) {
                        match t.as_slice() {
                            b"plural" | b"select" | b"selectordinal" => {
                                for sub in complex_submessages(p, style) {
                                    if collect_types(p, sub, types) {
                                        inconsistent = true;
                                    }
                                }
                            }
                            b"choice" => {
                                for (_, sub) in choice_parts(p, style) {
                                    if collect_types(p, sub, types) {
                                        inconsistent = true;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    i = occ.end;
                }
                None => i += 1,
            },
            _ => i += 1,
        }
    }
    inconsistent
}

fn pattern_has_date_arg(p: &[u8]) -> bool {
    let mut types = BTreeMap::new();
    collect_types(p, (0, p.len()), &mut types);
    types.values().any(|t| *t == ArgType::Date)
}

// ---- common/common_date.cpp intl_zval_to_millis ----

/// Sets *err_code and a custom message on failure.
fn intl_zval_to_millis(
    date: *mut zval,
    err: *mut intl_error_layout,
    err_code: *mut UErrorCode,
) -> f64 {
    unsafe {
    let date = zval_deref(date);
    match (*date).u1 & 0xff {
        IS_STRING => {
            let s = (*date).value.str_0;
            let mut lval: i64 = 0;
            let mut dval: f64 = 0.0;
            let mut oflow: i32 = 0;
            let mut trailing = false;
            let rc = _is_numeric_string_ex(
                zstr_val(s),
                zstr_len(s),
                &raw mut lval,
                &raw mut dval,
                false,
                &raw mut oflow,
                &raw mut trailing,
            );
            if rc as u32 == IS_LONG {
                return lval as f64 * 1000.0;
            }
            if rc as u32 == IS_DOUBLE {
                return dval * 1000.0;
            }
            let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
            zend_spprintf(&raw mut msg, 0, b"string '%s' is not numeric, which would be required for it to be a valid date\0".as_ptr() as *const ::core::ffi::c_char, zstr_val(s));
            intl_errors_set(err, U_ILLEGAL_ARGUMENT_ERROR, msg);
            _efree(msg as *mut ::core::ffi::c_void);
            *err_code = U_ILLEGAL_ARGUMENT_ERROR;
            0.0
        }
        IS_LONG => (*date).value.lval as f64 * 1000.0,
        IS_DOUBLE => f64::from_bits((*date).value.lval as u64) * 1000.0,
        IS_OBJECT => {
            let obj = (*date).value.ptr as *mut u8;
            let ce = *(obj.add(16) as *const *mut zend_class_entry);
            if php_zend_type_core::ptr_is_present(ce.is_null()) && instanceof_function_slow(ce, php_date_get_interface_ce()) {
                // php_date_obj { timelib_time *time; zend_object std; }
                let time_ptr = *(obj.sub(8) as *const *mut u8);
                if php_zend_type_core::ptr_is_absent(time_ptr.is_null()) {
                    // Uninitialized DateTime object.
                    let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
                    zend_spprintf(&raw mut msg, 0, b"DateTime object is not correctly initialized\0".as_ptr() as *const ::core::ffi::c_char);
                    intl_errors_set(err, U_ILLEGAL_ARGUMENT_ERROR, msg);
                    _efree(msg as *mut ::core::ffi::c_void);
                    *err_code = U_ILLEGAL_ARGUMENT_ERROR;
                    return 0.0;
                }
                // getTimestamp() via the class function table.
                let fn_table = (ce as *mut u8).add(64) as *const zend_array; // ce->function_table
                let func = zend_hash_str_find_ptr(
                    fn_table,
                    b"gettimestamp\0".as_ptr() as *const ::core::ffi::c_char,
                    12,
                );
                let mut retval = zval { value: zend_value { lval: 0 }, u1: IS_UNDEF, u2: 0 };
                if php_zend_type_core::ptr_is_present(func.is_null()) {
                    zend_call_known_function(
                        func,
                        obj as *mut ::core::ffi::c_void,
                        ce,
                        &raw mut retval,
                        0,
                        ::core::ptr::null_mut(),
                        ::core::ptr::null_mut(),
                    );
                }
                if !eg_exception().is_null() {
                    return 0.0;
                }
                let ts = if retval.u1 & 0xff == IS_LONG { retval.value.lval } else { 0 };
                // timelib_time.us (microseconds) at offset 48.
                let us = *(time_ptr.add(48) as *const i64);
                ts as f64 * 1000.0 + (us / 1000) as f64
            } else if php_zend_type_core::ptr_is_present(ce.is_null())
                && crate::ext_intl_stage5_common::instanceof_ce(
                    ce,
                    crate::ext_intl_stage5_handlers::calendar_ce(),
                )
            {
                // Calendar_object: handle (UCalendar*) at zo-8.
                let handle = *(obj.sub(8) as *const *mut crate::ext_intl_stage5_common::UCalendar);
                if php_zend_type_core::ptr_is_absent(handle.is_null()) {
                    intl_errors_set(err, U_ILLEGAL_ARGUMENT_ERROR, b"IntlCalendar object is not properly constructed\0".as_ptr() as *const ::core::ffi::c_char);
                    *err_code = U_ILLEGAL_ARGUMENT_ERROR;
                    return 0.0;
                }
                let mut status: UErrorCode = U_ZERO_ERROR;
                let rv = crate::ext_intl_stage5_common::ucal_getMillis(handle, &raw mut status);
                if php_zend_type_core::value_is_positive(status) {
                    intl_errors_set(err, status, b"call to internal Calendar::getTime() has failed\0".as_ptr() as *const ::core::ffi::c_char);
                    *err_code = status;
                }
                rv
            } else {
                intl_errors_set(err, U_ILLEGAL_ARGUMENT_ERROR, b"invalid object type for date/time (only IntlCalendar and DateTimeInterface permitted)\0".as_ptr() as *const ::core::ffi::c_char);
                *err_code = U_ILLEGAL_ARGUMENT_ERROR;
                0.0
            }
        }
        _ => {
            intl_errors_set(err, U_ILLEGAL_ARGUMENT_ERROR, b"invalid PHP type for date\0".as_ptr() as *const ::core::ffi::c_char);
            *err_code = U_ILLEGAL_ARGUMENT_ERROR;
            0.0
        }
    }
    }
}

// ---- msgformat_format.cpp + helpers conversion loop ----

enum Converted {
    Str(Vec<u8>), // UTF-8 bytes (may contain NUL)
    Double(f64),
    Long(i32),
    Int64(i64),
    Date(f64),
}
impl Converted {
    fn as_double(&self) -> f64 {
        match self {
            Converted::Double(v) | Converted::Date(v) => *v,
            Converted::Long(v) => *v as f64,
            Converted::Int64(v) => *v as f64,
            Converted::Str(s) => {
                let text = String::from_utf8_lossy(s);
                text.trim_start().parse::<f64>().unwrap_or(0.0)
            }
        }
    }
    fn as_int64(&self) -> i64 {
        match self {
            Converted::Long(v) => *v as i64,
            Converted::Int64(v) => *v,
            Converted::Double(v) | Converted::Date(v) => *v as i64,
            Converted::Str(_) => self.as_double() as i64,
        }
    }
    fn as_string_bytes(&self) -> Vec<u8> {
        match self {
            Converted::Str(s) => s.clone(),
            Converted::Long(v) => v.to_string().into_bytes(),
            Converted::Int64(v) => v.to_string().into_bytes(),
            Converted::Double(v) | Converted::Date(v) => {
                // PHP float-to-string, precision 14.
                unsafe {
                    let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
                    zend_spprintf(&raw mut msg, 0, b"%.*G\0".as_ptr() as *const ::core::ffi::c_char, 14i32, *v);
                    let bytes = std::slice::from_raw_parts(msg as *const u8, libc_strlen(msg)).to_vec();
                    _efree(msg as *mut ::core::ffi::c_void);
                    bytes
                }
            }
        }
    }
}

fn set_err_msg(
    mfo: *mut msg_object_layout,
    code: UErrorCode,
    fmt: &[u8],
    arg: *const ::core::ffi::c_char,
) {
    unsafe {
    if php_zend_type_core::ptr_is_absent(arg.is_null()) {
        intl_errors_set(msg_err_ptr(&mut *(mfo)), code, fmt.as_ptr() as *const ::core::ffi::c_char);
    } else {
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        zend_spprintf(&raw mut msg, 0, fmt.as_ptr() as *const ::core::ffi::c_char, arg);
        intl_errors_set(msg_err_ptr(&mut *(mfo)), code, msg);
        _efree(msg as *mut ::core::ffi::c_void);
    }
    *msg_err_code_ptr(&mut *(mfo)) = code;
    }
}

/// Convert one provided argument (helpers.cpp switch). Returns
/// None when an error/exception was set.
fn convert_arg(
    mfo: *mut msg_object_layout,
    key_name: &[u8],
    elem: *mut zval,
    arg_type: Option<ArgType>,
) -> Option<Converted> {
    unsafe {
    let elem = zval_deref(elem);
    let key_c = {
        let mut v = key_name.to_vec();
        v.push(0);
        v
    };
    match arg_type {
        Some(ArgType::Str) => {
            let (str_val, tmp) = zval_get_tmp_string(elem);
            if !eg_exception().is_null() {
                zend_tmp_string_release(tmp);
                return None;
            }
            let bytes = std::slice::from_raw_parts(zstr_val(str_val) as *const u8, zstr_len(str_val)).to_vec();
            zend_tmp_string_release(tmp);
            // Validate UTF-8 like intl_convert_utf8_to_utf16.
            let mut ustr: *mut u16 = ::core::ptr::null_mut();
            let mut ulen: i32 = 0;
            let mut status: UErrorCode = U_ZERO_ERROR;
            intl_convert_utf8_to_utf16(&raw mut ustr, &raw mut ulen, bytes.as_ptr() as *const ::core::ffi::c_char, bytes.len(), &raw mut status);
            if php_zend_type_core::ptr_is_present(ustr.is_null()) {
                _efree(ustr as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::value_is_positive(status) {
                let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
                let mut value_c = bytes.clone();
                value_c.push(0);
                zend_spprintf(&raw mut msg, 0, b"Invalid UTF-8 data in string argument: '%s'\0".as_ptr() as *const ::core::ffi::c_char, value_c.as_ptr() as *const ::core::ffi::c_char);
                intl_errors_set(msg_err_ptr(&mut *(mfo)), status, msg);
                _efree(msg as *mut ::core::ffi::c_void);
                *msg_err_code_ptr(&mut *(mfo)) = status;
                return None;
            }
            Some(Converted::Str(bytes))
        }
        Some(ArgType::Double) => Some(Converted::Double(zval_get_double(elem))),
        Some(ArgType::Long) => {
            let ty = (*elem).u1 & 0xff;
            if ty == IS_DOUBLE {
                let d = f64::from_bits((*elem).value.lval as u64);
                if d > i32::MAX as f64 || d < i32::MIN as f64 {
                    set_err_msg(mfo, U_ILLEGAL_ARGUMENT_ERROR, b"Found PHP float with absolute value too large for 32 bit integer argument\0", ::core::ptr::null());
                    return None;
                }
                Some(Converted::Long(d as i32))
            } else if ty == IS_LONG {
                let l = (*elem).value.lval;
                if !crate::intl_core::int32_arg_valid(l) {
                    set_err_msg(mfo, U_ILLEGAL_ARGUMENT_ERROR, b"Found PHP integer with absolute value too large for 32 bit integer argument\0", ::core::ptr::null());
                    return None;
                }
                Some(Converted::Long(l as i32))
            } else if ty == IS_STRING {
                Some(Converted::Long(zval_get_double(elem) as i32))
            } else {
                Some(Converted::Long(zval_get_long(elem) as i32))
            }
        }
        Some(ArgType::Int64) => {
            let ty = (*elem).u1 & 0xff;
            if ty == IS_DOUBLE {
                let d = f64::from_bits((*elem).value.lval as u64);
                if d > 9223372036854775807f64 || d < i64::MIN as f64 {
                    set_err_msg(mfo, U_ILLEGAL_ARGUMENT_ERROR, b"Found PHP float with absolute value too large for 64 bit integer argument\0", ::core::ptr::null());
                    return None;
                }
                Some(Converted::Int64(d as i64))
            } else if ty == IS_STRING {
                Some(Converted::Int64(zval_get_double(elem) as i64))
            } else {
                Some(Converted::Int64(zval_get_long(elem)))
            }
        }
        Some(ArgType::Date) => {
            let mut status: UErrorCode = U_ZERO_ERROR;
            let millis = intl_zval_to_millis(elem, msg_err_ptr(&mut *(mfo)), &raw mut status);
            if php_zend_type_core::value_is_positive(status) {
                // Upstream wraps: the inner error message is
                // replaced by this one (a second throw while
                // use_exceptions is on).
                if !eg_exception().is_null() {
                    
                    zend_clear_exception();
                }
                set_err_msg(mfo, status, b"The argument for key '%s' cannot be used as a date or time\0", key_c.as_ptr() as *const ::core::ffi::c_char);
                return None;
            }
            if !eg_exception().is_null() {
                return None;
            }
            Some(Converted::Date(millis))
        }
        None => {
            // Extra argument not used by the pattern.
            match (*elem).u1 & 0xff {
                IS_DOUBLE => Some(Converted::Double(f64::from_bits((*elem).value.lval as u64))),
                IS_LONG => Some(Converted::Int64((*elem).value.lval)),
                IS_NULL | IS_FALSE => Some(Converted::Int64(0)),
                IS_TRUE => Some(Converted::Int64(1)),
                IS_STRING | IS_OBJECT => {
                    // String argument path (may throw / warn).
                    convert_arg(mfo, key_name, elem, Some(ArgType::Str))
                }
                _ => {
                    set_err_msg(mfo, U_ILLEGAL_ARGUMENT_ERROR, b"No strategy to convert the value given for the argument with key '%s' is available\0", key_c.as_ptr() as *const ::core::ffi::c_char);
                    None
                }
            }
        }
    }
    }
}

/// Rewrite the pattern to compact numbered arguments for
/// umsg_vformat: present arguments become {0},{1},... in
/// first-occurrence order; missing arguments become the quoted
/// literal '{name}' (what ICU leaves in the output); a named
/// integer outside int32 and a plain string containing NUL are
/// substituted as quoted literals (the C varargs interface
/// would truncate/misread them). Returns the effective pattern
/// and the compact (name, type) list.
fn rewrite_pattern(
    p: &[u8],
    provided: &BTreeMap<Vec<u8>, Converted>,
    locale: &[u8],
) -> (Vec<u8>, Vec<(Vec<u8>, ArgType)>) {
    let mut out = Vec::new();
    let mut compact: Vec<(Vec<u8>, ArgType)> = Vec::new();
    rewrite_message(p, (0, p.len()), provided, locale, &mut out, &mut compact);
    (out, compact)
}

fn quote_literal(out: &mut Vec<u8>, text: &[u8]) {
    // ICU DOUBLE_OPTIONAL quoting: an apostrophe only starts a
    // quoted literal before a syntax character, so escape
    // syntax characters individually and double apostrophes.
    for &c in text {
        match c {
            b'\'' => out.extend_from_slice(b"''"),
            b'{' | b'}' | b'#' | b'|' => {
                out.push(b'\'');
                out.push(c);
                out.push(b'\'');
            }
            _ => out.push(c),
        }
    }
}

/// Pre-format a named integer outside int32 with a DECIMAL
/// formatter (MAX_FRACTION_DIGITS=0), as ICU's integer number
/// subformat would render it.
fn format_int64_literal(locale: &[u8], value: i64) -> Vec<u8> {
    unsafe {
    unsafe extern "C" {
        #[link_name = "unum_open_74"]
        fn unum_open2(style: i32, pattern: *const u16, pattern_length: i32, locale: *const ::core::ffi::c_char, parse_error: *mut UParseError, status: *mut UErrorCode) -> *mut ::core::ffi::c_void;
        #[link_name = "unum_close_74"]
        fn unum_close2(fmt: *mut ::core::ffi::c_void);
        #[link_name = "unum_setAttribute_74"]
        fn unum_setAttribute2(fmt: *mut ::core::ffi::c_void, attr: i32, new_value: i32);
        #[link_name = "unum_formatInt64_74"]
        fn unum_formatInt642(fmt: *const ::core::ffi::c_void, number: i64, result: *mut u16, result_length: i32, position: *mut ::core::ffi::c_void, status: *mut UErrorCode) -> i32;
    }
    let mut locale_c = locale.to_vec();
    locale_c.push(0);
    let mut status: UErrorCode = U_ZERO_ERROR;
    // UNUM_DECIMAL = 1, UNUM_MAX_FRACTION_DIGITS = 6.
    let fmt = unum_open2(1, ::core::ptr::null(), 0, locale_c.as_ptr() as *const ::core::ffi::c_char, ::core::ptr::null_mut(), &raw mut status);
    if php_zend_type_core::ptr_is_absent(fmt.is_null()) || php_zend_type_core::value_is_positive(status) {
        if php_zend_type_core::ptr_is_present(fmt.is_null()) {
            unum_close2(fmt);
        }
        return value.to_string().into_bytes();
    }
    unum_setAttribute2(fmt, 6, 0);
    let mut buf = [0u16; 64];
    status = U_ZERO_ERROR;
    let len = unum_formatInt642(fmt, value, buf.as_mut_ptr(), 64, ::core::ptr::null_mut(), &raw mut status);
    let result = if php_zend_type_core::value_is_nonpositive(status) && php_zend_type_core::value_is_nonnegative(len) {
        let mut code: UErrorCode = U_ZERO_ERROR;
        let s = intl_convert_utf16_to_utf8(buf.as_ptr(), len, &raw mut code);
        if php_zend_type_core::ptr_is_absent(s.is_null()) {
            value.to_string().into_bytes()
        } else {
            let bytes = std::slice::from_raw_parts(zstr_val(s) as *const u8, zstr_len(s)).to_vec();
            zend_string_release_ex(s, false);
            bytes
        }
    } else {
        value.to_string().into_bytes()
    };
    unum_close2(fmt);
    result
    }
}

fn rewrite_message(
    p: &[u8],
    range: (usize, usize),
    provided: &BTreeMap<Vec<u8>, Converted>,
    locale: &[u8],
    out: &mut Vec<u8>,
    compact: &mut Vec<(Vec<u8>, ArgType)>,
) {
    let (mut i, end) = range;
    while i < end {
        if p[i] == b'\'' {
            // Copy apostrophe quoting verbatim; a quoted '{'
            // does not start an argument.
            if i + 1 < end && p[i + 1] == b'\'' {
                out.extend_from_slice(&p[i..i + 2]);
                i += 2;
            } else if i + 1 < end && matches!(p[i + 1], b'{' | b'}' | b'#' | b'|') {
                let start = i;
                i += 1;
                while i < end {
                    if p[i] == b'\'' {
                        if i + 1 < end && p[i + 1] == b'\'' {
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
                out.extend_from_slice(&p[start..i]);
            } else {
                out.push(p[i]);
                i += 1;
            }
            continue;
        }
        if p[i] == b'{' {
            if let Some(occ) = parse_arg(p, i, end) {
                rewrite_arg(p, &occ, provided, locale, out, compact);
                i = occ.end;
                continue;
            }
        }
        out.push(p[i]);
        i += 1;
    }
}

fn rewrite_arg(
    p: &[u8],
    occ: &ArgOcc,
    provided: &BTreeMap<Vec<u8>, Converted>,
    locale: &[u8],
    out: &mut Vec<u8>,
    compact: &mut Vec<(Vec<u8>, ArgType)>,
) {
    let value = match provided.get(&occ.name) {
        Some(v) => v,
        None => {
            // Missing argument: ICU leaves {name} in the output.
            out.push(b'\'');
            out.push(b'{');
            out.extend_from_slice(&occ.name);
            out.push(b'}');
            out.push(b'\'');
            return;
        }
    };
    // Literal substitutions for values the C varargs interface
    // cannot carry faithfully.
    if occ.arg_type == ArgType::Int64 {
        let v = value.as_int64();
        if !crate::intl_core::int32_arg_valid(v) {
            let text = { format_int64_literal(locale, v) };
            quote_literal(out, &text);
            return;
        }
    }
    if occ.type_name.is_none() {
        let bytes = value.as_string_bytes();
        if bytes.contains(&0) {
            quote_literal(out, &bytes);
            return;
        }
    }
    let idx = match compact.iter().position(|(n, _)| n == &occ.name) {
        Some(pos) => pos,
        None => {
            compact.push((occ.name.clone(), occ.arg_type));
            compact.len() - 1
        }
    };
    out.push(b'{');
    out.extend_from_slice(idx.to_string().as_bytes());
    match occ.style {
        None => {
            // Copy ", type" part verbatim (from name_end to '}').
            out.extend_from_slice(&p[occ.name_end..occ.end - 1]);
        }
        Some(style) => {
            out.extend_from_slice(&p[occ.name_end..style.0]);
            match occ.type_name.as_deref() {
                Some(b"plural") | Some(b"select") | Some(b"selectordinal") => {
                    rewrite_complex_style(p, style, provided, locale, out, compact);
                }
                Some(b"choice") => {
                    rewrite_choice_style(p, style, provided, locale, out, compact);
                }
                _ => out.extend_from_slice(&p[style.0..style.1]),
            }
        }
    }
    out.push(b'}');
}

fn rewrite_complex_style(
    p: &[u8],
    style: (usize, usize),
    provided: &BTreeMap<Vec<u8>, Converted>,
    locale: &[u8],
    out: &mut Vec<u8>,
    compact: &mut Vec<(Vec<u8>, ArgType)>,
) {
    let (mut i, end) = style;
    while i < end {
        // Copy selector / offset text up to the submessage '{'.
        let start = i;
        while i < end && p[i] != b'{' {
            i += 1;
        }
        out.extend_from_slice(&p[start..i]);
        if i >= end {
            break;
        }
        match find_matching_brace(p, i, end) {
            Some(close) => {
                out.push(b'{');
                rewrite_message(p, (i + 1, close), provided, locale, out, compact);
                out.push(b'}');
                i = close + 1;
            }
            None => {
                out.extend_from_slice(&p[i..end]);
                break;
            }
        }
    }
}

fn rewrite_choice_style(
    p: &[u8],
    style: (usize, usize),
    provided: &BTreeMap<Vec<u8>, Converted>,
    locale: &[u8],
    out: &mut Vec<u8>,
    compact: &mut Vec<(Vec<u8>, ArgType)>,
) {
    let parts = choice_parts(p, style);
    for (idx, (limit, msg)) in parts.iter().enumerate() {
        if php_zend_type_core::value_is_positive(idx) {
            out.push(b'|');
        }
        // Reconstruct "limit#"/"limit<"/"limit<=" prefix verbatim
        // from the pattern (msg.0 is just past the separator).
        let prefix_start = msg.0 - (limit.len() + 1).min(msg.0);
        let _ = prefix_start;
        // limit text + separator: separator is 1 byte (#/<) or
        // 3 bytes (<= sign); recover from msg start.
        let sep_len = if msg.0 >= 3 && p[msg.0 - 3..msg.0] == *"≤".as_bytes() {
            3
        } else {
            1
        };
        out.extend_from_slice(limit);
        out.extend_from_slice(&p[msg.0 - sep_len..msg.0]);
        rewrite_message(p, *msg, provided, locale, out, compact);
    }
}

/// Freeze the PHP default timezone on first format (upstream
/// msgformat_set_timezone with tz_set caching).
fn msg_freeze_timezone(mfo: *mut msg_object_layout, pattern: &[u8]) -> bool {
    unsafe {
    if php_zend_type_core::value_is_nonzero((*mfo).tz_set) {
        return true;
    }
    let tzinfo = get_timezone_info();
    let name_ptr = if php_zend_type_core::ptr_is_absent(tzinfo.is_null()) {
        ::core::ptr::null()
    } else {
        *(tzinfo as *const *const ::core::ffi::c_char)
    };
    let name: Vec<u8> = if php_zend_type_core::ptr_is_absent(name_ptr.is_null()) {
        b"UTC".to_vec()
    } else {
        std::slice::from_raw_parts(name_ptr as *const u8, libc_strlen(name_ptr)).to_vec()
    };
    if pattern_has_date_arg(pattern) {
        // timezone_process throws IntlException for a zone ICU
        // does not know; detect via ucal_open returning
        // Etc/Unknown for an unknown ID.
        unsafe extern "C" {
            #[link_name = "ucal_open_74"]
            fn ucal_open(zone_id: *const u16, len: i32, locale: *const ::core::ffi::c_char, type_: i32, status: *mut UErrorCode) -> *mut ::core::ffi::c_void;
            #[link_name = "ucal_close_74"]
            fn ucal_close(cal: *mut ::core::ffi::c_void);
            #[link_name = "ucal_getTimeZoneID_74"]
            fn ucal_getTimeZoneID(cal: *const ::core::ffi::c_void, result: *mut u16, capacity: i32, status: *mut UErrorCode) -> i32;
        }
        let mut uname: *mut u16 = ::core::ptr::null_mut();
        let mut uname_len: i32 = 0;
        let mut status: UErrorCode = U_ZERO_ERROR;
        intl_convert_utf8_to_utf16(&raw mut uname, &raw mut uname_len, name.as_ptr() as *const ::core::ffi::c_char, name.len(), &raw mut status);
        let mut known = true;
        if php_zend_type_core::value_is_nonpositive(status) && php_zend_type_core::ptr_is_present(uname.is_null()) {
            let mut st: UErrorCode = U_ZERO_ERROR;
            let cal = ucal_open(uname, uname_len, b"en\0".as_ptr() as *const ::core::ffi::c_char, 0, &raw mut st);
            if php_zend_type_core::ptr_is_present(cal.is_null()) {
                let mut id_buf = [0u16; 64];
                let mut st2: UErrorCode = U_ZERO_ERROR;
                let id_len = ucal_getTimeZoneID(cal, id_buf.as_mut_ptr(), 64, &raw mut st2);
                let unknown: Vec<u16> = "Etc/Unknown".encode_utf16().collect();
                if php_zend_type_core::value_is_nonpositive(st2) && id_len as usize == unknown.len() && id_buf[..unknown.len()] == unknown[..] && name != b"Etc/Unknown" {
                    known = false;
                }
                ucal_close(cal);
            }
        }
        if php_zend_type_core::ptr_is_present(uname.is_null()) {
            _efree(uname as *mut ::core::ffi::c_void);
        }
        if !known {
            // timezone_throw_exception_with_call_location
            let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
            let mut name_c = name.clone();
            name_c.push(0);
            zend_spprintf(&raw mut msg, 0, b"No such time zone: \"%s\"\0".as_ptr() as *const ::core::ffi::c_char, name_c.as_ptr() as *const ::core::ffi::c_char);
            _efree(msg as *mut ::core::ffi::c_void);
            return false;
        }
    }
    if php_zend_type_core::ptr_is_present((*mfo).arg_types.is_null()) {
        zend_string_release_ex((*mfo).arg_types as *mut zend_string, false);
    }
    (*mfo).arg_types = zend_string_init(name.as_ptr() as *const ::core::ffi::c_char, name.len(), false)
        as *mut ::core::ffi::c_void;
    (*mfo).tz_set = 1;
    true
    }
}

/// msgfmt_do_format()
fn msgfmt_do_format(
    mfo: *mut msg_object_layout,
    args: *mut zend_array,
    return_value: *mut zval,
) {
    unsafe {
    if msg_err_code(&mut *(mfo)) > 0 {
        retval_bool(&mut *(return_value), false);
        return;
    }
    let mut provided: BTreeMap<Vec<u8>, Converted> = BTreeMap::new();
    let mut stop = false;
    hash_foreach_key_val(args, |h, key_str, elem| {
        if stop {
            return false;
        }
        if msg_err_code(&mut *(mfo)) > 0 || !eg_exception().is_null() {
            stop = true;
            return false;
        }
        // Re-derive types from the current pattern each round:
        // a __toString may have called setPattern (upstream
        // re-derives for the same reason).
        let pattern = msg_orig_pattern(mfo);
        let mut types = BTreeMap::new();
        if collect_types(&pattern, (0, pattern.len()), &mut types) {
            set_err_msg(mfo, U_ARGUMENT_TYPE_MISMATCH, b"Inconsistent types declared for an argument\0", ::core::ptr::null());
            stop = true;
            return false;
        }
        let key_name: Vec<u8> = if php_zend_type_core::ptr_is_absent(key_str.is_null()) {
            {
                if h > i32::MAX as u64 {
                    set_err_msg(mfo, U_ILLEGAL_ARGUMENT_ERROR, b"Found negative or too large array key\0", ::core::ptr::null());
                    return true;
                }
                h.to_string().into_bytes()
            }
        } else {
            {
                let s = key_str;
                let bytes = std::slice::from_raw_parts(zstr_val(s) as *const u8, zstr_len(s)).to_vec();
                let mut ustr: *mut u16 = ::core::ptr::null_mut();
                let mut ulen: i32 = 0;
                let mut status: UErrorCode = U_ZERO_ERROR;
                intl_convert_utf8_to_utf16(&raw mut ustr, &raw mut ulen, bytes.as_ptr() as *const ::core::ffi::c_char, bytes.len(), &raw mut status);
                if php_zend_type_core::ptr_is_present(ustr.is_null()) {
                    _efree(ustr as *mut ::core::ffi::c_void);
                }
                if php_zend_type_core::value_is_positive(status) {
                    let mut key_c = bytes.clone();
                    key_c.push(0);
                    set_err_msg(mfo, status, b"Invalid UTF-8 data in argument key: '%s'\0", key_c.as_ptr() as *const ::core::ffi::c_char);
                    return true;
                }
                bytes
            }
        };
        let arg_type = types.get(&key_name).copied();
        if let Some(converted) = convert_arg(mfo, &key_name, elem, arg_type) {
            provided.insert(key_name, converted);
        }
        true
    });
    if !eg_exception().is_null() {
        return; // RETURN_THROWS
    }
    if msg_err_code(&mut *(mfo)) > 0 {
        retval_bool(&mut *(return_value), false);
        return;
    }
    let pattern = msg_orig_pattern(mfo);
    if !msg_freeze_timezone(mfo, &pattern) {
        return; // IntlException thrown
    }
    {
        // A re-entrant setPattern() may have changed an
        // argument's type after it was converted as a string;
        // ICU MessageFormat::format() then fails with
        // U_INVALID_FORMAT_ERROR.
        let mut final_types = BTreeMap::new();
        collect_types(&pattern, (0, pattern.len()), &mut final_types);
        for (name, ty) in &final_types {
            if *ty != ArgType::Str {
                if let Some(Converted::Str(_)) = provided.get(name) {
                    set_err_msg(mfo, U_INVALID_FORMAT_ERROR, b"Call to ICU MessageFormat::format() has failed\0", ::core::ptr::null());
                    retval_bool(&mut *(return_value), false);
                    return;
                }
            }
        }
    }
    let locale_ptr = umsg_getLocale((*mfo).umsgf);
    let locale: Vec<u8> =
        std::slice::from_raw_parts(locale_ptr as *const u8, libc_strlen(locale_ptr)).to_vec();
    let (effective, compact) = rewrite_pattern(&pattern, &provided, &locale);
    // Build varargs; string arguments need UTF-16 buffers kept
    // alive until the call completes.
    let mut ustrings: Vec<*mut u16> = Vec::new();
    let mut varargs: Vec<VarArg> = Vec::new();
    for (name, arg_type) in &compact {
        let value = provided.get(name).expect("compact arg is provided");
        match arg_type {
            ArgType::Str => {
                let bytes = value.as_string_bytes();
                let mut ustr: *mut u16 = ::core::ptr::null_mut();
                let mut ulen: i32 = 0;
                let mut status: UErrorCode = U_ZERO_ERROR;
                intl_convert_utf8_to_utf16(&raw mut ustr, &raw mut ulen, bytes.as_ptr() as *const ::core::ffi::c_char, bytes.len(), &raw mut status);
                if php_zend_type_core::ptr_is_absent(ustr.is_null()) {
                    ustr = eumalloc(1);
                    *ustr = 0;
                }
                ustrings.push(ustr);
                varargs.push(VarArg::Gp(ustr as u64));
            }
            ArgType::Double | ArgType::Date => varargs.push(VarArg::Fp(value.as_double())),
            ArgType::Long | ArgType::Int64 => {
                varargs.push(VarArg::Gp(value.as_int64() as i32 as u64))
            }
        }
    }
    // Temporary formatter for the effective pattern, with the
    // frozen timezone as ICU default while it formats dates.
    let mut upattern: *mut u16 = ::core::ptr::null_mut();
    let mut upattern_len: i32 = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;
    intl_convert_utf8_to_utf16(&raw mut upattern, &raw mut upattern_len, effective.as_ptr() as *const ::core::ffi::c_char, effective.len(), &raw mut status);
    let mut locale_c = locale.clone();
    locale_c.push(0);
    let has_date = pattern_has_date_arg(&pattern);
    let mut saved_tz = [0u16; 128];
    let mut saved_tz_len: i32 = 0;
    let mut tz_swapped = false;
    if has_date {
        if let Some(tz) = msg_frozen_tz(mfo) {
            let mut st: UErrorCode = U_ZERO_ERROR;
            saved_tz_len = ucal_getDefaultTimeZone(saved_tz.as_mut_ptr(), 128, &raw mut st);
            let mut utz: *mut u16 = ::core::ptr::null_mut();
            let mut utz_len: i32 = 0;
            let mut st2: UErrorCode = U_ZERO_ERROR;
            intl_convert_utf8_to_utf16(&raw mut utz, &raw mut utz_len, tz.as_ptr() as *const ::core::ffi::c_char, tz.len(), &raw mut st2);
            if php_zend_type_core::value_is_nonpositive(st2) && php_zend_type_core::ptr_is_present(utz.is_null()) {
                let mut st3: UErrorCode = U_ZERO_ERROR;
                ucal_setDefaultTimeZone(utz, &raw mut st3);
                tz_swapped = php_zend_type_core::value_is_nonpositive(st3);
            }
            if php_zend_type_core::ptr_is_present(utz.is_null()) {
                _efree(utz as *mut ::core::ffi::c_void);
            }
        }
    }
    let mut fmt_status: UErrorCode = U_ZERO_ERROR;
    let tmp_fmt = if php_zend_type_core::value_is_nonpositive(status) {
        umsg_open(upattern, upattern_len, locale_c.as_ptr() as *const ::core::ffi::c_char, ::core::ptr::null_mut(), &raw mut fmt_status)
    } else {
        fmt_status = status;
        ::core::ptr::null_mut()
    };
    if php_zend_type_core::ptr_is_present(upattern.is_null()) {
        _efree(upattern as *mut ::core::ffi::c_void);
    }
    let mut result: *mut u16 = ::core::ptr::null_mut();
    let mut result_len: i32 = 0;
    let mut format_status: UErrorCode = U_ZERO_ERROR;
    if php_zend_type_core::ptr_is_present(tmp_fmt.is_null()) && php_zend_type_core::value_is_nonpositive(fmt_status) {
        let mut va = FabricatedVaList::new(&varargs);
        result_len = umsg_vformat(tmp_fmt, ::core::ptr::null_mut(), 0, va.as_mut_ptr(), &raw mut format_status);
        if format_status == U_BUFFER_OVERFLOW_ERROR {
            format_status = U_ZERO_ERROR;
            result = eumalloc(result_len + 1);
            let mut va2 = FabricatedVaList::new(&varargs);
            result_len = umsg_vformat(tmp_fmt, result, result_len + 1, va2.as_mut_ptr(), &raw mut format_status);
        }
        umsg_close(tmp_fmt);
    } else {
        if php_zend_type_core::ptr_is_present(tmp_fmt.is_null()) {
            umsg_close(tmp_fmt);
        }
        format_status = if php_zend_type_core::value_is_positive(fmt_status) { fmt_status } else { U_INVALID_FORMAT_ERROR };
    }
    if tz_swapped {
        // Restore the previous ICU default timezone.
        let mut restore = saved_tz;
        if saved_tz_len >= 128 {
            restore[127] = 0;
        } else if php_zend_type_core::value_is_nonnegative(saved_tz_len) {
            restore[saved_tz_len as usize] = 0;
        }
        let mut st: UErrorCode = U_ZERO_ERROR;
        ucal_setDefaultTimeZone(restore.as_ptr(), &raw mut st);
    }
    for ustr in ustrings {
        _efree(ustr as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::value_is_positive(format_status) {
        if php_zend_type_core::ptr_is_present(result.is_null()) {
            _efree(result as *mut ::core::ffi::c_void);
        }
        set_err_msg(mfo, format_status, b"Call to ICU MessageFormat::format() has failed\0", ::core::ptr::null());
        retval_bool(&mut *(return_value), false);
        return;
    }
    let u8str = intl_convert_utf16_to_utf8(result, result_len, msg_err_code_ptr(&mut *(mfo)));
    if php_zend_type_core::ptr_is_present(result.is_null()) {
        _efree(result as *mut ::core::ffi::c_void);
    }
    if check_status(msg_as_intl(mfo), b"Error converting formatted message to UTF-8\0", return_value) {
        return;
    }
    retval_str(return_value, u8str);
    }
}
#[no_mangle]

pub fn zif_msgfmt_format(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut args: *mut zend_array = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"Oh\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, MessageFormatter_ce_ptr.get(), &raw mut args) == FAILURE {
        return;
    }
    let mfo = msg_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(mfo.is_null()) {
        return;
    }
    msgfmt_do_format(mfo, args, return_value);
    }
}
#[no_mangle]

pub fn zif_msgfmt_format_message(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut pattern_len: usize = 0;
    let mut args: *mut zend_array = ::core::ptr::null_mut();
    let mut spattern: *mut u16 = ::core::ptr::null_mut();
    let mut spattern_len: i32 = 0;
    let mut parse_error = UParseError { line: 0, offset: 0, pre_context: [0; 16], post_context: [0; 16] };
    reset_global_error();
    if zend_parse_parameters(num_args(execute_data), b"ssh\0".as_ptr() as *const ::core::ffi::c_char, &raw mut locale, &raw mut locale_len, &raw mut pattern, &raw mut pattern_len, &raw mut args) == FAILURE {
        return;
    }
    if intl_check_locale_len(locale_len) {
        retval_null(&mut *(return_value));
        return;
    }
    // Stack MessageFormatter_object (upstream memset + init).
    let mut mfo_storage = msg_object_layout {
        err: intl_error_layout { custom_error_message: ::core::ptr::null_mut(), code: 0, _pad: 0 },
        umsgf: ::core::ptr::null_mut(),
        orig_format: ::core::ptr::null_mut(),
        orig_format_len: 0,
        arg_types: ::core::ptr::null_mut(),
        tz_set: 0,
        _pad: 0,
        zo: [0; 56],
    };
    let mfo = &raw mut mfo_storage;
    msgformat_data_init(mfo);
    if php_zend_type_core::value_is_positive(pattern_len) {
        intl_convert_utf8_to_utf16(&raw mut spattern, &raw mut spattern_len, pattern, pattern_len, msg_err_code_ptr(&mut *(mfo)));
    }
    if check_status(msg_as_intl(mfo), b"error converting pattern to UTF-16\0", return_value) {
        msgformat_data_free(mfo);
        return;
    }
    if php_zend_type_core::value_is_zero(locale_len) {
        locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    (*mfo).umsgf = umsg_open(spattern, spattern_len, locale, &raw mut parse_error, msg_err_code_ptr(&mut *(mfo)));
    if php_zend_type_core::ptr_is_present(spattern.is_null()) {
        _efree(spattern as *mut ::core::ffi::c_void);
    }
    if msg_err_code(&mut *(mfo)) == U_PATTERN_SYNTAX_ERROR {
        let mut parse_error_str = intl_parse_error_to_string(&raw mut parse_error);
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        let detail = if php_zend_type_core::ptr_is_absent(parse_error_str.s.is_null()) {
            b"unknown parser error\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            zstr_val(parse_error_str.s)
        };
        zend_spprintf(&raw mut msg, 0, b"pattern syntax error (%s)\0".as_ptr() as *const ::core::ffi::c_char, detail);
        if php_zend_type_core::ptr_is_present(parse_error_str.s.is_null()) { zend_string_release_ex(parse_error_str.s, false); }
        intl_error_set_code(::core::ptr::null_mut(), msg_err_code(&mut *(mfo)));
        intl_errors_set_custom_msg(msg_err_ptr(&mut *(mfo)), msg);
        _efree(msg as *mut ::core::ffi::c_void);
        retval_bool(&mut *(return_value), false);
        msgformat_data_free(mfo);
        return;
    }
    if check_status(msg_as_intl(mfo), b"Creating message formatter failed\0", return_value) {
        msgformat_data_free(mfo);
        return;
    }
    (*mfo).orig_format = _estrndup(pattern, pattern_len);
    (*mfo).orig_format_len = pattern_len as u64;
    msgfmt_do_format(mfo, args, return_value);
    msgformat_data_free(mfo);
    }
}

// ---- msgformat_parse.cpp ----
// Translated from MessageFormat::parse semantics with
// unum_*/udat_* subformat parsers. Named arguments fail with
// U_ARGUMENT_TYPE_MISMATCH (ICU parse supports numbered only);
// plural/select/selectordinal fail with U_MESSAGE_PARSE_ERROR;
// choice matches a branch literally and yields its limit.

enum Seg {
    Literal(Vec<u8>),
    Arg(ArgOcc),
}
enum ParsedValue {
    Long(i64),
    Double(f64),
    Str(Vec<u8>),
}

/// Unquote a literal message fragment (apostrophe rules).
fn unquote_literal(p: &[u8], range: (usize, usize)) -> Vec<u8> {
    let (mut i, end) = range;
    let mut out = Vec::new();
    while i < end {
        if p[i] == b'\'' {
            if i + 1 < end && p[i + 1] == b'\'' {
                out.push(b'\'');
                i += 2;
            } else if i + 1 < end && matches!(p[i + 1], b'{' | b'}' | b'#' | b'|') {
                i += 1;
                while i < end {
                    if p[i] == b'\'' {
                        if i + 1 < end && p[i + 1] == b'\'' {
                            out.push(b'\'');
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        out.push(p[i]);
                        i += 1;
                    }
                }
            } else {
                out.push(b'\'');
                i += 1;
            }
        } else {
            out.push(p[i]);
            i += 1;
        }
    }
    out
}

fn message_segments(p: &[u8], range: (usize, usize)) -> Vec<Seg> {
    let (mut i, end) = range;
    let mut segs = Vec::new();
    let mut lit_start = i;
    while i < end {
        if p[i] == b'\'' {
            // Skip quoted text so a quoted '{' is not an arg.
            if i + 1 < end && p[i + 1] == b'\'' {
                i += 2;
            } else if i + 1 < end && matches!(p[i + 1], b'{' | b'}' | b'#' | b'|') {
                i += 1;
                while i < end {
                    if p[i] == b'\'' {
                        if i + 1 < end && p[i + 1] == b'\'' {
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
            } else {
                i += 1;
            }
            continue;
        }
        if p[i] == b'{' {
            if let Some(occ) = parse_arg(p, i, end) {
                if lit_start < i {
                    segs.push(Seg::Literal(unquote_literal(p, (lit_start, i))));
                }
                i = occ.end;
                segs.push(Seg::Arg(occ));
                lit_start = i;
                continue;
            }
        }
        i += 1;
    }
    if lit_start < end {
        segs.push(Seg::Literal(unquote_literal(p, (lit_start, end))));
    }
    segs
}

struct ParseCtx<'a> {
    pattern: &'a [u8],
    source: &'a [u8],
    locale: Vec<u8>,
    tz: Option<Vec<u8>>, // frozen tz if tz_set, else ICU default
}

/// Parse a subformat value at source[pos..]; returns
/// (value, new_pos) or None on parse failure.
fn parse_subformat(
    ctx: &ParseCtx,
    occ: &ArgOcc,
    pos: usize,
) -> Option<(ParsedValue, usize)> {
    unsafe {
    unsafe extern "C" {
        #[link_name = "unum_open_74"]
        fn unum_open3(style: i32, pattern: *const u16, pattern_length: i32, locale: *const ::core::ffi::c_char, parse_error: *mut UParseError, status: *mut UErrorCode) -> *mut ::core::ffi::c_void;
        #[link_name = "unum_close_74"]
        fn unum_close3(fmt: *mut ::core::ffi::c_void);
        #[link_name = "unum_parseDouble_74"]
        fn unum_parseDouble3(fmt: *const ::core::ffi::c_void, text: *const u16, text_length: i32, parse_pos: *mut i32, status: *mut UErrorCode) -> f64;
        #[link_name = "unum_parseInt64_74"]
        fn unum_parseInt643(fmt: *const ::core::ffi::c_void, text: *const u16, text_length: i32, parse_pos: *mut i32, status: *mut UErrorCode) -> i64;
        #[link_name = "udat_open_74"]
        fn udat_open(time_style: i32, date_style: i32, locale: *const ::core::ffi::c_char, tz_id: *const u16, tz_id_length: i32, pattern: *const u16, pattern_length: i32, status: *mut UErrorCode) -> *mut ::core::ffi::c_void;
        #[link_name = "udat_close_74"]
        fn udat_close(fmt: *mut ::core::ffi::c_void);
        #[link_name = "udat_parse_74"]
        fn udat_parse(fmt: *const ::core::ffi::c_void, text: *const u16, text_length: i32, parse_pos: *mut i32, status: *mut UErrorCode) -> f64;
    }
    let rest = &ctx.source[pos..];
    let mut urest: *mut u16 = ::core::ptr::null_mut();
    let mut urest_len: i32 = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;
    intl_convert_utf8_to_utf16(&raw mut urest, &raw mut urest_len, rest.as_ptr() as *const ::core::ffi::c_char, rest.len(), &raw mut status);
    if php_zend_type_core::value_is_positive(status) {
        if php_zend_type_core::ptr_is_present(urest.is_null()) {
            _efree(urest as *mut ::core::ffi::c_void);
        }
        return None;
    }
    let mut locale_c = ctx.locale.clone();
    locale_c.push(0);
    let type_name = occ.type_name.as_deref();
    let style: Option<&[u8]> = occ.style.map(|(s, e)| trim(&ctx.pattern[s..e]));
    let mut result: Option<(ParsedValue, usize)> = None;
    match type_name {
        Some(b"number") | Some(b"spellout") | Some(b"ordinal") | Some(b"duration") => {
            // UNUM_DECIMAL=1 PERCENT=3 SPELLOUT=5 ORDINAL=6
            // DURATION=7 PATTERN_DECIMAL=0.
            let (unum_style, upattern, int_only): (i32, Option<&[u8]>, bool) =
                match type_name {
                    Some(b"spellout") => (5, None, true),
                    Some(b"ordinal") => (6, None, true),
                    Some(b"duration") => (7, None, true),
                    _ => match style {
                        None | Some(b"") => (1, None, false),
                        Some(b"integer") => (1, None, true),
                        Some(b"currency") => {
                            // ICU MessageFormat currency parse
                            // fails (currency Formattable object).
                            if php_zend_type_core::ptr_is_present(urest.is_null()) {
                                _efree(urest as *mut ::core::ffi::c_void);
                            }
                            return None;
                        }
                        Some(b"percent") => (3, None, false),
                        Some(s) if s.starts_with(b"::") => {
                            // Skeleton subformat parse fails in ICU.
                            if php_zend_type_core::ptr_is_present(urest.is_null()) {
                                _efree(urest as *mut ::core::ffi::c_void);
                            }
                            return None;
                        }
                        Some(s) => (0, Some(s), false),
                    },
                };
            let mut upat: *mut u16 = ::core::ptr::null_mut();
            let mut upat_len: i32 = 0;
            if let Some(pat) = upattern {
                let mut st: UErrorCode = U_ZERO_ERROR;
                intl_convert_utf8_to_utf16(&raw mut upat, &raw mut upat_len, pat.as_ptr() as *const ::core::ffi::c_char, pat.len(), &raw mut st);
            }
            let mut st: UErrorCode = U_ZERO_ERROR;
            let fmt = unum_open3(unum_style, upat, upat_len, locale_c.as_ptr() as *const ::core::ffi::c_char, ::core::ptr::null_mut(), &raw mut st);
            if php_zend_type_core::ptr_is_present(upat.is_null()) {
                _efree(upat as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(fmt.is_null()) && php_zend_type_core::value_is_nonpositive(st) {
                let mut parse_pos: i32 = 0;
                let mut st2: UErrorCode = U_ZERO_ERROR;
                if int_only {
                    let v = unum_parseInt643(fmt, urest, urest_len, &raw mut parse_pos, &raw mut st2);
                    if php_zend_type_core::value_is_nonpositive(st2) && php_zend_type_core::value_is_positive(parse_pos) {
                        let adv = intl_convert_utf16_offset_to_utf8(urest, urest_len, parse_pos);
                        result = Some((ParsedValue::Long(v), pos + adv as usize));
                    }
                } else {
                    let v = unum_parseDouble3(fmt, urest, urest_len, &raw mut parse_pos, &raw mut st2);
                    if php_zend_type_core::value_is_nonpositive(st2) && php_zend_type_core::value_is_positive(parse_pos) {
                        let adv = intl_convert_utf16_offset_to_utf8(urest, urest_len, parse_pos);
                        let value = if v == v.trunc() && v >= i64::MIN as f64 && v < 9223372036854775808f64 {
                            ParsedValue::Long(v as i64)
                        } else {
                            ParsedValue::Double(v)
                        };
                        result = Some((value, pos + adv as usize));
                    }
                }
            }
            if php_zend_type_core::ptr_is_present(fmt.is_null()) {
                unum_close3(fmt);
            }
        }
        Some(b"date") | Some(b"time") => {
            // UDAT_FULL=0 LONG=1 MEDIUM=2 SHORT=3 DEFAULT=2
            // NONE=-1 PATTERN=-2.
            let (mut date_style, mut time_style) = (-1i32, -1i32);
            let mut upat: *mut u16 = ::core::ptr::null_mut();
            let mut upat_len: i32 = 0;
            let style_val = match style {
                None | Some(b"") | Some(b"default") => 2,
                Some(b"short") => 3,
                Some(b"medium") => 2,
                Some(b"long") => 1,
                Some(b"full") => 0,
                Some(s) => {
                    let mut st: UErrorCode = U_ZERO_ERROR;
                    intl_convert_utf8_to_utf16(&raw mut upat, &raw mut upat_len, s.as_ptr() as *const ::core::ffi::c_char, s.len(), &raw mut st);
                    -2
                }
            };
            if style_val == -2 {
                date_style = -2;
                time_style = -2;
            } else if type_name == Some(b"date".as_slice()) {
                date_style = style_val;
            } else {
                time_style = style_val;
            }
            let mut utz: *mut u16 = ::core::ptr::null_mut();
            let mut utz_len: i32 = -1;
            if let Some(tz) = &ctx.tz {
                let mut st: UErrorCode = U_ZERO_ERROR;
                intl_convert_utf8_to_utf16(&raw mut utz, &raw mut utz_len, tz.as_ptr() as *const ::core::ffi::c_char, tz.len(), &raw mut st);
            }
            let mut st: UErrorCode = U_ZERO_ERROR;
            let fmt = udat_open(time_style, date_style, locale_c.as_ptr() as *const ::core::ffi::c_char, utz, utz_len, upat, upat_len, &raw mut st);
            if php_zend_type_core::ptr_is_present(upat.is_null()) {
                _efree(upat as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(utz.is_null()) {
                _efree(utz as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(fmt.is_null()) && php_zend_type_core::value_is_nonpositive(st) {
                let mut parse_pos: i32 = 0;
                let mut st2: UErrorCode = U_ZERO_ERROR;
                let millis = udat_parse(fmt, urest, urest_len, &raw mut parse_pos, &raw mut st2);
                if php_zend_type_core::value_is_nonpositive(st2) && php_zend_type_core::value_is_positive(parse_pos) {
                    let adv = intl_convert_utf16_offset_to_utf8(urest, urest_len, parse_pos);
                    result = Some((ParsedValue::Double(millis / 1000.0), pos + adv as usize));
                }
            }
            if php_zend_type_core::ptr_is_present(fmt.is_null()) {
                udat_close(fmt);
            }
        }
        _ => {}
    }
    if php_zend_type_core::ptr_is_present(urest.is_null()) {
        _efree(urest as *mut ::core::ffi::c_void);
    }
    result
    }
}

/// Recursive segment matcher with backtracking for string
/// arguments and choice branches. Trailing source text is
/// ignored (ICU parse does not require full consumption),
/// except that a final string argument consumes the rest.
fn match_segments(
    ctx: &ParseCtx,
    segs: &[Seg],
    pos: usize,
    results: &mut BTreeMap<u64, ParsedValue>,
    max_index: &mut i64,
) -> bool {
    unsafe {
    if segs.is_empty() {
        return true;
    }
    match &segs[0] {
        Seg::Literal(lit) => {
            if ctx.source[pos..].starts_with(lit) {
                match_segments(ctx, &segs[1..], pos + lit.len(), results, max_index)
            } else {
                false
            }
        }
        Seg::Arg(occ) => {
            let index: u64 = occ.name.iter().fold(0u64, |acc, c| acc * 10 + (c - b'0') as u64);
            if index as i64 > *max_index {
                *max_index = index as i64;
            }
            match occ.type_name.as_deref() {
                None | Some(b"select") => {
                    // String argument: shortest consumption that
                    // lets the rest match (first next literal).
                    if php_zend_type_core::value_is_one(segs.len()) {
                        let text = ctx.source[pos..].to_vec();
                        if text.is_empty() {
                            return false;
                        }
                        results.insert(index, ParsedValue::Str(text));
                        return true;
                    }
                    let mut end = pos;
                    loop {
                        if end > pos || occ.type_name.is_some() {
                            let saved: Vec<(u64, bool)> =
                                results.keys().map(|k| (*k, true)).collect();
                            let _ = saved;
                            results.insert(index, ParsedValue::Str(ctx.source[pos..end].to_vec()));
                            if match_segments(ctx, &segs[1..], end, results, max_index) {
                                return true;
                            }
                        }
                        if end >= ctx.source.len() {
                            return false;
                        }
                        end += 1;
                        while end < ctx.source.len() && (ctx.source[end] & 0xC0) == 0x80 {
                            end += 1;
                        }
                    }
                }
                Some(b"choice") => {
                    let style = occ.style.unwrap_or((0, 0));
                    for (limit, msg_range) in choice_parts(ctx.pattern, style) {
                        let branch = message_segments(ctx.pattern, msg_range);
                        if branch.iter().any(|s| matches!(s, Seg::Arg(_))) {
                            continue;
                        }
                        let lit: Vec<u8> = branch
                            .iter()
                            .flat_map(|s| match s {
                                Seg::Literal(l) => l.clone(),
                                Seg::Arg(_) => Vec::new(),
                            })
                            .collect();
                        if ctx.source[pos..].starts_with(&lit) {
                            let limit_val: f64 =
                                String::from_utf8_lossy(trim(&limit)).parse().unwrap_or(0.0);
                            results.insert(index, ParsedValue::Double(limit_val));
                            if match_segments(ctx, &segs[1..], pos + lit.len(), results, max_index) {
                                return true;
                            }
                        }
                    }
                    false
                }
                Some(b"plural") | Some(b"selectordinal") => false,
                Some(_) => match parse_subformat(ctx, occ, pos) {
                    Some((value, new_pos)) => {
                        results.insert(index, value);
                        match_segments(ctx, &segs[1..], new_pos, results, max_index)
                    }
                    None => false,
                },
            }
        }
    }
    }
}

fn msgfmt_do_parse(
    mfo: *mut msg_object_layout,
    source: *const ::core::ffi::c_char,
    source_len: usize,
    return_value: *mut zval,
) {
    unsafe {
    // Converting parse string failed (UTF-16 validation).
    let mut sstr: *mut u16 = ::core::ptr::null_mut();
    let mut sstr_len: i32 = 0;
    intl_convert_utf8_to_utf16(&raw mut sstr, &raw mut sstr_len, source, source_len, msg_err_code_ptr(&mut *(mfo)));
    if php_zend_type_core::ptr_is_present(sstr.is_null()) {
        _efree(sstr as *mut ::core::ffi::c_void);
    }
    if check_status(msg_as_intl(mfo), b"Converting parse string failed\0", return_value) {
        return;
    }
    let pattern = msg_orig_pattern(mfo);
    let mut types = BTreeMap::new();
    collect_types(&pattern, (0, pattern.len()), &mut types);
    if types.keys().any(|name| is_named(name)) {
        *msg_err_code_ptr(&mut *(mfo)) = U_ARGUMENT_TYPE_MISMATCH;
        check_status(msg_as_intl(mfo), b"Parsing failed\0", return_value);
        return;
    }
    let locale_ptr = umsg_getLocale((*mfo).umsgf);
    let locale: Vec<u8> =
        std::slice::from_raw_parts(locale_ptr as *const u8, libc_strlen(locale_ptr)).to_vec();
    let tz = if php_zend_type_core::value_is_nonzero((*mfo).tz_set) { msg_frozen_tz(mfo) } else { None };
    let source_bytes = std::slice::from_raw_parts(source as *const u8, source_len).to_vec();
    let ctx = ParseCtx { pattern: &pattern, source: &source_bytes, locale, tz };
    let segs = message_segments(&pattern, (0, pattern.len()));
    let mut results: BTreeMap<u64, ParsedValue> = BTreeMap::new();
    let mut max_index: i64 = -1;
    // max_index must reflect the pattern even if matching fails
    // partway; compute from types.
    for name in types.keys() {
        let idx: i64 = name.iter().fold(0i64, |acc, c| acc * 10 + (c - b'0') as i64);
        if idx > max_index {
            max_index = idx;
        }
    }
    let mut match_max = -1i64;
    if !match_segments(&ctx, &segs, 0, &mut results, &mut match_max) {
        *msg_err_code_ptr(&mut *(mfo)) = U_MESSAGE_PARSE_ERROR;
        check_status(msg_as_intl(mfo), b"Parsing failed\0", return_value);
        return;
    }
    let count = if php_zend_type_core::value_is_negative(max_index) { 0 } else { (max_index + 1) as u32 };
    array_init_size(return_value, count);
    zend_hash_real_init_packed((*return_value).value.arr);
    for i in 0..count as u64 {
        let mut value = zval { value: zend_value { lval: 0 }, u1: IS_LONG, u2: 0 };
        match results.get(&i) {
            Some(ParsedValue::Long(v)) => {
                value.value.lval = *v;
                value.u1 = IS_LONG;
            }
            Some(ParsedValue::Double(v)) => {
                value.value.lval = v.to_bits() as i64;
                value.u1 = IS_DOUBLE;
            }
            Some(ParsedValue::Str(s)) => {
                value.value.str_0 = zend_string_init(s.as_ptr() as *const ::core::ffi::c_char, s.len(), false);
                value.u1 = IS_STRING;
            }
            None => {
                value.value.lval = 0;
                value.u1 = IS_LONG;
            }
        }
        add_next_index_zval(return_value, &raw mut value);
    }
    }
}
#[no_mangle]

pub fn zif_msgfmt_parse(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut source: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut source_len: usize = 0;
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"Os\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, MessageFormatter_ce_ptr.get(), &raw mut source, &raw mut source_len) == FAILURE {
        return;
    }
    let mfo = msg_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(mfo.is_null()) {
        return;
    }
    msgfmt_do_parse(mfo, source, source_len, return_value);
    }
}
#[no_mangle]

pub fn zif_msgfmt_parse_message(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut source: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut pattern_len: usize = 0;
    let mut source_len: usize = 0;
    let mut spattern: *mut u16 = ::core::ptr::null_mut();
    let mut spattern_len: i32 = 0;
    reset_global_error();
    if zend_parse_parameters(num_args(execute_data), b"sss\0".as_ptr() as *const ::core::ffi::c_char, &raw mut locale, &raw mut locale_len, &raw mut pattern, &raw mut pattern_len, &raw mut source, &raw mut source_len) == FAILURE {
        return;
    }
    if intl_check_locale_len(locale_len) {
        retval_null(&mut *(return_value));
        return;
    }
    let mut mfo_storage = msg_object_layout {
        err: intl_error_layout { custom_error_message: ::core::ptr::null_mut(), code: 0, _pad: 0 },
        umsgf: ::core::ptr::null_mut(),
        orig_format: ::core::ptr::null_mut(),
        orig_format_len: 0,
        arg_types: ::core::ptr::null_mut(),
        tz_set: 0,
        _pad: 0,
        zo: [0; 56],
    };
    let mfo = &raw mut mfo_storage;
    msgformat_data_init(mfo);
    if php_zend_type_core::value_is_positive(pattern_len) {
        intl_convert_utf8_to_utf16(&raw mut spattern, &raw mut spattern_len, pattern, pattern_len, msg_err_code_ptr(&mut *(mfo)));
    }
    if check_status(msg_as_intl(mfo), b"error converting pattern to UTF-16\0", return_value) {
        msgformat_data_free(mfo);
        return;
    }
    if php_zend_type_core::value_is_zero(locale_len) {
        locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    (*mfo).umsgf = umsg_open(spattern, spattern_len, locale, ::core::ptr::null_mut(), msg_err_code_ptr(&mut *(mfo)));
    if php_zend_type_core::ptr_is_present(spattern.is_null()) {
        _efree(spattern as *mut ::core::ffi::c_void);
    }
    if check_status(msg_as_intl(mfo), b"Creating message formatter failed\0", return_value) {
        msgformat_data_free(mfo);
        return;
    }
    (*mfo).orig_format = _estrndup(pattern, pattern_len);
    (*mfo).orig_format_len = pattern_len as u64;
    msgfmt_do_parse(mfo, source, source_len, return_value);
    msgformat_data_free(mfo);
    }
}

// ---- class registration (msgformat_class.cpp + arginfo) ----

static CLASS_MESSAGEFORMATTER_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 12]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(zim_MessageFormatter___construct), &raw const ARGINFO_CLASS_MESSAGEFORMATTER___CONSTRUCT.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"create\0", Some(zif_msgfmt_create), &raw const ARGINFO_CLASS_MESSAGEFORMATTER_CREATE.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC | ZEND_ACC_STATIC),
    method_entry(b"format\0", Some(zif_msgfmt_format), &raw const ARGINFO_CLASS_MESSAGEFORMATTER_FORMAT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"formatMessage\0", Some(zif_msgfmt_format_message), &raw const ARGINFO_CLASS_MESSAGEFORMATTER_FORMATMESSAGE.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC | ZEND_ACC_STATIC),
    method_entry(b"parse\0", Some(zif_msgfmt_parse), &raw const ARGINFO_CLASS_MESSAGEFORMATTER_PARSE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"parseMessage\0", Some(zif_msgfmt_parse_message), &raw const ARGINFO_CLASS_MESSAGEFORMATTER_PARSEMESSAGE.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC | ZEND_ACC_STATIC),
    method_entry(b"setPattern\0", Some(zif_msgfmt_set_pattern), &raw const ARGINFO_CLASS_MESSAGEFORMATTER_SETPATTERN.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getPattern\0", Some(zif_msgfmt_get_pattern), &raw const ARGINFO_CLASS_MESSAGEFORMATTER_GETPATTERN.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getLocale\0", Some(zif_msgfmt_get_locale), &raw const ARGINFO_CLASS_MESSAGEFORMATTER_GETLOCALE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(zif_msgfmt_get_error_code), &raw const ARGINFO_CLASS_MESSAGEFORMATTER_GETERRORCODE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(zif_msgfmt_get_error_message), &raw const ARGINFO_CLASS_MESSAGEFORMATTER_GETERRORMESSAGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

/// msgformat_register_class()
pub fn msgformat_register_class() {
    unsafe {
    let ce = register_internal_class(
        b"MessageFormatter\0",
        &raw const CLASS_MESSAGEFORMATTER_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    MessageFormatter_ce_ptr.set(ce);
    (*ce).create_object = Some(messageformatter_object_create);
    (*ce).default_object_handlers =
        (MESSAGEFORMATTER_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    ::core::ptr::copy_nonoverlapping(
        &raw const std_object_handlers as *const _,
        MESSAGEFORMATTER_HANDLERS.as_ptr(),
        1,
    );
    (*MESSAGEFORMATTER_HANDLERS.as_ptr()).offset = MSG_OBJECT_ZO_OFFSET as i32;
    (*MESSAGEFORMATTER_HANDLERS.as_ptr()).clone_obj = Some(messageformatter_object_clone);
    (*MESSAGEFORMATTER_HANDLERS.as_ptr()).free_obj = Some(messageformatter_object_free);
    }
}
pub static ARGINFO_CLASS_MESSAGEFORMATTER___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_MESSAGEFORMATTER_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(2usize as *const ::core::ffi::c_char, b"MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL|TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_MESSAGEFORMATTER_FORMAT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"values\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_MESSAGEFORMATTER_FORMATMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"values\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_MESSAGEFORMATTER_PARSE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_ARRAY|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_MESSAGEFORMATTER_PARSEMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_ARRAY|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"message\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_MESSAGEFORMATTER_SETPATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL|TENTATIVE, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_MESSAGEFORMATTER_GETPATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_MESSAGEFORMATTER_GETLOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING|TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_MESSAGEFORMATTER_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG|TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_MESSAGEFORMATTER_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING|TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_MSGFMT_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(2usize as *const ::core::ffi::c_char, b"MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_MSGFMT_FORMAT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"values\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
]);
pub static ARGINFO_MSGFMT_FORMAT_MESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"values\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
]);
pub static ARGINFO_MSGFMT_PARSE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_ARRAY|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_MSGFMT_PARSE_MESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_ARRAY|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"message\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_MSGFMT_SET_PATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_MSGFMT_GET_PATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_MSGFMT_GET_LOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_MSGFMT_GET_ERROR_CODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_MSGFMT_GET_ERROR_MESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"MessageFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
