//! Verify command assembly without a Redis daemon or sockets.
use php_c2rust_redis::ext_redis_redis_cmd::{
    redis_cmd_fmt, redis_cmd_fmt_ex, redis_cmd_free_ex, redis_cmd_len, redis_cmd_str, RedisCmd,
};

unsafe fn command_bytes(command: *mut RedisCmd) -> Vec<u8> {
    assert!(!command.is_null());
    let len = unsafe { redis_cmd_len(command) };
    let ptr = unsafe { redis_cmd_str(command).cast::<u8>() };
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) }.to_vec();
    unsafe { redis_cmd_free_ex(command, 1) };
    bytes
}

#[test]
fn formats_mixed_redis_arguments_in_order() {
    let _allocator = php_c2rust::init_mm_for_tests();
    let payload = b"binary\0data";
    let bytes = unsafe {
        command_bytes(redis_cmd_fmt(
            std::ptr::null_mut(),
            c"ECHO".as_ptr(),
            c"silfsi".as_ptr(),
            payload.as_ptr().cast::<std::ffi::c_char>(),
            payload.len(),
            -17i32,
            4_294_967_296i64,
            1.25f64,
            c"tail".as_ptr(),
            4usize,
            42i32,
        ))
    };
    assert_eq!(
        bytes,
        b"*7\r\n$4\r\nECHO\r\n$11\r\nbinary\0data\r\n$3\r\n-17\r\n$10\r\n4294967296\r\n$4\r\n1.25\r\n$4\r\ntail\r\n$2\r\n42\r\n"
    );
    let bytes = unsafe {
        command_bytes(redis_cmd_fmt_ex(
            std::ptr::null_mut(),
            c"ECHO-suffix".as_ptr(),
            4usize,
            c"sf".as_ptr(),
            c"one".as_ptr(),
            3usize,
            -0.5f64,
        ))
    };
    assert_eq!(bytes, b"*3\r\n$4\r\nECHO\r\n$3\r\none\r\n$4\r\n-0.5\r\n");
}
