use php_zend_helpers::decl4::{sapi_get_request_time};
use crate::ext_apcu_php_apc::apcu_globals;
use php_zend_helpers::sys::{time};

pub type __int64_t = i64;
pub type __time_t = ::core::ffi::c_long;
pub type time_t = __time_t;
pub type zend_apcu_globals = _zend_apcu_globals;
pub type _zend_apcu_globals = php_zend_layout::ZendApcuGlobals<time_t>;
pub type zend_bool = bool;
pub type zend_long = int64_t;
pub type int64_t = __int64_t;
#[no_mangle]
pub extern "C" fn apc_time() -> time_t {
    {
    if php_zend_helpers::ptr_mut_c(apcu_globals.as_ptr()).use_request_time {
        if php_zend_type_core::value_is_zero(php_zend_helpers::ptr_mut_c(apcu_globals.as_ptr()).request_time) {
            php_zend_helpers::ptr_mut_c(apcu_globals.as_ptr()).request_time = sapi_get_request_time() as time_t;
        }
        return php_zend_helpers::ptr_mut_c(apcu_globals.as_ptr()).request_time;
    } else {
        return php_zend_helpers::c_time(::core::ptr::null_mut::<time_t>())
    };
    }
}
