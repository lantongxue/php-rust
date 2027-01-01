#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriIp4ParserStruct {
    pub stackCount: ::core::ffi::c_uchar,
    pub stackOne: ::core::ffi::c_uchar,
    pub stackTwo: ::core::ffi::c_uchar,
    pub stackThree: ::core::ffi::c_uchar,
}
pub type UriIp4Parser = UriIp4ParserStruct;
#[no_mangle]
pub extern "C" fn uriStackToOctet(
    mut parser: *mut UriIp4Parser,
    mut octet: *mut ::core::ffi::c_uchar,
) {
    match php_zend_helpers::ptr_mut(parser).stackCount as ::core::ffi::c_int {
        1 => {
            php_zend_helpers::ptr_write(octet, php_zend_helpers::ptr_mut(parser).stackOne);
        }
        2 => {
            php_zend_helpers::ptr_write(octet, (php_zend_helpers::ptr_mut(parser).stackOne as ::core::ffi::c_int * 10 as ::core::ffi::c_int
                + php_zend_helpers::ptr_mut(parser).stackTwo as ::core::ffi::c_int) as ::core::ffi::c_uchar);
        }
        3 => {
            php_zend_helpers::ptr_write(octet, (php_zend_helpers::ptr_mut(parser).stackOne as ::core::ffi::c_int
                * 100 as ::core::ffi::c_int
                + php_zend_helpers::ptr_mut(parser).stackTwo as ::core::ffi::c_int * 10 as ::core::ffi::c_int
                + php_zend_helpers::ptr_mut(parser).stackThree as ::core::ffi::c_int) as ::core::ffi::c_uchar);
        }
        _ => {}
    }
    php_zend_helpers::ptr_mut(parser).stackCount = 0 as ::core::ffi::c_uchar;
    }
#[no_mangle]
pub extern "C" fn uriPushToStack(
    mut parser: *mut UriIp4Parser,
    mut digit: ::core::ffi::c_uchar,
) {
    match php_zend_helpers::ptr_mut(parser).stackCount as ::core::ffi::c_int {
        0 => {
            php_zend_helpers::ptr_mut(parser).stackOne = digit;
            php_zend_helpers::ptr_mut(parser).stackCount = 1 as ::core::ffi::c_uchar;
        }
        1 => {
            php_zend_helpers::ptr_mut(parser).stackTwo = digit;
            php_zend_helpers::ptr_mut(parser).stackCount = 2 as ::core::ffi::c_uchar;
        }
        2 => {
            php_zend_helpers::ptr_mut(parser).stackThree = digit;
            php_zend_helpers::ptr_mut(parser).stackCount = 3 as ::core::ffi::c_uchar;
        }
        _ => {}
    };
    }
