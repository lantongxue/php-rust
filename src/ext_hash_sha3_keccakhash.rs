#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(raw_ref_op)]
extern "C" {
    fn KeccakWidth1600_SpongeInitialize(
        spongeInstance: *mut KeccakWidth1600_SpongeInstance,
        rate: ::core::ffi::c_uint,
        capacity: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn KeccakWidth1600_SpongeAbsorb(
        spongeInstance: *mut KeccakWidth1600_SpongeInstance,
        data: *const ::core::ffi::c_uchar,
        dataByteLen: size_t,
    ) -> ::core::ffi::c_int;
    fn KeccakWidth1600_SpongeAbsorbLastFewBits(
        spongeInstance: *mut KeccakWidth1600_SpongeInstance,
        delimitedData: ::core::ffi::c_uchar,
    ) -> ::core::ffi::c_int;
    fn KeccakWidth1600_SpongeSqueeze(
        spongeInstance: *mut KeccakWidth1600_SpongeInstance,
        data: *mut ::core::ffi::c_uchar,
        dataByteLen: size_t,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct KeccakWidth1600_SpongeInstanceStruct {
    pub state: [::core::ffi::c_uchar; 200],
    pub rate: ::core::ffi::c_uint,
    pub byteIOIndex: ::core::ffi::c_uint,
    pub squeezing: ::core::ffi::c_int,
}
pub type KeccakWidth1600_SpongeInstance = KeccakWidth1600_SpongeInstanceStruct;
pub type BitSequence = ::core::ffi::c_uchar;
pub type DataLength = size_t;
pub type HashReturn = ::core::ffi::c_uint;
pub const BAD_HASHLEN: HashReturn = 2;
pub const FAIL: HashReturn = 1;
pub const SUCCESS: HashReturn = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct Keccak_HashInstance {
    pub sponge: KeccakWidth1600_SpongeInstance,
    pub fixedOutputLength: ::core::ffi::c_uint,
    pub delimitedSuffix: ::core::ffi::c_uchar,
}
#[no_mangle]
pub unsafe extern "C" fn Keccak_HashInitialize(
    mut instance: *mut Keccak_HashInstance,
    mut rate: ::core::ffi::c_uint,
    mut capacity: ::core::ffi::c_uint,
    mut hashbitlen: ::core::ffi::c_uint,
    mut delimitedSuffix: ::core::ffi::c_uchar,
) -> HashReturn {
    let mut result: HashReturn = SUCCESS;
    if delimitedSuffix as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        return FAIL;
    }
    result =
        KeccakWidth1600_SpongeInitialize(&raw mut (*instance).sponge, rate, capacity) as HashReturn;
    if result as ::core::ffi::c_uint != SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint {
        return result;
    }
    (*instance).fixedOutputLength = hashbitlen;
    (*instance).delimitedSuffix = delimitedSuffix;
    return SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn Keccak_HashUpdate(
    mut instance: *mut Keccak_HashInstance,
    mut data: *const BitSequence,
    mut databitlen: DataLength,
) -> HashReturn {
    if databitlen.wrapping_rem(8 as DataLength) == 0 as DataLength {
        return KeccakWidth1600_SpongeAbsorb(
            &raw mut (*instance).sponge,
            data as *const ::core::ffi::c_uchar,
            (databitlen as size_t).wrapping_div(8 as size_t),
        ) as HashReturn;
    } else {
        let mut ret: HashReturn = KeccakWidth1600_SpongeAbsorb(
            &raw mut (*instance).sponge,
            data as *const ::core::ffi::c_uchar,
            (databitlen as size_t).wrapping_div(8 as size_t),
        ) as HashReturn;
        if ret as ::core::ffi::c_uint == SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint {
            let mut lastByte: ::core::ffi::c_uchar = *data
                .offset(databitlen.wrapping_div(8 as DataLength) as isize)
                as ::core::ffi::c_uchar;
            let mut delimitedLastBytes: ::core::ffi::c_ushort = (lastByte as ::core::ffi::c_ushort
                as ::core::ffi::c_int
                | ((*instance).delimitedSuffix as ::core::ffi::c_ushort as ::core::ffi::c_int)
                    << databitlen.wrapping_rem(8 as DataLength))
                as ::core::ffi::c_ushort;
            if delimitedLastBytes as ::core::ffi::c_int & 0xff00 as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
            {
                (*instance).delimitedSuffix = (delimitedLastBytes as ::core::ffi::c_int
                    & 0xff as ::core::ffi::c_int)
                    as ::core::ffi::c_uchar;
            } else {
                let mut oneByte: [::core::ffi::c_uchar; 1] = [0; 1];
                oneByte[0 as ::core::ffi::c_int as usize] =
                    (delimitedLastBytes as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar;
                ret = KeccakWidth1600_SpongeAbsorb(
                    &raw mut (*instance).sponge,
                    &raw mut oneByte as *mut ::core::ffi::c_uchar,
                    1 as size_t,
                ) as HashReturn;
                (*instance).delimitedSuffix =
                    (delimitedLastBytes as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
                        & 0xff as ::core::ffi::c_int) as ::core::ffi::c_uchar;
            }
        }
        return ret;
    };
}
#[no_mangle]
pub unsafe extern "C" fn Keccak_HashFinal(
    mut instance: *mut Keccak_HashInstance,
    mut hashval: *mut BitSequence,
) -> HashReturn {
    let mut ret: HashReturn = KeccakWidth1600_SpongeAbsorbLastFewBits(
        &raw mut (*instance).sponge,
        (*instance).delimitedSuffix,
    ) as HashReturn;
    if ret as ::core::ffi::c_uint == SUCCESS as ::core::ffi::c_int as ::core::ffi::c_uint {
        return KeccakWidth1600_SpongeSqueeze(
            &raw mut (*instance).sponge,
            hashval as *mut ::core::ffi::c_uchar,
            (*instance)
                .fixedOutputLength
                .wrapping_div(8 as ::core::ffi::c_uint) as size_t,
        ) as HashReturn;
    } else {
        return ret;
    };
}
#[no_mangle]
pub unsafe extern "C" fn Keccak_HashSqueeze(
    mut instance: *mut Keccak_HashInstance,
    mut data: *mut BitSequence,
    mut databitlen: DataLength,
) -> HashReturn {
    if databitlen.wrapping_rem(8 as DataLength) != 0 as DataLength {
        return FAIL;
    }
    return KeccakWidth1600_SpongeSqueeze(
        &raw mut (*instance).sponge,
        data as *mut ::core::ffi::c_uchar,
        (databitlen as size_t).wrapping_div(8 as size_t),
    ) as HashReturn;
}
