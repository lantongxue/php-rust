#!/usr/bin/env python3
"""Fix up c2rust output for Zend/zend_closures.c (round 6, module 1).

1. Standard preamble drop.
2. 8 extern types -> opaque structs (fixup_common.opaque_types):
   _zend_ini_entry, _zend_unserialize_data, _zend_serialize_data,
   _zend_strtod_bigint, _zend_encoding, _zend_ini_parser_param,
   _zend_fiber, _zend_fiber_context. Pointer-only uses; real definitions
   live in untranslated TUs (zend_ini.c, zend_var.c, zend_multibyte.c)
   or in zend_fibers.rs (_zend_fiber, _zend_fiber_context).
3. Delete the duplicate `zend_ce_closure` static: c2rust emitted BOTH
   `#[export_name = "zend_ce_closure"] pub static mut zend_ce_closure_0`
   (from the `extern ZEND_API` decl in Zend/zend_closures.h:36) AND
   `#[no_mangle] pub static mut zend_ce_closure` (from the definition
   in Zend/zend_closures.c:40) — two definitions exporting the same
   symbol, a duplicate-symbol link error. The `zend_ce_closure_0`
   copy is deleted; the `#[no_mangle]` one is the real definition.
   (zend_exceptions.c, with the identical header/.c pattern for
   `zend_ce_exception`, did NOT double-emit — another c2rust quirk.)
4. SEVEN FAILED FUNCTIONS, HAND-WRITTEN: every function whose body
   references `zend_ce_closure` failed to translate with
   "name not declared: 'zend_ce_closure'" — the same importer quirk
   that dropped `zend_is_class_subtype_of_type` (zend_inheritance.c),
   `zif_method_exists` (zend_builtin_functions.c) and
   `zend_get_callable_name_ex` (zend_API.c) in rounds 4-5. The quirk
   is about the symbol itself, not the TU: it fails in every TU that
   references it, including this one, where the static IS defined
   (the generated file defines it at line ~2151, yet the importer
   still could not see it while translating function bodies).
   The 7 functions are faithful manual translations, following this
   TU's own translated idioms (ZPP parse blocks mirror the translated
   `zim_Closure_bindTo`; ZEND_MAP_PTR_GET/SET/INIT mirror the
   translated `zend_closure_bind_var` / `do_closure_bind`;
   `zend_free_trampoline` is inlined exactly as round 5 did in
   zend_builtin_functions.rs; ZVAL_COPY/ZVAL_OBJ_COPY follow the
   translated `zend_closure_get_closure` / `do_closure_bind` forms):
   - `zend_register_closure_ce` (Zend/zend_closures.c:724-741)
   - `zend_create_closure_ex` (754-831)
   - `zend_get_closure_invoke_method` (485-512)
   - `zim_Closure_fromCallable` (396-419)
   - `zend_create_closure_from_callable` (334-394)
   - `zim_Closure_bind` (258-273)
   - `zend_closure_from_frame` (888-940)
   `zend_closure_from_frame`'s C line range is from the
   `zend_closure_from_frame` definition; the exact span is recorded
   in the appended code comment.

940-line TU; it defines `zend_ce_closure`, so after this round the
gen-shim NULL stub for it goes away and the hand-written
`zend_is_class_subtype_of_type` / `zif_method_exists` Closure
branches become live (they previously compared against NULL).
"""
import sys
import os

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fixup_common import drop_preamble, load, opaque_types, save

MODULE = "zend_closures"

EXTERN_TYPES = [
    "_zend_ini_entry",
    "_zend_unserialize_data",
    "_zend_serialize_data",
    "_zend_strtod_bigint",
    "_zend_encoding",
    "_zend_ini_parser_param",
    "_zend_fiber",
    "_zend_fiber_context",
]

text = load(MODULE)
text = drop_preamble(text)
text = opaque_types(text, EXTERN_TYPES)

assert "asm!" not in text and "c2rust_asm_casts" not in text
assert "::f128::f128" not in text
assert "core::intrinsics" not in text
assert "alloca" not in text
assert "VaList" not in text
print("no asm/f128/intrinsics/alloca/VaList sites (as expected)")

