extern "C" {









    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn execute_ex(execute_data: *mut zend_execute_data);
    fn mmap(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: ::core::ffi::c_int,
        __flags: ::core::ffi::c_int,
        __fd: ::core::ffi::c_int,
        __offset: __off_t,
    ) -> *mut ::core::ffi::c_void;
    fn munmap(__addr: *mut ::core::ffi::c_void, __len: size_t) -> ::core::ffi::c_int;
    static mut jit_globals: zend_jit_globals;
    fn zend_jit_check_support() -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type int64_t = __int64_t;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type _IO_FILE = php_zend_layout::IoFile;
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type ptrdiff_t = isize;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type _zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_object_get_properties_for_t =
    Option<unsafe extern "C" fn(*mut zend_object, zend_prop_purpose) -> *mut zend_array>;
pub type zend_prop_purpose = _zend_prop_purpose;
pub type _zend_prop_purpose = ::core::ffi::c_uint;
pub const _ZEND_PROP_PURPOSE_NON_EXHAUSTIVE_ENUM: _zend_prop_purpose = 6;
pub const ZEND_PROP_PURPOSE_GET_OBJECT_VARS: _zend_prop_purpose = 5;
pub const ZEND_PROP_PURPOSE_JSON: _zend_prop_purpose = 4;
pub const ZEND_PROP_PURPOSE_VAR_EXPORT: _zend_prop_purpose = 3;
pub const ZEND_PROP_PURPOSE_SERIALIZE: _zend_prop_purpose = 2;
pub const ZEND_PROP_PURPOSE_ARRAY_CAST: _zend_prop_purpose = 1;
pub const ZEND_PROP_PURPOSE_DEBUG: _zend_prop_purpose = 0;
pub type zend_object = php_zend_layout::NominalObject;
pub type _zend_object = php_zend_layout::NominalObject;
pub type zval = php_zend_layout::NominalZval;
pub type _zval_struct = php_zend_layout::NominalZval;
pub type C2RustUnnamed = php_zend_layout::ZvalU2;
pub type C2RustUnnamed_0 = php_zend_layout::ZvalU1;
pub type C2RustUnnamed_1 = php_zend_layout::ZvalU1V;
pub type C2RustUnnamed_2 = php_zend_layout::ZvalU1Extra;
pub type zend_value = php_zend_layout::NominalZendValue;
pub type _zend_value = php_zend_layout::NominalZendValue;
pub type C2RustUnnamed_3 = php_zend_layout::ZendValueWw;
pub type zend_function = php_zend_layout::NominalFunction;
pub type _zend_function = php_zend_layout::NominalFunction;
pub type zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type _zend_internal_function = php_zend_layout::NominalInternalFunction;
pub type zend_frameless_function_info = php_zend_layout::ZendFramelessFunctionInfo;
pub type _zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type zend_module_entry = php_zend_layout::NominalModuleEntry;
pub type _zend_function_entry = php_zend_layout::NominalFunctionEntry;
pub type _zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_type = php_zend_layout::ZendType;
pub type zif_handler = php_zend_layout::NominalZifHandler;
pub type zend_execute_data = php_zend_layout::NominalExecuteData;
pub type _zend_execute_data = php_zend_layout::NominalExecuteData;
pub type zend_array = php_zend_layout::NominalArray;
pub type _zend_array = php_zend_layout::NominalArray;
pub type dtor_func_t = php_zend_layout::NominalDtorFunc;
pub type C2RustUnnamed_4 = php_zend_layout::NominalArrayData;
pub type Bucket = php_zend_layout::NominalBucket;
pub type _Bucket = php_zend_layout::NominalBucket;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed_5 = php_zend_layout::GcHeaderU;
pub type C2RustUnnamed_6 = php_zend_layout::ZendArrayU;
pub type C2RustUnnamed_7 = php_zend_layout::ZendArrayUV;
pub type zend_op = php_zend_layout::NominalOp;
pub type _zend_op = php_zend_layout::NominalOp;
pub type znode_op = _znode_op;
pub type _znode_op = php_zend_layout::ZnodeOp;
pub type zend_vm_opcode_handler_t = *const ::core::ffi::c_void;
pub type _zend_module_dep = php_zend_layout::ZendModuleDep;
pub type zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type _zend_property_info = php_zend_layout::NominalPropertyInfo;
pub type zend_class_entry = php_zend_layout::NominalClassEntry;
pub type _zend_class_entry = php_zend_layout::NominalClassEntry;
pub type C2RustUnnamed_8 = php_zend_layout::NominalClassInfo;
pub type C2RustUnnamed_9 = php_zend_layout::NominalClassInfoInternal;
pub type C2RustUnnamed_10 = php_zend_layout::NominalClassInfoUser;
pub type HashTable = php_zend_layout::NominalArray;
pub type zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type _zend_trait_precedence = php_zend_layout::NominalTraitPrecedence;
pub type zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type _zend_trait_method_reference = php_zend_layout::NominalTraitMethodReference;
pub type zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type _zend_trait_alias = php_zend_layout::NominalTraitAlias;
pub type zend_class_name = php_zend_layout::NominalClassName;
pub type _zend_class_name = php_zend_layout::NominalClassName;
pub type C2RustUnnamed_11 = php_zend_layout::NominalClassInterfaces;
pub type zend_unserialize_data = _zend_unserialize_data;
pub type zend_serialize_data = _zend_serialize_data;
pub type zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type _zend_object_iterator = php_zend_layout::NominalObjectIterator;
pub type zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type _zend_object_iterator_funcs = php_zend_layout::NominalObjectIteratorFuncs;
pub type C2RustUnnamed_12 = php_zend_layout::NominalClassCreateObject;
pub type zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type _zend_class_arrayaccess_funcs = php_zend_layout::NominalClassArrayAccessFuncs;
pub type zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type _zend_class_iterator_funcs = php_zend_layout::NominalClassIteratorFuncs;
pub type zend_object_handlers = php_zend_layout::NominalHandlers;
pub type zend_inheritance_cache_entry = php_zend_layout::NominalInheritanceCacheEntry;
pub type _zend_inheritance_cache_entry = php_zend_layout::NominalInheritanceCacheEntry;
pub type zend_error_info = php_zend_layout::NominalErrorInfo;
pub type _zend_error_info = php_zend_layout::NominalErrorInfo;
pub type zend_class_dependency = php_zend_layout::NominalClassDependency;
pub type _zend_class_dependency = php_zend_layout::NominalClassDependency;
pub type zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
pub type _zend_class_mutable_data = php_zend_layout::NominalClassMutableData;
pub type C2RustUnnamed_13 = php_zend_layout::NominalClassParent;
pub type zend_internal_arg_info = php_zend_layout::NominalInternalArgInfo;
pub type zend_op_array = php_zend_layout::NominalOpArray;
pub type _zend_op_array = php_zend_layout::NominalOpArray;
pub type zend_try_catch_element = _zend_try_catch_element;
pub type _zend_try_catch_element = php_zend_layout::ZendTryCatchElement;
pub type zend_live_range = _zend_live_range;
pub type _zend_live_range = php_zend_layout::ZendLiveRange;
pub type zend_arg_info = php_zend_layout::NominalArgInfo;
pub type _zend_arg_info = php_zend_layout::NominalArgInfo;
pub type C2RustUnnamed_14 = php_zend_layout::NominalFunctionCommon;
pub type zend_ast_ref = _zend_ast_ref;
pub type _zend_ast_ref = php_zend_layout::ZendAstRef;
pub type zend_reference = php_zend_layout::NominalReference;
pub type _zend_reference = php_zend_layout::NominalReference;
pub type zend_property_info_source_list = php_zend_layout::NominalPropertyInfoSourceList;
pub type zend_resource = _zend_resource;
pub type _zend_resource = php_zend_layout::ZendResource;
pub type zend_refcounted = _zend_refcounted;
pub type _zend_refcounted = php_zend_layout::ZendRefcounted;
pub type zend_object_compare_t =
    Option<unsafe extern "C" fn(*mut zval, *mut zval) -> ::core::ffi::c_int>;
pub type zend_object_do_operation_t =
    Option<unsafe extern "C" fn(uint8_t, *mut zval, *mut zval, *mut zval) -> zend_result>;
pub type zend_object_get_gc_t = php_zend_layout::NominalObjectGetGc;
pub type zend_object_get_closure_t = php_zend_layout::NominalObjectGetClosure;
pub type zend_object_get_debug_info_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut ::core::ffi::c_int) -> *mut HashTable>;
pub type zend_object_count_elements_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zend_long) -> zend_result>;
pub type zend_object_cast_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, ::core::ffi::c_int) -> zend_result>;
pub type zend_object_get_class_name_t =
    Option<unsafe extern "C" fn(*const zend_object) -> *mut zend_string>;
