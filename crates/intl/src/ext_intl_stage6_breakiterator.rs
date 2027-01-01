use crate::ext_intl_intl_error::IntlException_ce_ptr;
// Round 523 stage 6: IntlBreakIterator /
// IntlRuleBasedBreakIterator / IntlCodePointBreakIterator /
// IntlPartsIterator hand translations.
// Upstream breakiterator/breakiterator_class.cpp,
// breakiterator_methods.cpp,
// rulebasedbreakiterator_methods.cpp,
// codepointiterator_methods.cpp,
// codepointiterator_internal.cpp (PHP::CodePointBreakIterator)
// and breakiterator_iterators.cpp are C++ binding ICU
// BreakIterator/RuleBasedBreakIterator/UText; translated to
// Rust binding the ICU 74 C API ubrk_*/utext_*. The
// CodePointBreakIterator is reimplemented over a UText exactly
// as codepointiterator_internal.cpp does. Factory instances
// are RuleBasedBreakIterators in ICU (measured), so they get
// the IntlRuleBasedBreakIterator class like upstream's
// getDynamicClassID dispatch. getRules() has no ubrk_*
// equivalent: the rule source is read back from the compiled
// binary rules header (fRuleSource offset/length at bytes
// 40/44), which is the same normalized source ICU returns.

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;
use crate::ext_intl_stage5_common::*;
use crate::ext_intl_stage5_handlers::{
    intliterator_create_object, intliterator_handlers_ptr, iterator_fetch_no_check,
    zend_object_iterator_funcs_layout, zend_object_iterator_layout, zoi_with_current_dtor,
    zoi_with_current_get_current_data, zoi_with_current_get_gc,
    zoi_with_current_invalidate_current, zoi_with_current_layout, zoi_with_current_valid,
    IntlIterator_ce_ptr,
};
use crate::ext_intl_stage6_arginfo::*;
use crate::ext_intl_stage6_common::*;
use crate::ext_intl_stage6_consts::{BREAKITER_CONSTS, PARTS_CONSTS};

extern "C" {
    fn zend_throw_exception_ex(
        ce: *mut zend_class_entry,
        code: i64,
        format: *const ::core::ffi::c_char,
        ...
    ) -> *mut ::core::ffi::c_void;
}

// BreakIterator_object { intl_error err; BreakIterator *biter;
// zval text; zend_string *compiled_rules; zend_object zo; }
// zo@48, size 104. biter slot holds a boxed BreakState.
#[repr(C)]
struct breakiter_layout {
    err: intl_error_layout,
    biter: *mut BreakState,
    text: zval,
    compiled_rules: *mut zend_string,
    zo: [u8; 56],
}
const BI_ZO_OFFSET: usize = 48;
const BI_OBJECT_SIZE: usize = 104;
const DONE: i32 = -1;

#[derive(PartialEq, Clone, Copy)]
enum BreakKind {
    RuleBased,
    CodePoint,
}
struct BreakState {
    kind: BreakKind,
    ubrk: *mut UBreakIterator,
    utext: *mut UText,
    last_cp: i32,
}

pub static BreakIterator_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
pub static RuleBasedBreakIterator_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
pub static CodePointBreakIterator_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
static IntlPartsIterator_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
static BI_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(handlers_box());

fn bio_from_zo(zo: &mut ::core::ffi::c_void) -> *mut breakiter_layout {
    ((zo as *mut ::core::ffi::c_void) as *mut u8).wrapping_sub(BI_ZO_OFFSET) as *mut breakiter_layout
}
fn bio_fetch(object: *mut zval) -> *mut breakiter_layout {
    unsafe {
    bio_from_zo(&mut *(obj_of_zval(object)))
    }
}
fn bio_err(bio: &mut breakiter_layout) -> *mut intl_error_layout {
    &raw mut (*bio).err
}
/// BREAKITER_METHOD_FETCH_OBJECT (after INIT_VARS global reset)
fn bio_fetch_constructed(
    execute_data: *mut zend_execute_data,
) -> *mut breakiter_layout {
    unsafe {
    let bio = bio_fetch(this_ptr(execute_data));
    intl_error_reset(bio_err(&mut *(bio)) as *mut intl_error);
    if php_zend_type_core::ptr_is_absent((*bio).biter.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Found unconstructed BreakIterator\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    bio
    }
}

fn state_free(state: *mut BreakState) {
    unsafe {
    if php_zend_type_core::ptr_is_absent(state.is_null()) {
        return;
    }
    let boxed = Box::from_raw(state);
    if php_zend_type_core::ptr_is_present(boxed.ubrk.is_null()) {
        ubrk_close(boxed.ubrk);
    }
    if php_zend_type_core::ptr_is_present(boxed.utext.is_null()) {
        utext_close(boxed.utext);
    }
    }
}

fn bi_free_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let bio = bio_from_zo(&mut *(object));
    zval_ptr_dtor(&raw mut (*bio).text);
    if php_zend_type_core::ptr_is_present((*bio).biter.is_null()) {
        state_free((*bio).biter);
        (*bio).biter = ::core::ptr::null_mut();
    }
    if php_zend_type_core::ptr_is_present((*bio).compiled_rules.is_null()) {
        zend_string_release_ex((*bio).compiled_rules, false);
        (*bio).compiled_rules = ::core::ptr::null_mut();
    }
    intl_error_reset(bio_err(&mut *(bio)) as *mut intl_error);
    zend_object_std_dtor(object);
    }
}
fn bi_create_object(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = alloc_object(BI_OBJECT_SIZE, BI_ZO_OFFSET, ce);
    let bio = obj as *mut breakiter_layout;
    intl_error_init(bio_err(&mut *(bio)));
    (*bio).biter = ::core::ptr::null_mut();
    (*bio).compiled_rules = ::core::ptr::null_mut();
    (*bio).text.u1 = IS_UNDEF;
    let zo = obj.add(BI_ZO_OFFSET);
    set_handlers(zo, (BI_HANDLERS.as_ptr() as *const _));
    zo as *mut ::core::ffi::c_void
    }
}

