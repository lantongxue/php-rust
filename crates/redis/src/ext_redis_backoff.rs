extern "C" {
    fn php_mt_rand_range(min: zend_long, max: zend_long) -> zend_long;
}
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint64_t = __uint64_t;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub type RedisBackoff = php_zend_layout::Redisbackoff;
pub type redis_backoff_algorithm = php_zend_layout::OptExternFn2<*mut RedisBackoff, ::core::ffi::c_uint, zend_ulong>;
unsafe fn random_range(
    mut min: zend_ulong,
    mut max: zend_ulong,
) -> zend_ulong {
    if max < min {
        return php_mt_rand_range(max as zend_long, min as zend_long) as zend_ulong;
    }
    return php_mt_rand_range(min as zend_long, max as zend_long) as zend_ulong;
}
unsafe extern "C" fn redis_default_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut backoff: zend_ulong = if php_zend_type_core::value_is_nonzero(retry_index) {
        (*self_0).base
    } else {
        random_range(0 as zend_ulong, (*self_0).base)
    };
    return crate::redis_core::capped((*self_0).cap, backoff);
}
unsafe extern "C" fn redis_constant_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut backoff: zend_ulong = (*self_0).base;
    return crate::redis_core::capped((*self_0).cap, backoff);
}
unsafe extern "C" fn redis_uniform_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut backoff: zend_ulong = random_range(0 as zend_ulong, (*self_0).base);
    return crate::redis_core::capped((*self_0).cap, backoff);
}
unsafe extern "C" fn redis_exponential_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut backoff: zend_ulong = crate::redis_core::exponential((*self_0).base, retry_index);
    return crate::redis_core::capped((*self_0).cap, backoff);
}
unsafe extern "C" fn redis_full_jitter_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut backoff: zend_ulong = crate::redis_core::exponential((*self_0).base, retry_index);
    let mut cap: zend_ulong = crate::redis_core::capped((*self_0).cap, backoff);
    return random_range(0 as zend_ulong, cap);
}
unsafe extern "C" fn redis_equal_jitter_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut backoff: zend_ulong = crate::redis_core::exponential((*self_0).base, retry_index);
    let mut temp: zend_ulong = crate::redis_core::capped((*self_0).cap, backoff);
    return crate::redis_core::equal_jitter(temp, random_range(0 as zend_ulong, temp));
}
unsafe extern "C" fn redis_decorrelated_jitter_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    (*self_0).previous_backoff = random_range(
        (*self_0).base,
        crate::redis_core::decorrelated_upper((*self_0).previous_backoff),
    );
    return crate::redis_core::capped((*self_0).cap, (*self_0).previous_backoff);
}
static redis_backoff_algorithms: php_zend_helpers::SyncStatic<[redis_backoff_algorithm; 7]> = php_zend_helpers::SyncStatic({
    [
        Some(
            redis_default_backoff
               ,
        ),
        Some(
            redis_decorrelated_jitter_backoff
               ,
        ),
        Some(
            redis_full_jitter_backoff
               ,
        ),
        Some(
            redis_equal_jitter_backoff
               ,
        ),
        Some(
            redis_exponential_backoff
               ,
        ),
        Some(
            redis_uniform_backoff
               ,
        ),
        Some(
            redis_constant_backoff
               ,
        ),
    ]
});
#[no_mangle]
pub unsafe extern "C" fn redis_initialize_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_interval: ::core::ffi::c_ulong,
) {
    (*self_0).algorithm = 0 as ::core::ffi::c_uint;
    (*self_0).base = retry_interval as zend_ulong;
    (*self_0).cap = retry_interval as zend_ulong;
    (*self_0).previous_backoff = 0 as zend_ulong;
}
#[no_mangle]
pub unsafe extern "C" fn redis_backoff_reset(mut self_0: *mut RedisBackoff) {
    (*self_0).previous_backoff = 0 as zend_ulong;
}
#[no_mangle]
pub unsafe extern "C" fn redis_backoff_compute(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    return redis_backoff_algorithms[(*self_0).algorithm as usize]
        .expect("non-null function pointer")(self_0, retry_index);
}
