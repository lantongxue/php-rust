extern "C" {
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn php_output_write(str: *const ::core::ffi::c_char, len: size_t) -> size_t;
}
pub type size_t = usize;
#[no_mangle]
pub unsafe extern "C" fn php_info_print_css() {
    let mut __str: *const ::core::ffi::c_char =
        b"body {background-color: #fff; color: #222; font-family: sans-serif;}\n\0" as *const u8
            as *const ::core::ffi::c_char;
    php_output_write(__str, strlen(__str));
    let mut __str_0: *const ::core::ffi::c_char =
        b"pre {margin: 0; font-family: monospace;}\n\0" as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_0, strlen(__str_0));
    let mut __str_1: *const ::core::ffi::c_char =
        b"a {color: inherit;}\n\0" as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_1, strlen(__str_1));
    let mut __str_2: *const ::core::ffi::c_char =
        b"a:hover {text-decoration: none;}\n\0" as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_2, strlen(__str_2));
    let mut __str_3: *const ::core::ffi::c_char = b"table {border-collapse: collapse; border: 0; width: 934px; box-shadow: 1px 2px 3px rgba(0, 0, 0, 0.2);}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_3, strlen(__str_3));
    let mut __str_4: *const ::core::ffi::c_char =
        b".center {text-align: center;}\n\0" as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_4, strlen(__str_4));
    let mut __str_5: *const ::core::ffi::c_char =
        b".center table {margin: 1em auto; text-align: left;}\n\0" as *const u8
            as *const ::core::ffi::c_char;
    php_output_write(__str_5, strlen(__str_5));
    let mut __str_6: *const ::core::ffi::c_char = b".center th {text-align: center !important;}\n\0"
        as *const u8
        as *const ::core::ffi::c_char;
    php_output_write(__str_6, strlen(__str_6));
    let mut __str_7: *const ::core::ffi::c_char = b"td, th {border: 1px solid #666; font-size: 75%; vertical-align: baseline; padding: 4px 5px;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_7, strlen(__str_7));
    let mut __str_8: *const ::core::ffi::c_char =
        b"th {position: sticky; top: 0; background: inherit;}\n\0" as *const u8
            as *const ::core::ffi::c_char;
    php_output_write(__str_8, strlen(__str_8));
    let mut __str_9: *const ::core::ffi::c_char =
        b"h1 {font-size: 150%;}\n\0" as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_9, strlen(__str_9));
    let mut __str_10: *const ::core::ffi::c_char =
        b"h2 {font-size: 125%;}\n\0" as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_10, strlen(__str_10));
    let mut __str_11: *const ::core::ffi::c_char =
        b"h2 > a {text-decoration: none;}\n\0" as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_11, strlen(__str_11));
    let mut __str_12: *const ::core::ffi::c_char = b"h2 > a:hover {text-decoration: underline;}\n\0"
        as *const u8
        as *const ::core::ffi::c_char;
    php_output_write(__str_12, strlen(__str_12));
    let mut __str_13: *const ::core::ffi::c_char =
        b".p {text-align: left;}\n\0" as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_13, strlen(__str_13));
    let mut __str_14: *const ::core::ffi::c_char =
        b".e {background-color: #ccf; width: 300px; font-weight: bold;}\n\0" as *const u8
            as *const ::core::ffi::c_char;
    php_output_write(__str_14, strlen(__str_14));
    let mut __str_15: *const ::core::ffi::c_char =
        b".h {background-color: #99c; font-weight: bold;}\n\0" as *const u8
            as *const ::core::ffi::c_char;
    php_output_write(__str_15, strlen(__str_15));
    let mut __str_16: *const ::core::ffi::c_char = b".v {background-color: #ddd; max-width: 300px; overflow-x: auto; word-wrap: break-word;}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_16, strlen(__str_16));
    let mut __str_17: *const ::core::ffi::c_char =
        b".v i {color: #999;}\n\0" as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_17, strlen(__str_17));
    let mut __str_18: *const ::core::ffi::c_char =
        b"img {float: right; border: 0;}\n\0" as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_18, strlen(__str_18));
    let mut __str_19: *const ::core::ffi::c_char =
        b"hr {width: 934px; background-color: #ccc; border: 0; height: 1px;}\n\0" as *const u8
            as *const ::core::ffi::c_char;
    php_output_write(__str_19, strlen(__str_19));
    let mut __str_20: *const ::core::ffi::c_char = b":root {--php-dark-grey: #333; --php-dark-blue: #4F5B93; --php-medium-blue: #8892BF; --php-light-blue: #E2E4EF; --php-accent-purple: #793862}\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_20, strlen(__str_20));
    let mut __str_21: *const ::core::ffi::c_char = b"@media (prefers-color-scheme: dark) {\n  body {background: var(--php-dark-grey); color: var(--php-light-blue)}\n  .h td, td.e, th {border-color: #606A90}\n  td {border-color: #505153}\n  .e {background-color: #404A77}\n  .h {background-color: var(--php-dark-blue)}\n  .v {background-color: var(--php-dark-grey)}\n  hr {background-color: #505153}\n}\n\0"
        as *const u8 as *const ::core::ffi::c_char;
    php_output_write(__str_21, strlen(__str_21));
}