/// Clone the boxed state; null on ubrk_clone failure.
fn state_clone(state: *mut BreakState) -> *mut BreakState {
    unsafe {
    match (*state).kind {
        BreakKind::RuleBased => {
            let mut status: UErrorCode = U_ZERO_ERROR;
            let cloned = ubrk_clone((*state).ubrk, &raw mut status);
            if php_zend_type_core::ptr_is_absent(cloned.is_null()) {
                return ::core::ptr::null_mut();
            }
            Box::into_raw(Box::new(BreakState {
                kind: BreakKind::RuleBased,
                ubrk: cloned,
                utext: ::core::ptr::null_mut(),
                last_cp: DONE,
            }))
        }
        BreakKind::CodePoint => {
            let mut status: UErrorCode = U_ZERO_ERROR;
            let ut = utext_clone(
                ::core::ptr::null_mut(),
                (*state).utext,
                false as i8,
                true as i8,
                &raw mut status,
            );
            Box::into_raw(Box::new(BreakState {
                kind: BreakKind::CodePoint,
                ubrk: ::core::ptr::null_mut(),
                utext: ut,
                last_cp: (*state).last_cp,
            }))
        }
    }
    }
}

fn bi_clone_obj(
    object: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let orig = bio_from_zo(&mut *(object));
    let ret_val = bi_create_object(ce_of_object(object));
    let new = bio_from_zo(&mut *(ret_val));
    zend_objects_clone_members(ret_val, object);
    if php_zend_type_core::ptr_is_present((*orig).biter.is_null()) {
        let cloned = state_clone((*orig).biter);
        if php_zend_type_core::ptr_is_absent(cloned.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Failed to clone BreakIterator\0".as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            (*new).biter = cloned;
            // ZVAL_COPY(&bio_new->text, &bio_orig->text)
            (*new).text = (*orig).text;
            z_try_addref(&raw mut (*new).text);
            if php_zend_type_core::ptr_is_present((*orig).compiled_rules.is_null()) {
                (*new).compiled_rules = zstr_copy((*orig).compiled_rules);
            }
        }
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot clone uninitialized BreakIterator\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }
    ret_val
    }
}

/// Binary rules of an RBBI state (ubrk_getBinaryRules).
fn binary_rules(state: *mut BreakState) -> Option<Vec<u8>> {
    unsafe {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let len = ubrk_getBinaryRules(
        (*state).ubrk,
        ::core::ptr::null_mut(),
        0,
        &raw mut status,
    );
    if php_zend_type_core::value_is_nonpositive(len) {
        return None;
    }
    let mut buf = vec![0u8; len as usize];
    status = U_ZERO_ERROR;
    let len2 = ubrk_getBinaryRules(
        (*state).ubrk,
        buf.as_mut_ptr(),
        len,
        &raw mut status,
    );
    if php_zend_type_core::value_is_positive(status) || len2 != len {
        return None;
    }
    Some(buf)
    }
}

extern "C" fn bi_compare_objects(
    object1: *mut zval,
    object2: *mut zval,
) -> i32 {
    unsafe {
    // ZEND_COMPARE_OBJECTS_FALLBACK: different ce/handlers -> 1
    let ce1 = ce_of_object(obj_of_zval(object1));
    let ce2 = ce_of_object(obj_of_zval(object2));
    if ce1 != ce2 {
        return 1;
    }
    let bio1 = bio_fetch(object1);
    let bio2 = bio_fetch(object2);
    if php_zend_type_core::ptr_is_absent((*bio1).biter.is_null()) || php_zend_type_core::ptr_is_absent((*bio2).biter.is_null()) {
        return if (*bio1).biter == (*bio2).biter { 0 } else { 1 };
    }
    let s1 = (*bio1).biter;
    let s2 = (*bio2).biter;
    if (*s1).kind != (*s2).kind {
        return 1;
    }
    match (*s1).kind {
        BreakKind::CodePoint => {
            // CodePointBreakIterator::operator== : utext_equals
            if utext_equals((*s1).utext, (*s2).utext) != 0 {
                0
            } else {
                1
            }
        }
        BreakKind::RuleBased => {
            // RuleBasedBreakIterator::operator== equivalent:
            // same compiled rules, same text, same position.
            if bi_current(bio1) != bi_current(bio2) {
                return 1;
            }
            let t1 = &(*bio1).text;
            let t2 = &(*bio2).text;
            let text_eq = match (t1.u1 & 0xff, t2.u1 & 0xff) {
                (IS_UNDEF, IS_UNDEF) => true,
                (IS_STRING, IS_STRING) => {
                    zstr_bytes(t1.value.str_0) == zstr_bytes(t2.value.str_0)
                }
                _ => false,
            };
            if !text_eq {
                return 1;
            }
            match (binary_rules(s1), binary_rules(s2)) {
                (Some(a), Some(b)) if a == b => 0,
                _ => 1,
            }
        }
    }
    }
}

