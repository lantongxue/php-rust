
pub type size_t = usize;
pub type zend_arena = _zend_arena;
pub type _zend_arena = php_zend_layout::ZendArena;
pub type st_mysqlnd_memory_pool = php_zend_layout::NominalMysqlndMemoryPool<zend_arena>;
pub type MYSQLND_MEMORY_POOL = st_mysqlnd_memory_pool;
pub const ZEND_MM_ALIGNMENT_MASK: size_t = !ZEND_MM_ALIGNMENT.wrapping_sub(1 as size_t);
use php_zend_core::zend_alloc::_efree;
use php_zend_helpers::zend_arena_create;


#[inline(always)]
fn zend_arena_destroy(mut arena: *mut zend_arena) {
    unsafe {
    loop {
        let mut prev: *mut zend_arena = (*arena).prev;
        _efree(arena as *mut ::core::ffi::c_void);
        arena = prev;
        if php_zend_type_core::ptr_is_absent(arena.is_null()) {
            break;
        }
    }
    }
}
use php_zend_helpers::zend_arena_alloc;

use php_zend_helpers::zend_arena_checkpoint;

use php_zend_helpers::zend_arena_release;

use php_zend_helpers::DBG_ENTER;

fn mysqlnd_mempool_get_chunk(
    mut pool: *mut MYSQLND_MEMORY_POOL,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    DBG_ENTER(b"mysqlnd_mempool_get_chunk\0" as *const u8 as *const ::core::ffi::c_char);
    return zend_arena_alloc(&raw mut php_zend_helpers::ptr_mut(pool).arena, size);
    }
#[no_mangle]
pub extern "C" fn mysqlnd_mempool_create(
    mut arena_size: size_t,
) -> *mut MYSQLND_MEMORY_POOL {
    let mut arena: *mut zend_arena = ::core::ptr::null_mut::<zend_arena>();
    let mut ret: *mut MYSQLND_MEMORY_POOL = ::core::ptr::null_mut::<MYSQLND_MEMORY_POOL>();
    DBG_ENTER(b"mysqlnd_mempool_create\0" as *const u8 as *const ::core::ffi::c_char);
    arena = zend_arena_create(
        if arena_size
            > (::core::mem::size_of::<zend_arena>() as usize)
                .wrapping_add(8 as ::core::ffi::c_int as usize)
                .wrapping_sub(1 as usize)
                & !(8 as ::core::ffi::c_int as usize).wrapping_sub(1 as usize)
        {
            arena_size
        } else {
            (::core::mem::size_of::<zend_arena>() as size_t)
                .wrapping_add(8 as ::core::ffi::c_int as size_t)
                .wrapping_sub(1 as size_t)
                & !(8 as ::core::ffi::c_int as size_t).wrapping_sub(1 as size_t)
        },
    );
    ret = zend_arena_alloc(
        &raw mut arena,
        ::core::mem::size_of::<MYSQLND_MEMORY_POOL>() as size_t,
    ) as *mut MYSQLND_MEMORY_POOL;
    php_zend_helpers::ptr_mut(ret).arena = arena;
    php_zend_helpers::ptr_mut(ret).checkpoint = NULL_0;
    php_zend_helpers::ptr_mut(ret).get_chunk = Some(
        mysqlnd_mempool_get_chunk
           ,
    )
       ;
    return ret;
    }
pub fn mysqlnd_mempool_destroy(mut pool: *mut MYSQLND_MEMORY_POOL) {
    DBG_ENTER(b"mysqlnd_mempool_destroy\0" as *const u8 as *const ::core::ffi::c_char);
    zend_arena_destroy(php_zend_helpers::ptr_mut(pool).arena);
    }
pub fn mysqlnd_mempool_save_state(mut pool: *mut MYSQLND_MEMORY_POOL) {
    unsafe {
    DBG_ENTER(b"mysqlnd_mempool_save_state\0" as *const u8 as *const ::core::ffi::c_char);
    (*pool).checkpoint = zend_arena_checkpoint(&mut *((*pool).arena));
    }
}
pub fn mysqlnd_mempool_restore_state(mut pool: *mut MYSQLND_MEMORY_POOL) {
    DBG_ENTER(b"mysqlnd_mempool_restore_state\0" as *const u8 as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(pool).checkpoint.is_null()) {
        zend_arena_release(&raw mut php_zend_helpers::ptr_mut(pool).arena, php_zend_helpers::ptr_mut(pool).checkpoint);
        php_zend_helpers::ptr_mut(pool).checkpoint = NULL_0;
    }
    }
pub const ZEND_MM_ALIGNMENT: size_t = 8 as ::core::ffi::c_int as size_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const ZEND_MM_CHUNK_SIZE: size_t =
    (2 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int =
    4 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t =
    ZEND_MM_CHUNK_SIZE.wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