# 3. Delete the duplicate zend_ce_closure_0 static (see header, item 3).
dup = (
    '#[export_name = "zend_ce_closure"]\n'
    "pub static mut zend_ce_closure_0: *mut zend_class_entry =\n"
    "    ::core::ptr::null::<zend_class_entry>() as *mut zend_class_entry;\n"
)
assert text.count(dup) == 1, "duplicate zend_ce_closure_0 static not found exactly once"
text = text.replace(dup, "", 1)
assert "zend_ce_closure_0" not in text
print("deleted duplicate zend_ce_closure_0 static (kept the #[no_mangle] definition)")

# 4. Hand-written functions (see header, item 4).
handwritten = '''
// Hand-written (round 6): seven functions failed to translate in
// c2rust, all with "name not declared: 'zend_ce_closure'" — the
// importer quirk from rounds 4-5 (see fixup-zend_closures.py).
// Faithful manual translations of Zend/zend_closures.c, following
// this TU's own translated idioms.

#[no_mangle]
pub unsafe extern "C" fn zend_register_closure_ce() {
    zend_ce_closure = register_class_Closure();
    (*zend_ce_closure).c2rust_unnamed_0.create_object = Some(zend_closure_new);
    (*zend_ce_closure).default_object_handlers = &raw const closure_handlers;

    memcpy(
        &raw mut closure_handlers as *mut ::core::ffi::c_void,
        &raw const std_object_handlers as *const ::core::ffi::c_void,
        ::core::mem::size_of::<zend_object_handlers>() as size_t,
    );
    closure_handlers.free_obj = Some(zend_closure_free_storage);
    closure_handlers.get_constructor = Some(zend_closure_get_constructor);
    closure_handlers.get_method = Some(zend_closure_get_method);
    closure_handlers.compare = Some(zend_closure_compare);
    closure_handlers.clone_obj = Some(zend_closure_clone);
    closure_handlers.get_debug_info = Some(zend_closure_get_debug_info);
    closure_handlers.get_closure = Some(zend_closure_get_closure);
    closure_handlers.get_gc = Some(zend_closure_get_gc);
}

unsafe extern "C" fn zend_create_closure_ex(
    mut res: *mut zval,
    mut func: *mut zend_function,
    mut scope: *mut zend_class_entry,
    mut called_scope: *mut zend_class_entry,
    mut this_ptr: *mut zval,
    mut is_fake: bool,
) {
    let mut closure: *mut zend_closure;
    let mut ptr: *mut ::core::ffi::c_void;

    object_init_ex(res, zend_ce_closure);

    closure = (*res).value.obj as *mut zend_closure;

    if scope.is_null()
        && !this_ptr.is_null()
        && zval_get_type(this_ptr) as ::core::ffi::c_int != IS_UNDEF
    {
        /* use dummy scope if we're binding an object without specifying a scope */
        /* maybe it would be better to create one for this purpose */
        scope = zend_ce_closure;
    }

    if (*func).type_0 as ::core::ffi::c_int == ZEND_USER_FUNCTION {
        memcpy(
            &raw mut (*closure).func as *mut ::core::ffi::c_void,
            func as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_op_array>() as size_t,
        );
        (*closure).func.common.fn_flags |= ZEND_ACC_CLOSURE as uint32_t;
        (*closure).func.common.fn_flags &= !ZEND_ACC_IMMUTABLE as uint32_t;

        zend_string_addref((*closure).func.op_array.function_name);
        if !(*closure).func.op_array.refcount.is_null() {
            *(*closure).func.op_array.refcount += 1;
        }

        /* For fake closures, we want to reuse the static variables of the original function. */
        // ZEND_MAP_PTR_GET(func->op_array.static_variables_ptr)
        let mut ht: *mut HashTable =
            (if (*func).op_array.static_variables_ptr__ptr as uintptr_t
                & 1 as ::core::ffi::c_long as uintptr_t
                != 0
            {
                *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                    .offset((*func).op_array.static_variables_ptr__ptr as intptr_t as isize)
                    as *mut *mut ::core::ffi::c_void)
            } else {
                (*func).op_array.static_variables_ptr__ptr as *mut ::core::ffi::c_void
            }) as *mut HashTable;
        if !is_fake {
            if ht.is_null() {
                ht = (*closure).func.op_array.static_variables;
            }
            // ZEND_MAP_PTR_INIT(closure->func.op_array.static_variables_ptr,
            //     ht ? zend_array_dup(ht) : NULL)
            (*closure).func.op_array.static_variables_ptr__ptr = if ht.is_null() {
                ::core::ptr::null_mut::<HashTable>()
            } else {
                zend_array_dup(ht)
            };
        } else if !(*func).op_array.static_variables.is_null() {
            if ht.is_null() {
                ht = zend_array_dup((*func).op_array.static_variables);
                // ZEND_MAP_PTR_SET(func->op_array.static_variables_ptr, ht)
                if (*func).op_array.static_variables_ptr__ptr as uintptr_t
                    & 1 as ::core::ffi::c_long as uintptr_t
                    != 0
                {
                    let mut __p: *mut *mut ::core::ffi::c_void =
                        (compiler_globals.map_ptr_base as *mut ::core::ffi::c_char).offset(
                            (*func).op_array.static_variables_ptr__ptr as intptr_t as isize,
                        ) as *mut *mut ::core::ffi::c_void;
                    *__p = ht as *mut ::core::ffi::c_void;
                } else {
                    (*func).op_array.static_variables_ptr__ptr = ht;
                }
            }
            // ZEND_MAP_PTR_INIT(closure->func.op_array.static_variables_ptr, ht)
            (*closure).func.op_array.static_variables_ptr__ptr = ht;
        }

        /* Runtime cache is scope-dependent, so we cannot reuse it if the scope changed */
        // ZEND_MAP_PTR_GET(func->op_array.run_time_cache)
        ptr = (if (*func).op_array.run_time_cache__ptr as uintptr_t
            & 1 as ::core::ffi::c_long as uintptr_t
            != 0
        {
            *((compiler_globals.map_ptr_base as *mut ::core::ffi::c_char)
                .offset((*func).op_array.run_time_cache__ptr as intptr_t as isize)
                as *mut *mut ::core::ffi::c_void)
        } else {
            (*func).op_array.run_time_cache__ptr as *mut ::core::ffi::c_void
        }) as *mut ::core::ffi::c_void;
        if ptr.is_null()
            || (*func).common.scope != scope
            || (*func).common.fn_flags & ZEND_ACC_HEAP_RT_CACHE as uint32_t != 0
        {
            if ptr.is_null()
                && (*func).common.fn_flags & ZEND_ACC_CLOSURE as uint32_t != 0
                && ((*func).common.scope == scope
                    || (*func).common.fn_flags & ZEND_ACC_IMMUTABLE as uint32_t == 0)
            {
                /* If a real closure is used for the first time, we create a shared runtime cache
                 * and remember which scope it is for. */
                if (*func).common.scope != scope {
                    (*func).common.scope = scope;
                }
                ptr = zend_arena_alloc(
                    &raw mut compiler_globals.arena,
                    (*func).op_array.cache_size as size_t,
                );
                // ZEND_MAP_PTR_SET(func->op_array.run_time_cache, ptr)
                if (*func).op_array.run_time_cache__ptr as uintptr_t
                    & 1 as ::core::ffi::c_long as uintptr_t
                    != 0
                {
                    let mut __p: *mut *mut ::core::ffi::c_void =
                        (compiler_globals.map_ptr_base as *mut ::core::ffi::c_char).offset(
                            (*func).op_array.run_time_cache__ptr as intptr_t as isize,
                        ) as *mut *mut ::core::ffi::c_void;
                    *__p = ptr;
                } else {
                    (*func).op_array.run_time_cache__ptr = ptr as *mut *mut ::core::ffi::c_void;
                }
                (*closure).func.op_array.fn_flags &= !ZEND_ACC_HEAP_RT_CACHE as uint32_t;
            } else {
                /* Otherwise, we use a non-shared runtime cache */
                ptr = _emalloc((*func).op_array.cache_size as size_t);
                (*closure).func.op_array.fn_flags |= ZEND_ACC_HEAP_RT_CACHE as uint32_t;
            }
            memset(ptr, 0 as ::core::ffi::c_int, (*func).op_array.cache_size as size_t);
        }
        // ZEND_MAP_PTR_INIT(closure->func.op_array.run_time_cache, ptr)
        (*closure).func.op_array.run_time_cache__ptr = ptr as *mut *mut ::core::ffi::c_void;
    } else {
        memcpy(
            &raw mut (*closure).func as *mut ::core::ffi::c_void,
            func as *const ::core::ffi::c_void,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        (*closure).func.common.fn_flags |= ZEND_ACC_CLOSURE as uint32_t;
        /* wrap internal function handler to avoid memory leak */
        if (*closure).func.internal_function.handler == Some(zend_closure_internal_handler) {
            /* avoid infinity recursion, by taking handler from nested closure */
            let mut nested: *mut zend_closure = (func as *mut ::core::ffi::c_char)
                .offset(-(::core::mem::size_of::<zend_object>() as usize as isize))
                as *mut zend_closure;
            // ZEND_ASSERT(nested->std.ce == zend_ce_closure) — compiled out (ZEND_DEBUG == 0).
            (*closure).orig_internal_handler = (*nested).orig_internal_handler;
        } else {
            (*closure).orig_internal_handler = (*closure).func.internal_function.handler;
        }
        (*closure).func.internal_function.handler = Some(zend_closure_internal_handler);
        zend_string_addref((*closure).func.op_array.function_name);
        if (*func).common.scope.is_null() {
            /* if it's a free function, we won't set scope & this since they're meaningless */
            this_ptr = ::core::ptr::null_mut::<zval>();
            scope = ::core::ptr::null_mut::<zend_class_entry>();
        }
    }

    (*closure).this_ptr.u1.type_info = IS_UNDEF as uint32_t;
    /* Invariant:
     * If the closure is unscoped or static, it has no bound object. */
    (*closure).func.common.scope = scope;
    (*closure).called_scope = called_scope;
    if !scope.is_null() {
        (*closure).func.common.fn_flags |= ZEND_ACC_PUBLIC as uint32_t;
        if !this_ptr.is_null()
            && zval_get_type(this_ptr) as ::core::ffi::c_int == IS_OBJECT
            && (*closure).func.common.fn_flags & ZEND_ACC_STATIC as uint32_t == 0
        {
            // ZVAL_OBJ_COPY(&closure->this_ptr, Z_OBJ_P(this_ptr))
            let mut __z: *mut zval = &raw mut (*closure).this_ptr;
            let mut __o: *mut zend_object = (*this_ptr).value.obj;
            zend_gc_addref(&raw mut (*__o).gc);
            (*__z).value.obj = __o;
            (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn zend_get_closure_invoke_method(
    mut object: *mut zend_object,
) -> *mut zend_function {
    let mut closure: *mut zend_closure = object as *mut zend_closure;
    let mut invoke: *mut zend_function =
        _emalloc(::core::mem::size_of::<zend_function>() as size_t) as *mut zend_function;
    let keep_flags: uint32_t = (ZEND_ACC_RETURN_REFERENCE
        | ZEND_ACC_VARIADIC
        | ZEND_ACC_HAS_RETURN_TYPE
        | ZEND_ACC_DEPRECATED) as uint32_t;

    (*invoke).common = (*closure).func.common;
    /* We return ZEND_INTERNAL_FUNCTION, but arg_info representation is the
     * same as for ZEND_USER_FUNCTION (uses zend_string* instead of char*).
     * This is not a problem, because ZEND_ACC_HAS_TYPE_HINTS is never set,
     * and we won't check arguments on internal function. We also set
     * ZEND_ACC_USER_ARG_INFO flag to prevent invalid usage by Reflection */
    (*invoke).type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
    (*invoke).internal_function.fn_flags = (ZEND_ACC_PUBLIC | ZEND_ACC_CALL_VIA_HANDLER)
        as uint32_t
        | ((*closure).func.common.fn_flags & keep_flags);
    if (*closure).func.type_0 as ::core::ffi::c_int != ZEND_INTERNAL_FUNCTION
        || (*closure).func.common.fn_flags & ZEND_ACC_USER_ARG_INFO as uint32_t != 0
    {
        (*invoke).internal_function.fn_flags |= ZEND_ACC_USER_ARG_INFO as uint32_t;
    }
    (*invoke).internal_function.handler = Some(zim_Closure___invoke);
    (*invoke).internal_function.doc_comment = ::core::ptr::null_mut::<zend_string>();
    (*invoke).internal_function.module = ::core::ptr::null_mut::<_zend_module_entry>();
    (*invoke).internal_function.scope = zend_ce_closure;
    (*invoke).internal_function.function_name =
        *zend_known_strings.offset(ZEND_STR_MAGIC_INVOKE as ::core::ffi::c_int as isize);
    return invoke;
}

unsafe extern "C" fn zend_create_closure_from_callable(
    mut return_value: *mut zval,
    mut callable: *mut zval,
    mut error: *mut *mut ::core::ffi::c_char,
) -> zend_result {
    let mut fcc: zend_fcall_info_cache = _zend_fcall_info_cache {
        function_handler: ::core::ptr::null_mut::<zend_function>(),
        calling_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        called_scope: ::core::ptr::null_mut::<zend_class_entry>(),
        object: ::core::ptr::null_mut::<zend_object>(),
        closure: ::core::ptr::null_mut::<zend_object>(),
    };
    let mut mptr: *mut zend_function;
    let mut instance: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut call: zend_internal_function = ::core::mem::zeroed();

    if !zend_is_callable_ex(
        callable,
        ::core::ptr::null_mut::<zend_object>(),
        0 as uint32_t,
        ::core::ptr::null_mut::<*mut zend_string>(),
        &raw mut fcc,
        error,
    ) {
        return FAILURE;
    }

    mptr = fcc.function_handler;
    if (*mptr).common.fn_flags & ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t != 0 {
        /* For Closure::fromCallable([$closure, "__invoke"]) return $closure. */
        if !fcc.object.is_null()
            && (*fcc.object).ce == zend_ce_closure
            && zend_string_equals(
                (*mptr).common.function_name,
                *zend_known_strings.offset(ZEND_STR_MAGIC_INVOKE as ::core::ffi::c_int as isize),
            )
        {
            // RETVAL_OBJ_COPY(fcc.object)
            let mut __z: *mut zval = return_value;
            let mut __o: *mut zend_object = fcc.object;
            zend_gc_addref(&raw mut (*__o).gc);
            (*__z).value.obj = __o;
            (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
            // zend_free_trampoline(mptr), inlined from Zend/zend_object_handlers.h:345
            // (same form as round 5's zif_method_exists).
            if mptr == &raw mut executor_globals.trampoline as *mut zend_function {
                executor_globals.trampoline.common.attributes =
                    ::core::ptr::null_mut::<HashTable>();
                executor_globals.trampoline.common.function_name =
                    ::core::ptr::null_mut::<zend_string>();
            } else {
                _efree(mptr as *mut ::core::ffi::c_void);
            }
            return SUCCESS;
        }

        if (*mptr).common.scope.is_null() {
            return FAILURE;
        }
        if (*mptr).common.fn_flags & ZEND_ACC_STATIC as uint32_t != 0 {
            if (*(*mptr).common.scope).__callstatic.is_null() {
                return FAILURE;
            }
        } else {
            if (*(*mptr).common.scope).__call.is_null() {
                return FAILURE;
            }
        }

        memset(
            &raw mut call as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        call.type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
        call.fn_flags =
            (*mptr).common.fn_flags & (ZEND_ACC_STATIC | ZEND_ACC_DEPRECATED) as uint32_t;
        call.handler = Some(zend_closure_call_magic);
        call.function_name = (*mptr).common.function_name;
        call.scope = (*mptr).common.scope;
        call.doc_comment = ::core::ptr::null_mut::<zend_string>();
        call.attributes = (*mptr).common.attributes;

        // zend_free_trampoline(mptr), inlined (see above).
        if mptr == &raw mut executor_globals.trampoline as *mut zend_function {
            executor_globals.trampoline.common.attributes =
                ::core::ptr::null_mut::<HashTable>();
            executor_globals.trampoline.common.function_name =
                ::core::ptr::null_mut::<zend_string>();
        } else {
            _efree(mptr as *mut ::core::ffi::c_void);
        }
        mptr = &raw mut call as *mut zend_internal_function as *mut zend_function;
    }

    if !fcc.object.is_null() {
        // ZVAL_OBJ(&instance, fcc.object)
        instance.value.obj = fcc.object;
        instance.u1.type_info = IS_OBJECT_EX as uint32_t;
        zend_create_fake_closure(
            return_value,
            mptr,
            (*mptr).common.scope,
            fcc.called_scope,
            &raw mut instance,
        );
    } else {
        zend_create_fake_closure(
            return_value,
            mptr,
            (*mptr).common.scope,
            fcc.called_scope,
            ::core::ptr::null_mut::<zval>(),
        );
    }

    if mptr as *mut ::core::ffi::c_void == &raw mut call as *mut ::core::ffi::c_void {
        zend_string_release((*mptr).common.function_name);
    }

    return SUCCESS;
}

#[no_mangle]
pub unsafe extern "C" fn zim_Closure_fromCallable(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut callable: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 1 as uint32_t;
    let mut _max_num_args: uint32_t = 1 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        _i = _i.wrapping_add(1);
        _real_arg = _real_arg.offset(1);
        _arg = _real_arg;
        // Z_PARAM_ZVAL(callable)
        zend_parse_arg_zval_deref(_arg, &raw mut callable, 0 as ::core::ffi::c_int != 0);
        _optional = 1 as ::core::ffi::c_int != 0;
        _i = _i.wrapping_add(1);
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }

    if zval_get_type(callable) as ::core::ffi::c_int == IS_OBJECT
        && instanceof_function((*(*callable).value.obj).ce, zend_ce_closure) as ::core::ffi::c_int
            != 0
    {
        /* It's already a closure */
        // RETURN_COPY(callable): ZVAL_COPY is copy + GC_ADDREF when refcounted.
        let mut _z1: *mut zval = return_value;
        let mut _z2: *const zval = callable;
        let mut _gc: *mut zend_refcounted = (*_z2).value.counted;
        let mut _t: uint32_t = (*_z2).u1.type_info;
        (*_z1).value.counted = _gc;
        (*_z1).u1.type_info = _t;
        if _t & Z_TYPE_FLAGS_MASK as uint32_t != 0 as uint32_t {
            zend_gc_addref(&raw mut (*_gc).gc);
        }
        return;
    }

    if zend_create_closure_from_callable(return_value, callable, &raw mut error) == FAILURE {
        if !error.is_null() {
            zend_type_error(
                b"Failed to create closure from callable: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                error,
            );
            _efree(error as *mut ::core::ffi::c_void);
        } else {
            zend_type_error(
                b"Failed to create closure from callable\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn zim_Closure_bind(
    mut execute_data: *mut zend_execute_data,
    mut return_value: *mut zval,
) {
    let mut zclosure: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut newthis: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut scope_obj: *mut zend_object = ::core::ptr::null_mut::<zend_object>();
    let mut scope_str: *mut zend_string = *zend_known_strings
        .offset(ZEND_STR_STATIC as ::core::ffi::c_int as isize)
        as *mut zend_string;
    let _flags: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut _min_num_args: uint32_t = 2 as uint32_t;
    let mut _max_num_args: uint32_t = 3 as ::core::ffi::c_int as uint32_t;
    let mut _num_args: uint32_t = (*execute_data).This.u2.num_args;
    let mut _i: uint32_t = 0 as uint32_t;
    let mut _real_arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _arg: *mut zval = ::core::ptr::null_mut::<zval>();
    let mut _expected_type: zend_expected_type = Z_EXPECTED_LONG;
    let mut _error: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut _dummy: bool = 0 as ::core::ffi::c_int != 0;
    let mut _optional: bool = 0 as ::core::ffi::c_int != 0;
    let mut _error_code: ::core::ffi::c_int = ZPP_ERROR_OK;
    if (_num_args < _min_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        || (_num_args > _max_num_args) as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameters_count_error(_min_num_args, _max_num_args);
        }
        _error_code = ZPP_ERROR_FAILURE;
    } else {
        _real_arg = (execute_data as *mut zval).offset(
            (ZEND_CALL_FRAME_SLOT + (0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)) as isize,
        );
        // arg 1: Z_PARAM_OBJECT_OF_CLASS(zclosure, zend_ce_closure)
        _i = _i.wrapping_add(1);
        _real_arg = _real_arg.offset(1);
        _arg = _real_arg;
        if !zend_parse_arg_object(
            _arg,
            &raw mut zclosure,
            zend_ce_closure,
            0 as ::core::ffi::c_int != 0,
        ) as ::core::ffi::c_int as ::core::ffi::c_long
            != 0
        {
            // Z_PARAM_OBJECT_OF_CLASS_EX: _ce is non-null, so the
            // error is ZPP_ERROR_WRONG_CLASS with the class name.
            _error = &raw mut (*(*zend_ce_closure).name).val as *mut ::core::ffi::c_char;
            _error_code = ZPP_ERROR_WRONG_CLASS;
        } else {
            // arg 2: Z_PARAM_OBJECT_OR_NULL(newthis)
            _optional = 1 as ::core::ffi::c_int != 0;
            _i = _i.wrapping_add(1);
            if !_optional || _i <= _num_args {
                _real_arg = _real_arg.offset(1);
                _arg = _real_arg;
                if !zend_parse_arg_object(
                    _arg,
                    &raw mut newthis,
                    ::core::ptr::null_mut::<zend_class_entry>(),
                    1 as ::core::ffi::c_int != 0,
                ) as ::core::ffi::c_int as ::core::ffi::c_long
                    != 0
                {
                    _expected_type = Z_EXPECTED_OBJECT_OR_NULL as zend_expected_type;
                    _error_code = ZPP_ERROR_WRONG_ARG;
                } else {
                    // arg 3 (optional): Z_PARAM_OBJ_OR_STR_OR_NULL(scope_obj, scope_str)
                    _i = _i.wrapping_add(1);
                    if _i <= _num_args {
                        _real_arg = _real_arg.offset(1);
                        _arg = _real_arg;
                        if !zend_parse_arg_obj_or_str(
                            _arg,
                            &raw mut scope_obj,
                            ::core::ptr::null_mut::<zend_class_entry>(),
                            &raw mut scope_str,
                            1 as ::core::ffi::c_int != 0,
                            _i,
                        ) as ::core::ffi::c_int
                            as ::core::ffi::c_long
                            != 0
                        {
                            _expected_type =
                                Z_EXPECTED_OBJECT_OR_STRING_OR_NULL as zend_expected_type;
                            _error_code = ZPP_ERROR_WRONG_ARG;
                        }
                    }
                }
            }
        }
    }
    if (_error_code != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if _flags & ZEND_PARSE_PARAMS_QUIET == 0 {
            zend_wrong_parameter_error(_error_code, _i, _error, _expected_type, _arg);
        }
        return;
    }
    do_closure_bind(return_value, zclosure, newthis, scope_obj, scope_str);
}

#[no_mangle]
pub unsafe extern "C" fn zend_closure_from_frame(
    mut return_value: *mut zval,
    mut call: *mut zend_execute_data,
) {
    let mut instance: zval = _zval_struct {
        value: _zend_value { lval: 0 },
        u1: C2RustUnnamed_0 { type_info: 0 },
        u2: C2RustUnnamed { next: 0 },
    };
    let mut trampoline: zend_internal_function = ::core::mem::zeroed();
    let mut mptr: *mut zend_function = (*call).func;

    if (*call).This.u1.type_info & ZEND_CALL_CLOSURE as uint32_t != 0 {
        // RETURN_OBJ(ZEND_CLOSURE_OBJECT(mptr))
        let mut __z: *mut zval = return_value;
        let mut __o: *mut zend_object = (mptr as *mut ::core::ffi::c_char)
            .offset(-(::core::mem::size_of::<zend_object>() as usize as isize))
            as *mut zend_object;
        (*__z).value.obj = __o;
        (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
        return;
    }

    if (*mptr).common.fn_flags & ZEND_ACC_CALL_VIA_TRAMPOLINE as uint32_t != 0 {
        if (*call).This.u1.type_info & ZEND_CALL_HAS_THIS as uint32_t != 0
            && (*(*call).This.value.obj).ce == zend_ce_closure
            && zend_string_equals(
                (*mptr).common.function_name,
                *zend_known_strings.offset(ZEND_STR_MAGIC_INVOKE as ::core::ffi::c_int as isize),
            )
        {
            // zend_free_trampoline(mptr), inlined from Zend/zend_object_handlers.h:345
            // (same form as round 5's zif_method_exists).
            if mptr == &raw mut executor_globals.trampoline as *mut zend_function {
                executor_globals.trampoline.common.attributes =
                    ::core::ptr::null_mut::<HashTable>();
                executor_globals.trampoline.common.function_name =
                    ::core::ptr::null_mut::<zend_string>();
            } else {
                _efree(mptr as *mut ::core::ffi::c_void);
            }
            // RETURN_OBJ_COPY(Z_OBJ(call->This))
            let mut __z: *mut zval = return_value;
            let mut __o: *mut zend_object = (*call).This.value.obj;
            zend_gc_addref(&raw mut (*__o).gc);
            (*__z).value.obj = __o;
            (*__z).u1.type_info = IS_OBJECT_EX as uint32_t;
            return;
        }

        memset(
            &raw mut trampoline as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<zend_internal_function>() as size_t,
        );
        trampoline.type_0 = ZEND_INTERNAL_FUNCTION as uint8_t;
        trampoline.fn_flags = (*mptr).common.fn_flags
            & (ZEND_ACC_STATIC
                | ZEND_ACC_VARIADIC
                | ZEND_ACC_RETURN_REFERENCE
                | ZEND_ACC_DEPRECATED) as uint32_t;
        trampoline.handler = Some(zend_closure_call_magic);
        trampoline.function_name = (*mptr).common.function_name;
        trampoline.scope = (*mptr).common.scope;
        trampoline.doc_comment = ::core::ptr::null_mut::<zend_string>();
        if trampoline.fn_flags & ZEND_ACC_VARIADIC as uint32_t != 0 {
            trampoline.arg_info = &raw mut trampoline_arg_info
                as *mut [zend_internal_arg_info; 1]
                as *mut zend_internal_arg_info;
        }
        trampoline.attributes = (*mptr).common.attributes;

        // zend_free_trampoline(mptr), inlined (see above).
        if mptr == &raw mut executor_globals.trampoline as *mut zend_function {
            executor_globals.trampoline.common.attributes =
                ::core::ptr::null_mut::<HashTable>();
            executor_globals.trampoline.common.function_name =
                ::core::ptr::null_mut::<zend_string>();
        } else {
            _efree(mptr as *mut ::core::ffi::c_void);
        }
        mptr = &raw mut trampoline as *mut zend_internal_function as *mut zend_function;
    }

    if (*call).This.u1.type_info & ZEND_CALL_HAS_THIS as uint32_t != 0 {
        // ZVAL_OBJ(&instance, Z_OBJ(call->This))
        instance.value.obj = (*call).This.value.obj;
        instance.u1.type_info = IS_OBJECT_EX as uint32_t;

        zend_create_fake_closure(
            return_value,
            mptr,
            (*mptr).common.scope,
            (*(*call).This.value.obj).ce,
            &raw mut instance,
        );
    } else {
        zend_create_fake_closure(
            return_value,
            mptr,
            (*mptr).common.scope,
            (*call).This.value.ce,
            ::core::ptr::null_mut::<zval>(),
        );
    }

    if mptr as *mut ::core::ffi::c_void == &raw mut trampoline as *mut ::core::ffi::c_void {
        zend_string_release((*mptr).common.function_name);
    }
}
'''
text += handwritten
for name in [
    "fn zend_register_closure_ce(",
    "fn zend_create_closure_ex(",
    "fn zend_get_closure_invoke_method(",
    "fn zend_create_closure_from_callable(",
    "fn zim_Closure_fromCallable(",
    "fn zim_Closure_bind(",
    "fn zend_closure_from_frame(",
]:
    assert name in text, f"hand-written fn missing: {name}"
print("appended 7 hand-written functions")

print("NOTE: 7 functions hand-written (zend_ce_closure importer quirk); duplicate static removed")

save(MODULE, text)