extern "C" fn bi_get_debug_info(
    object: *mut ::core::ffi::c_void,
    is_temp: *mut i32,
) -> *mut zend_array {
    unsafe {
    *is_temp = 1;
    let debug_info = zend_new_array(8);
    let bio = bio_from_zo(&mut *(object));
    let mut val = zval {
        value: zend_value { lval: 0 },
        u1: IS_FALSE,
        u2: 0,
    };
    if php_zend_type_core::ptr_is_absent((*bio).biter.is_null()) {
        zend_hash_str_update(
            debug_info,
            b"valid\0".as_ptr() as *const ::core::ffi::c_char,
            5,
            &raw mut val,
        );
        return debug_info;
    }
    val.u1 = IS_TRUE;
    zend_hash_str_update(
        debug_info,
        b"valid\0".as_ptr() as *const ::core::ffi::c_char,
        5,
        &raw mut val,
    );
    if (*bio).text.u1 & 0xff == IS_UNDEF {
        val.u1 = IS_NULL;
        zend_hash_str_update(
            debug_info,
            b"text\0".as_ptr() as *const ::core::ffi::c_char,
            4,
            &raw mut val,
        );
    } else {
        let mut text = (*bio).text;
        z_try_addref(&raw mut text);
        zend_hash_str_update(
            debug_info,
            b"text\0".as_ptr() as *const ::core::ffi::c_char,
            4,
            &raw mut text,
        );
    }
    // typeid(*biter).name() mangled names, measured on oracle
    let type_name: &[u8] = match (*(*bio).biter).kind {
        BreakKind::RuleBased => b"N6icu_7422RuleBasedBreakIteratorE\0",
        BreakKind::CodePoint => b"N3PHP22CodePointBreakIteratorE\0",
    };
    retval_stringl(
        &raw mut val,
        type_name.as_ptr() as *const ::core::ffi::c_char,
        type_name.len() - 1,
    );
    zend_hash_str_update(
        debug_info,
        b"type\0".as_ptr() as *const ::core::ffi::c_char,
        4,
        &raw mut val,
    );
    debug_info
    }
}

// ---- position operations (dispatch RBBI / CodePoint) ----

fn bi_current(bio: *mut breakiter_layout) -> i32 {
    unsafe {
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => ubrk_current((*state).ubrk),
        BreakKind::CodePoint => utext_getNativeIndex((*state).utext) as i32,
    }
    }
}
fn bi_first(bio: *mut breakiter_layout) -> i32 {
    unsafe {
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => ubrk_first((*state).ubrk),
        BreakKind::CodePoint => {
            utext_setNativeIndex((*state).utext, 0);
            (*state).last_cp = DONE;
            0
        }
    }
    }
}
fn bi_last(bio: *mut breakiter_layout) -> i32 {
    unsafe {
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => ubrk_last((*state).ubrk),
        BreakKind::CodePoint => {
            let pos = utext_nativeLength((*state).utext);
            utext_setNativeIndex((*state).utext, pos);
            (*state).last_cp = DONE;
            pos as i32
        }
    }
    }
}
fn bi_previous(bio: *mut breakiter_layout) -> i32 {
    unsafe {
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => ubrk_previous((*state).ubrk),
        BreakKind::CodePoint => {
            (*state).last_cp = utext_previous32((*state).utext);
            if (*state).last_cp == DONE {
                DONE
            } else {
                utext_getNativeIndex((*state).utext) as i32
            }
        }
    }
    }
}
fn bi_next(bio: *mut breakiter_layout) -> i32 {
    unsafe {
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => ubrk_next((*state).ubrk),
        BreakKind::CodePoint => {
            (*state).last_cp = utext_next32((*state).utext);
            if (*state).last_cp == DONE {
                DONE
            } else {
                utext_getNativeIndex((*state).utext) as i32
            }
        }
    }
    }
}
fn bi_next_n(bio: *mut breakiter_layout, n: i32) -> i32 {
    unsafe {
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => {
            // BreakIterator::next(int32_t) default implementation
            // in ICU: loop next()/previous().
            let mut result = bi_current(bio);
            if php_zend_type_core::value_is_positive(n) {
                for _ in 0..n {
                    result = ubrk_next((*state).ubrk);
                    if result == DONE {
                        break;
                    }
                }
            } else if php_zend_type_core::value_is_negative(n) {
                for _ in 0..(-n) {
                    result = ubrk_previous((*state).ubrk);
                    if result == DONE {
                        break;
                    }
                }
            }
            result
        }
        BreakKind::CodePoint => {
            let res = utext_moveIndex32((*state).utext, n);
            if php_zend_type_core::value_is_nonzero(res) {
                (*state).last_cp = utext_current32((*state).utext);
                utext_getNativeIndex((*state).utext) as i32
            } else {
                (*state).last_cp = DONE;
                DONE
            }
        }
    }
    }
}
fn bi_following(bio: *mut breakiter_layout, offset: i32) -> i32 {
    unsafe {
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => ubrk_following((*state).ubrk, offset),
        BreakKind::CodePoint => {
            (*state).last_cp = utext_next32From((*state).utext, offset as i64);
            if (*state).last_cp == DONE {
                DONE
            } else {
                utext_getNativeIndex((*state).utext) as i32
            }
        }
    }
    }
}
fn bi_preceding(bio: *mut breakiter_layout, offset: i32) -> i32 {
    unsafe {
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => ubrk_preceding((*state).ubrk, offset),
        BreakKind::CodePoint => {
            (*state).last_cp = utext_previous32From((*state).utext, offset as i64);
            if (*state).last_cp == DONE {
                DONE
            } else {
                utext_getNativeIndex((*state).utext) as i32
            }
        }
    }
    }
}
fn bi_is_boundary(bio: *mut breakiter_layout, offset: i32) -> bool {
    unsafe {
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => ubrk_isBoundary((*state).ubrk, offset) != 0,
        BreakKind::CodePoint => {
            utext_setNativeIndex((*state).utext, offset as i64);
            offset as i64 == utext_getNativeIndex((*state).utext)
        }
    }
    }
}

// ---- registration ----