pub type zend_object_get_constructor_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_function>;
pub type zend_object_get_method_t = php_zend_layout::NominalObjectGetMethod;
pub type zend_object_get_properties_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut HashTable>;
pub type zend_object_unset_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval) -> ()>;
pub type zend_object_has_dimension_t = php_zend_layout::NominalObjectHasDimension;
pub type zend_object_unset_property_t = php_zend_layout::NominalObjectUnsetProperty;
pub type zend_object_has_property_t = php_zend_layout::NominalObjectHasProperty;
pub type zend_object_get_property_ptr_ptr_t = php_zend_layout::NominalObjectGetPropertyPtrPtr;
pub type zend_object_write_dimension_t =
    Option<unsafe extern "C" fn(*mut zend_object, *mut zval, *mut zval) -> ()>;
pub type zend_object_read_dimension_t = php_zend_layout::NominalObjectReadDimension;
pub type zend_object_write_property_t = php_zend_layout::NominalObjectWriteProperty;
pub type zend_object_read_property_t = php_zend_layout::NominalObjectReadProperty;
pub type zend_object_clone_obj_with_t = php_zend_layout::NominalObjectCloneObjWith;
pub type zend_object_clone_obj_t =
    Option<unsafe extern "C" fn(*mut zend_object) -> *mut zend_object>;
