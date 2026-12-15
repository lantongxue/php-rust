pub type UriBool = ::core::ffi::c_int;
pub const URI_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn uriIsUnreserved(mut code: ::core::ffi::c_int) -> UriBool {
    match code {
        48 => {}
        45 => {}
        97 | 65 | 98 | 66 | 99 | 67 | 100 | 68 | 101 | 69 | 102 | 70 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 49 | 50 | 51 | 52 | 53 | 54 | 55
        | 56 | 57 | 46 | 95 | 126 => {}
        _ => return URI_FALSE,
    }
    return URI_TRUE;
}