/// breakiterator_register_BreakIterator_class
pub fn breakiterator_register_BreakIterator_class() {
    unsafe {
    let ce = register_internal_class(
        b"IntlBreakIterator\0",
        &raw const CLASS_INTLBREAKITERATOR_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    zend_class_implements(ce, 1, zend_ce_aggregate.get());
    BreakIterator_ce_ptr.set(ce);
    for (name, value) in BREAKITER_CONSTS {
        declare_long_const(ce, name, *value);
    }
    (*ce).create_object = Some(bi_create_object);
    (*ce).default_object_handlers = (BI_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    ce_set_get_iterator(ce, bi_get_iterator);
    init_handlers(
        BI_HANDLERS.as_ptr(),
        BI_ZO_OFFSET as i32,
        Some(bi_free_obj),
        None,
        Some(bi_clone_obj),
    );
    handler_set_debug(&mut *BI_HANDLERS.as_ptr(), bi_get_debug_info);
    handler_set_compare(&mut *BI_HANDLERS.as_ptr(), bi_compare_objects);

    let rbbi = register_subclass(
        b"IntlRuleBasedBreakIterator\0",
        &raw const CLASS_INTLRULEBASEDBREAKITERATOR_METHODS as *const zend_function_entry,
        BreakIterator_ce_ptr.get(),
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    RuleBasedBreakIterator_ce_ptr.set(rbbi);
    (*rbbi).create_object = Some(bi_create_object);
    (*rbbi).default_object_handlers = (BI_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    ce_set_get_iterator(rbbi, bi_get_iterator);

    let cpbi = register_subclass(
        b"IntlCodePointBreakIterator\0",
        &raw const CLASS_INTLCODEPOINTBREAKITERATOR_METHODS as *const zend_function_entry,
        BreakIterator_ce_ptr.get(),
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    CodePointBreakIterator_ce_ptr.set(cpbi);
    (*cpbi).create_object = Some(bi_create_object);
    (*cpbi).default_object_handlers = (BI_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    ce_set_get_iterator(cpbi, bi_get_iterator);
    }
}

/// breakiterator_register_IntlPartsIterator_class
pub fn breakiterator_register_IntlPartsIterator_class() {
    let ce = register_subclass(
        b"IntlPartsIterator\0",
        &raw const CLASS_INTLPARTSITERATOR_METHODS as *const zend_function_entry,
        IntlIterator_ce_ptr.get(),
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    IntlPartsIterator_ce_ptr.set(ce);
    for (name, value) in PARTS_CONSTS {
        declare_long_const(ce, name, php_zend_helpers::ptr_read(value));
    }
    php_zend_helpers::ptr_mut(ce).create_object = Some(intliterator_create_object);
    php_zend_helpers::ptr_mut(ce).default_object_handlers =
        intliterator_handlers_ptr() as *const ::core::ffi::c_void;
    }

// ---- IntlBreakIterator methods ----

pub fn zim_IntlBreakIterator___construct(
    _execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    zend_throw_exception(
        ::core::ptr::null_mut(),
        b"An object of this type cannot be created with the new operator\0".as_ptr()
            as *const ::core::ffi::c_char,
        0,
    );
    }
}

/// _breakiter_factory: UBRK_CHARACTER 0, WORD 1, LINE 2,
/// SENTENCE 3, TITLE 4.
fn bi_factory(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    type_: i32,
) {
    unsafe {
    let mut locale_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut dummy: usize = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"|s!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale_str,
        &raw mut dummy,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(locale_str.is_null()) {
        locale_str = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    let biter = ubrk_open(
        type_,
        locale_str,
        ::core::ptr::null(),
        0,
        &raw mut status,
    );
    intl_error_set_code(::core::ptr::null_mut(), status);
    if php_zend_type_core::value_is_positive(status) {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"error creating BreakIterator\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_null(&mut *(return_value));
        return;
    }
    object_init_ex(return_value, RuleBasedBreakIterator_ce_ptr.get());
    let bio = bio_fetch(return_value);
    (*bio).biter = Box::into_raw(Box::new(BreakState {
        kind: BreakKind::RuleBased,
        ubrk: biter,
        utext: ::core::ptr::null_mut(),
        last_cp: DONE,
    }));
    }
}

macro_rules! factory {
    ($name:ident, $type:expr) => {
        #[no_mangle]
        pub fn $name(
            execute_data: *mut zend_execute_data,
            return_value: *mut zval,
        ) {
            unsafe {
            bi_factory(execute_data, return_value, $type);
                    }
        }
    };
}
factory!(zim_IntlBreakIterator_createCharacterInstance, 0);
factory!(zim_IntlBreakIterator_createWordInstance, 1);
factory!(zim_IntlBreakIterator_createLineInstance, 2);
factory!(zim_IntlBreakIterator_createSentenceInstance, 3);
factory!(zim_IntlBreakIterator_createTitleInstance, 4);

pub fn zim_IntlBreakIterator_createCodePointInstance(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let mut uec: UErrorCode = U_ZERO_ERROR;
    let ut = utext_openUChars(
        ::core::ptr::null_mut(),
        ::core::ptr::null(),
        0,
        &raw mut uec,
    );
    object_init_ex(return_value, CodePointBreakIterator_ce_ptr.get());
    let bio = bio_fetch(return_value);
    (*bio).biter = Box::into_raw(Box::new(BreakState {
        kind: BreakKind::CodePoint,
        ubrk: ::core::ptr::null_mut(),
        utext: ut,
        last_cp: DONE,
    }));
    }
}

pub fn zim_IntlBreakIterator_getText(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    if (*bio).text.u1 & 0xff == IS_UNDEF {
        retval_null(&mut *(return_value));
    } else {
        *return_value = (*bio).text;
        z_try_addref(return_value);
    }
    }
}

pub fn zim_IntlBreakIterator_setText(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut text: *mut zend_string = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"S\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut text,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    let ut = utext_openUTF8(
        ::core::ptr::null_mut(),
        zstr_val(text),
        zstr_len(text) as i64,
        &raw mut (*bio).err.code,
    );
    if bi_check_status(bio, b"error opening UText\0", return_value) {
        return;
    }
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => {
            ubrk_setUText((*state).ubrk, ut, &raw mut (*bio).err.code);
            utext_close(ut);
        }
        BreakKind::CodePoint => {
            (*state).utext = utext_clone(
                (*state).utext,
                ut,
                false as i8,
                true as i8,
                &raw mut (*bio).err.code,
            );
            utext_close(ut);
            (*state).last_cp = DONE;
        }
    }
    if bi_check_status(
        bio,
        b"error calling BreakIterator::setText()\0",
        return_value,
    ) {
        return;
    }
    zval_ptr_dtor(&raw mut (*bio).text);
    // ZVAL_STR_COPY(&bio->text, text)
    (*bio).text.value.str_0 = zstr_copy(text);
    // ZVAL_STR_COPY: interned strings get IS_INTERNED_STRING_EX
    (*bio).text.u1 = if *((text as *const u8).add(4) as *const u32) & (1 << 6) != 0 {
        IS_STRING
    } else {
        IS_STRING_EX
    };
    (*bio).text.u2 = 0;
    retval_bool(&mut *(return_value), true);
    }
}

/// INTL_METHOD_CHECK_STATUS for the breakiter layout.
fn bi_check_status(
    bio: *mut breakiter_layout,
    msg: &[u8],
    return_value: *mut zval,
) -> bool {
    unsafe {
    intl_error_set_code(::core::ptr::null_mut(), (*bio).err.code);
    if php_zend_type_core::value_is_positive((*bio).err.code) {
        intl_errors_set_custom_msg(bio_err(&mut *(bio)), msg.as_ptr() as *const ::core::ffi::c_char);
        retval_bool(&mut *(return_value), false);
        return true;
    }
    false
    }
}

fn bi_no_args(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    f: unsafe fn(*mut breakiter_layout) -> i32,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    retval_long(&mut *(return_value), f(bio) as i64);
    }
}
fn bi_int32_arg(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    f: unsafe fn(*mut breakiter_layout, i32) -> i32,
) {
    unsafe {
    let mut arg: i64 = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut arg,
    ) == FAILURE
    {
        return;
    }
    // fetch happens after range check upstream, but INIT_VARS
    // already reset the global error; object error reset is in
    // FETCH. Range check first:
    if !crate::intl_core::int32_arg_valid(arg) {
        zend_argument_value_error(
            1,
            b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
            i32::MIN,
            i32::MAX,
        );
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    retval_long(&mut *(return_value), f(bio, arg as i32) as i64);
    }
}

macro_rules! no_args_method {
    ($name:ident, $f:ident) => {
        #[no_mangle]
        pub fn $name(
            execute_data: *mut zend_execute_data,
            return_value: *mut zval,
        ) {
            unsafe {
            bi_no_args(execute_data, return_value, $f);
                    }
        }
    };
}
no_args_method!(zim_IntlBreakIterator_first, bi_first);
no_args_method!(zim_IntlBreakIterator_last, bi_last);
no_args_method!(zim_IntlBreakIterator_previous, bi_previous);
no_args_method!(zim_IntlBreakIterator_current, bi_current);

macro_rules! int32_method {
    ($name:ident, $f:ident) => {
        #[no_mangle]
        pub fn $name(
            execute_data: *mut zend_execute_data,
            return_value: *mut zval,
        ) {
            unsafe {
            bi_int32_arg(execute_data, return_value, $f);
                    }
        }
    };
}
int32_method!(zim_IntlBreakIterator_following, bi_following);
int32_method!(zim_IntlBreakIterator_preceding, bi_preceding);

pub fn zim_IntlBreakIterator_next(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut arg: *mut zval = ::core::ptr::null_mut();
    if zend_parse_parameters(
        num_args(execute_data),
        b"|z\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut arg,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(arg.is_null()) || (*zval_deref(arg)).u1 & 0xff == IS_NULL {
        // upstream ZEND_NUM_ARGS()=0 then _breakiter_no_args
        reset_global_error();
        let bio = bio_fetch_constructed(execute_data);
        if php_zend_type_core::ptr_is_absent(bio.is_null()) {
            return;
        }
        retval_long(&mut *(return_value), bi_next(bio) as i64);
    } else {
        bi_int32_arg(execute_data, return_value, bi_next_n);
    }
    }
}

