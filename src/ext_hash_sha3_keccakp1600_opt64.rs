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
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type UINT8 = ::core::ffi::c_uchar;
pub type UINT64 = ::core::ffi::c_ulonglong;
static mut KeccakF1600RoundConstants: [UINT64; 24] = [
    0x1 as ::core::ffi::c_ulonglong,
    0x8082 as ::core::ffi::c_ulonglong,
    0x800000000000808a as ::core::ffi::c_ulonglong,
    0x8000000080008000 as ::core::ffi::c_ulonglong,
    0x808b as ::core::ffi::c_ulonglong,
    0x80000001 as ::core::ffi::c_ulonglong,
    0x8000000080008081 as ::core::ffi::c_ulonglong,
    0x8000000000008009 as ::core::ffi::c_ulonglong,
    0x8a as ::core::ffi::c_ulonglong,
    0x88 as ::core::ffi::c_ulonglong,
    0x80008009 as ::core::ffi::c_ulonglong,
    0x8000000a as ::core::ffi::c_ulonglong,
    0x8000808b as ::core::ffi::c_ulonglong,
    0x800000000000008b as ::core::ffi::c_ulonglong,
    0x8000000000008089 as ::core::ffi::c_ulonglong,
    0x8000000000008003 as ::core::ffi::c_ulonglong,
    0x8000000000008002 as ::core::ffi::c_ulonglong,
    0x8000000000000080 as ::core::ffi::c_ulonglong,
    0x800a as ::core::ffi::c_ulonglong,
    0x800000008000000a as ::core::ffi::c_ulonglong,
    0x8000000080008081 as ::core::ffi::c_ulonglong,
    0x8000000000008080 as ::core::ffi::c_ulonglong,
    0x80000001 as ::core::ffi::c_ulonglong,
    0x8000000080008008 as ::core::ffi::c_ulonglong,
];
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_Initialize(mut state: *mut ::core::ffi::c_void) {
    memset(state, 0 as ::core::ffi::c_int, 200 as size_t);
    *(state as *mut UINT64).offset(1 as ::core::ffi::c_int as isize) =
        !(0 as ::core::ffi::c_int as UINT64);
    *(state as *mut UINT64).offset(2 as ::core::ffi::c_int as isize) =
        !(0 as ::core::ffi::c_int as UINT64);
    *(state as *mut UINT64).offset(8 as ::core::ffi::c_int as isize) =
        !(0 as ::core::ffi::c_int as UINT64);
    *(state as *mut UINT64).offset(12 as ::core::ffi::c_int as isize) =
        !(0 as ::core::ffi::c_int as UINT64);
    *(state as *mut UINT64).offset(17 as ::core::ffi::c_int as isize) =
        !(0 as ::core::ffi::c_int as UINT64);
    *(state as *mut UINT64).offset(20 as ::core::ffi::c_int as isize) =
        !(0 as ::core::ffi::c_int as UINT64);
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_AddBytesInLane(
    mut state: *mut ::core::ffi::c_void,
    mut lanePosition: ::core::ffi::c_uint,
    mut data: *const ::core::ffi::c_uchar,
    mut offset: ::core::ffi::c_uint,
    mut length: ::core::ffi::c_uint,
) {
    let mut lane: UINT64 = 0;
    if length == 0 as ::core::ffi::c_uint {
        return;
    }
    if length == 1 as ::core::ffi::c_uint {
        lane = *data.offset(0 as ::core::ffi::c_int as isize) as UINT64;
    } else {
        lane = 0 as UINT64;
        memcpy(
            &raw mut lane as *mut ::core::ffi::c_void,
            data as *const ::core::ffi::c_void,
            length as size_t,
        );
    }
    lane <<= offset.wrapping_mul(8 as ::core::ffi::c_uint);
    *(state as *mut UINT64).offset(lanePosition as isize) ^= lane;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_AddLanes(
    mut state: *mut ::core::ffi::c_void,
    mut data: *const ::core::ffi::c_uchar,
    mut laneCount: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i.wrapping_add(8 as ::core::ffi::c_uint) <= laneCount {
        *(state as *mut UINT64).offset(i.wrapping_add(0 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(0 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(2 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(2 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(3 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(3 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(4 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(4 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(5 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(5 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(6 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(6 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(7 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(7 as ::core::ffi::c_uint) as isize);
        i = i.wrapping_add(8 as ::core::ffi::c_uint);
    }
    while i.wrapping_add(4 as ::core::ffi::c_uint) <= laneCount {
        *(state as *mut UINT64).offset(i.wrapping_add(0 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(0 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(2 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(2 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(3 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(3 as ::core::ffi::c_uint) as isize);
        i = i.wrapping_add(4 as ::core::ffi::c_uint);
    }
    while i.wrapping_add(2 as ::core::ffi::c_uint) <= laneCount {
        *(state as *mut UINT64).offset(i.wrapping_add(0 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(0 as ::core::ffi::c_uint) as isize);
        *(state as *mut UINT64).offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize);
        i = i.wrapping_add(2 as ::core::ffi::c_uint);
    }
    if i < laneCount {
        *(state as *mut UINT64).offset(i.wrapping_add(0 as ::core::ffi::c_uint) as isize) ^=
            *(data as *mut UINT64).offset(i.wrapping_add(0 as ::core::ffi::c_uint) as isize);
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_AddBytes(
    mut state: *mut ::core::ffi::c_void,
    mut data: *const ::core::ffi::c_uchar,
    mut offset: ::core::ffi::c_uint,
    mut length: ::core::ffi::c_uint,
) {
    if offset == 0 as ::core::ffi::c_uint {
        KeccakP1600_AddLanes(state, data, length.wrapping_div(8 as ::core::ffi::c_uint));
        KeccakP1600_AddBytesInLane(
            state,
            length.wrapping_div(8 as ::core::ffi::c_uint),
            data.offset(
                length
                    .wrapping_div(8 as ::core::ffi::c_uint)
                    .wrapping_mul(8 as ::core::ffi::c_uint) as isize,
            ),
            0 as ::core::ffi::c_uint,
            length.wrapping_rem(8 as ::core::ffi::c_uint),
        );
    } else {
        let mut _sizeLeft: ::core::ffi::c_uint = length;
        let mut _lanePosition: ::core::ffi::c_uint = offset.wrapping_div(8 as ::core::ffi::c_uint);
        let mut _offsetInLane: ::core::ffi::c_uint = offset.wrapping_rem(8 as ::core::ffi::c_uint);
        let mut _curData: *const ::core::ffi::c_uchar = data;
        while _sizeLeft > 0 as ::core::ffi::c_uint {
            let mut _bytesInLane: ::core::ffi::c_uint =
                (8 as ::core::ffi::c_uint).wrapping_sub(_offsetInLane);
            if _bytesInLane > _sizeLeft {
                _bytesInLane = _sizeLeft;
            }
            KeccakP1600_AddBytesInLane(state, _lanePosition, _curData, _offsetInLane, _bytesInLane);
            _sizeLeft = _sizeLeft.wrapping_sub(_bytesInLane);
            _lanePosition = _lanePosition.wrapping_add(1);
            _offsetInLane = 0 as ::core::ffi::c_uint;
            _curData = _curData.offset(_bytesInLane as isize);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_OverwriteBytesInLane(
    mut state: *mut ::core::ffi::c_void,
    mut lanePosition: ::core::ffi::c_uint,
    mut data: *const ::core::ffi::c_uchar,
    mut offset: ::core::ffi::c_uint,
    mut length: ::core::ffi::c_uint,
) {
    if lanePosition == 1 as ::core::ffi::c_uint
        || lanePosition == 2 as ::core::ffi::c_uint
        || lanePosition == 8 as ::core::ffi::c_uint
        || lanePosition == 12 as ::core::ffi::c_uint
        || lanePosition == 17 as ::core::ffi::c_uint
        || lanePosition == 20 as ::core::ffi::c_uint
    {
        let mut i: ::core::ffi::c_uint = 0;
        i = 0 as ::core::ffi::c_uint;
        while i < length {
            *(state as *mut ::core::ffi::c_uchar).offset(
                lanePosition
                    .wrapping_mul(8 as ::core::ffi::c_uint)
                    .wrapping_add(offset)
                    .wrapping_add(i) as isize,
            ) = !(*data.offset(i as isize) as ::core::ffi::c_int) as ::core::ffi::c_uchar;
            i = i.wrapping_add(1);
        }
    } else {
        memcpy(
            (state as *mut ::core::ffi::c_uchar)
                .offset(lanePosition.wrapping_mul(8 as ::core::ffi::c_uint) as isize)
                .offset(offset as isize) as *mut ::core::ffi::c_void,
            data as *const ::core::ffi::c_void,
            length as size_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_OverwriteLanes(
    mut state: *mut ::core::ffi::c_void,
    mut data: *const ::core::ffi::c_uchar,
    mut laneCount: ::core::ffi::c_uint,
) {
    let mut lanePosition: ::core::ffi::c_uint = 0;
    lanePosition = 0 as ::core::ffi::c_uint;
    while lanePosition < laneCount {
        if lanePosition == 1 as ::core::ffi::c_uint
            || lanePosition == 2 as ::core::ffi::c_uint
            || lanePosition == 8 as ::core::ffi::c_uint
            || lanePosition == 12 as ::core::ffi::c_uint
            || lanePosition == 17 as ::core::ffi::c_uint
            || lanePosition == 20 as ::core::ffi::c_uint
        {
            *(state as *mut UINT64).offset(lanePosition as isize) =
                !*(data as *const UINT64).offset(lanePosition as isize);
        } else {
            *(state as *mut UINT64).offset(lanePosition as isize) =
                *(data as *const UINT64).offset(lanePosition as isize);
        }
        lanePosition = lanePosition.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_OverwriteBytes(
    mut state: *mut ::core::ffi::c_void,
    mut data: *const ::core::ffi::c_uchar,
    mut offset: ::core::ffi::c_uint,
    mut length: ::core::ffi::c_uint,
) {
    if offset == 0 as ::core::ffi::c_uint {
        KeccakP1600_OverwriteLanes(state, data, length.wrapping_div(8 as ::core::ffi::c_uint));
        KeccakP1600_OverwriteBytesInLane(
            state,
            length.wrapping_div(8 as ::core::ffi::c_uint),
            data.offset(
                length
                    .wrapping_div(8 as ::core::ffi::c_uint)
                    .wrapping_mul(8 as ::core::ffi::c_uint) as isize,
            ),
            0 as ::core::ffi::c_uint,
            length.wrapping_rem(8 as ::core::ffi::c_uint),
        );
    } else {
        let mut _sizeLeft: ::core::ffi::c_uint = length;
        let mut _lanePosition: ::core::ffi::c_uint = offset.wrapping_div(8 as ::core::ffi::c_uint);
        let mut _offsetInLane: ::core::ffi::c_uint = offset.wrapping_rem(8 as ::core::ffi::c_uint);
        let mut _curData: *const ::core::ffi::c_uchar = data;
        while _sizeLeft > 0 as ::core::ffi::c_uint {
            let mut _bytesInLane: ::core::ffi::c_uint =
                (8 as ::core::ffi::c_uint).wrapping_sub(_offsetInLane);
            if _bytesInLane > _sizeLeft {
                _bytesInLane = _sizeLeft;
            }
            KeccakP1600_OverwriteBytesInLane(
                state,
                _lanePosition,
                _curData,
                _offsetInLane,
                _bytesInLane,
            );
            _sizeLeft = _sizeLeft.wrapping_sub(_bytesInLane);
            _lanePosition = _lanePosition.wrapping_add(1);
            _offsetInLane = 0 as ::core::ffi::c_uint;
            _curData = _curData.offset(_bytesInLane as isize);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_OverwriteWithZeroes(
    mut state: *mut ::core::ffi::c_void,
    mut byteCount: ::core::ffi::c_uint,
) {
    let mut lanePosition: ::core::ffi::c_uint = 0;
    lanePosition = 0 as ::core::ffi::c_uint;
    while lanePosition < byteCount.wrapping_div(8 as ::core::ffi::c_uint) {
        if lanePosition == 1 as ::core::ffi::c_uint
            || lanePosition == 2 as ::core::ffi::c_uint
            || lanePosition == 8 as ::core::ffi::c_uint
            || lanePosition == 12 as ::core::ffi::c_uint
            || lanePosition == 17 as ::core::ffi::c_uint
            || lanePosition == 20 as ::core::ffi::c_uint
        {
            *(state as *mut UINT64).offset(lanePosition as isize) =
                !(0 as ::core::ffi::c_int) as UINT64;
        } else {
            *(state as *mut UINT64).offset(lanePosition as isize) = 0 as UINT64;
        }
        lanePosition = lanePosition.wrapping_add(1);
    }
    if byteCount.wrapping_rem(8 as ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint {
        lanePosition = byteCount.wrapping_div(8 as ::core::ffi::c_uint);
        if lanePosition == 1 as ::core::ffi::c_uint
            || lanePosition == 2 as ::core::ffi::c_uint
            || lanePosition == 8 as ::core::ffi::c_uint
            || lanePosition == 12 as ::core::ffi::c_uint
            || lanePosition == 17 as ::core::ffi::c_uint
            || lanePosition == 20 as ::core::ffi::c_uint
        {
            memset(
                (state as *mut ::core::ffi::c_uchar)
                    .offset(lanePosition.wrapping_mul(8 as ::core::ffi::c_uint) as isize)
                    as *mut ::core::ffi::c_void,
                0xff as ::core::ffi::c_int,
                byteCount.wrapping_rem(8 as ::core::ffi::c_uint) as size_t,
            );
        } else {
            memset(
                (state as *mut ::core::ffi::c_uchar)
                    .offset(lanePosition.wrapping_mul(8 as ::core::ffi::c_uint) as isize)
                    as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                byteCount.wrapping_rem(8 as ::core::ffi::c_uint) as size_t,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_Permute_Nrounds(
    state: *mut ::core::ffi::c_void,
    rounds: ::core::ffi::c_uint,
) {
    // Keccak-p[1600] defines at most 24 rounds.
    if rounds > 24 {
        return;
    }
    // Callers supply 200 initialized bytes in PHP's lane representation.
    let lane_state = state.cast::<[u64; 25]>();
    let mut lanes = unsafe { lane_state.read_unaligned() };
    if php_hash_algorithms::keccak::permute_n_complemented(&mut lanes, rounds as usize) {
        unsafe { lane_state.write_unaligned(lanes) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_Permute_24rounds(state: *mut ::core::ffi::c_void) {
    // The callers provide 200 initialized bytes in the PHP lane representation.
    let lane_state = state.cast::<[u64; 25]>();
    let mut lanes = unsafe { lane_state.read_unaligned() };
    php_hash_algorithms::keccak::permute_complemented(&mut lanes);
    unsafe { lane_state.write_unaligned(lanes); }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_Permute_12rounds(state: *mut ::core::ffi::c_void) {
    // Use the same checked adapter and the final twelve round constants.
    unsafe { KeccakP1600_Permute_Nrounds(state, 12) };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractBytesInLane(
    mut state: *const ::core::ffi::c_void,
    mut lanePosition: ::core::ffi::c_uint,
    mut data: *mut ::core::ffi::c_uchar,
    mut offset: ::core::ffi::c_uint,
    mut length: ::core::ffi::c_uint,
) {
    let mut lane: UINT64 = *(state as *mut UINT64).offset(lanePosition as isize);
    if lanePosition == 1 as ::core::ffi::c_uint
        || lanePosition == 2 as ::core::ffi::c_uint
        || lanePosition == 8 as ::core::ffi::c_uint
        || lanePosition == 12 as ::core::ffi::c_uint
        || lanePosition == 17 as ::core::ffi::c_uint
        || lanePosition == 20 as ::core::ffi::c_uint
    {
        lane = !lane;
    }
    let mut lane1: [UINT64; 1] = [0; 1];
    lane1[0 as ::core::ffi::c_int as usize] = lane;
    memcpy(
        data as *mut ::core::ffi::c_void,
        (&raw mut lane1 as *mut UINT64 as *mut UINT8).offset(offset as isize)
            as *const ::core::ffi::c_void,
        length as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractLanes(
    mut state: *const ::core::ffi::c_void,
    mut data: *mut ::core::ffi::c_uchar,
    mut laneCount: ::core::ffi::c_uint,
) {
    memcpy(
        data as *mut ::core::ffi::c_void,
        state,
        laneCount.wrapping_mul(8 as ::core::ffi::c_uint) as size_t,
    );
    if laneCount > 1 as ::core::ffi::c_uint {
        *(data as *mut UINT64).offset(1 as ::core::ffi::c_int as isize) =
            !*(data as *mut UINT64).offset(1 as ::core::ffi::c_int as isize);
        if laneCount > 2 as ::core::ffi::c_uint {
            *(data as *mut UINT64).offset(2 as ::core::ffi::c_int as isize) =
                !*(data as *mut UINT64).offset(2 as ::core::ffi::c_int as isize);
            if laneCount > 8 as ::core::ffi::c_uint {
                *(data as *mut UINT64).offset(8 as ::core::ffi::c_int as isize) =
                    !*(data as *mut UINT64).offset(8 as ::core::ffi::c_int as isize);
                if laneCount > 12 as ::core::ffi::c_uint {
                    *(data as *mut UINT64).offset(12 as ::core::ffi::c_int as isize) =
                        !*(data as *mut UINT64).offset(12 as ::core::ffi::c_int as isize);
                    if laneCount > 17 as ::core::ffi::c_uint {
                        *(data as *mut UINT64).offset(17 as ::core::ffi::c_int as isize) =
                            !*(data as *mut UINT64).offset(17 as ::core::ffi::c_int as isize);
                        if laneCount > 20 as ::core::ffi::c_uint {
                            *(data as *mut UINT64).offset(20 as ::core::ffi::c_int as isize) =
                                !*(data as *mut UINT64).offset(20 as ::core::ffi::c_int as isize);
                        }
                    }
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractBytes(
    mut state: *const ::core::ffi::c_void,
    mut data: *mut ::core::ffi::c_uchar,
    mut offset: ::core::ffi::c_uint,
    mut length: ::core::ffi::c_uint,
) {
    if offset == 0 as ::core::ffi::c_uint {
        KeccakP1600_ExtractLanes(state, data, length.wrapping_div(8 as ::core::ffi::c_uint));
        KeccakP1600_ExtractBytesInLane(
            state,
            length.wrapping_div(8 as ::core::ffi::c_uint),
            data.offset(
                length
                    .wrapping_div(8 as ::core::ffi::c_uint)
                    .wrapping_mul(8 as ::core::ffi::c_uint) as isize,
            ),
            0 as ::core::ffi::c_uint,
            length.wrapping_rem(8 as ::core::ffi::c_uint),
        );
    } else {
        let mut _sizeLeft: ::core::ffi::c_uint = length;
        let mut _lanePosition: ::core::ffi::c_uint = offset.wrapping_div(8 as ::core::ffi::c_uint);
        let mut _offsetInLane: ::core::ffi::c_uint = offset.wrapping_rem(8 as ::core::ffi::c_uint);
        let mut _curData: *mut ::core::ffi::c_uchar = data;
        while _sizeLeft > 0 as ::core::ffi::c_uint {
            let mut _bytesInLane: ::core::ffi::c_uint =
                (8 as ::core::ffi::c_uint).wrapping_sub(_offsetInLane);
            if _bytesInLane > _sizeLeft {
                _bytesInLane = _sizeLeft;
            }
            KeccakP1600_ExtractBytesInLane(
                state,
                _lanePosition,
                _curData,
                _offsetInLane,
                _bytesInLane,
            );
            _sizeLeft = _sizeLeft.wrapping_sub(_bytesInLane);
            _lanePosition = _lanePosition.wrapping_add(1);
            _offsetInLane = 0 as ::core::ffi::c_uint;
            _curData = _curData.offset(_bytesInLane as isize);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractAndAddBytesInLane(
    mut state: *const ::core::ffi::c_void,
    mut lanePosition: ::core::ffi::c_uint,
    mut input: *const ::core::ffi::c_uchar,
    mut output: *mut ::core::ffi::c_uchar,
    mut offset: ::core::ffi::c_uint,
    mut length: ::core::ffi::c_uint,
) {
    let mut lane: UINT64 = *(state as *mut UINT64).offset(lanePosition as isize);
    if lanePosition == 1 as ::core::ffi::c_uint
        || lanePosition == 2 as ::core::ffi::c_uint
        || lanePosition == 8 as ::core::ffi::c_uint
        || lanePosition == 12 as ::core::ffi::c_uint
        || lanePosition == 17 as ::core::ffi::c_uint
        || lanePosition == 20 as ::core::ffi::c_uint
    {
        lane = !lane;
    }
    let mut i: ::core::ffi::c_uint = 0;
    let mut lane1: [UINT64; 1] = [0; 1];
    lane1[0 as ::core::ffi::c_int as usize] = lane;
    i = 0 as ::core::ffi::c_uint;
    while i < length {
        *output.offset(i as isize) = (*input.offset(i as isize) as ::core::ffi::c_int
            ^ *(&raw mut lane1 as *mut UINT64 as *mut UINT8).offset(offset.wrapping_add(i) as isize)
                as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractAndAddLanes(
    mut state: *const ::core::ffi::c_void,
    mut input: *const ::core::ffi::c_uchar,
    mut output: *mut ::core::ffi::c_uchar,
    mut laneCount: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < laneCount {
        *(output as *mut UINT64).offset(i as isize) = *(input as *mut UINT64).offset(i as isize)
            ^ *(state as *const UINT64).offset(i as isize);
        i = i.wrapping_add(1);
    }
    if laneCount > 1 as ::core::ffi::c_uint {
        *(output as *mut UINT64).offset(1 as ::core::ffi::c_int as isize) =
            !*(output as *mut UINT64).offset(1 as ::core::ffi::c_int as isize);
        if laneCount > 2 as ::core::ffi::c_uint {
            *(output as *mut UINT64).offset(2 as ::core::ffi::c_int as isize) =
                !*(output as *mut UINT64).offset(2 as ::core::ffi::c_int as isize);
            if laneCount > 8 as ::core::ffi::c_uint {
                *(output as *mut UINT64).offset(8 as ::core::ffi::c_int as isize) =
                    !*(output as *mut UINT64).offset(8 as ::core::ffi::c_int as isize);
                if laneCount > 12 as ::core::ffi::c_uint {
                    *(output as *mut UINT64).offset(12 as ::core::ffi::c_int as isize) =
                        !*(output as *mut UINT64).offset(12 as ::core::ffi::c_int as isize);
                    if laneCount > 17 as ::core::ffi::c_uint {
                        *(output as *mut UINT64).offset(17 as ::core::ffi::c_int as isize) =
                            !*(output as *mut UINT64).offset(17 as ::core::ffi::c_int as isize);
                        if laneCount > 20 as ::core::ffi::c_uint {
                            *(output as *mut UINT64).offset(20 as ::core::ffi::c_int as isize) =
                                !*(output as *mut UINT64).offset(20 as ::core::ffi::c_int as isize);
                        }
                    }
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractAndAddBytes(
    mut state: *const ::core::ffi::c_void,
    mut input: *const ::core::ffi::c_uchar,
    mut output: *mut ::core::ffi::c_uchar,
    mut offset: ::core::ffi::c_uint,
    mut length: ::core::ffi::c_uint,
) {
    if offset == 0 as ::core::ffi::c_uint {
        KeccakP1600_ExtractAndAddLanes(
            state,
            input,
            output,
            length.wrapping_div(8 as ::core::ffi::c_uint),
        );
        KeccakP1600_ExtractAndAddBytesInLane(
            state,
            length.wrapping_div(8 as ::core::ffi::c_uint),
            input.offset(
                length
                    .wrapping_div(8 as ::core::ffi::c_uint)
                    .wrapping_mul(8 as ::core::ffi::c_uint) as isize,
            ),
            output.offset(
                length
                    .wrapping_div(8 as ::core::ffi::c_uint)
                    .wrapping_mul(8 as ::core::ffi::c_uint) as isize,
            ),
            0 as ::core::ffi::c_uint,
            length.wrapping_rem(8 as ::core::ffi::c_uint),
        );
    } else {
        let mut _sizeLeft: ::core::ffi::c_uint = length;
        let mut _lanePosition: ::core::ffi::c_uint = offset.wrapping_div(8 as ::core::ffi::c_uint);
        let mut _offsetInLane: ::core::ffi::c_uint = offset.wrapping_rem(8 as ::core::ffi::c_uint);
        let mut _curInput: *const ::core::ffi::c_uchar = input;
        let mut _curOutput: *mut ::core::ffi::c_uchar = output;
        while _sizeLeft > 0 as ::core::ffi::c_uint {
            let mut _bytesInLane: ::core::ffi::c_uint =
                (8 as ::core::ffi::c_uint).wrapping_sub(_offsetInLane);
            if _bytesInLane > _sizeLeft {
                _bytesInLane = _sizeLeft;
            }
            KeccakP1600_ExtractAndAddBytesInLane(
                state,
                _lanePosition,
                _curInput,
                _curOutput,
                _offsetInLane,
                _bytesInLane,
            );
            _sizeLeft = _sizeLeft.wrapping_sub(_bytesInLane);
            _lanePosition = _lanePosition.wrapping_add(1);
            _offsetInLane = 0 as ::core::ffi::c_uint;
            _curInput = _curInput.offset(_bytesInLane as isize);
            _curOutput = _curOutput.offset(_bytesInLane as isize);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakF1600_FastLoop_Absorb(
    state: *mut ::core::ffi::c_void,
    lane_count: ::core::ffi::c_uint,
    data: *const ::core::ffi::c_uchar,
    data_len: size_t,
) -> size_t {
    let lane_count = lane_count as usize;
    if !(1..=25).contains(&lane_count) || data_len < lane_count * 8
        || data_len > isize::MAX as usize || data.is_null()
    {
        return 0;
    }
    // Keep the complemented state layout and borrow only the caller's input.
    let lane_state = state.cast::<[u64; 25]>();
    let mut lanes = unsafe { lane_state.read_unaligned() };
    let input = unsafe { ::core::slice::from_raw_parts(data, data_len) };
    let consumed = php_hash_algorithms::keccak::absorb_complemented(&mut lanes, lane_count, input);
    unsafe { lane_state.write_unaligned(lanes); }
    consumed
}
