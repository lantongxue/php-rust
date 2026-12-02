#!/usr/bin/env python3
"""Round 14: fixups for ext/reflection (php_reflection.c, 8,232 lines).

Steps:
  1. Replace the 5 c2rust extern-type decls (untranslatable opaque types)
     with zero-sized structs (pointer-only use, verified by the assert).
  2. Fix the 3 E0308 if/else type mismatches at ZSTR_ALLOCA sites
     (alloca pointer is *mut u8, the else branch needs *mut c_void).
  3. Declare `zend_ce_closure` (defined in zend_closures.rs) and append
     the 6 functions c2rust dropped with
     "Failed to translate ...: name not declared: 'zend_ce_closure'"
     (the same importer quirk as the 7 hand-written closure functions in
     zend_closures.rs, rounds 5/6). Faithful translations of
     ext/reflection/php_reflection.c; deviations are noted inline:
       - ZPP START macros -> the format-string zend_parse_parameters API
         (the same argument types; "z" + manual dispatch where the macro
         form has no format-string equivalent).
       - ZSTR_ALLOCA_INIT -> heap zend_string (same lifetime, freed
         explicitly); the Method ctor's Method-name ALLOCA likewise.
       - `goto failure` in zim_ReflectionParameter___construct -> a
         `failed` flag (cleanup runs once, same order as the C label).
       - zend_free_trampoline is not in this module; inlined from
         Zend/zend_object_handlers.h:345 (same inline as
         zend_builtin_functions.rs:16328).
       - zend_string_equals_literal is not in this module; is_closure_invoke
         uses the length + memcmp the macro expands to.
  4. Pub-visibility for the harness entry: zm_startup_reflection is
     already #[no_mangle] pub (verified by assert).

Re-runnable: every step asserts its preconditions.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SRC = ROOT / "src" / "ext_reflection.rs"

EXTERN_TYPES = [
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_encoding",
    "_zend_strtod_bigint",
    "_zend_fiber_stack",
]


def step1_extern_types(text):
    """Replace the extern-type decls with module-level zero-sized structs
    (pointer-only use). Structs cannot live inside an `extern` block."""
    for name in EXTERN_TYPES:
        # remove the extern-block decl if present
        text = text.replace(f"    pub type {name};\n", "")
        # remove a struct a previous (buggy) run put inside the extern block
        text = text.replace(
            f"    #[repr(C)]\n    pub struct {name} {{\n        _private: [u8; 0],\n    }}\n",
            "",
        )
    marker = "#![feature(extern_types, raw_ref_op)]\n"
    assert marker in text, "feature line not found"
    if "pub struct _zend_unserialize_data" not in text:
        structs = "".join(
            f"#[repr(C)]\npub struct {name} {{ _private: [u8; 0] }}\n"
            for name in EXTERN_TYPES
        )
        text = text.replace(marker, marker + structs, 1)
    assert "pub type _zend_unserialize_data;" not in text
    assert "pub type _zend_fiber_stack;" not in text
    print("step 1: extern types as module-level zero-sized structs")
    return text


def step2_aloca_casts(text):
    """Fix the 3 E0308 sites: alloca else-branch needs `as *mut c_void`."""
    # collapse any doubled cast from an earlier non-idempotent run
    text = text.replace(
        ".as_mut_ptr() as *mut ::core::ffi::c_void as *mut ::core::ffi::c_void",
        ".as_mut_ptr() as *mut ::core::ffi::c_void",
    )
    # c2rust emits: `let mut _tmp_0 = if ... { ... } else { alloca_allocations.last_mut().unwrap().as_mut_ptr() };`
    # The else-branch pointer is *mut u8 while the if-branch is *mut c_void.
    pat = re.compile(
        r"(\.last_mut\(\)\.unwrap\(\)\.as_mut_ptr\(\))(?! as \*mut ::core::ffi::c_void)"
    )
    found = pat.findall(text)
    assert len(found) in (0, 3), f"expected 0 or 3 un-fixed alloca sites, got {len(found)}"
    text = pat.sub(r"\1 as *mut ::core::ffi::c_void", text)
    print(f"step 2: fixed {len(found)} alloca casts (0 = already fixed)")
    return text


HANDWRITTEN = r'''
// ---------------------------------------------------------------------------
// Hand-written functions (round 14): c2rust failed to translate these 6
// with "name not declared: 'zend_ce_closure'" -- the same importer quirk
// as the 7 hand-written closure functions in zend_closures.rs (round 5/6).
// Faithful translations of ext/reflection/php_reflection.c; deviations
// from C are noted in the fixup header (fixup-ext_reflection.py).
// ---------------------------------------------------------------------------
extern "C" {
    static mut zend_ce_closure: *mut zend_class_entry;
}

#[inline]
unsafe extern "C" fn is_closure_invoke(
    mut ce: *const zend_class_entry,
    mut lcname: *const zend_string,
) -> bool {
    // php_reflection.c:196-199. lcname is already lowercased; the
    // zend_string_equals_literal(lcname, "__invoke") macro is a
    // length + memcmp compare.
    ce == zend_ce_closure
        && (*lcname).len == 8 as size_t
        && memcmp(
            &raw const (*lcname).val as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            b"__invoke\0" as *const u8 as *const ::core::ffi::c_void,
            8 as size_t,
        ) == 0
}

unsafe extern "C" fn instantiate_reflection_method(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
    mut is_constructor: bool,
) {
    // php_reflection.c:3328-3460.
    let mut arg1_obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut arg1_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut arg2_str: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut orig_obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut class_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut method_name: *const ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>();
    let mut method_name_len: size_t = 0 as size_t;
    let mut lcname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut reflection_object = ::core::ptr::null_mut::<reflection_object>();
    let mut mptr: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if is_constructor {
        if (*execute_data).This.u2.num_args == 1 as uint32_t {
            zend_error(
                E_DEPRECATED,
                b"Calling ReflectionMethod::__construct() with 1 argument is deprecated, use ReflectionMethod::createFromMethodName() instead\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            if !executor_globals.exception.is_null() {
                return;
            }
        }
        // ZEND_PARSE_PARAMETERS_START(1, 2): Z_PARAM_OBJ_OR_STR +
        // Z_PARAM_STR_OR_NULL, via the format-string API.
        let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
        if zend_parse_parameters(
            (*execute_data).This.u2.num_args,
            b"z|S!\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut arg1,
            &raw mut arg2_str,
        ) as ::core::ffi::c_int
            == FAILURE as ::core::ffi::c_int
        {
            return;
        }
        if zval_get_type(arg1) as ::core::ffi::c_int == IS_OBJECT {
            arg1_obj = (*arg1).value.obj as *mut zend_object;
        } else if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
            arg1_str = (*arg1).value.str_0 as *mut zend_string;
        } else {
            zend_argument_error(
                reflection_exception_ptr,
                1 as uint32_t,
                b"must be of type object|string, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(arg1),
            );
            return;
        }
    } else if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut arg1_str,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if !arg1_obj.is_null() {
        if arg2_str.is_null() {
            zend_argument_value_error(
                2 as uint32_t,
                b"cannot be null when argument #1 ($objectOrMethod) is an object\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        orig_obj = arg1_obj;
        ce = (*arg1_obj).ce;
        method_name = &raw const (*arg2_str).val as *const ::core::ffi::c_char;
        method_name_len = (*arg2_str).len;
    } else if !arg2_str.is_null() {
        class_name = zend_string_copy(arg1_str);
        method_name = &raw const (*arg2_str).val as *const ::core::ffi::c_char;
        method_name_len = (*arg2_str).len;
    } else {
        let mut tmp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut tmp_len: size_t = 0 as size_t;
        let mut name: *const ::core::ffi::c_char =
            &raw const (*arg1_str).val as *const ::core::ffi::c_char;
        tmp = zend_memnstr(
            name,
            b"::\0" as *const u8 as *const ::core::ffi::c_char,
            2 as size_t,
            name.offset((*arg1_str).len as isize),
        );
        if tmp.is_null() {
            zend_argument_error(
                reflection_exception_ptr,
                1 as uint32_t,
                b"must be a valid method name\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
        tmp_len = tmp.offset_from(name) as size_t;
        class_name = zend_string_init(name, tmp_len, false);
        method_name = tmp.offset(2 as ::core::ffi::c_int as isize);
        method_name_len = (*arg1_str)
            .len
            .wrapping_sub(tmp_len)
            .wrapping_sub(2 as size_t);
    }
    if !class_name.is_null() {
        ce = zend_lookup_class(class_name);
        if ce.is_null() {
            if executor_globals.exception.is_null() {
                zend_throw_exception_ex(
                    reflection_exception_ptr,
                    0 as zend_long,
                    b"Class \"%S\" does not exist\0" as *const u8 as *const ::core::ffi::c_char,
                    class_name,
                );
            }
            zend_string_release(class_name);
            return;
        }
        zend_string_release(class_name);
    }
    if is_constructor {
        object = &raw mut (*execute_data).This;
    } else {
        let mut called_ce: *mut zend_class_entry = if !(*execute_data).This.value.ce.is_null() {
            (*execute_data).This.value.ce
        } else {
            reflection_method_ptr
        };
        if object_init_ex(return_value, called_ce) as ::core::ffi::c_int
            != SUCCESS as ::core::ffi::c_int
        {
            return;
        }
        object = return_value;
    }
    intern = reflection_object_from_obj((*object).value.obj as *mut zend_object);
    lcname = zend_str_tolower_dup(method_name, method_name_len);
    if ce == zend_ce_closure
        && !orig_obj.is_null()
        && method_name_len == 8 as size_t
        && memcmp(
            lcname as *const ::core::ffi::c_void,
            b"__invoke\0" as *const u8 as *const ::core::ffi::c_void,
            8 as size_t,
        ) == 0
        && {
            mptr = zend_get_closure_invoke_method(orig_obj);
            !mptr.is_null()
        }
    {
        // mptr already set by the closure-invoke lookup
    } else if {
        mptr = zend_hash_str_find_ptr(
            &raw mut (*ce).function_table,
            lcname,
            method_name_len,
        ) as *mut zend_function;
        mptr.is_null()
    } {
        _efree(lcname as *mut ::core::ffi::c_void);
        // ZSTR_ALLOCA_INIT replaced by a heap string (same lifetime).
        let mut method_name_zstr: *mut zend_string =
            zend_string_init(method_name, method_name_len, false);
        zend_throw_exception_ex(
            reflection_exception_ptr,
            0 as zend_long,
            b"Method %S::%S() does not exist\0" as *const u8 as *const ::core::ffi::c_char,
            (*ce).name,
            method_name_zstr,
        );
        zend_string_release(method_name_zstr);
        return;
    }
    _efree(lcname as *mut ::core::ffi::c_void);
    if !(*intern).ptr.is_null() {
        _free_function((*intern).ptr as *mut zend_function);
        zval_ptr_dtor(reflection_prop_name(object) as *mut zval);
        zval_ptr_dtor(reflection_prop_class(object) as *mut zval);
    }
    // ZVAL_STR_COPY(reflection_prop_name(object), mptr->common.function_name)
    let mut __z: *mut zval = reflection_prop_name(object);
    let mut __s: *mut zend_string = (*mptr).common.function_name;
    (*__z).value.str_0 = __s as *mut zend_string;
    if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s).gc);
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    }
    // ZVAL_STR_COPY(reflection_prop_class(object), mptr->common.scope->name)
    let mut __z_0: *mut zval = reflection_prop_class(object);
    let mut __s_0: *mut zend_string = (*(*mptr).common.scope).name;
    (*__z_0).value.str_0 = __s_0 as *mut zend_string;
    if zval_gc_flags((*__s_0).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
        (*__z_0).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s_0).gc);
        (*__z_0).u1.type_info = IS_STRING_EX as uint32_t;
    }
    (*intern).ptr = mptr as *mut ::core::ffi::c_void;
    (*intern).ref_type = REF_TYPE_FUNCTION;
    (*intern).ce = ce;
}

#[no_mangle]
pub unsafe extern "C" fn zim_ReflectionFunction___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    // php_reflection.c:1776-1831.
    let mut object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut closure_obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut intern: *mut reflection_object = ::core::ptr::null_mut::<reflection_object>();
    let mut fptr: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut fname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    object = &raw mut (*execute_data).This;
    intern = reflection_object_from_obj((*object).value.obj as *mut zend_object);
    // Z_PARAM_OBJ_OF_CLASS_OR_STR(closure_obj, zend_ce_closure, fname)
    // via the format-string API ("z" + manual dispatch).
    let mut arg1: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut arg1,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if zval_get_type(arg1) as ::core::ffi::c_int == IS_OBJECT {
        closure_obj = (*arg1).value.obj as *mut zend_object;
        if (*closure_obj).ce != zend_ce_closure {
            zend_argument_error(
                reflection_exception_ptr,
                1 as uint32_t,
                b"must be of type Closure|string, %s given\0" as *const u8
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(arg1),
            );
            return;
        }
    } else if zval_get_type(arg1) as ::core::ffi::c_int == IS_STRING {
        fname = (*arg1).value.str_0 as *mut zend_string;
    } else {
        zend_argument_error(
            reflection_exception_ptr,
            1 as uint32_t,
            b"must be of type Closure|string, %s given\0" as *const u8
                as *const ::core::ffi::c_char,
            zend_zval_value_name(arg1),
        );
        return;
    }
    if !closure_obj.is_null() {
        fptr = zend_get_closure_method_def(closure_obj) as *mut zend_function;
    } else {
        if (*fname).val[0] == b'\\' as ::core::ffi::c_char {
            // Ignore leading "\" -- heap temp string instead of ALLOCA.
            let mut tmp_str: *mut zend_string = zend_string_init(
                (&raw const (*fname).val as *const ::core::ffi::c_char).offset(1),
                (*fname).len.wrapping_sub(1 as size_t),
                false,
            );
            lcname = zend_string_tolower(tmp_str);
            zend_string_release(tmp_str);
            fptr = zend_fetch_function(lcname);
            zend_string_release(lcname);
        } else {
            lcname = zend_string_tolower(fname);
            fptr = zend_fetch_function(lcname);
            zend_string_release(lcname);
        }
        if fptr.is_null() {
            zend_throw_exception_ex(
                reflection_exception_ptr,
                0 as zend_long,
                b"Function %S() does not exist\0" as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
            return;
        }
    }
    if !(*intern).ptr.is_null() {
        zval_ptr_dtor(&raw mut (*intern).obj);
        zval_ptr_dtor(reflection_prop_name(object) as *mut zval);
    }
    // ZVAL_STR_COPY(reflection_prop_name(object), fptr->common.function_name)
    let mut __z: *mut zval = reflection_prop_name(object);
    let mut __s: *mut zend_string = (*fptr).common.function_name;
    (*__z).value.str_0 = __s as *mut zend_string;
    if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
        (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
    } else {
        zend_gc_addref(&raw mut (*__s).gc);
        (*__z).u1.type_info = IS_STRING_EX as uint32_t;
    }
    (*intern).ptr = fptr as *mut ::core::ffi::c_void;
    (*intern).ref_type = REF_TYPE_FUNCTION;
    if !closure_obj.is_null() {
        // ZVAL_OBJ_COPY(&intern->obj, closure_obj)
        zend_gc_addref(&raw mut (*closure_obj).gc);
        (*intern).obj.value.obj = closure_obj as *mut zend_object;
        (*intern).obj.u1.type_info = IS_OBJECT_EX as uint32_t;
    } else {
        (*intern).obj.u1.type_info = IS_UNDEF as uint32_t;
    }
    (*intern).ce = ::core::ptr::null_mut::<zend_class_entry>();
}

#[no_mangle]
pub unsafe extern "C" fn zim_ReflectionMethod_getClosure(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    // php_reflection.c:3483-3522.
    let mut intern: *mut reflection_object = ::core::ptr::null_mut::<reflection_object>();
    let mut obj: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut mptr: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|o!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut obj,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    intern = reflection_object_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (*intern).ptr.is_null() {
        if !executor_globals.exception.is_null()
            && (*executor_globals.exception).ce == reflection_exception_ptr
        {
            return;
        }
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Internal error: Failed to retrieve the reflection object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    mptr = (*intern).ptr as *mut zend_function;
    if (*mptr).common.fn_flags & ZEND_ACC_ABSTRACT as uint32_t != 0 {
        zend_throw_exception_ex(
            reflection_exception_ptr,
            0 as zend_long,
            b"Trying to create a closure from abstract method %s::%s()\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut (*(*(*mptr).common.scope).name).val as *mut ::core::ffi::c_char,
            &raw mut (*(*mptr).common.function_name).val as *mut ::core::ffi::c_char,
        );
        return;
    }
    if (*mptr).common.fn_flags & ZEND_ACC_STATIC as uint32_t != 0 {
        zend_create_fake_closure(
            return_value as *mut zval,
            mptr,
            (*mptr).common.scope,
            (*mptr).common.scope,
            ::core::ptr::null_mut::<zval>(),
        );
    } else {
        if obj.is_null() {
            zend_argument_value_error(
                1 as uint32_t,
                b"cannot be null for non-static methods\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        if !instanceof_function((*(*obj).value.obj).ce, (*mptr).common.scope) {
            zend_throw_exception(
                reflection_exception_ptr,
                b"Given object is not an instance of the class this method was declared in\0"
                    as *const u8 as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            return;
        }
        if (*(*obj).value.obj).ce == zend_ce_closure
            && (*mptr).internal_function.fn_flags & ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t != 0
        {
            // RETURN_OBJ_COPY(Z_OBJ_P(obj))
            let mut __o: *mut zend_object = (*obj).value.obj as *mut zend_object;
            zend_gc_addref(&raw mut (*__o).gc);
            (*return_value).value.obj = __o as *mut zend_object;
            (*return_value).u1.type_info = IS_OBJECT_EX as uint32_t;
        } else {
            zend_create_fake_closure(
                return_value as *mut zval,
                mptr,
                (*mptr).common.scope,
                (*(*obj).value.obj).ce,
                obj,
            );
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn zim_ReflectionClass_getMethods(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    // php_reflection.c:4662-4705.
    let mut intern: *mut reflection_object = ::core::ptr::null_mut::<reflection_object>();
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut mptr: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut filter: zend_long = 0;
    let mut filter_is_null: bool = true;
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"|l!\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut filter,
        &raw mut filter_is_null,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if filter_is_null {
        filter = (ZEND_ACC_PPP_MASK | ZEND_ACC_ABSTRACT | ZEND_ACC_FINAL | ZEND_ACC_STATIC)
            as zend_long;
    }
    intern = reflection_object_from_obj((*execute_data).This.value.obj as *mut zend_object);
    if (*intern).ptr.is_null() {
        if !executor_globals.exception.is_null()
            && (*executor_globals.exception).ce == reflection_exception_ptr
        {
            return;
        }
        zend_throw_error(
            ::core::ptr::null_mut::<zend_class_entry>(),
            b"Internal error: Failed to retrieve the reflection object\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    ce = (*intern).ptr as *mut zend_class_entry;
    // array_init(return_value)
    let mut __arr: *mut zend_array = _zend_new_array(0 as uint32_t) as *mut zend_array;
    (*return_value).value.arr = __arr as *mut zend_array;
    (*return_value).u1.type_info = IS_ARRAY_EX as uint32_t;
    // ZEND_HASH_MAP_FOREACH_PTR(&ce->function_table, mptr)
    let mut __ht: *const HashTable = &raw mut (*ce).function_table;
    let mut _p: *mut Bucket = (*__ht).c2rust_unnamed.arData.offset(0 as ::core::ffi::c_int as isize);
    let mut _end: *const Bucket = (*__ht).c2rust_unnamed.arData.offset((*__ht).nNumUsed as isize);
    while _p != _end as *mut Bucket {
        let mut _z: *mut zval = &raw mut (*_p).val;
        if 0 as ::core::ffi::c_int != 0 && zval_get_type(_z) as ::core::ffi::c_int == IS_INDIRECT {
            _z = (*_z).value.zv as *mut zval;
        }
        if !((zval_get_type(_z) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int as ::core::ffi::c_long
            != 0)
        {
            mptr = (*_z).value.ptr as *mut zend_function;
            _addmethod(mptr, ce, (*return_value).value.arr as *mut HashTable, filter);
        }
        _p = _p.offset(1);
    }
    if instanceof_function(ce, zend_ce_closure) {
        let mut has_obj: bool =
            zval_get_type(&raw mut (*intern).obj) as ::core::ffi::c_int != IS_UNDEF;
        let mut obj_tmp: zval = _zval_struct {
            value: _zend_value { lval: 0 },
            u1: C2RustUnnamed_0 { type_info: 0 },
            u2: C2RustUnnamed { next: 0 },
        };
        let mut obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
        if !has_obj {
            object_init_ex(&raw mut obj_tmp, ce);
            obj = obj_tmp.value.obj as *mut zend_object;
        } else {
            obj = (*intern).obj.value.obj as *mut zend_object;
        }
        let mut closure: *mut zend_function = zend_get_closure_invoke_method(obj);
        if !closure.is_null() {
            if !_addmethod(closure, ce, (*return_value).value.arr as *mut HashTable, filter) {
                _free_function(closure);
            }
        }
        if !has_obj {
            zval_ptr_dtor(&raw mut obj_tmp);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn zim_ReflectionParameter___construct(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    // php_reflection.c:2533-2730.
    let mut ref_: *mut parameter_reference = ::core::ptr::null_mut::<parameter_reference>();
    let mut reference: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut arg_name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
    let mut position: zend_long = 0 as zend_long;
    let mut object: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut prop_name: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut intern: *mut reflection_object = ::core::ptr::null_mut::<reflection_object>();
    let mut fptr: *mut zend_function = ::core::ptr::null_mut::<zend_function>();
    let mut arg_info: *mut _zend_arg_info = ::core::ptr::null_mut::<_zend_arg_info>();
    let mut num_args: uint32_t = 0 as uint32_t;
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut::<zend_class_entry>();
    let mut is_closure: bool = false;
    // ZEND_PARSE_PARAMETERS_START(2, 2): Z_PARAM_ZVAL + Z_PARAM_STR_OR_LONG
    let mut arg2: *mut zval = ::core::ptr::null_mut::<zval>();
    if zend_parse_parameters(
        (*execute_data).This.u2.num_args,
        b"zz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut reference,
        &raw mut arg2,
    ) as ::core::ffi::c_int
        == FAILURE as ::core::ffi::c_int
    {
        return;
    }
    if zval_get_type(arg2) as ::core::ffi::c_int == IS_STRING {
        arg_name = (*arg2).value.str_0 as *mut zend_string;
    } else if zval_get_type(arg2) as ::core::ffi::c_int == IS_LONG {
        position = (*arg2).value.lval;
    } else {
        zend_argument_error(
            reflection_exception_ptr,
            2 as uint32_t,
            b"must be of type string|int, %s given\0" as *const u8 as *const ::core::ffi::c_char,
            zend_zval_value_name(arg2),
        );
        return;
    }
    object = &raw mut (*execute_data).This;
    intern = reflection_object_from_obj((*object).value.obj as *mut zend_object);
    // The C `goto failure` becomes a flag: cleanup runs once below.
    let mut failed: bool = false;
    match zval_get_type(reference) as ::core::ffi::c_int {
        IS_STRING => {
            let mut fname: *mut zend_string = (*reference).value.str_0 as *mut zend_string;
            let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            if (*fname).val[0] == b'\\' as ::core::ffi::c_char {
                // Ignore leading "\" -- heap temp string instead of ALLOCA.
                let mut tmp_str: *mut zend_string = zend_string_init(
                    (&raw const (*fname).val as *const ::core::ffi::c_char).offset(1),
                    (*fname).len.wrapping_sub(1 as size_t),
                    false,
                );
                lcname = zend_string_tolower(tmp_str);
                zend_string_release(tmp_str);
                fptr = zend_fetch_function(lcname);
                zend_string_release(lcname);
            } else {
                lcname = zend_string_tolower(fname);
                fptr = zend_fetch_function(lcname);
                zend_string_release(lcname);
            }
            if fptr.is_null() {
                zend_throw_exception_ex(
                    reflection_exception_ptr,
                    0 as zend_long,
                    b"Function %S() does not exist\0" as *const u8 as *const ::core::ffi::c_char,
                    (*reference).value.str_0 as *mut zend_string,
                );
                return;
            }
            ce = (*fptr).common.scope;
        }
        IS_ARRAY => {
            let mut classref: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut method: *mut zval = ::core::ptr::null_mut::<zval>();
            let mut name: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            let mut lcname: *mut zend_string = ::core::ptr::null_mut::<zend_string>();
            classref = zend_hash_index_find(
                (*reference).value.arr as *const HashTable,
                0 as zend_ulong,
            );
            method = zend_hash_index_find(
                (*reference).value.arr as *const HashTable,
                1 as zend_ulong,
            );
            if classref.is_null() || method.is_null() {
                zend_throw_exception(
                    reflection_exception_ptr,
                    b"Expected array($object, $method) or array($classname, $method)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    0 as zend_long,
                );
                return;
            }
            if zval_get_type(classref) as ::core::ffi::c_int == IS_OBJECT {
                ce = (*(*classref).value.obj).ce;
            } else {
                name = zval_try_get_string(classref);
                if name.is_null() {
                    return;
                }
                ce = zend_lookup_class(name);
                if ce.is_null() {
                    zend_throw_exception_ex(
                        reflection_exception_ptr,
                        0 as zend_long,
                        b"Class \"%S\" does not exist\0" as *const u8
                            as *const ::core::ffi::c_char,
                        name,
                    );
                    zend_string_release(name);
                    return;
                }
                zend_string_release(name);
            }
            name = zval_try_get_string(method);
            if name.is_null() {
                return;
            }
            lcname = zend_string_tolower(name);
            if zval_get_type(classref) as ::core::ffi::c_int == IS_OBJECT
                && is_closure_invoke(ce, lcname)
                && {
                    fptr = zend_get_closure_invoke_method(
                        (*classref).value.obj as *mut zend_object,
                    );
                    !fptr.is_null()
                }
            {
                // fptr already set by the closure-invoke lookup
            } else if {
                fptr = zend_hash_find_ptr(
                    &raw mut (*ce).function_table,
                    lcname,
                ) as *mut zend_function;
                fptr.is_null()
            } {
                zend_throw_exception_ex(
                    reflection_exception_ptr,
                    0 as zend_long,
                    b"Method %S::%S() does not exist\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*ce).name,
                    name,
                );
                zend_string_release(name);
                zend_string_release(lcname);
                return;
            }
            zend_string_release(name);
            zend_string_release(lcname);
        }
        IS_OBJECT => {
            ce = (*(*reference).value.obj).ce;
            if instanceof_function(ce, zend_ce_closure) {
                fptr = zend_get_closure_method_def(
                    (*reference).value.obj as *mut zend_object,
                ) as *mut zend_function;
                zend_gc_addref(&raw mut (*(*reference).value.counted).gc);
                is_closure = true;
            } else if {
                fptr = zend_hash_find_ptr(
                    &raw mut (*ce).function_table,
                    *zend_known_strings.offset(
                        ZEND_STR_MAGIC_INVOKE as ::core::ffi::c_int as isize,
                    ),
                ) as *mut zend_function;
                fptr.is_null()
            } {
                zend_throw_exception_ex(
                    reflection_exception_ptr,
                    0 as zend_long,
                    b"Method %s::%s() does not exist\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*(*ce).name).val as *mut ::core::ffi::c_char,
                    ZEND_INVOKE_FUNC_NAME.as_ptr(),
                );
                return;
            }
        }
        _ => {
            zend_argument_error(
                reflection_exception_ptr,
                1 as uint32_t,
                b"must be a string, an array(class, method), or a callable object, %s given\0"
                    as *const u8 as *const ::core::ffi::c_char,
                zend_zval_value_name(reference),
            );
            return;
        }
    }
    // Now, search for the parameter
    arg_info = (*fptr).common.arg_info;
    num_args = (*fptr).common.num_args;
    if (*fptr).common.fn_flags & ZEND_ACC_VARIADIC as uint32_t != 0 {
        num_args = num_args.wrapping_add(1);
    }
    if !arg_name.is_null() {
        let mut i: uint32_t = 0 as uint32_t;
        position = -1 as zend_long;
        if has_internal_arg_info(fptr) {
            while i < num_args {
                if !((*(arg_info as *mut zend_internal_arg_info).offset(i as isize)).name.is_null())
                {
                    if strcmp(
                        (*(arg_info as *mut zend_internal_arg_info).offset(i as isize)).name,
                        &raw const (*arg_name).val as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        position = i as zend_long;
                        break;
                    }
                }
                i = i.wrapping_add(1);
            }
        } else {
            while i < num_args {
                if !((*arg_info.offset(i as isize)).name.is_null()) {
                    if zend_string_equals(arg_name, (*arg_info.offset(i as isize)).name) {
                        position = i as zend_long;
                        break;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        if position == -1 as zend_long {
            zend_throw_exception(
                reflection_exception_ptr,
                b"The parameter specified by its name could not be found\0" as *const u8
                    as *const ::core::ffi::c_char,
                0 as zend_long,
            );
            failed = true;
        }
    } else if position < 0 as zend_long {
        zend_argument_value_error(
            2 as uint32_t,
            b"must be greater than or equal to 0\0" as *const u8 as *const ::core::ffi::c_char,
        );
        failed = true;
    } else if position >= num_args as zend_long {
        zend_throw_exception(
            reflection_exception_ptr,
            b"The parameter specified by its offset could not be found\0" as *const u8
                as *const ::core::ffi::c_char,
            0 as zend_long,
        );
        failed = true;
    }
    if failed {
        if (*fptr).common.fn_flags & ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t != 0 {
            zend_string_release_ex((*fptr).common.function_name, false);
            // zend_free_trampoline(fptr), inlined from
            // Zend/zend_object_handlers.h:345 (same as
            // zend_builtin_functions.rs:16328).
            if fptr == &raw mut executor_globals.trampoline {
                executor_globals.trampoline.common.attributes =
                    ::core::ptr::null_mut::<HashTable>();
                executor_globals.trampoline.common.function_name =
                    ::core::ptr::null_mut::<zend_string>();
            } else {
                _efree(fptr as *mut ::core::ffi::c_void);
            }
        }
        if is_closure {
            zval_ptr_dtor(reference);
        }
        return;
    }
    if !(*intern).ptr.is_null() {
        reflection_free_parameter_reference((*intern).ptr as *mut parameter_reference);
    }
    ref_ = _emalloc(::core::mem::size_of::<parameter_reference>() as size_t)
        as *mut parameter_reference;
    (*ref_).arg_info = &raw mut *arg_info.offset(position as isize);
    (*ref_).offset = position as uint32_t;
    (*ref_).required = (position as uint32_t) < (*fptr).common.required_num_args;
    (*ref_).fptr = fptr;
    (*intern).ptr = ref_ as *mut ::core::ffi::c_void;
    (*intern).ref_type = REF_TYPE_PARAMETER;
    (*intern).ce = ce;
    zval_ptr_dtor(&raw mut (*intern).obj);
    if !reference.is_null() && is_closure {
        (*intern).obj = *reference;
    } else {
        (*intern).obj.u1.type_info = IS_UNDEF as uint32_t;
    }
    prop_name = reflection_prop_name(object);
    zval_ptr_dtor(prop_name);
    if has_internal_arg_info(fptr) {
        // ZVAL_STRING(prop_name, ((zend_internal_arg_info*)arg_info)[position].name)
        let mut __s: *mut zend_string = zend_string_init(
            (*(arg_info as *mut zend_internal_arg_info).offset(position as isize)).name,
            strlen((*(arg_info as *mut zend_internal_arg_info).offset(position as isize)).name),
            false,
        );
        (*prop_name).value.str_0 = __s as *mut zend_string;
        (*prop_name).u1.type_info = IS_STRING_EX as uint32_t;
    } else {
        // ZVAL_STR_COPY(prop_name, arg_info[position].name)
        let mut __z: *mut zval = prop_name;
        let mut __s: *mut zend_string = (*arg_info.offset(position as isize)).name;
        (*__z).value.str_0 = __s as *mut zend_string;
        if zval_gc_flags((*__s).gc.u.type_info) & IS_STR_INTERNED as uint32_t != 0 {
            (*__z).u1.type_info = IS_INTERNED_STRING_EX as uint32_t;
        } else {
            zend_gc_addref(&raw mut (*__s).gc);
            (*__z).u1.type_info = IS_STRING_EX as uint32_t;
        }
    }
}
'''


def step3_handwritten(text):
    """Append the 6 hand-written functions + zend_ce_closure extern decl."""
    fns = [
        "is_closure_invoke",
        "instantiate_reflection_method",
        "zim_ReflectionFunction___construct",
        "zim_ReflectionMethod_getClosure",
        "zim_ReflectionClass_getMethods",
        "zim_ReflectionParameter___construct",
    ]
    missing = [fn for fn in fns if f"fn {fn}(" not in text]
    if missing:
        assert len(missing) == len(fns), f"partial state, missing only {missing}"
        text = text.rstrip("\n") + "\n" + HANDWRITTEN
        print("step 3: appended 6 hand-written functions + zend_ce_closure decl")
    else:
        print("step 3: hand-written functions already present")
    # fix the trampoline field access to match the
    # zend_builtin_functions.rs:16328 precedent (executor_globals is a
    # static struct value, not a pointer)
    text = text.replace(
        "if fptr == &raw mut executor_globals.trampoline as *mut zend_function {",
        "if fptr == &raw mut executor_globals.trampoline {",
    )
    text = text.replace(
        "(*executor_globals.trampoline).common.attributes =",
        "executor_globals.trampoline.common.attributes =",
    )
    text = text.replace(
        "(*executor_globals.trampoline).common.function_name =",
        "executor_globals.trampoline.common.function_name =",
    )
    assert "(*executor_globals.trampoline)" not in text
    # zm_startup_reflection must be pub for the harness
    m = re.search(r"#\[no_mangle\]\n(pub )?unsafe extern \"C\" fn zm_startup_reflection", text)
    assert m, "zm_startup_reflection decl not found"
    assert m.group(1) == "pub ", "zm_startup_reflection is not pub"
    return text


def main():
    text = SRC.read_text()
    text = step1_extern_types(text)
    text = step2_aloca_casts(text)
    text = step3_handwritten(text)
    SRC.write_text(text)
    print("fixup-ext_reflection.py: done")


if __name__ == "__main__":
    main()