pub fn zim_IntlBreakIterator_isBoundary(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut offset: i64 = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut offset,
    ) == FAILURE
    {
        return;
    }
    if !crate::intl_core::int32_arg_valid(offset) {
        zend_argument_value_error(
            1,
            b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
            i32::MIN,
            i32::MAX,
        );
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    retval_bool(&mut *(return_value), bi_is_boundary(bio, offset as i32));
    }
}

pub fn zim_IntlBreakIterator_getLocale(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut locale_type: i64 = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale_type,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_nonzero(locale_type) && php_zend_type_core::value_is_not_one(locale_type) {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"invalid locale type\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    let state = (*bio).biter;
    match (*state).kind {
        BreakKind::RuleBased => {
            let locale = ubrk_getLocaleByType(
                (*state).ubrk,
                locale_type as i32,
                &raw mut (*bio).err.code,
            );
            if bi_check_status(bio, b"Call to ICU method has failed\0", return_value) {
                return;
            }
            // ICU C++ Locale name for root is "" (ubrk C API
            // returns "root"); measured on oracle.
            if libc_strlen(locale) == 4
                && ::core::slice::from_raw_parts(locale as *const u8, 4) == b"root"
            {
                retval_empty_string(return_value);
            } else {
                retval_stringl(return_value, locale, libc_strlen(locale));
            }
        }
        BreakKind::CodePoint => {
            // BreakIterator::getLocale base: empty Locale
            retval_empty_string(return_value);
        }
    }
    }
}

pub fn zim_IntlBreakIterator_getPartsIterator(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut key_type: i64 = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut key_type,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_nonzero(key_type) && php_zend_type_core::value_is_not_one(key_type) && key_type != 2 {
        zend_argument_value_error(
            1,
            b"must be one of IntlPartsIterator::KEY_SEQUENTIAL, IntlPartsIterator::KEY_LEFT, or IntlPartsIterator::KEY_RIGHT\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    parts_iterator_from_breakiterator(
        this_ptr(execute_data),
        return_value,
        key_type as i32,
    );
    }
}