pub type zend_object_dtor_obj_t = php_zend_layout::NominalObjectDtorObj;
pub type zend_object_free_obj_t = php_zend_layout::NominalObjectFreeObj;
pub type _zend_shared_segment = php_zend_layout::ZendSharedSegment;
pub type zend_shared_segment = _zend_shared_segment;
pub type create_segments_t = Option<
    unsafe extern "C" fn(
        size_t,
        *mut *mut *mut zend_shared_segment,
        *mut ::core::ffi::c_int,
        *mut *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int,
>;
pub type detach_segment_t =
    Option<unsafe extern "C" fn(*mut zend_shared_segment) -> ::core::ffi::c_int>;
pub type zend_shared_memory_handlers = php_zend_layout::ZendSharedMemoryHandlers<create_segments_t, detach_segment_t>;
pub type zend_jit_globals = _zend_jit_globals;
pub type _zend_jit_globals = php_zend_layout::ZendJitGlobals<zend_sym_node, zend_jit_trace_rec, zend_jit_trace_stack_frame, zend_op>;
pub type zend_jit_trace_stack_frame = _zend_jit_trace_stack_frame;
pub type zend_jit_trace_rec = _zend_jit_trace_rec;
pub type zend_sym_node = _sym_node;
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
pub const MAXPATHLEN: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const ALLOC_FAILURE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ALLOC_SUCCESS: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MAP_FAILED: *mut ::core::ffi::c_void =
    -(1 as ::core::ffi::c_int) as *mut ::core::ffi::c_void;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
unsafe extern "C" fn find_preferred_mmap_base(
    mut requested_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut huge_page_size: size_t = (2 as ::core::ffi::c_int
        * 1024 as ::core::ffi::c_int
        * 1024 as ::core::ffi::c_int) as size_t;
    let mut last_free_addr: uintptr_t = huge_page_size as uintptr_t;
    let mut last_candidate: uintptr_t = MAP_FAILED as uintptr_t;
    let mut start: uintptr_t = 0;
    let mut end: uintptr_t = 0;
    let mut text_start: uintptr_t = 0 as uintptr_t;
    let mut f: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buffer: [::core::ffi::c_char; 4096] = [0; 4096];
    f = fopen(
        b"/proc/self/maps\0" as *const u8 as *const ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if php_zend_type_core::ptr_is_absent(f.is_null()) {
        return MAP_FAILED;
    }
    while !fgets(&raw mut buffer as *mut ::core::ffi::c_char, MAXPATHLEN, f).is_null()
        && sscanf(
            &raw mut buffer as *mut ::core::ffi::c_char,
            b"%lx-%lx\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut start,
            &raw mut end,
        ) == 2 as ::core::ffi::c_int
    {
        let mut heap_segment: bool = !strstr(
            &raw mut buffer as *mut ::core::ffi::c_char,
            b"[heap]\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null();
        if heap_segment {
            let mut start_base: uintptr_t = start
                & !(huge_page_size as uintptr_t).wrapping_sub(1 as ::core::ffi::c_int as uintptr_t);
            if last_free_addr.wrapping_add(requested_size as uintptr_t) >= start_base {
                last_free_addr = end.wrapping_add(huge_page_size as uintptr_t).wrapping_add(
                    (huge_page_size as uintptr_t)
                        .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t),
                ) & !(huge_page_size as uintptr_t)
                    .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t);
                continue;
            }
        }
        if ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>,
            uintptr_t,
        >(Some(
            execute_ex as unsafe extern "C" fn(*mut zend_execute_data) -> (),
        )) >= start
        {
            if last_free_addr.wrapping_add(requested_size as uintptr_t) <= start {
                last_candidate = start
                    .wrapping_sub(requested_size as uintptr_t)
                    .wrapping_add(
                        (huge_page_size as uintptr_t)
                            .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t),
                    )
                    & !(huge_page_size as uintptr_t)
                        .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t);
                if last_candidate.wrapping_add(requested_size as uintptr_t) > start {
                    last_candidate = (last_candidate as ::core::ffi::c_ulong)
                        .wrapping_sub(huge_page_size as ::core::ffi::c_ulong)
                        as uintptr_t as uintptr_t;
                }
            }
            if ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut zend_execute_data) -> ()>,
                uintptr_t,
            >(Some(
                execute_ex as unsafe extern "C" fn(*mut zend_execute_data) -> (),
            )) < end
            {
                if last_candidate != MAP_FAILED as uintptr_t {
                    if end.wrapping_sub(last_candidate) < UINT32_MAX as uintptr_t {
                        break;
                    }
                    last_candidate = MAP_FAILED as uintptr_t;
                }
                text_start = start;
            }
        } else {
            if last_free_addr
                .wrapping_add(requested_size as uintptr_t)
                .wrapping_sub(text_start)
                > UINT32_MAX as uintptr_t
            {
                break;
            }
            if last_free_addr.wrapping_add(requested_size as uintptr_t) <= start {
                last_candidate = last_free_addr;
                break;
            }
        }
        last_free_addr = end.wrapping_add(
            (huge_page_size as uintptr_t).wrapping_sub(1 as ::core::ffi::c_int as uintptr_t),
        ) & !(huge_page_size as uintptr_t)
            .wrapping_sub(1 as ::core::ffi::c_int as uintptr_t);
        if heap_segment {
            last_free_addr = (last_free_addr as ::core::ffi::c_ulong)
                .wrapping_add(huge_page_size as ::core::ffi::c_ulong)
                as uintptr_t as uintptr_t;
        }
    }
    fclose(f);
    return last_candidate as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn create_segments(
    mut requested_size: size_t,
    mut shared_segments_p: *mut *mut *mut zend_shared_segment,
    mut shared_segments_count: *mut ::core::ffi::c_int,
    mut error_in: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut huge_page_size_0: size_t = 0;
    let mut current_block: u64;
    let mut shared_segment: *mut zend_shared_segment =
        ::core::ptr::null_mut::<zend_shared_segment>();
    let mut flags: ::core::ffi::c_int = PROT_READ | PROT_WRITE;
    let mut fd: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut hint: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if php_zend_type_core::value_is_nonzero(jit_globals.enabled as ::core::ffi::c_int)
        && php_zend_type_core::value_is_nonzero(jit_globals.buffer_size)
        && zend_jit_check_support() == SUCCESS as ::core::ffi::c_int
    {
        hint = find_preferred_mmap_base(requested_size);
    } else {
        hint = MAP_FAILED;
    }
    if hint != MAP_FAILED {
        let mut huge_page_size: size_t = (2 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int
            * 1024 as ::core::ffi::c_int) as size_t;
        if requested_size >= huge_page_size
            && requested_size.wrapping_rem(huge_page_size) == 0 as size_t
        {
            p = mmap(
                hint,
                requested_size,
                flags,
                MAP_SHARED | MAP_ANONYMOUS | MAP_HUGETLB | MAP_FIXED,
                -(1 as ::core::ffi::c_int),
                0 as __off_t,
            );
            if p != MAP_FAILED {
                current_block = 1608152415753874203;
            } else {
                current_block = 3640593987805443782;
            }
        } else {
            current_block = 3640593987805443782;
        }
        match current_block {
            1608152415753874203 => {}
            _ => {
                p = mmap(
                    hint,
                    requested_size,
                    flags,
                    MAP_SHARED | MAP_ANONYMOUS | MAP_FIXED,
                    -(1 as ::core::ffi::c_int),
                    0 as __off_t,
                );
                if p != MAP_FAILED {
                    current_block = 1608152415753874203;
                } else {
                    current_block = 1856101646708284338;
                }
            }
        }
    } else {
        current_block = 1856101646708284338;
    }
    match current_block {
        1856101646708284338 => {
            huge_page_size_0 = (2 as ::core::ffi::c_int
                * 1024 as ::core::ffi::c_int
                * 1024 as ::core::ffi::c_int) as size_t;
            if requested_size >= huge_page_size_0
                && requested_size.wrapping_rem(huge_page_size_0) == 0 as size_t
            {
                p = mmap(
                    NULL,
                    requested_size.wrapping_add(huge_page_size_0),
                    flags,
                    MAP_SHARED | MAP_ANONYMOUS | MAP_32BIT,
                    fd,
                    0 as __off_t,
                );
                if p != MAP_FAILED {
                    munmap(p, requested_size.wrapping_add(huge_page_size_0));
                    p = ((p as ptrdiff_t as size_t)
                        .wrapping_add(huge_page_size_0.wrapping_sub(1 as size_t))
                        & !huge_page_size_0.wrapping_sub(1 as size_t))
                        as *mut ::core::ffi::c_void;
                    p = mmap(
                        p,
                        requested_size,
                        flags,
                        MAP_SHARED | MAP_ANONYMOUS | MAP_32BIT | MAP_HUGETLB | MAP_FIXED,
                        -(1 as ::core::ffi::c_int),
                        0 as __off_t,
                    );
                    if p != MAP_FAILED {
                        current_block = 1608152415753874203;
                    } else {
                        p = mmap(
                            NULL,
                            requested_size,
                            flags,
                            MAP_SHARED | MAP_ANONYMOUS | MAP_32BIT,
                            fd,
                            0 as __off_t,
                        );
                        if p != MAP_FAILED {
                            current_block = 1608152415753874203;
                        } else {
                            current_block = 15089075282327824602;
                        }
                    }
                } else {
                    current_block = 15089075282327824602;
                }
                match current_block {
                    1608152415753874203 => {}
                    _ => {
                        p = mmap(
                            ::core::ptr::null_mut::<::core::ffi::c_void>(),
                            requested_size,
                            flags,
                            MAP_SHARED | MAP_ANONYMOUS | MAP_HUGETLB,
                            fd,
                            0 as __off_t,
                        );
                        if p != MAP_FAILED {
                            current_block = 1608152415753874203;
                        } else {
                            current_block = 13472856163611868459;
                        }
                    }
                }
            } else {
                current_block = 13472856163611868459;
            }
            match current_block {
                1608152415753874203 => {}
                _ => {
                    p = mmap(
                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        requested_size,
                        flags,
                        MAP_SHARED | MAP_ANONYMOUS,
                        fd,
                        0 as __off_t,
                    );
                    if p == MAP_FAILED {
                        *error_in = b"mmap\0" as *const u8 as *const ::core::ffi::c_char;
                        return ALLOC_FAILURE;
                    }
                }
            }
        }
        _ => {}
    }
    *shared_segments_count = 1 as ::core::ffi::c_int;
    *shared_segments_p = calloc(
        1 as size_t,
        (::core::mem::size_of::<zend_shared_segment>() as size_t)
            .wrapping_add(::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t),
    ) as *mut *mut zend_shared_segment;
    if php_zend_type_core::ptr_is_absent((*shared_segments_p).is_null()) {
        munmap(p, requested_size);
        *error_in = b"calloc\0" as *const u8 as *const ::core::ffi::c_char;
        return ALLOC_FAILURE;
    }
    shared_segment = (*shared_segments_p as *mut ::core::ffi::c_char)
        .offset(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize as isize)
        as *mut zend_shared_segment;
    let ref mut fresh0 = *(*shared_segments_p).offset(0 as ::core::ffi::c_int as isize);
    *fresh0 = shared_segment;
    (*shared_segment).p = p;
    (*shared_segment).pos = 0 as size_t;
    (*shared_segment).size = requested_size;
    return ALLOC_SUCCESS;
}
unsafe extern "C" fn detach_segment(
    mut shared_segment: *mut zend_shared_segment,
) -> ::core::ffi::c_int {
    munmap((*shared_segment).p, (*shared_segment).size);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn segment_type_size() -> size_t {
    return ::core::mem::size_of::<zend_shared_segment>() as size_t;
}
#[no_mangle]
pub static mut zend_alloc_mmap_handlers: zend_shared_memory_handlers = unsafe {
    zend_shared_memory_handlers {
        create_segments: Some(
            create_segments
                as unsafe extern "C" fn(
                    size_t,
                    *mut *mut *mut zend_shared_segment,
                    *mut ::core::ffi::c_int,
                    *mut *const ::core::ffi::c_char,
                ) -> ::core::ffi::c_int,
        ),
        detach_segment: Some(
            detach_segment as unsafe extern "C" fn(*mut zend_shared_segment) -> ::core::ffi::c_int,
        ),
        segment_type_size: Some(segment_type_size as unsafe extern "C" fn() -> size_t),
    }
};
pub const MAP_HUGETLB: ::core::ffi::c_int = 0x40000 as ::core::ffi::c_int;
pub const PROT_READ: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const PROT_WRITE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const MAP_SHARED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const MAP_FIXED: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const MAP_ANONYMOUS: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const MAP_32BIT: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_wide_data = php_zend_layout::IoWideData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_codecvt = php_zend_layout::IoCodecvt;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _IO_marker = php_zend_layout::IoMarker;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_ini_entry = php_zend_layout::ZendIniEntry<zend_string>;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_unserialize_data = php_zend_layout::ZendUnserializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_serialize_data = php_zend_layout::ZendSerializeData;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_jit_trace_stack_frame = php_zend_layout::ZendJitTraceStackFrame;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _zend_jit_trace_rec = php_zend_layout::ZendJitTraceRec;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _sym_node = php_zend_layout::SymNode;
