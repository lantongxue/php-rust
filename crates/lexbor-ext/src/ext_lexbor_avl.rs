use php_lexbor_helpers::decl::{lexbor_calloc, lexbor_dobject_calloc, lexbor_dobject_free, lexbor_free};
use crate::ext_lexbor_dobject::lexbor_dobject_create;
use php_zend_helpers::sys::{memset};
use crate::ext_lexbor_dobject::lexbor_dobject_init;
use crate::ext_lexbor_dobject::lexbor_dobject_clean;
use crate::ext_lexbor_dobject::lexbor_dobject_destroy;

pub type size_t = usize;
pub type __uint8_t = u8;
pub type uint8_t = __uint8_t;
pub type lxb_status_t = ::core::ffi::c_uint;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const LXB_STATUS_WARNING: C2RustUnnamed = 20;
pub const LXB_STATUS_STOP: C2RustUnnamed = 19;
pub const LXB_STATUS_NEXT: C2RustUnnamed = 18;
pub const LXB_STATUS_STOPPED: C2RustUnnamed = 17;
pub const LXB_STATUS_ABORTED: C2RustUnnamed = 16;
pub const LXB_STATUS_SMALL_BUFFER: C2RustUnnamed = 15;
pub const LXB_STATUS_CONTINUE: C2RustUnnamed = 14;
pub const LXB_STATUS_ERROR_OVERFLOW: C2RustUnnamed = 13;
pub const LXB_STATUS_ERROR_UNEXPECTED_DATA: C2RustUnnamed = 12;
pub const LXB_STATUS_ERROR_UNEXPECTED_RESULT: C2RustUnnamed = 11;
pub const LXB_STATUS_ERROR_WRONG_STAGE: C2RustUnnamed = 10;
pub const LXB_STATUS_ERROR_WRONG_ARGS: C2RustUnnamed = 9;
pub const LXB_STATUS_ERROR_NOT_EXISTS: C2RustUnnamed = 8;
pub const LXB_STATUS_ERROR_TOO_SMALL_SIZE: C2RustUnnamed = 7;
pub const LXB_STATUS_ERROR_NO_FREE_SLOT: C2RustUnnamed = 6;
pub const LXB_STATUS_ERROR_INCOMPLETE_OBJECT: C2RustUnnamed = 5;
pub const LXB_STATUS_ERROR_SMALL_BUFFER: C2RustUnnamed = 4;
pub const LXB_STATUS_ERROR_OBJECT_IS_NULL: C2RustUnnamed = 3;
pub const LXB_STATUS_ERROR_MEMORY_ALLOCATION: C2RustUnnamed = 2;
pub const LXB_STATUS_ERROR: C2RustUnnamed = 1;
pub const LXB_STATUS_OK: C2RustUnnamed = 0;
pub type lexbor_mem_chunk = php_lexbor_layout::LexborMemChunk;
pub type lexbor_mem_chunk_t = lexbor_mem_chunk;
pub type lexbor_mem = php_lexbor_layout::LexborMem;
pub type lexbor_mem_t = lexbor_mem;
pub type lexbor_array_t = php_lexbor_layout::LexborArray;
pub type lexbor_dobject_t = php_lexbor_layout::LexborDobject;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_avl {
    pub nodes: *mut lexbor_dobject_t,
    pub last_right: *mut lexbor_avl_node_t,
}
pub type lexbor_avl_node_t = lexbor_avl_node;
pub type lexbor_avl_node = php_lexbor_layout::LexborAvlNode;
pub type lexbor_avl_t = lexbor_avl;
pub type lexbor_avl_node_f = php_zend_layout::OptRustFn4<*mut lexbor_avl_t, *mut *mut lexbor_avl_node_t, *mut lexbor_avl_node_t, *mut ::core::ffi::c_void, lxb_status_t>;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;




















pub fn lexbor_avl_foreach_recursion(
    mut avl: *mut lexbor_avl_t,
    mut scope: *mut lexbor_avl_node_t,
    mut callback: lexbor_avl_node_f,
    mut ctx: *mut ::core::ffi::c_void,
) {
    if php_zend_type_core::ptr_is_absent(scope.is_null()) {
        return;
    }
    callback
        .expect(
            "non-null function pointer",
        )(avl, ::core::ptr::null_mut::<*mut lexbor_avl_node_t>(), scope, ctx);
    lexbor_avl_foreach_recursion(avl, php_zend_helpers::ptr_mut(scope).left, callback, ctx);
    lexbor_avl_foreach_recursion(avl, php_zend_helpers::ptr_mut(scope).right, callback, ctx);
    }