pub fn zim_IntlBreakIterator_getErrorCode(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch(this_ptr(execute_data));
    retval_long(&mut *(return_value), (*bio).err.code as i64);
    }
}
pub fn zim_IntlBreakIterator_getErrorMessage(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch(this_ptr(execute_data));
    let message = intl_error_get_message(bio_err(&mut *(bio)));
    retval_str(return_value, message);
    }
}
pub fn zim_IntlBreakIterator_getIterator(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    zend_create_internal_iterator_zval(return_value, this_ptr(execute_data));
    }
}

// ---- IntlRuleBasedBreakIterator methods ----

pub fn zim_IntlRuleBasedBreakIterator___construct(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let mut rules: *mut zend_string = ::core::ptr::null_mut();
    let mut compiled: bool = false;
    let mut status: UErrorCode = U_ZERO_ERROR;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"S|b\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut rules,
        &raw mut compiled,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch(this_ptr(execute_data));
    intl_error_reset(bio_err(&mut *(bio)) as *mut intl_error);
    if php_zend_type_core::ptr_is_present((*bio).biter.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"IntlRuleBasedBreakIterator object is already constructed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let rbbi: *mut UBreakIterator;
    if !compiled {
        let rules_bytes = zstr_bytes(rules);
        let Some(rules16) = utf8_to_utf16_status(&rules_bytes, &raw mut status) else {
            zend_throw_exception(
                IntlException_ce_ptr.get() as *mut _,
                b"IntlRuleBasedBreakIterator::__construct(): rules were not a valid UTF-8 string\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                0,
            );
            return;
        };
        let mut parse_error = UParseError {
            line: 0,
            offset: 0,
            pre_context: [0; 16],
            post_context: [0; 16],
        };
        rbbi = ubrk_openRules(
            rules16.as_ptr(),
            rules16.len() as i32,
            ::core::ptr::null(),
            0,
            &raw mut parse_error,
            &raw mut status,
        );
        intl_error_set_code(::core::ptr::null_mut(), status);
        if php_zend_type_core::value_is_positive(status) {
            let mut parse_error_str = intl_parse_error_to_string(&raw mut parse_error);
            let msg = if php_zend_type_core::ptr_is_absent(parse_error_str.s.is_null()) {
                b"\0".as_ptr() as *const ::core::ffi::c_char
            } else {
                zstr_val(parse_error_str.s)
            };
            zend_throw_exception_ex(
                IntlException_ce_ptr.get() as *mut _,
                0,
                b"IntlRuleBasedBreakIterator::__construct(): unable to create RuleBasedBreakIterator from rules (%s)\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                msg,
            );
            // smart_str_free
            if php_zend_type_core::ptr_is_present(parse_error_str.s.is_null()) {
                zend_string_release_ex(parse_error_str.s, false);
                parse_error_str.s = ::core::ptr::null_mut();
            }
            if php_zend_type_core::ptr_is_present(rbbi.is_null()) {
                ubrk_close(rbbi);
            }
            return;
        }
    } else {
        rbbi = ubrk_openBinaryRules(
            zstr_val(rules) as *const u8,
            zstr_len(rules) as i32,
            ::core::ptr::null(),
            0,
            &raw mut status,
        );
        if php_zend_type_core::value_is_positive(status) {
            zend_throw_exception(
                IntlException_ce_ptr.get() as *mut _,
                b"IntlRuleBasedBreakIterator::__construct(): unable to create instance from compiled rules\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                0,
            );
            if php_zend_type_core::ptr_is_present(rbbi.is_null()) {
                ubrk_close(rbbi);
            }
            return;
        }
    }
    (*bio).biter = Box::into_raw(Box::new(BreakState {
        kind: BreakKind::RuleBased,
        ubrk: rbbi,
        utext: ::core::ptr::null_mut(),
        last_cp: DONE,
    }));
    if compiled {
        (*bio).compiled_rules = zstr_copy(rules);
    }
    }
}

pub fn zim_IntlRuleBasedBreakIterator_getRules(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    // Rule source from the binary-rules header (see file doc).
    let Some(bin) = binary_rules((*bio).biter) else {
        intl_errors_set(
            bio_err(&mut *(bio)),
            (*bio).err.code,
            b"Error converting result to UTF-8 string\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    };
    if bin.len() < 48 {
        retval_empty_string(return_value);
        return;
    }
    let off = i32::from_le_bytes(bin[40..44].try_into().unwrap()) as usize;
    let len = i32::from_le_bytes(bin[44..48].try_into().unwrap()) as usize;
    if off + len > bin.len() {
        retval_empty_string(return_value);
        return;
    }
    retval_stringl(
        return_value,
        bin[off..].as_ptr() as *const ::core::ffi::c_char,
        len,
    );
    }
}

pub fn zim_IntlRuleBasedBreakIterator_getRuleStatus(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    retval_long(&mut *(return_value), ubrk_getRuleStatus((*(*bio).biter).ubrk) as i64);
    }
}

