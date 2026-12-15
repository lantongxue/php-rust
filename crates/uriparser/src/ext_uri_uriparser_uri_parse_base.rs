#[no_mangle]
pub unsafe extern "C" fn uriWriteQuadToDoubleByte(
    mut hexDigits: *const ::core::ffi::c_uchar,
    mut digitCount: ::core::ffi::c_int,
    mut output: *mut ::core::ffi::c_uchar,
) {
    match digitCount {
        1 => {
            *output.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_uchar;
            *output.offset(1 as ::core::ffi::c_int as isize) = *hexDigits
                .offset(0 as ::core::ffi::c_int as isize);
        }
        2 => {
            *output.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_uchar;
            *output.offset(1 as ::core::ffi::c_int as isize) = (16 as ::core::ffi::c_int
                * *hexDigits.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                + *hexDigits.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        }
        3 => {
            *output.offset(0 as ::core::ffi::c_int as isize) = *hexDigits
                .offset(0 as ::core::ffi::c_int as isize);
            *output.offset(1 as ::core::ffi::c_int as isize) = (16 as ::core::ffi::c_int
                * *hexDigits.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                + *hexDigits.offset(2 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        }
        4 => {
            *output.offset(0 as ::core::ffi::c_int as isize) = (16 as ::core::ffi::c_int
                * *hexDigits.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                + *hexDigits.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int) as ::core::ffi::c_uchar;
            *output.offset(1 as ::core::ffi::c_int as isize) = (16 as ::core::ffi::c_int
                * *hexDigits.offset(2 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                + *hexDigits.offset(3 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn uriGetOctetValue(
    mut digits: *const ::core::ffi::c_uchar,
    mut digitCount: ::core::ffi::c_int,
) -> ::core::ffi::c_uchar {
    match digitCount {
        1 => return *digits.offset(0 as ::core::ffi::c_int as isize),
        2 => {
            return (10 as ::core::ffi::c_int
                * *digits.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                + *digits.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as ::core::ffi::c_uchar;
        }
        3 | _ => {
            return (100 as ::core::ffi::c_int
                * *digits.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                + 10 as ::core::ffi::c_int
                    * *digits.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                + *digits.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as ::core::ffi::c_uchar;
        }
    };
}
