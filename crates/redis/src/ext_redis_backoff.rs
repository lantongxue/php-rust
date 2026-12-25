extern "C" {
    fn php_mt_rand_range(min: zend_long, max: zend_long) -> zend_long;
}
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint64_t = __uint64_t;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct RedisBackoff {
    pub algorithm: ::core::ffi::c_uint,
    pub base: zend_ulong,
    pub cap: zend_ulong,
    pub previous_backoff: zend_ulong,
}
pub type redis_backoff_algorithm = Option<
    unsafe extern "C" fn(*mut RedisBackoff, ::core::ffi::c_uint) -> zend_ulong,
>;
unsafe extern "C" fn random_range(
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
    return if (*self_0).cap < backoff { (*self_0).cap } else { backoff };
}
unsafe extern "C" fn redis_constant_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut backoff: zend_ulong = (*self_0).base;
    return if (*self_0).cap < backoff { (*self_0).cap } else { backoff };
}
unsafe extern "C" fn redis_uniform_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut backoff: zend_ulong = random_range(0 as zend_ulong, (*self_0).base);
    return if (*self_0).cap < backoff { (*self_0).cap } else { backoff };
}
unsafe extern "C" fn redis_exponential_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut pow: zend_ulong = (if retry_index < 10 as ::core::ffi::c_uint {
        retry_index
    } else {
        10 as ::core::ffi::c_uint
    }) as zend_ulong;
    let mut backoff: zend_ulong = (*self_0)
        .base
        .wrapping_mul(((1 as ::core::ffi::c_int) << pow) as zend_ulong);
    return if (*self_0).cap < backoff { (*self_0).cap } else { backoff };
}
unsafe extern "C" fn redis_full_jitter_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut pow: zend_ulong = (if retry_index < 10 as ::core::ffi::c_uint {
        retry_index
    } else {
        10 as ::core::ffi::c_uint
    }) as zend_ulong;
    let mut backoff: zend_ulong = (*self_0)
        .base
        .wrapping_mul(((1 as ::core::ffi::c_int) << pow) as zend_ulong);
    let mut cap: zend_ulong = if (*self_0).cap < backoff {
        (*self_0).cap
    } else {
        backoff
    };
    return random_range(0 as zend_ulong, cap);
}
unsafe extern "C" fn redis_equal_jitter_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    let mut pow: zend_ulong = (if retry_index < 10 as ::core::ffi::c_uint {
        retry_index
    } else {
        10 as ::core::ffi::c_uint
    }) as zend_ulong;
    let mut backoff: zend_ulong = (*self_0)
        .base
        .wrapping_mul(((1 as ::core::ffi::c_int) << pow) as zend_ulong);
    let mut temp: zend_ulong = if (*self_0).cap < backoff {
        (*self_0).cap
    } else {
        backoff
    };
    return temp
        .wrapping_div(2 as zend_ulong)
        .wrapping_add(random_range(0 as zend_ulong, temp).wrapping_div(2 as zend_ulong));
}
unsafe extern "C" fn redis_decorrelated_jitter_backoff(
    mut self_0: *mut RedisBackoff,
    mut retry_index: ::core::ffi::c_uint,
) -> zend_ulong {
    (*self_0).previous_backoff = random_range(
        (*self_0).base,
        (*self_0).previous_backoff.wrapping_mul(3 as zend_ulong),
    );
    return if (*self_0).cap < (*self_0).previous_backoff {
        (*self_0).cap
    } else {
        (*self_0).previous_backoff
    };
}
static mut redis_backoff_algorithms: [redis_backoff_algorithm; 7] = unsafe {
    [
        Some(
            redis_default_backoff
                as unsafe extern "C" fn(
                    *mut RedisBackoff,
                    ::core::ffi::c_uint,
                ) -> zend_ulong,
        ),
        Some(
            redis_decorrelated_jitter_backoff
                as unsafe extern "C" fn(
                    *mut RedisBackoff,
                    ::core::ffi::c_uint,
                ) -> zend_ulong,
        ),
        Some(
            redis_full_jitter_backoff
                as unsafe extern "C" fn(
                    *mut RedisBackoff,
                    ::core::ffi::c_uint,
                ) -> zend_ulong,
        ),
        Some(
            redis_equal_jitter_backoff
                as unsafe extern "C" fn(
                    *mut RedisBackoff,
                    ::core::ffi::c_uint,
                ) -> zend_ulong,
        ),
        Some(
            redis_exponential_backoff
                as unsafe extern "C" fn(
                    *mut RedisBackoff,
                    ::core::ffi::c_uint,
                ) -> zend_ulong,
        ),
        Some(
            redis_uniform_backoff
                as unsafe extern "C" fn(
                    *mut RedisBackoff,
                    ::core::ffi::c_uint,
                ) -> zend_ulong,
        ),
        Some(
            redis_constant_backoff
                as unsafe extern "C" fn(
                    *mut RedisBackoff,
                    ::core::ffi::c_uint,
                ) -> zend_ulong,
        ),
    ]
};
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