pub fn zim_IntlRuleBasedBreakIterator_getRuleStatusVec(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    let ubrk = (*(*bio).biter).ubrk;
    let mut num_rules = ubrk_getRuleStatusVec(
        ubrk,
        ::core::ptr::null_mut(),
        0,
        &raw mut (*bio).err.code,
    );
    // ZEND_ASSERT(err == U_BUFFER_OVERFLOW_ERROR)
    (*bio).err.code = U_ZERO_ERROR;
    let mut rules = vec![0i32; num_rules.max(0) as usize];
    num_rules = ubrk_getRuleStatusVec(
        ubrk,
        rules.as_mut_ptr(),
        num_rules,
        &raw mut (*bio).err.code,
    );
    if php_zend_type_core::value_is_positive((*bio).err.code) {
        intl_errors_set(
            bio_err(&mut *(bio)),
            (*bio).err.code,
            b"failed obtaining the status values\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    array_init(return_value);
    zend_hash_real_init_packed((*return_value).value.arr);
    for i in 0..num_rules {
        add_next_index_long(return_value, rules[i as usize] as i64);
    }
    }
}

pub fn zim_IntlRuleBasedBreakIterator_getBinaryRules(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    let Some(bin) = binary_rules((*bio).biter) else {
        intl_errors_set(
            bio_err(&mut *(bio)),
            (*bio).err.code,
            b"the rules are too large\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    };
    retval_stringl(
        return_value,
        bin.as_ptr() as *const ::core::ffi::c_char,
        bin.len(),
    );
    }
}

pub fn zim_IntlCodePointBreakIterator_getLastCodePoint(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let bio = bio_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(bio.is_null()) {
        return;
    }
    retval_long(&mut *(return_value), (*(*bio).biter).last_cp as i64);
    }
}

// ---- BreakIterator plain iterator (foreach over positions) ----

/// _breakiter_prolog: bio or null-state error set.
fn bi_iter_prolog(
    iter: *mut zend_object_iterator_layout,
) -> *mut breakiter_layout {
    unsafe {
    let bio = bio_fetch(&raw mut (*iter).data);
    intl_errors_reset(bio_err(&mut *(bio)));
    if php_zend_type_core::ptr_is_absent((*bio).biter.is_null()) {
        intl_errors_set(
            bio_err(&mut *(bio)),
            U_INVALID_STATE_ERROR,
            b"The BreakIterator object backing the PHP iterator is not properly constructed\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
    }
    bio
    }
}
fn bi_iter_destroy_it(iter: *mut zend_object_iterator_layout) {
    unsafe {
    zval_ptr_dtor(&raw mut (*iter).data);
    }
}
fn bi_iter_move_forward(iter: *mut zend_object_iterator_layout) {
    let bio = bi_iter_prolog(iter);
    let zoi = iter as *mut zoi_with_current_layout;
    zoi_with_current_invalidate_current(iter);
    if php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut(bio).biter.is_null()) {
        return;
    }
    let pos = bi_next(bio);
    if pos != DONE {
        retval_long(&mut php_zend_helpers::ptr_mut(zoi).current, pos as i64);
    }
    }
fn bi_iter_rewind(iter: *mut zend_object_iterator_layout) {
    let bio = bi_iter_prolog(iter);
    let zoi = iter as *mut zoi_with_current_layout;
    if php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut(bio).biter.is_null()) {
        return;
    }
    let pos = bi_first(bio);
    retval_long(&mut php_zend_helpers::ptr_mut(zoi).current, pos as i64);
    }
fn bi_iter_dtor_self(iter: *mut zend_object_iterator_layout) {
    bi_iter_destroy_it(iter);
    }

static BI_ITERATOR_FUNCS: zend_object_iterator_funcs_layout =
    zend_object_iterator_funcs_layout {
        dtor: Some(bi_iter_dtor_self),
        valid: Some(zoi_with_current_valid),
        get_current_data: Some(zoi_with_current_get_current_data),
        get_current_key: None,
        move_forward: Some(bi_iter_move_forward),
        rewind: Some(bi_iter_rewind),
        invalidate_current: Some(zoi_with_current_invalidate_current),
        get_gc: None,
    };

/// _breakiterator_get_iterator (ce->get_iterator)
extern "C" fn bi_get_iterator(
    _ce: *mut zend_class_entry,
    object: *mut zval,
    by_ref: i32,
) -> *mut ::core::ffi::c_void {
    unsafe {
    if php_zend_type_core::value_is_nonzero(by_ref) {
        zend_throw_exception(
            ::core::ptr::null_mut(),
            b"Iteration by reference is not supported\0".as_ptr()
                as *const ::core::ffi::c_char,
            0,
        );
        return ::core::ptr::null_mut();
    }
    let bio = bio_fetch(object);
    if php_zend_type_core::ptr_is_absent((*bio).biter.is_null()) {
        zend_throw_exception(
            ::core::ptr::null_mut(),
            b"The BreakIterator is not properly constructed\0".as_ptr()
                as *const ::core::ffi::c_char,
            0,
        );
        return ::core::ptr::null_mut();
    }
    let iter = _emalloc(::core::mem::size_of::<zoi_with_current_layout>())
        as *mut zoi_with_current_layout;
    ::core::ptr::write_bytes(
        iter as *mut u8,
        0,
        ::core::mem::size_of::<zoi_with_current_layout>(),
    );
    zend_iterator_init(iter as *mut ::core::ffi::c_void);
    zval_obj_copy(&raw mut (*iter).zoi.data, obj_of_zval(object));
    (*iter).zoi.funcs = &raw const BI_ITERATOR_FUNCS;
    (*iter).zoi.index = 0;
    (*iter).destroy_it = Some(bi_iter_destroy_it);
    (*iter).wrapping_obj.u1 = IS_UNDEF;
    (*iter).current.u1 = IS_UNDEF;
    iter as *mut ::core::ffi::c_void
    }
}

// ---- IntlPartsIterator ----
// zoi_break_iter_parts { zoi_with_current zoi_cur;
// parts_iter_key_type key_type; BreakIterator_object *bio;
// zend_ulong index_right; }
#[repr(C)]
struct parts_iter_layout {
    zoi_cur: zoi_with_current_layout,
    key_type: i32,
    _pad: i32,
    bio: *mut breakiter_layout,
    index_right: u64,
}

