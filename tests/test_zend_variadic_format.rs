use std::ffi::CStr;
use std::ptr;
use php_c2rust::main_snprintf::ap_php_asprintf;

#[test]
fn asprintf_copies_cursor_for_size_query_and_output() {
    let mut out = ptr::null_mut();
    let len = unsafe {
        ap_php_asprintf(
            &mut out,
            c"%s:%*.*f:%d:%lld:%s:%d:%d:%d".as_ptr(),
            c"prefix".as_ptr().cast_mut(),
            6i32,
            2i32,
            1.25f64,
            -17i32,
            4_294_967_296i64,
            c"tail".as_ptr().cast_mut(),
            31i32,
            32i32,
            33i32,
        )
    };
    assert!(!out.is_null());
    let bytes = unsafe { CStr::from_ptr(out).to_bytes().to_vec() };
    unsafe { libc::free(out.cast()) };
    let want = b"prefix:  1.25:-17:4294967296:tail:31:32:33";
    assert_eq!(len as usize, want.len());
    assert_eq!(bytes, want);
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
#[test]
fn apple_arm64_reads_c_long_double_as_double() {
    // Here C long double has exactly the same variadic ABI as double.
    let mut out = ptr::null_mut();
    let len = unsafe { ap_php_asprintf(&mut out, c"%.2Lf:%d".as_ptr(), -0.5f64, 42i32) };
    assert!(!out.is_null());
    let bytes = unsafe { CStr::from_ptr(out).to_bytes().to_vec() };
    unsafe { libc::free(out.cast()) };
    assert_eq!(len, 8);
    assert_eq!(bytes, b"-0.50:42");
}
