extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_ptr_stack {
    pub top: ::core::ffi::c_int,
    pub max: ::core::ffi::c_int,
    pub elements: *mut *mut ::core::ffi::c_void,
    pub top_element: *mut *mut ::core::ffi::c_void,
    pub persistent: bool,
}
pub type zend_ptr_stack = _zend_ptr_stack;
pub const PTR_STACK_BLOCK_SIZE: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_init_ex(
    mut stack: *mut zend_ptr_stack,
    mut persistent: bool,
) {
    (*stack).elements = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    (*stack).top_element = (*stack).elements;
    (*stack).max = 0 as ::core::ffi::c_int;
    (*stack).top = (*stack).max;
    (*stack).persistent = persistent;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_init(mut stack: *mut zend_ptr_stack) {
    zend_ptr_stack_init_ex(stack, 0 as ::core::ffi::c_int != 0);
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_n_push(
    mut stack: *mut zend_ptr_stack,
    mut count: ::core::ffi::c_int,
    mut args: ...
) {
    let mut ptr: VaListImpl;
    let mut elem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if (*stack).top + count > (*stack).max {
        loop {
            (*stack).max += PTR_STACK_BLOCK_SIZE;
            if !((*stack).top + count > (*stack).max) {
                break;
            }
        }
        (*stack).elements = (if (*stack).persistent as ::core::ffi::c_int != 0 {
            _safe_realloc(
                (*stack).elements as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
                (*stack).max as size_t,
                0 as size_t,
            )
        } else {
            _safe_erealloc(
                (*stack).elements as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<*mut ::core::ffi::c_void>() as size_t,
                (*stack).max as size_t,
                0 as size_t,
            )
        }) as *mut *mut ::core::ffi::c_void;
        (*stack).top_element = (*stack).elements.offset((*stack).top as isize);
    }
    ptr = VaListImpl::from_va_list(args.clone());
    while count > 0 as ::core::ffi::c_int {
        elem = ptr.arg::<*mut ::core::ffi::c_void>();
        (*stack).top += 1;
        let fresh0 = (*stack).top_element;
        (*stack).top_element = (*stack).top_element.offset(1);
        *fresh0 = elem;
        count -= 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_n_pop(
    mut stack: *mut zend_ptr_stack,
    mut count: ::core::ffi::c_int,
    mut args: ...
) {
    let mut ptr: VaListImpl;
    let mut elem: *mut *mut ::core::ffi::c_void =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    ptr = VaListImpl::from_va_list(args.clone());
    while count > 0 as ::core::ffi::c_int {
        elem = ptr.arg::<*mut *mut ::core::ffi::c_void>();
        (*stack).top_element = (*stack).top_element.offset(-1);
        *elem = *(*stack).top_element;
        (*stack).top -= 1;
        count -= 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_destroy(mut stack: *mut zend_ptr_stack) {
    if !(*stack).elements.is_null() {
        if (*stack).persistent as ::core::ffi::c_int != 0 {
            free((*stack).elements as *mut ::core::ffi::c_void);
        } else {
            _efree((*stack).elements as *mut ::core::ffi::c_void);
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_apply(
    mut stack: *mut zend_ptr_stack,
    mut func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
) {
    let mut i: ::core::ffi::c_int = (*stack).top;
    loop {
        i -= 1;
        if !(i >= 0 as ::core::ffi::c_int) {
            break;
        }
        func.expect("non-null function pointer")(*(*stack).elements.offset(i as isize));
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_reverse_apply(
    mut stack: *mut zend_ptr_stack,
    mut func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < (*stack).top {
        let fresh1 = i;
        i = i + 1;
        func.expect("non-null function pointer")(*(*stack).elements.offset(fresh1 as isize));
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_clean(
    mut stack: *mut zend_ptr_stack,
    mut func: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    mut free_elements: bool,
) {
    zend_ptr_stack_apply(stack, func);
    if free_elements {
        let mut i: ::core::ffi::c_int = (*stack).top;
        loop {
            i -= 1;
            if !(i >= 0 as ::core::ffi::c_int) {
                break;
            }
            if (*stack).persistent as ::core::ffi::c_int != 0 {
                free(*(*stack).elements.offset(i as isize));
            } else {
                _efree(*(*stack).elements.offset(i as isize));
            };
        }
    }
    (*stack).top = 0 as ::core::ffi::c_int;
    (*stack).top_element = (*stack).elements;
}
#[no_mangle]
pub unsafe extern "C" fn zend_ptr_stack_num_elements(
    mut stack: *mut zend_ptr_stack,
) -> ::core::ffi::c_int {
    return (*stack).top;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// ---------------------------------------------------------------------------
// Fixups (hand-written, round 5).
// ---------------------------------------------------------------------------

// SysV AMD64 va_list, by value (24 bytes). Same hand-written struct as
// rounds 4 (zend_API) and 5 (zend_ast); see fixup-zend_API.py for the
// verification notes. x86_64 SysV-specific.
#[repr(C)]
pub struct VaListImpl {
    gp_offset: u32,
    fp_offset: u32,
    overflow_arg_area: *mut ::core::ffi::c_void,
    reg_save_area: *mut ::core::ffi::c_void,
}

fn va_list_align_up(x: usize, a: usize) -> usize {
    (x + a - 1) & !(a - 1)
}

impl VaListImpl {
    pub unsafe fn from_va_list(ap: ::core::ffi::VaList<'_>) -> VaListImpl {
        ::std::mem::transmute(ap)
    }

    pub unsafe fn as_va_list(&mut self) -> ::core::ffi::VaList<'_> {
        ::std::mem::transmute_copy(self)
    }

    pub unsafe fn arg<T: 'static>(&mut self) -> T {
        let size = ::std::mem::size_of::<T>();
        assert!(
            size <= 8,
            "php-c2rust VaListImpl::arg: type larger than 8 bytes is unsupported"
        );
        let is_fp = ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f64>()
            || ::std::any::TypeId::of::<T>() == ::std::any::TypeId::of::<f32>();
        if is_fp {
            if self.fp_offset + 16 <= 48 + 16 * 16 {
                let ptr =
                    (self.reg_save_area as *mut u8).add(self.fp_offset as usize) as *const T;
                self.fp_offset += 16;
                return ::std::ptr::read_unaligned(ptr);
            }
            let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
            self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
            return ::std::ptr::read_unaligned(ovf as *const T);
        }
        if self.gp_offset < 48 {
            let ptr = (self.reg_save_area as *mut u8).add(self.gp_offset as usize);
            self.gp_offset += 8;
            let mut out = ::std::mem::MaybeUninit::<T>::uninit();
            ::std::ptr::copy_nonoverlapping(ptr, out.as_mut_ptr() as *mut u8, size);
            return out.assume_init();
        }
        let ovf = va_list_align_up(self.overflow_arg_area as usize, 8);
        self.overflow_arg_area = (ovf + 8) as *mut ::core::ffi::c_void;
        let mut out = ::std::mem::MaybeUninit::<T>::uninit();
        ::std::ptr::copy_nonoverlapping(ovf as *const u8, out.as_mut_ptr() as *mut u8, size);
        out.assume_init()
    }
}