use self::bi_iter_destroy_it as parts_destroy_it;
fn parts_get_current_key(
    iter: *mut zend_object_iterator_layout,
    key: *mut zval,
) {
    unsafe {
    let zoi_bit = iter as *mut parts_iter_layout;
    if (*zoi_bit).key_type == 2 && php_zend_type_core::value_is_zero((*iter).index) {
        retval_long(&mut *(key), (*zoi_bit).index_right as i64);
    } else {
        retval_long(&mut *(key), (*iter).index as i64);
    }
    }
}
fn parts_move_forward(iter: *mut zend_object_iterator_layout) {
    unsafe {
    let zoi_bit = iter as *mut parts_iter_layout;
    let bio = (*zoi_bit).bio;
    zoi_with_current_invalidate_current(iter);
    let cur = bi_current(bio);
    if cur == DONE {
        return;
    }
    let next = bi_next(bio);
    if next == DONE {
        return;
    }
    if php_zend_type_core::value_is_one((*zoi_bit).key_type) {
        (*iter).index = cur as u64;
    } else if (*zoi_bit).key_type == 2 {
        (*iter).index = next as u64;
        (*zoi_bit).index_right = next as u64;
    }
    let text = (*bio).text.value.str_0;
    let s = zstr_val(text);
    let res = zend_string_alloc((next - cur) as usize, false);
    ::core::ptr::copy_nonoverlapping(
        s.add(cur as usize),
        zstr_val(res),
        (next - cur) as usize,
    );
    *zstr_val(res).add((next - cur) as usize) = 0;
    retval_str(&raw mut (*zoi_bit).zoi_cur.current, res);
    }
}
fn parts_rewind(iter: *mut zend_object_iterator_layout) {
    let zoi_bit = iter as *mut parts_iter_layout;
    let bio = php_zend_helpers::ptr_mut(zoi_bit).bio;
    if php_zend_helpers::ptr_mut(zoi_bit).zoi_cur.current.u1 & 0xff != IS_UNDEF {
        zoi_with_current_invalidate_current(iter);
    }
    bi_first(bio);
    parts_move_forward(iter);
    }

static PARTS_ITERATOR_FUNCS: zend_object_iterator_funcs_layout =
    zend_object_iterator_funcs_layout {
        dtor: Some(zoi_with_current_dtor),
        valid: Some(zoi_with_current_valid),
        get_current_data: Some(zoi_with_current_get_current_data),
        get_current_key: Some(parts_get_current_key),
        move_forward: Some(parts_move_forward),
        rewind: Some(parts_rewind),
        invalidate_current: Some(zoi_with_current_invalidate_current),
        get_gc: Some(zoi_with_current_get_gc),
    };

/// IntlIterator_from_BreakIterator_parts
fn parts_iterator_from_breakiterator(
    break_iter_zv: *mut zval,
    object: *mut zval,
    key_type: i32,
) {
    unsafe {
    object_init_ex(object, IntlPartsIterator_ce_ptr.get());
    let ii = iterator_fetch_no_check(object);
    let iter = _emalloc(::core::mem::size_of::<parts_iter_layout>())
        as *mut parts_iter_layout;
    ::core::ptr::write_bytes(
        iter as *mut u8,
        0,
        ::core::mem::size_of::<parts_iter_layout>(),
    );
    zend_iterator_init(iter as *mut ::core::ffi::c_void);
    // ZVAL_COPY(&ii->iterator->data, break_iter_zv)
    (*iter).zoi_cur.zoi.data = *break_iter_zv;
    z_try_addref(&raw mut (*iter).zoi_cur.zoi.data);
    (*iter).zoi_cur.zoi.funcs = &raw const PARTS_ITERATOR_FUNCS;
    (*iter).zoi_cur.zoi.index = 0;
    (*iter).zoi_cur.destroy_it = Some(parts_destroy_it);
    (*iter).zoi_cur.wrapping_obj.u1 = IS_UNDEF;
    (*iter).zoi_cur.current.u1 = IS_UNDEF;
    (*iter).bio = bio_fetch(break_iter_zv);
    (*iter).key_type = key_type;
    (*iter).index_right = 0;
    (*ii).handle = iter as *mut ::core::ffi::c_void;
    }
}

/// INTLITERATOR_METHOD_FETCH_OBJECT for parts methods.
fn parts_fetch_constructed(
    execute_data: *mut zend_execute_data,
) -> *mut intl_object_layout {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return ::core::ptr::null_mut();
    }
    let ii = iterator_fetch_no_check(this_ptr(execute_data));
    intl_error_reset(err_ptr(&mut *(ii)) as *mut intl_error);
    if php_zend_type_core::ptr_is_absent((*ii).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Found unconstructed IntlIterator\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    ii
    }
}

pub fn zim_IntlPartsIterator_getBreakIterator(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let ii = parts_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(ii.is_null()) {
        return;
    }
    let iter = php_zend_helpers::ptr_mut(ii).handle as *mut zend_object_iterator_layout;
    // RETURN_COPY_DEREF(&ii->iterator->data)
    let data = zval_deref(&raw mut php_zend_helpers::ptr_mut(iter).data);
    php_zend_helpers::ptr_write(return_value, php_zend_helpers::ptr_read(data));
    z_try_addref(return_value);
    }

pub fn zim_IntlPartsIterator_getRuleStatus(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let ii = parts_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(ii.is_null()) {
        return;
    }
    let iter = (*ii).handle as *mut zend_object_iterator_layout;
    let obj = obj_of_zval(&raw mut (*iter).data);
    let ce = ce_of_object(obj);
    // zend_call_method_with_0_params(..., "getrulestatus", ...)
    let fn_table = (ce as *const u8).add(64) as *const zend_array;
    let func = zend_hash_str_find_ptr(
        fn_table,
        b"getrulestatus\0".as_ptr() as *const ::core::ffi::c_char,
        13,
    );
    if php_zend_type_core::ptr_is_absent(func.is_null()) {
        let ce_name = *((ce as *const u8).add(8) as *const *mut zend_string);
        zend_error_noreturn(
            16, // E_CORE_ERROR
            b"Couldn't find implementation for method %s::%s\0".as_ptr()
                as *const ::core::ffi::c_char,
            zstr_val(ce_name),
            b"getrulestatus\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    zend_call_method_with_0_params(
        obj,
        ce,
        ::core::ptr::null_mut(),
        b"getrulestatus\0".as_ptr() as *const ::core::ffi::c_char,
        return_value,
    );
    }
}
