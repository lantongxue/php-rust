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
    mut state: *mut ::core::ffi::c_void,
    mut nr: ::core::ffi::c_uint,
) {
    let mut Aba: UINT64 = 0;
    let mut Abe: UINT64 = 0;
    let mut Abi: UINT64 = 0;
    let mut Abo: UINT64 = 0;
    let mut Abu: UINT64 = 0;
    let mut Aga: UINT64 = 0;
    let mut Age: UINT64 = 0;
    let mut Agi: UINT64 = 0;
    let mut Ago: UINT64 = 0;
    let mut Agu: UINT64 = 0;
    let mut Aka: UINT64 = 0;
    let mut Ake: UINT64 = 0;
    let mut Aki: UINT64 = 0;
    let mut Ako: UINT64 = 0;
    let mut Aku: UINT64 = 0;
    let mut Ama: UINT64 = 0;
    let mut Ame: UINT64 = 0;
    let mut Ami: UINT64 = 0;
    let mut Amo: UINT64 = 0;
    let mut Amu: UINT64 = 0;
    let mut Asa: UINT64 = 0;
    let mut Ase: UINT64 = 0;
    let mut Asi: UINT64 = 0;
    let mut Aso: UINT64 = 0;
    let mut Asu: UINT64 = 0;
    let mut Bba: UINT64 = 0;
    let mut Bbe: UINT64 = 0;
    let mut Bbi: UINT64 = 0;
    let mut Bbo: UINT64 = 0;
    let mut Bbu: UINT64 = 0;
    let mut Bga: UINT64 = 0;
    let mut Bge: UINT64 = 0;
    let mut Bgi: UINT64 = 0;
    let mut Bgo: UINT64 = 0;
    let mut Bgu: UINT64 = 0;
    let mut Bka: UINT64 = 0;
    let mut Bke: UINT64 = 0;
    let mut Bki: UINT64 = 0;
    let mut Bko: UINT64 = 0;
    let mut Bku: UINT64 = 0;
    let mut Bma: UINT64 = 0;
    let mut Bme: UINT64 = 0;
    let mut Bmi: UINT64 = 0;
    let mut Bmo: UINT64 = 0;
    let mut Bmu: UINT64 = 0;
    let mut Bsa: UINT64 = 0;
    let mut Bse: UINT64 = 0;
    let mut Bsi: UINT64 = 0;
    let mut Bso: UINT64 = 0;
    let mut Bsu: UINT64 = 0;
    let mut Ca: UINT64 = 0;
    let mut Ce: UINT64 = 0;
    let mut Ci: UINT64 = 0;
    let mut Co: UINT64 = 0;
    let mut Cu: UINT64 = 0;
    let mut Da: UINT64 = 0;
    let mut De: UINT64 = 0;
    let mut Di: UINT64 = 0;
    let mut Do: UINT64 = 0;
    let mut Du: UINT64 = 0;
    let mut Eba: UINT64 = 0;
    let mut Ebe: UINT64 = 0;
    let mut Ebi: UINT64 = 0;
    let mut Ebo: UINT64 = 0;
    let mut Ebu: UINT64 = 0;
    let mut Ega: UINT64 = 0;
    let mut Ege: UINT64 = 0;
    let mut Egi: UINT64 = 0;
    let mut Ego: UINT64 = 0;
    let mut Egu: UINT64 = 0;
    let mut Eka: UINT64 = 0;
    let mut Eke: UINT64 = 0;
    let mut Eki: UINT64 = 0;
    let mut Eko: UINT64 = 0;
    let mut Eku: UINT64 = 0;
    let mut Ema: UINT64 = 0;
    let mut Eme: UINT64 = 0;
    let mut Emi: UINT64 = 0;
    let mut Emo: UINT64 = 0;
    let mut Emu: UINT64 = 0;
    let mut Esa: UINT64 = 0;
    let mut Ese: UINT64 = 0;
    let mut Esi: UINT64 = 0;
    let mut Eso: UINT64 = 0;
    let mut Esu: UINT64 = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut stateAsLanes: *mut UINT64 = state as *mut UINT64;
    Aba = *stateAsLanes.offset(0 as ::core::ffi::c_int as isize);
    Abe = *stateAsLanes.offset(1 as ::core::ffi::c_int as isize);
    Abi = *stateAsLanes.offset(2 as ::core::ffi::c_int as isize);
    Abo = *stateAsLanes.offset(3 as ::core::ffi::c_int as isize);
    Abu = *stateAsLanes.offset(4 as ::core::ffi::c_int as isize);
    Aga = *stateAsLanes.offset(5 as ::core::ffi::c_int as isize);
    Age = *stateAsLanes.offset(6 as ::core::ffi::c_int as isize);
    Agi = *stateAsLanes.offset(7 as ::core::ffi::c_int as isize);
    Ago = *stateAsLanes.offset(8 as ::core::ffi::c_int as isize);
    Agu = *stateAsLanes.offset(9 as ::core::ffi::c_int as isize);
    Aka = *stateAsLanes.offset(10 as ::core::ffi::c_int as isize);
    Ake = *stateAsLanes.offset(11 as ::core::ffi::c_int as isize);
    Aki = *stateAsLanes.offset(12 as ::core::ffi::c_int as isize);
    Ako = *stateAsLanes.offset(13 as ::core::ffi::c_int as isize);
    Aku = *stateAsLanes.offset(14 as ::core::ffi::c_int as isize);
    Ama = *stateAsLanes.offset(15 as ::core::ffi::c_int as isize);
    Ame = *stateAsLanes.offset(16 as ::core::ffi::c_int as isize);
    Ami = *stateAsLanes.offset(17 as ::core::ffi::c_int as isize);
    Amo = *stateAsLanes.offset(18 as ::core::ffi::c_int as isize);
    Amu = *stateAsLanes.offset(19 as ::core::ffi::c_int as isize);
    Asa = *stateAsLanes.offset(20 as ::core::ffi::c_int as isize);
    Ase = *stateAsLanes.offset(21 as ::core::ffi::c_int as isize);
    Asi = *stateAsLanes.offset(22 as ::core::ffi::c_int as isize);
    Aso = *stateAsLanes.offset(23 as ::core::ffi::c_int as isize);
    Asu = *stateAsLanes.offset(24 as ::core::ffi::c_int as isize);
    Ca = Aba ^ Aga ^ Aka ^ Ama ^ Asa;
    Ce = Abe ^ Age ^ Ake ^ Ame ^ Ase;
    Ci = Abi ^ Agi ^ Aki ^ Ami ^ Asi;
    Co = Abo ^ Ago ^ Ako ^ Amo ^ Aso;
    Cu = Abu ^ Agu ^ Aku ^ Amu ^ Asu;
    i = (24 as ::core::ffi::c_uint).wrapping_sub(nr);
    if i & 1 as ::core::ffi::c_uint != 0 as ::core::ffi::c_uint {
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[i as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Aba = Eba;
        Abe = Ebe;
        Abi = Ebi;
        Abo = Ebo;
        Abu = Ebu;
        Aga = Ega;
        Age = Ege;
        Agi = Egi;
        Ago = Ego;
        Agu = Egu;
        Aka = Eka;
        Ake = Eke;
        Aki = Eki;
        Ako = Eko;
        Aku = Eku;
        Ama = Ema;
        Ame = Eme;
        Ami = Emi;
        Amo = Emo;
        Amu = Emu;
        Asa = Esa;
        Ase = Ese;
        Asi = Esi;
        Aso = Eso;
        Asu = Esu;
        i = i.wrapping_add(1);
    }
    while i < 24 as ::core::ffi::c_uint {
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[i as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[i.wrapping_add(1 as ::core::ffi::c_uint) as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        i = i.wrapping_add(2 as ::core::ffi::c_uint);
    }
    *stateAsLanes.offset(0 as ::core::ffi::c_int as isize) = Aba;
    *stateAsLanes.offset(1 as ::core::ffi::c_int as isize) = Abe;
    *stateAsLanes.offset(2 as ::core::ffi::c_int as isize) = Abi;
    *stateAsLanes.offset(3 as ::core::ffi::c_int as isize) = Abo;
    *stateAsLanes.offset(4 as ::core::ffi::c_int as isize) = Abu;
    *stateAsLanes.offset(5 as ::core::ffi::c_int as isize) = Aga;
    *stateAsLanes.offset(6 as ::core::ffi::c_int as isize) = Age;
    *stateAsLanes.offset(7 as ::core::ffi::c_int as isize) = Agi;
    *stateAsLanes.offset(8 as ::core::ffi::c_int as isize) = Ago;
    *stateAsLanes.offset(9 as ::core::ffi::c_int as isize) = Agu;
    *stateAsLanes.offset(10 as ::core::ffi::c_int as isize) = Aka;
    *stateAsLanes.offset(11 as ::core::ffi::c_int as isize) = Ake;
    *stateAsLanes.offset(12 as ::core::ffi::c_int as isize) = Aki;
    *stateAsLanes.offset(13 as ::core::ffi::c_int as isize) = Ako;
    *stateAsLanes.offset(14 as ::core::ffi::c_int as isize) = Aku;
    *stateAsLanes.offset(15 as ::core::ffi::c_int as isize) = Ama;
    *stateAsLanes.offset(16 as ::core::ffi::c_int as isize) = Ame;
    *stateAsLanes.offset(17 as ::core::ffi::c_int as isize) = Ami;
    *stateAsLanes.offset(18 as ::core::ffi::c_int as isize) = Amo;
    *stateAsLanes.offset(19 as ::core::ffi::c_int as isize) = Amu;
    *stateAsLanes.offset(20 as ::core::ffi::c_int as isize) = Asa;
    *stateAsLanes.offset(21 as ::core::ffi::c_int as isize) = Ase;
    *stateAsLanes.offset(22 as ::core::ffi::c_int as isize) = Asi;
    *stateAsLanes.offset(23 as ::core::ffi::c_int as isize) = Aso;
    *stateAsLanes.offset(24 as ::core::ffi::c_int as isize) = Asu;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_Permute_24rounds(mut state: *mut ::core::ffi::c_void) {
    let mut Aba: UINT64 = 0;
    let mut Abe: UINT64 = 0;
    let mut Abi: UINT64 = 0;
    let mut Abo: UINT64 = 0;
    let mut Abu: UINT64 = 0;
    let mut Aga: UINT64 = 0;
    let mut Age: UINT64 = 0;
    let mut Agi: UINT64 = 0;
    let mut Ago: UINT64 = 0;
    let mut Agu: UINT64 = 0;
    let mut Aka: UINT64 = 0;
    let mut Ake: UINT64 = 0;
    let mut Aki: UINT64 = 0;
    let mut Ako: UINT64 = 0;
    let mut Aku: UINT64 = 0;
    let mut Ama: UINT64 = 0;
    let mut Ame: UINT64 = 0;
    let mut Ami: UINT64 = 0;
    let mut Amo: UINT64 = 0;
    let mut Amu: UINT64 = 0;
    let mut Asa: UINT64 = 0;
    let mut Ase: UINT64 = 0;
    let mut Asi: UINT64 = 0;
    let mut Aso: UINT64 = 0;
    let mut Asu: UINT64 = 0;
    let mut Bba: UINT64 = 0;
    let mut Bbe: UINT64 = 0;
    let mut Bbi: UINT64 = 0;
    let mut Bbo: UINT64 = 0;
    let mut Bbu: UINT64 = 0;
    let mut Bga: UINT64 = 0;
    let mut Bge: UINT64 = 0;
    let mut Bgi: UINT64 = 0;
    let mut Bgo: UINT64 = 0;
    let mut Bgu: UINT64 = 0;
    let mut Bka: UINT64 = 0;
    let mut Bke: UINT64 = 0;
    let mut Bki: UINT64 = 0;
    let mut Bko: UINT64 = 0;
    let mut Bku: UINT64 = 0;
    let mut Bma: UINT64 = 0;
    let mut Bme: UINT64 = 0;
    let mut Bmi: UINT64 = 0;
    let mut Bmo: UINT64 = 0;
    let mut Bmu: UINT64 = 0;
    let mut Bsa: UINT64 = 0;
    let mut Bse: UINT64 = 0;
    let mut Bsi: UINT64 = 0;
    let mut Bso: UINT64 = 0;
    let mut Bsu: UINT64 = 0;
    let mut Ca: UINT64 = 0;
    let mut Ce: UINT64 = 0;
    let mut Ci: UINT64 = 0;
    let mut Co: UINT64 = 0;
    let mut Cu: UINT64 = 0;
    let mut Da: UINT64 = 0;
    let mut De: UINT64 = 0;
    let mut Di: UINT64 = 0;
    let mut Do: UINT64 = 0;
    let mut Du: UINT64 = 0;
    let mut Eba: UINT64 = 0;
    let mut Ebe: UINT64 = 0;
    let mut Ebi: UINT64 = 0;
    let mut Ebo: UINT64 = 0;
    let mut Ebu: UINT64 = 0;
    let mut Ega: UINT64 = 0;
    let mut Ege: UINT64 = 0;
    let mut Egi: UINT64 = 0;
    let mut Ego: UINT64 = 0;
    let mut Egu: UINT64 = 0;
    let mut Eka: UINT64 = 0;
    let mut Eke: UINT64 = 0;
    let mut Eki: UINT64 = 0;
    let mut Eko: UINT64 = 0;
    let mut Eku: UINT64 = 0;
    let mut Ema: UINT64 = 0;
    let mut Eme: UINT64 = 0;
    let mut Emi: UINT64 = 0;
    let mut Emo: UINT64 = 0;
    let mut Emu: UINT64 = 0;
    let mut Esa: UINT64 = 0;
    let mut Ese: UINT64 = 0;
    let mut Esi: UINT64 = 0;
    let mut Eso: UINT64 = 0;
    let mut Esu: UINT64 = 0;
    let mut stateAsLanes: *mut UINT64 = state as *mut UINT64;
    Aba = *stateAsLanes.offset(0 as ::core::ffi::c_int as isize);
    Abe = *stateAsLanes.offset(1 as ::core::ffi::c_int as isize);
    Abi = *stateAsLanes.offset(2 as ::core::ffi::c_int as isize);
    Abo = *stateAsLanes.offset(3 as ::core::ffi::c_int as isize);
    Abu = *stateAsLanes.offset(4 as ::core::ffi::c_int as isize);
    Aga = *stateAsLanes.offset(5 as ::core::ffi::c_int as isize);
    Age = *stateAsLanes.offset(6 as ::core::ffi::c_int as isize);
    Agi = *stateAsLanes.offset(7 as ::core::ffi::c_int as isize);
    Ago = *stateAsLanes.offset(8 as ::core::ffi::c_int as isize);
    Agu = *stateAsLanes.offset(9 as ::core::ffi::c_int as isize);
    Aka = *stateAsLanes.offset(10 as ::core::ffi::c_int as isize);
    Ake = *stateAsLanes.offset(11 as ::core::ffi::c_int as isize);
    Aki = *stateAsLanes.offset(12 as ::core::ffi::c_int as isize);
    Ako = *stateAsLanes.offset(13 as ::core::ffi::c_int as isize);
    Aku = *stateAsLanes.offset(14 as ::core::ffi::c_int as isize);
    Ama = *stateAsLanes.offset(15 as ::core::ffi::c_int as isize);
    Ame = *stateAsLanes.offset(16 as ::core::ffi::c_int as isize);
    Ami = *stateAsLanes.offset(17 as ::core::ffi::c_int as isize);
    Amo = *stateAsLanes.offset(18 as ::core::ffi::c_int as isize);
    Amu = *stateAsLanes.offset(19 as ::core::ffi::c_int as isize);
    Asa = *stateAsLanes.offset(20 as ::core::ffi::c_int as isize);
    Ase = *stateAsLanes.offset(21 as ::core::ffi::c_int as isize);
    Asi = *stateAsLanes.offset(22 as ::core::ffi::c_int as isize);
    Aso = *stateAsLanes.offset(23 as ::core::ffi::c_int as isize);
    Asu = *stateAsLanes.offset(24 as ::core::ffi::c_int as isize);
    Ca = Aba ^ Aga ^ Aka ^ Ama ^ Asa;
    Ce = Abe ^ Age ^ Ake ^ Ame ^ Ase;
    Ci = Abi ^ Agi ^ Aki ^ Ami ^ Asi;
    Co = Abo ^ Ago ^ Ako ^ Amo ^ Aso;
    Cu = Abu ^ Agu ^ Aku ^ Amu ^ Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[0 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[1 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[2 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[3 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[4 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[5 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[6 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[7 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[8 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[9 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[10 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[11 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[12 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[13 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[14 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[15 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[16 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[17 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[18 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[19 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[20 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[21 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[22 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[23 as ::core::ffi::c_int as usize];
    Abe = Bbe ^ (!Bbi | Bbo);
    Abi = Bbi ^ Bbo & Bbu;
    Abo = Bbo ^ (Bbu | Bba);
    Abu = Bbu ^ Bba & Bbe;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Age = Bge ^ Bgi & Bgo;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ago = Bgo ^ (Bgu | Bga);
    Agu = Bgu ^ Bga & Bge;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ake = Bke ^ Bki & Bko;
    Aki = Bki ^ !Bko & Bku;
    Ako = !Bko ^ (Bku | Bka);
    Aku = Bku ^ Bka & Bke;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ame = Bme ^ (Bmi | Bmo);
    Ami = Bmi ^ (!Bmo | Bmu);
    Amo = !Bmo ^ Bmu & Bma;
    Amu = Bmu ^ (Bma | Bme);
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ase = !Bse ^ (Bsi | Bso);
    Asi = Bsi ^ Bso & Bsu;
    Aso = Bso ^ (Bsu | Bsa);
    Asu = Bsu ^ Bsa & Bse;
    *stateAsLanes.offset(0 as ::core::ffi::c_int as isize) = Aba;
    *stateAsLanes.offset(1 as ::core::ffi::c_int as isize) = Abe;
    *stateAsLanes.offset(2 as ::core::ffi::c_int as isize) = Abi;
    *stateAsLanes.offset(3 as ::core::ffi::c_int as isize) = Abo;
    *stateAsLanes.offset(4 as ::core::ffi::c_int as isize) = Abu;
    *stateAsLanes.offset(5 as ::core::ffi::c_int as isize) = Aga;
    *stateAsLanes.offset(6 as ::core::ffi::c_int as isize) = Age;
    *stateAsLanes.offset(7 as ::core::ffi::c_int as isize) = Agi;
    *stateAsLanes.offset(8 as ::core::ffi::c_int as isize) = Ago;
    *stateAsLanes.offset(9 as ::core::ffi::c_int as isize) = Agu;
    *stateAsLanes.offset(10 as ::core::ffi::c_int as isize) = Aka;
    *stateAsLanes.offset(11 as ::core::ffi::c_int as isize) = Ake;
    *stateAsLanes.offset(12 as ::core::ffi::c_int as isize) = Aki;
    *stateAsLanes.offset(13 as ::core::ffi::c_int as isize) = Ako;
    *stateAsLanes.offset(14 as ::core::ffi::c_int as isize) = Aku;
    *stateAsLanes.offset(15 as ::core::ffi::c_int as isize) = Ama;
    *stateAsLanes.offset(16 as ::core::ffi::c_int as isize) = Ame;
    *stateAsLanes.offset(17 as ::core::ffi::c_int as isize) = Ami;
    *stateAsLanes.offset(18 as ::core::ffi::c_int as isize) = Amo;
    *stateAsLanes.offset(19 as ::core::ffi::c_int as isize) = Amu;
    *stateAsLanes.offset(20 as ::core::ffi::c_int as isize) = Asa;
    *stateAsLanes.offset(21 as ::core::ffi::c_int as isize) = Ase;
    *stateAsLanes.offset(22 as ::core::ffi::c_int as isize) = Asi;
    *stateAsLanes.offset(23 as ::core::ffi::c_int as isize) = Aso;
    *stateAsLanes.offset(24 as ::core::ffi::c_int as isize) = Asu;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_Permute_12rounds(mut state: *mut ::core::ffi::c_void) {
    let mut Aba: UINT64 = 0;
    let mut Abe: UINT64 = 0;
    let mut Abi: UINT64 = 0;
    let mut Abo: UINT64 = 0;
    let mut Abu: UINT64 = 0;
    let mut Aga: UINT64 = 0;
    let mut Age: UINT64 = 0;
    let mut Agi: UINT64 = 0;
    let mut Ago: UINT64 = 0;
    let mut Agu: UINT64 = 0;
    let mut Aka: UINT64 = 0;
    let mut Ake: UINT64 = 0;
    let mut Aki: UINT64 = 0;
    let mut Ako: UINT64 = 0;
    let mut Aku: UINT64 = 0;
    let mut Ama: UINT64 = 0;
    let mut Ame: UINT64 = 0;
    let mut Ami: UINT64 = 0;
    let mut Amo: UINT64 = 0;
    let mut Amu: UINT64 = 0;
    let mut Asa: UINT64 = 0;
    let mut Ase: UINT64 = 0;
    let mut Asi: UINT64 = 0;
    let mut Aso: UINT64 = 0;
    let mut Asu: UINT64 = 0;
    let mut Bba: UINT64 = 0;
    let mut Bbe: UINT64 = 0;
    let mut Bbi: UINT64 = 0;
    let mut Bbo: UINT64 = 0;
    let mut Bbu: UINT64 = 0;
    let mut Bga: UINT64 = 0;
    let mut Bge: UINT64 = 0;
    let mut Bgi: UINT64 = 0;
    let mut Bgo: UINT64 = 0;
    let mut Bgu: UINT64 = 0;
    let mut Bka: UINT64 = 0;
    let mut Bke: UINT64 = 0;
    let mut Bki: UINT64 = 0;
    let mut Bko: UINT64 = 0;
    let mut Bku: UINT64 = 0;
    let mut Bma: UINT64 = 0;
    let mut Bme: UINT64 = 0;
    let mut Bmi: UINT64 = 0;
    let mut Bmo: UINT64 = 0;
    let mut Bmu: UINT64 = 0;
    let mut Bsa: UINT64 = 0;
    let mut Bse: UINT64 = 0;
    let mut Bsi: UINT64 = 0;
    let mut Bso: UINT64 = 0;
    let mut Bsu: UINT64 = 0;
    let mut Ca: UINT64 = 0;
    let mut Ce: UINT64 = 0;
    let mut Ci: UINT64 = 0;
    let mut Co: UINT64 = 0;
    let mut Cu: UINT64 = 0;
    let mut Da: UINT64 = 0;
    let mut De: UINT64 = 0;
    let mut Di: UINT64 = 0;
    let mut Do: UINT64 = 0;
    let mut Du: UINT64 = 0;
    let mut Eba: UINT64 = 0;
    let mut Ebe: UINT64 = 0;
    let mut Ebi: UINT64 = 0;
    let mut Ebo: UINT64 = 0;
    let mut Ebu: UINT64 = 0;
    let mut Ega: UINT64 = 0;
    let mut Ege: UINT64 = 0;
    let mut Egi: UINT64 = 0;
    let mut Ego: UINT64 = 0;
    let mut Egu: UINT64 = 0;
    let mut Eka: UINT64 = 0;
    let mut Eke: UINT64 = 0;
    let mut Eki: UINT64 = 0;
    let mut Eko: UINT64 = 0;
    let mut Eku: UINT64 = 0;
    let mut Ema: UINT64 = 0;
    let mut Eme: UINT64 = 0;
    let mut Emi: UINT64 = 0;
    let mut Emo: UINT64 = 0;
    let mut Emu: UINT64 = 0;
    let mut Esa: UINT64 = 0;
    let mut Ese: UINT64 = 0;
    let mut Esi: UINT64 = 0;
    let mut Eso: UINT64 = 0;
    let mut Esu: UINT64 = 0;
    let mut stateAsLanes: *mut UINT64 = state as *mut UINT64;
    Aba = *stateAsLanes.offset(0 as ::core::ffi::c_int as isize);
    Abe = *stateAsLanes.offset(1 as ::core::ffi::c_int as isize);
    Abi = *stateAsLanes.offset(2 as ::core::ffi::c_int as isize);
    Abo = *stateAsLanes.offset(3 as ::core::ffi::c_int as isize);
    Abu = *stateAsLanes.offset(4 as ::core::ffi::c_int as isize);
    Aga = *stateAsLanes.offset(5 as ::core::ffi::c_int as isize);
    Age = *stateAsLanes.offset(6 as ::core::ffi::c_int as isize);
    Agi = *stateAsLanes.offset(7 as ::core::ffi::c_int as isize);
    Ago = *stateAsLanes.offset(8 as ::core::ffi::c_int as isize);
    Agu = *stateAsLanes.offset(9 as ::core::ffi::c_int as isize);
    Aka = *stateAsLanes.offset(10 as ::core::ffi::c_int as isize);
    Ake = *stateAsLanes.offset(11 as ::core::ffi::c_int as isize);
    Aki = *stateAsLanes.offset(12 as ::core::ffi::c_int as isize);
    Ako = *stateAsLanes.offset(13 as ::core::ffi::c_int as isize);
    Aku = *stateAsLanes.offset(14 as ::core::ffi::c_int as isize);
    Ama = *stateAsLanes.offset(15 as ::core::ffi::c_int as isize);
    Ame = *stateAsLanes.offset(16 as ::core::ffi::c_int as isize);
    Ami = *stateAsLanes.offset(17 as ::core::ffi::c_int as isize);
    Amo = *stateAsLanes.offset(18 as ::core::ffi::c_int as isize);
    Amu = *stateAsLanes.offset(19 as ::core::ffi::c_int as isize);
    Asa = *stateAsLanes.offset(20 as ::core::ffi::c_int as isize);
    Ase = *stateAsLanes.offset(21 as ::core::ffi::c_int as isize);
    Asi = *stateAsLanes.offset(22 as ::core::ffi::c_int as isize);
    Aso = *stateAsLanes.offset(23 as ::core::ffi::c_int as isize);
    Asu = *stateAsLanes.offset(24 as ::core::ffi::c_int as isize);
    Ca = Aba ^ Aga ^ Aka ^ Ama ^ Asa;
    Ce = Abe ^ Age ^ Ake ^ Ame ^ Ase;
    Ci = Abi ^ Agi ^ Aki ^ Ami ^ Asi;
    Co = Abo ^ Ago ^ Ako ^ Amo ^ Aso;
    Cu = Abu ^ Agu ^ Aku ^ Amu ^ Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[12 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[13 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[14 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[15 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[16 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[17 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[18 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[19 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[20 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[21 as ::core::ffi::c_int as usize];
    Ca = Aba;
    Abe = Bbe ^ (!Bbi | Bbo);
    Ce = Abe;
    Abi = Bbi ^ Bbo & Bbu;
    Ci = Abi;
    Abo = Bbo ^ (Bbu | Bba);
    Co = Abo;
    Abu = Bbu ^ Bba & Bbe;
    Cu = Abu;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Ca ^= Aga;
    Age = Bge ^ Bgi & Bgo;
    Ce ^= Age;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Agi;
    Ago = Bgo ^ (Bgu | Bga);
    Co ^= Ago;
    Agu = Bgu ^ Bga & Bge;
    Cu ^= Agu;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ca ^= Aka;
    Ake = Bke ^ Bki & Bko;
    Ce ^= Ake;
    Aki = Bki ^ !Bko & Bku;
    Ci ^= Aki;
    Ako = !Bko ^ (Bku | Bka);
    Co ^= Ako;
    Aku = Bku ^ Bka & Bke;
    Cu ^= Aku;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ca ^= Ama;
    Ame = Bme ^ (Bmi | Bmo);
    Ce ^= Ame;
    Ami = Bmi ^ (!Bmo | Bmu);
    Ci ^= Ami;
    Amo = !Bmo ^ Bmu & Bma;
    Co ^= Amo;
    Amu = Bmu ^ (Bma | Bme);
    Cu ^= Amu;
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ca ^= Asa;
    Ase = !Bse ^ (Bsi | Bso);
    Ce ^= Ase;
    Asi = Bsi ^ Bso & Bsu;
    Ci ^= Asi;
    Aso = Bso ^ (Bsu | Bsa);
    Co ^= Aso;
    Asu = Bsu ^ Bsa & Bse;
    Cu ^= Asu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Aba ^= Da;
    Bba = Aba;
    Age ^= De;
    Bbe = Age << 44 as ::core::ffi::c_int
        ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Aki ^= Di;
    Bbi = Aki << 43 as ::core::ffi::c_int
        ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Amo ^= Do;
    Bbo = Amo << 21 as ::core::ffi::c_int
        ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Asu ^= Du;
    Bbu = Asu << 14 as ::core::ffi::c_int
        ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Eba = Bba ^ (Bbe | Bbi);
    Eba ^= KeccakF1600RoundConstants[22 as ::core::ffi::c_int as usize];
    Ca = Eba;
    Ebe = Bbe ^ (!Bbi | Bbo);
    Ce = Ebe;
    Ebi = Bbi ^ Bbo & Bbu;
    Ci = Ebi;
    Ebo = Bbo ^ (Bbu | Bba);
    Co = Ebo;
    Ebu = Bbu ^ Bba & Bbe;
    Cu = Ebu;
    Abo ^= Do;
    Bga = Abo << 28 as ::core::ffi::c_int
        ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Agu ^= Du;
    Bge = Agu << 20 as ::core::ffi::c_int
        ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Aka ^= Da;
    Bgi =
        Aka << 3 as ::core::ffi::c_int ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Ame ^= De;
    Bgo = Ame << 45 as ::core::ffi::c_int
        ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Asi ^= Di;
    Bgu = Asi << 61 as ::core::ffi::c_int
        ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Ega = Bga ^ (Bge | Bgi);
    Ca ^= Ega;
    Ege = Bge ^ Bgi & Bgo;
    Ce ^= Ege;
    Egi = Bgi ^ (Bgo | !Bgu);
    Ci ^= Egi;
    Ego = Bgo ^ (Bgu | Bga);
    Co ^= Ego;
    Egu = Bgu ^ Bga & Bge;
    Cu ^= Egu;
    Abe ^= De;
    Bka =
        Abe << 1 as ::core::ffi::c_int ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Agi ^= Di;
    Bke =
        Agi << 6 as ::core::ffi::c_int ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Ako ^= Do;
    Bki = Ako << 25 as ::core::ffi::c_int
        ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Amu ^= Du;
    Bko =
        Amu << 8 as ::core::ffi::c_int ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Asa ^= Da;
    Bku = Asa << 18 as ::core::ffi::c_int
        ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Eka = Bka ^ (Bke | Bki);
    Ca ^= Eka;
    Eke = Bke ^ Bki & Bko;
    Ce ^= Eke;
    Eki = Bki ^ !Bko & Bku;
    Ci ^= Eki;
    Eko = !Bko ^ (Bku | Bka);
    Co ^= Eko;
    Eku = Bku ^ Bka & Bke;
    Cu ^= Eku;
    Abu ^= Du;
    Bma = Abu << 27 as ::core::ffi::c_int
        ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Aga ^= Da;
    Bme = Aga << 36 as ::core::ffi::c_int
        ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Ake ^= De;
    Bmi = Ake << 10 as ::core::ffi::c_int
        ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Ami ^= Di;
    Bmo = Ami << 15 as ::core::ffi::c_int
        ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Aso ^= Do;
    Bmu = Aso << 56 as ::core::ffi::c_int
        ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ema = Bma ^ Bme & Bmi;
    Ca ^= Ema;
    Eme = Bme ^ (Bmi | Bmo);
    Ce ^= Eme;
    Emi = Bmi ^ (!Bmo | Bmu);
    Ci ^= Emi;
    Emo = !Bmo ^ Bmu & Bma;
    Co ^= Emo;
    Emu = Bmu ^ (Bma | Bme);
    Cu ^= Emu;
    Abi ^= Di;
    Bsa = Abi << 62 as ::core::ffi::c_int
        ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ago ^= Do;
    Bse = Ago << 55 as ::core::ffi::c_int
        ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Aku ^= Du;
    Bsi = Aku << 39 as ::core::ffi::c_int
        ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ama ^= Da;
    Bso = Ama << 41 as ::core::ffi::c_int
        ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ase ^= De;
    Bsu =
        Ase << 2 as ::core::ffi::c_int ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Esa = Bsa ^ !Bse & Bsi;
    Ca ^= Esa;
    Ese = !Bse ^ (Bsi | Bso);
    Ce ^= Ese;
    Esi = Bsi ^ Bso & Bsu;
    Ci ^= Esi;
    Eso = Bso ^ (Bsu | Bsa);
    Co ^= Eso;
    Esu = Bsu ^ Bsa & Bse;
    Cu ^= Esu;
    Da = Cu
        ^ (Ce << 1 as ::core::ffi::c_int
            ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    De = Ca
        ^ (Ci << 1 as ::core::ffi::c_int
            ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Di = Ce
        ^ (Co << 1 as ::core::ffi::c_int
            ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Do = Ci
        ^ (Cu << 1 as ::core::ffi::c_int
            ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Du = Co
        ^ (Ca << 1 as ::core::ffi::c_int
            ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    Eba ^= Da;
    Bba = Eba;
    Ege ^= De;
    Bbe = Ege << 44 as ::core::ffi::c_int
        ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
    Eki ^= Di;
    Bbi = Eki << 43 as ::core::ffi::c_int
        ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
    Emo ^= Do;
    Bbo = Emo << 21 as ::core::ffi::c_int
        ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    Esu ^= Du;
    Bbu = Esu << 14 as ::core::ffi::c_int
        ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    Aba = Bba ^ (Bbe | Bbi);
    Aba ^= KeccakF1600RoundConstants[23 as ::core::ffi::c_int as usize];
    Abe = Bbe ^ (!Bbi | Bbo);
    Abi = Bbi ^ Bbo & Bbu;
    Abo = Bbo ^ (Bbu | Bba);
    Abu = Bbu ^ Bba & Bbe;
    Ebo ^= Do;
    Bga = Ebo << 28 as ::core::ffi::c_int
        ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
    Egu ^= Du;
    Bge = Egu << 20 as ::core::ffi::c_int
        ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    Eka ^= Da;
    Bgi =
        Eka << 3 as ::core::ffi::c_int ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
    Eme ^= De;
    Bgo = Eme << 45 as ::core::ffi::c_int
        ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
    Esi ^= Di;
    Bgu = Esi << 61 as ::core::ffi::c_int
        ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
    Aga = Bga ^ (Bge | Bgi);
    Age = Bge ^ Bgi & Bgo;
    Agi = Bgi ^ (Bgo | !Bgu);
    Ago = Bgo ^ (Bgu | Bga);
    Agu = Bgu ^ Bga & Bge;
    Ebe ^= De;
    Bka =
        Ebe << 1 as ::core::ffi::c_int ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    Egi ^= Di;
    Bke =
        Egi << 6 as ::core::ffi::c_int ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    Eko ^= Do;
    Bki = Eko << 25 as ::core::ffi::c_int
        ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
    Emu ^= Du;
    Bko =
        Emu << 8 as ::core::ffi::c_int ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
    Esa ^= Da;
    Bku = Esa << 18 as ::core::ffi::c_int
        ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
    Aka = Bka ^ (Bke | Bki);
    Ake = Bke ^ Bki & Bko;
    Aki = Bki ^ !Bko & Bku;
    Ako = !Bko ^ (Bku | Bka);
    Aku = Bku ^ Bka & Bke;
    Ebu ^= Du;
    Bma = Ebu << 27 as ::core::ffi::c_int
        ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
    Ega ^= Da;
    Bme = Ega << 36 as ::core::ffi::c_int
        ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
    Eke ^= De;
    Bmi = Eke << 10 as ::core::ffi::c_int
        ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    Emi ^= Di;
    Bmo = Emi << 15 as ::core::ffi::c_int
        ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    Eso ^= Do;
    Bmu = Eso << 56 as ::core::ffi::c_int
        ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
    Ama = Bma ^ Bme & Bmi;
    Ame = Bme ^ (Bmi | Bmo);
    Ami = Bmi ^ (!Bmo | Bmu);
    Amo = !Bmo ^ Bmu & Bma;
    Amu = Bmu ^ (Bma | Bme);
    Ebi ^= Di;
    Bsa = Ebi << 62 as ::core::ffi::c_int
        ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
    Ego ^= Do;
    Bse = Ego << 55 as ::core::ffi::c_int
        ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
    Eku ^= Du;
    Bsi = Eku << 39 as ::core::ffi::c_int
        ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
    Ema ^= Da;
    Bso = Ema << 41 as ::core::ffi::c_int
        ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
    Ese ^= De;
    Bsu =
        Ese << 2 as ::core::ffi::c_int ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
    Asa = Bsa ^ !Bse & Bsi;
    Ase = !Bse ^ (Bsi | Bso);
    Asi = Bsi ^ Bso & Bsu;
    Aso = Bso ^ (Bsu | Bsa);
    Asu = Bsu ^ Bsa & Bse;
    *stateAsLanes.offset(0 as ::core::ffi::c_int as isize) = Aba;
    *stateAsLanes.offset(1 as ::core::ffi::c_int as isize) = Abe;
    *stateAsLanes.offset(2 as ::core::ffi::c_int as isize) = Abi;
    *stateAsLanes.offset(3 as ::core::ffi::c_int as isize) = Abo;
    *stateAsLanes.offset(4 as ::core::ffi::c_int as isize) = Abu;
    *stateAsLanes.offset(5 as ::core::ffi::c_int as isize) = Aga;
    *stateAsLanes.offset(6 as ::core::ffi::c_int as isize) = Age;
    *stateAsLanes.offset(7 as ::core::ffi::c_int as isize) = Agi;
    *stateAsLanes.offset(8 as ::core::ffi::c_int as isize) = Ago;
    *stateAsLanes.offset(9 as ::core::ffi::c_int as isize) = Agu;
    *stateAsLanes.offset(10 as ::core::ffi::c_int as isize) = Aka;
    *stateAsLanes.offset(11 as ::core::ffi::c_int as isize) = Ake;
    *stateAsLanes.offset(12 as ::core::ffi::c_int as isize) = Aki;
    *stateAsLanes.offset(13 as ::core::ffi::c_int as isize) = Ako;
    *stateAsLanes.offset(14 as ::core::ffi::c_int as isize) = Aku;
    *stateAsLanes.offset(15 as ::core::ffi::c_int as isize) = Ama;
    *stateAsLanes.offset(16 as ::core::ffi::c_int as isize) = Ame;
    *stateAsLanes.offset(17 as ::core::ffi::c_int as isize) = Ami;
    *stateAsLanes.offset(18 as ::core::ffi::c_int as isize) = Amo;
    *stateAsLanes.offset(19 as ::core::ffi::c_int as isize) = Amu;
    *stateAsLanes.offset(20 as ::core::ffi::c_int as isize) = Asa;
    *stateAsLanes.offset(21 as ::core::ffi::c_int as isize) = Ase;
    *stateAsLanes.offset(22 as ::core::ffi::c_int as isize) = Asi;
    *stateAsLanes.offset(23 as ::core::ffi::c_int as isize) = Aso;
    *stateAsLanes.offset(24 as ::core::ffi::c_int as isize) = Asu;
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
    mut state: *mut ::core::ffi::c_void,
    mut laneCount: ::core::ffi::c_uint,
    mut data: *const ::core::ffi::c_uchar,
    mut dataByteLen: size_t,
) -> size_t {
    let mut originalDataByteLen: size_t = dataByteLen;
    let mut Aba: UINT64 = 0;
    let mut Abe: UINT64 = 0;
    let mut Abi: UINT64 = 0;
    let mut Abo: UINT64 = 0;
    let mut Abu: UINT64 = 0;
    let mut Aga: UINT64 = 0;
    let mut Age: UINT64 = 0;
    let mut Agi: UINT64 = 0;
    let mut Ago: UINT64 = 0;
    let mut Agu: UINT64 = 0;
    let mut Aka: UINT64 = 0;
    let mut Ake: UINT64 = 0;
    let mut Aki: UINT64 = 0;
    let mut Ako: UINT64 = 0;
    let mut Aku: UINT64 = 0;
    let mut Ama: UINT64 = 0;
    let mut Ame: UINT64 = 0;
    let mut Ami: UINT64 = 0;
    let mut Amo: UINT64 = 0;
    let mut Amu: UINT64 = 0;
    let mut Asa: UINT64 = 0;
    let mut Ase: UINT64 = 0;
    let mut Asi: UINT64 = 0;
    let mut Aso: UINT64 = 0;
    let mut Asu: UINT64 = 0;
    let mut Bba: UINT64 = 0;
    let mut Bbe: UINT64 = 0;
    let mut Bbi: UINT64 = 0;
    let mut Bbo: UINT64 = 0;
    let mut Bbu: UINT64 = 0;
    let mut Bga: UINT64 = 0;
    let mut Bge: UINT64 = 0;
    let mut Bgi: UINT64 = 0;
    let mut Bgo: UINT64 = 0;
    let mut Bgu: UINT64 = 0;
    let mut Bka: UINT64 = 0;
    let mut Bke: UINT64 = 0;
    let mut Bki: UINT64 = 0;
    let mut Bko: UINT64 = 0;
    let mut Bku: UINT64 = 0;
    let mut Bma: UINT64 = 0;
    let mut Bme: UINT64 = 0;
    let mut Bmi: UINT64 = 0;
    let mut Bmo: UINT64 = 0;
    let mut Bmu: UINT64 = 0;
    let mut Bsa: UINT64 = 0;
    let mut Bse: UINT64 = 0;
    let mut Bsi: UINT64 = 0;
    let mut Bso: UINT64 = 0;
    let mut Bsu: UINT64 = 0;
    let mut Ca: UINT64 = 0;
    let mut Ce: UINT64 = 0;
    let mut Ci: UINT64 = 0;
    let mut Co: UINT64 = 0;
    let mut Cu: UINT64 = 0;
    let mut Da: UINT64 = 0;
    let mut De: UINT64 = 0;
    let mut Di: UINT64 = 0;
    let mut Do: UINT64 = 0;
    let mut Du: UINT64 = 0;
    let mut Eba: UINT64 = 0;
    let mut Ebe: UINT64 = 0;
    let mut Ebi: UINT64 = 0;
    let mut Ebo: UINT64 = 0;
    let mut Ebu: UINT64 = 0;
    let mut Ega: UINT64 = 0;
    let mut Ege: UINT64 = 0;
    let mut Egi: UINT64 = 0;
    let mut Ego: UINT64 = 0;
    let mut Egu: UINT64 = 0;
    let mut Eka: UINT64 = 0;
    let mut Eke: UINT64 = 0;
    let mut Eki: UINT64 = 0;
    let mut Eko: UINT64 = 0;
    let mut Eku: UINT64 = 0;
    let mut Ema: UINT64 = 0;
    let mut Eme: UINT64 = 0;
    let mut Emi: UINT64 = 0;
    let mut Emo: UINT64 = 0;
    let mut Emu: UINT64 = 0;
    let mut Esa: UINT64 = 0;
    let mut Ese: UINT64 = 0;
    let mut Esi: UINT64 = 0;
    let mut Eso: UINT64 = 0;
    let mut Esu: UINT64 = 0;
    let mut stateAsLanes: *mut UINT64 = state as *mut UINT64;
    let mut inDataAsLanes: *mut UINT64 = data as *mut UINT64;
    Aba = *stateAsLanes.offset(0 as ::core::ffi::c_int as isize);
    Abe = *stateAsLanes.offset(1 as ::core::ffi::c_int as isize);
    Abi = *stateAsLanes.offset(2 as ::core::ffi::c_int as isize);
    Abo = *stateAsLanes.offset(3 as ::core::ffi::c_int as isize);
    Abu = *stateAsLanes.offset(4 as ::core::ffi::c_int as isize);
    Aga = *stateAsLanes.offset(5 as ::core::ffi::c_int as isize);
    Age = *stateAsLanes.offset(6 as ::core::ffi::c_int as isize);
    Agi = *stateAsLanes.offset(7 as ::core::ffi::c_int as isize);
    Ago = *stateAsLanes.offset(8 as ::core::ffi::c_int as isize);
    Agu = *stateAsLanes.offset(9 as ::core::ffi::c_int as isize);
    Aka = *stateAsLanes.offset(10 as ::core::ffi::c_int as isize);
    Ake = *stateAsLanes.offset(11 as ::core::ffi::c_int as isize);
    Aki = *stateAsLanes.offset(12 as ::core::ffi::c_int as isize);
    Ako = *stateAsLanes.offset(13 as ::core::ffi::c_int as isize);
    Aku = *stateAsLanes.offset(14 as ::core::ffi::c_int as isize);
    Ama = *stateAsLanes.offset(15 as ::core::ffi::c_int as isize);
    Ame = *stateAsLanes.offset(16 as ::core::ffi::c_int as isize);
    Ami = *stateAsLanes.offset(17 as ::core::ffi::c_int as isize);
    Amo = *stateAsLanes.offset(18 as ::core::ffi::c_int as isize);
    Amu = *stateAsLanes.offset(19 as ::core::ffi::c_int as isize);
    Asa = *stateAsLanes.offset(20 as ::core::ffi::c_int as isize);
    Ase = *stateAsLanes.offset(21 as ::core::ffi::c_int as isize);
    Asi = *stateAsLanes.offset(22 as ::core::ffi::c_int as isize);
    Aso = *stateAsLanes.offset(23 as ::core::ffi::c_int as isize);
    Asu = *stateAsLanes.offset(24 as ::core::ffi::c_int as isize);
    while dataByteLen >= laneCount.wrapping_mul(8 as ::core::ffi::c_uint) as size_t {
        if laneCount == 21 as ::core::ffi::c_uint {
            Aba ^= *inDataAsLanes.offset(0 as ::core::ffi::c_int as isize);
            Abe ^= *inDataAsLanes.offset(1 as ::core::ffi::c_int as isize);
            Abi ^= *inDataAsLanes.offset(2 as ::core::ffi::c_int as isize);
            Abo ^= *inDataAsLanes.offset(3 as ::core::ffi::c_int as isize);
            Abu ^= *inDataAsLanes.offset(4 as ::core::ffi::c_int as isize);
            Aga ^= *inDataAsLanes.offset(5 as ::core::ffi::c_int as isize);
            Age ^= *inDataAsLanes.offset(6 as ::core::ffi::c_int as isize);
            Agi ^= *inDataAsLanes.offset(7 as ::core::ffi::c_int as isize);
            Ago ^= *inDataAsLanes.offset(8 as ::core::ffi::c_int as isize);
            Agu ^= *inDataAsLanes.offset(9 as ::core::ffi::c_int as isize);
            Aka ^= *inDataAsLanes.offset(10 as ::core::ffi::c_int as isize);
            Ake ^= *inDataAsLanes.offset(11 as ::core::ffi::c_int as isize);
            Aki ^= *inDataAsLanes.offset(12 as ::core::ffi::c_int as isize);
            Ako ^= *inDataAsLanes.offset(13 as ::core::ffi::c_int as isize);
            Aku ^= *inDataAsLanes.offset(14 as ::core::ffi::c_int as isize);
            Ama ^= *inDataAsLanes.offset(15 as ::core::ffi::c_int as isize);
            Ame ^= *inDataAsLanes.offset(16 as ::core::ffi::c_int as isize);
            Ami ^= *inDataAsLanes.offset(17 as ::core::ffi::c_int as isize);
            Amo ^= *inDataAsLanes.offset(18 as ::core::ffi::c_int as isize);
            Amu ^= *inDataAsLanes.offset(19 as ::core::ffi::c_int as isize);
            Asa ^= *inDataAsLanes.offset(20 as ::core::ffi::c_int as isize);
        } else if laneCount < 16 as ::core::ffi::c_uint {
            if laneCount < 8 as ::core::ffi::c_uint {
                if laneCount < 4 as ::core::ffi::c_uint {
                    if laneCount < 2 as ::core::ffi::c_uint {
                        if !(laneCount < 1 as ::core::ffi::c_uint) {
                            Aba ^= *inDataAsLanes.offset(0 as ::core::ffi::c_int as isize);
                        }
                    } else {
                        Aba ^= *inDataAsLanes.offset(0 as ::core::ffi::c_int as isize);
                        Abe ^= *inDataAsLanes.offset(1 as ::core::ffi::c_int as isize);
                        if !(laneCount < 3 as ::core::ffi::c_uint) {
                            Abi ^= *inDataAsLanes.offset(2 as ::core::ffi::c_int as isize);
                        }
                    }
                } else {
                    Aba ^= *inDataAsLanes.offset(0 as ::core::ffi::c_int as isize);
                    Abe ^= *inDataAsLanes.offset(1 as ::core::ffi::c_int as isize);
                    Abi ^= *inDataAsLanes.offset(2 as ::core::ffi::c_int as isize);
                    Abo ^= *inDataAsLanes.offset(3 as ::core::ffi::c_int as isize);
                    if laneCount < 6 as ::core::ffi::c_uint {
                        if !(laneCount < 5 as ::core::ffi::c_uint) {
                            Abu ^= *inDataAsLanes.offset(4 as ::core::ffi::c_int as isize);
                        }
                    } else {
                        Abu ^= *inDataAsLanes.offset(4 as ::core::ffi::c_int as isize);
                        Aga ^= *inDataAsLanes.offset(5 as ::core::ffi::c_int as isize);
                        if !(laneCount < 7 as ::core::ffi::c_uint) {
                            Age ^= *inDataAsLanes.offset(6 as ::core::ffi::c_int as isize);
                        }
                    }
                }
            } else {
                Aba ^= *inDataAsLanes.offset(0 as ::core::ffi::c_int as isize);
                Abe ^= *inDataAsLanes.offset(1 as ::core::ffi::c_int as isize);
                Abi ^= *inDataAsLanes.offset(2 as ::core::ffi::c_int as isize);
                Abo ^= *inDataAsLanes.offset(3 as ::core::ffi::c_int as isize);
                Abu ^= *inDataAsLanes.offset(4 as ::core::ffi::c_int as isize);
                Aga ^= *inDataAsLanes.offset(5 as ::core::ffi::c_int as isize);
                Age ^= *inDataAsLanes.offset(6 as ::core::ffi::c_int as isize);
                Agi ^= *inDataAsLanes.offset(7 as ::core::ffi::c_int as isize);
                if laneCount < 12 as ::core::ffi::c_uint {
                    if laneCount < 10 as ::core::ffi::c_uint {
                        if !(laneCount < 9 as ::core::ffi::c_uint) {
                            Ago ^= *inDataAsLanes.offset(8 as ::core::ffi::c_int as isize);
                        }
                    } else {
                        Ago ^= *inDataAsLanes.offset(8 as ::core::ffi::c_int as isize);
                        Agu ^= *inDataAsLanes.offset(9 as ::core::ffi::c_int as isize);
                        if !(laneCount < 11 as ::core::ffi::c_uint) {
                            Aka ^= *inDataAsLanes.offset(10 as ::core::ffi::c_int as isize);
                        }
                    }
                } else {
                    Ago ^= *inDataAsLanes.offset(8 as ::core::ffi::c_int as isize);
                    Agu ^= *inDataAsLanes.offset(9 as ::core::ffi::c_int as isize);
                    Aka ^= *inDataAsLanes.offset(10 as ::core::ffi::c_int as isize);
                    Ake ^= *inDataAsLanes.offset(11 as ::core::ffi::c_int as isize);
                    if laneCount < 14 as ::core::ffi::c_uint {
                        if !(laneCount < 13 as ::core::ffi::c_uint) {
                            Aki ^= *inDataAsLanes.offset(12 as ::core::ffi::c_int as isize);
                        }
                    } else {
                        Aki ^= *inDataAsLanes.offset(12 as ::core::ffi::c_int as isize);
                        Ako ^= *inDataAsLanes.offset(13 as ::core::ffi::c_int as isize);
                        if !(laneCount < 15 as ::core::ffi::c_uint) {
                            Aku ^= *inDataAsLanes.offset(14 as ::core::ffi::c_int as isize);
                        }
                    }
                }
            }
        } else {
            Aba ^= *inDataAsLanes.offset(0 as ::core::ffi::c_int as isize);
            Abe ^= *inDataAsLanes.offset(1 as ::core::ffi::c_int as isize);
            Abi ^= *inDataAsLanes.offset(2 as ::core::ffi::c_int as isize);
            Abo ^= *inDataAsLanes.offset(3 as ::core::ffi::c_int as isize);
            Abu ^= *inDataAsLanes.offset(4 as ::core::ffi::c_int as isize);
            Aga ^= *inDataAsLanes.offset(5 as ::core::ffi::c_int as isize);
            Age ^= *inDataAsLanes.offset(6 as ::core::ffi::c_int as isize);
            Agi ^= *inDataAsLanes.offset(7 as ::core::ffi::c_int as isize);
            Ago ^= *inDataAsLanes.offset(8 as ::core::ffi::c_int as isize);
            Agu ^= *inDataAsLanes.offset(9 as ::core::ffi::c_int as isize);
            Aka ^= *inDataAsLanes.offset(10 as ::core::ffi::c_int as isize);
            Ake ^= *inDataAsLanes.offset(11 as ::core::ffi::c_int as isize);
            Aki ^= *inDataAsLanes.offset(12 as ::core::ffi::c_int as isize);
            Ako ^= *inDataAsLanes.offset(13 as ::core::ffi::c_int as isize);
            Aku ^= *inDataAsLanes.offset(14 as ::core::ffi::c_int as isize);
            Ama ^= *inDataAsLanes.offset(15 as ::core::ffi::c_int as isize);
            if laneCount < 24 as ::core::ffi::c_uint {
                if laneCount < 20 as ::core::ffi::c_uint {
                    if laneCount < 18 as ::core::ffi::c_uint {
                        if !(laneCount < 17 as ::core::ffi::c_uint) {
                            Ame ^= *inDataAsLanes.offset(16 as ::core::ffi::c_int as isize);
                        }
                    } else {
                        Ame ^= *inDataAsLanes.offset(16 as ::core::ffi::c_int as isize);
                        Ami ^= *inDataAsLanes.offset(17 as ::core::ffi::c_int as isize);
                        if !(laneCount < 19 as ::core::ffi::c_uint) {
                            Amo ^= *inDataAsLanes.offset(18 as ::core::ffi::c_int as isize);
                        }
                    }
                } else {
                    Ame ^= *inDataAsLanes.offset(16 as ::core::ffi::c_int as isize);
                    Ami ^= *inDataAsLanes.offset(17 as ::core::ffi::c_int as isize);
                    Amo ^= *inDataAsLanes.offset(18 as ::core::ffi::c_int as isize);
                    Amu ^= *inDataAsLanes.offset(19 as ::core::ffi::c_int as isize);
                    if laneCount < 22 as ::core::ffi::c_uint {
                        if !(laneCount < 21 as ::core::ffi::c_uint) {
                            Asa ^= *inDataAsLanes.offset(20 as ::core::ffi::c_int as isize);
                        }
                    } else {
                        Asa ^= *inDataAsLanes.offset(20 as ::core::ffi::c_int as isize);
                        Ase ^= *inDataAsLanes.offset(21 as ::core::ffi::c_int as isize);
                        if !(laneCount < 23 as ::core::ffi::c_uint) {
                            Asi ^= *inDataAsLanes.offset(22 as ::core::ffi::c_int as isize);
                        }
                    }
                }
            } else {
                Ame ^= *inDataAsLanes.offset(16 as ::core::ffi::c_int as isize);
                Ami ^= *inDataAsLanes.offset(17 as ::core::ffi::c_int as isize);
                Amo ^= *inDataAsLanes.offset(18 as ::core::ffi::c_int as isize);
                Amu ^= *inDataAsLanes.offset(19 as ::core::ffi::c_int as isize);
                Asa ^= *inDataAsLanes.offset(20 as ::core::ffi::c_int as isize);
                Ase ^= *inDataAsLanes.offset(21 as ::core::ffi::c_int as isize);
                Asi ^= *inDataAsLanes.offset(22 as ::core::ffi::c_int as isize);
                Aso ^= *inDataAsLanes.offset(23 as ::core::ffi::c_int as isize);
                if !(laneCount < 25 as ::core::ffi::c_uint) {
                    Asu ^= *inDataAsLanes.offset(24 as ::core::ffi::c_int as isize);
                }
            }
        }
        Ca = Aba ^ Aga ^ Aka ^ Ama ^ Asa;
        Ce = Abe ^ Age ^ Ake ^ Ame ^ Ase;
        Ci = Abi ^ Agi ^ Aki ^ Ami ^ Asi;
        Co = Abo ^ Ago ^ Ako ^ Amo ^ Aso;
        Cu = Abu ^ Agu ^ Aku ^ Amu ^ Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[0 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[1 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[2 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[3 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[4 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[5 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[6 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[7 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[8 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[9 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[10 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[11 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[12 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[13 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[14 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[15 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[16 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[17 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[18 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[19 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[20 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[21 as ::core::ffi::c_int as usize];
        Ca = Aba;
        Abe = Bbe ^ (!Bbi | Bbo);
        Ce = Abe;
        Abi = Bbi ^ Bbo & Bbu;
        Ci = Abi;
        Abo = Bbo ^ (Bbu | Bba);
        Co = Abo;
        Abu = Bbu ^ Bba & Bbe;
        Cu = Abu;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Ca ^= Aga;
        Age = Bge ^ Bgi & Bgo;
        Ce ^= Age;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Agi;
        Ago = Bgo ^ (Bgu | Bga);
        Co ^= Ago;
        Agu = Bgu ^ Bga & Bge;
        Cu ^= Agu;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ca ^= Aka;
        Ake = Bke ^ Bki & Bko;
        Ce ^= Ake;
        Aki = Bki ^ !Bko & Bku;
        Ci ^= Aki;
        Ako = !Bko ^ (Bku | Bka);
        Co ^= Ako;
        Aku = Bku ^ Bka & Bke;
        Cu ^= Aku;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ca ^= Ama;
        Ame = Bme ^ (Bmi | Bmo);
        Ce ^= Ame;
        Ami = Bmi ^ (!Bmo | Bmu);
        Ci ^= Ami;
        Amo = !Bmo ^ Bmu & Bma;
        Co ^= Amo;
        Amu = Bmu ^ (Bma | Bme);
        Cu ^= Amu;
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ca ^= Asa;
        Ase = !Bse ^ (Bsi | Bso);
        Ce ^= Ase;
        Asi = Bsi ^ Bso & Bsu;
        Ci ^= Asi;
        Aso = Bso ^ (Bsu | Bsa);
        Co ^= Aso;
        Asu = Bsu ^ Bsa & Bse;
        Cu ^= Asu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Aba ^= Da;
        Bba = Aba;
        Age ^= De;
        Bbe = Age << 44 as ::core::ffi::c_int
            ^ Age >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Aki ^= Di;
        Bbi = Aki << 43 as ::core::ffi::c_int
            ^ Aki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Amo ^= Do;
        Bbo = Amo << 21 as ::core::ffi::c_int
            ^ Amo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Asu ^= Du;
        Bbu = Asu << 14 as ::core::ffi::c_int
            ^ Asu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Eba = Bba ^ (Bbe | Bbi);
        Eba ^= KeccakF1600RoundConstants[22 as ::core::ffi::c_int as usize];
        Ca = Eba;
        Ebe = Bbe ^ (!Bbi | Bbo);
        Ce = Ebe;
        Ebi = Bbi ^ Bbo & Bbu;
        Ci = Ebi;
        Ebo = Bbo ^ (Bbu | Bba);
        Co = Ebo;
        Ebu = Bbu ^ Bba & Bbe;
        Cu = Ebu;
        Abo ^= Do;
        Bga = Abo << 28 as ::core::ffi::c_int
            ^ Abo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Agu ^= Du;
        Bge = Agu << 20 as ::core::ffi::c_int
            ^ Agu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Aka ^= Da;
        Bgi = Aka << 3 as ::core::ffi::c_int
            ^ Aka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Ame ^= De;
        Bgo = Ame << 45 as ::core::ffi::c_int
            ^ Ame >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Asi ^= Di;
        Bgu = Asi << 61 as ::core::ffi::c_int
            ^ Asi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Ega = Bga ^ (Bge | Bgi);
        Ca ^= Ega;
        Ege = Bge ^ Bgi & Bgo;
        Ce ^= Ege;
        Egi = Bgi ^ (Bgo | !Bgu);
        Ci ^= Egi;
        Ego = Bgo ^ (Bgu | Bga);
        Co ^= Ego;
        Egu = Bgu ^ Bga & Bge;
        Cu ^= Egu;
        Abe ^= De;
        Bka = Abe << 1 as ::core::ffi::c_int
            ^ Abe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Agi ^= Di;
        Bke = Agi << 6 as ::core::ffi::c_int
            ^ Agi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Ako ^= Do;
        Bki = Ako << 25 as ::core::ffi::c_int
            ^ Ako >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Amu ^= Du;
        Bko = Amu << 8 as ::core::ffi::c_int
            ^ Amu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Asa ^= Da;
        Bku = Asa << 18 as ::core::ffi::c_int
            ^ Asa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Eka = Bka ^ (Bke | Bki);
        Ca ^= Eka;
        Eke = Bke ^ Bki & Bko;
        Ce ^= Eke;
        Eki = Bki ^ !Bko & Bku;
        Ci ^= Eki;
        Eko = !Bko ^ (Bku | Bka);
        Co ^= Eko;
        Eku = Bku ^ Bka & Bke;
        Cu ^= Eku;
        Abu ^= Du;
        Bma = Abu << 27 as ::core::ffi::c_int
            ^ Abu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Aga ^= Da;
        Bme = Aga << 36 as ::core::ffi::c_int
            ^ Aga >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Ake ^= De;
        Bmi = Ake << 10 as ::core::ffi::c_int
            ^ Ake >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Ami ^= Di;
        Bmo = Ami << 15 as ::core::ffi::c_int
            ^ Ami >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Aso ^= Do;
        Bmu = Aso << 56 as ::core::ffi::c_int
            ^ Aso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ema = Bma ^ Bme & Bmi;
        Ca ^= Ema;
        Eme = Bme ^ (Bmi | Bmo);
        Ce ^= Eme;
        Emi = Bmi ^ (!Bmo | Bmu);
        Ci ^= Emi;
        Emo = !Bmo ^ Bmu & Bma;
        Co ^= Emo;
        Emu = Bmu ^ (Bma | Bme);
        Cu ^= Emu;
        Abi ^= Di;
        Bsa = Abi << 62 as ::core::ffi::c_int
            ^ Abi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ago ^= Do;
        Bse = Ago << 55 as ::core::ffi::c_int
            ^ Ago >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Aku ^= Du;
        Bsi = Aku << 39 as ::core::ffi::c_int
            ^ Aku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ama ^= Da;
        Bso = Ama << 41 as ::core::ffi::c_int
            ^ Ama >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ase ^= De;
        Bsu = Ase << 2 as ::core::ffi::c_int
            ^ Ase >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Esa = Bsa ^ !Bse & Bsi;
        Ca ^= Esa;
        Ese = !Bse ^ (Bsi | Bso);
        Ce ^= Ese;
        Esi = Bsi ^ Bso & Bsu;
        Ci ^= Esi;
        Eso = Bso ^ (Bsu | Bsa);
        Co ^= Eso;
        Esu = Bsu ^ Bsa & Bse;
        Cu ^= Esu;
        Da = Cu
            ^ (Ce << 1 as ::core::ffi::c_int
                ^ Ce >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        De = Ca
            ^ (Ci << 1 as ::core::ffi::c_int
                ^ Ci >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Di = Ce
            ^ (Co << 1 as ::core::ffi::c_int
                ^ Co >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Do = Ci
            ^ (Cu << 1 as ::core::ffi::c_int
                ^ Cu >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Du = Co
            ^ (Ca << 1 as ::core::ffi::c_int
                ^ Ca >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
        Eba ^= Da;
        Bba = Eba;
        Ege ^= De;
        Bbe = Ege << 44 as ::core::ffi::c_int
            ^ Ege >> 64 as ::core::ffi::c_int - 44 as ::core::ffi::c_int;
        Eki ^= Di;
        Bbi = Eki << 43 as ::core::ffi::c_int
            ^ Eki >> 64 as ::core::ffi::c_int - 43 as ::core::ffi::c_int;
        Emo ^= Do;
        Bbo = Emo << 21 as ::core::ffi::c_int
            ^ Emo >> 64 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
        Esu ^= Du;
        Bbu = Esu << 14 as ::core::ffi::c_int
            ^ Esu >> 64 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
        Aba = Bba ^ (Bbe | Bbi);
        Aba ^= KeccakF1600RoundConstants[23 as ::core::ffi::c_int as usize];
        Abe = Bbe ^ (!Bbi | Bbo);
        Abi = Bbi ^ Bbo & Bbu;
        Abo = Bbo ^ (Bbu | Bba);
        Abu = Bbu ^ Bba & Bbe;
        Ebo ^= Do;
        Bga = Ebo << 28 as ::core::ffi::c_int
            ^ Ebo >> 64 as ::core::ffi::c_int - 28 as ::core::ffi::c_int;
        Egu ^= Du;
        Bge = Egu << 20 as ::core::ffi::c_int
            ^ Egu >> 64 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
        Eka ^= Da;
        Bgi = Eka << 3 as ::core::ffi::c_int
            ^ Eka >> 64 as ::core::ffi::c_int - 3 as ::core::ffi::c_int;
        Eme ^= De;
        Bgo = Eme << 45 as ::core::ffi::c_int
            ^ Eme >> 64 as ::core::ffi::c_int - 45 as ::core::ffi::c_int;
        Esi ^= Di;
        Bgu = Esi << 61 as ::core::ffi::c_int
            ^ Esi >> 64 as ::core::ffi::c_int - 61 as ::core::ffi::c_int;
        Aga = Bga ^ (Bge | Bgi);
        Age = Bge ^ Bgi & Bgo;
        Agi = Bgi ^ (Bgo | !Bgu);
        Ago = Bgo ^ (Bgu | Bga);
        Agu = Bgu ^ Bga & Bge;
        Ebe ^= De;
        Bka = Ebe << 1 as ::core::ffi::c_int
            ^ Ebe >> 64 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        Egi ^= Di;
        Bke = Egi << 6 as ::core::ffi::c_int
            ^ Egi >> 64 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
        Eko ^= Do;
        Bki = Eko << 25 as ::core::ffi::c_int
            ^ Eko >> 64 as ::core::ffi::c_int - 25 as ::core::ffi::c_int;
        Emu ^= Du;
        Bko = Emu << 8 as ::core::ffi::c_int
            ^ Emu >> 64 as ::core::ffi::c_int - 8 as ::core::ffi::c_int;
        Esa ^= Da;
        Bku = Esa << 18 as ::core::ffi::c_int
            ^ Esa >> 64 as ::core::ffi::c_int - 18 as ::core::ffi::c_int;
        Aka = Bka ^ (Bke | Bki);
        Ake = Bke ^ Bki & Bko;
        Aki = Bki ^ !Bko & Bku;
        Ako = !Bko ^ (Bku | Bka);
        Aku = Bku ^ Bka & Bke;
        Ebu ^= Du;
        Bma = Ebu << 27 as ::core::ffi::c_int
            ^ Ebu >> 64 as ::core::ffi::c_int - 27 as ::core::ffi::c_int;
        Ega ^= Da;
        Bme = Ega << 36 as ::core::ffi::c_int
            ^ Ega >> 64 as ::core::ffi::c_int - 36 as ::core::ffi::c_int;
        Eke ^= De;
        Bmi = Eke << 10 as ::core::ffi::c_int
            ^ Eke >> 64 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
        Emi ^= Di;
        Bmo = Emi << 15 as ::core::ffi::c_int
            ^ Emi >> 64 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
        Eso ^= Do;
        Bmu = Eso << 56 as ::core::ffi::c_int
            ^ Eso >> 64 as ::core::ffi::c_int - 56 as ::core::ffi::c_int;
        Ama = Bma ^ Bme & Bmi;
        Ame = Bme ^ (Bmi | Bmo);
        Ami = Bmi ^ (!Bmo | Bmu);
        Amo = !Bmo ^ Bmu & Bma;
        Amu = Bmu ^ (Bma | Bme);
        Ebi ^= Di;
        Bsa = Ebi << 62 as ::core::ffi::c_int
            ^ Ebi >> 64 as ::core::ffi::c_int - 62 as ::core::ffi::c_int;
        Ego ^= Do;
        Bse = Ego << 55 as ::core::ffi::c_int
            ^ Ego >> 64 as ::core::ffi::c_int - 55 as ::core::ffi::c_int;
        Eku ^= Du;
        Bsi = Eku << 39 as ::core::ffi::c_int
            ^ Eku >> 64 as ::core::ffi::c_int - 39 as ::core::ffi::c_int;
        Ema ^= Da;
        Bso = Ema << 41 as ::core::ffi::c_int
            ^ Ema >> 64 as ::core::ffi::c_int - 41 as ::core::ffi::c_int;
        Ese ^= De;
        Bsu = Ese << 2 as ::core::ffi::c_int
            ^ Ese >> 64 as ::core::ffi::c_int - 2 as ::core::ffi::c_int;
        Asa = Bsa ^ !Bse & Bsi;
        Ase = !Bse ^ (Bsi | Bso);
        Asi = Bsi ^ Bso & Bsu;
        Aso = Bso ^ (Bsu | Bsa);
        Asu = Bsu ^ Bsa & Bse;
        inDataAsLanes = inDataAsLanes.offset(laneCount as isize);
        dataByteLen =
            dataByteLen.wrapping_sub(laneCount.wrapping_mul(8 as ::core::ffi::c_uint) as size_t);
    }
    *stateAsLanes.offset(0 as ::core::ffi::c_int as isize) = Aba;
    *stateAsLanes.offset(1 as ::core::ffi::c_int as isize) = Abe;
    *stateAsLanes.offset(2 as ::core::ffi::c_int as isize) = Abi;
    *stateAsLanes.offset(3 as ::core::ffi::c_int as isize) = Abo;
    *stateAsLanes.offset(4 as ::core::ffi::c_int as isize) = Abu;
    *stateAsLanes.offset(5 as ::core::ffi::c_int as isize) = Aga;
    *stateAsLanes.offset(6 as ::core::ffi::c_int as isize) = Age;
    *stateAsLanes.offset(7 as ::core::ffi::c_int as isize) = Agi;
    *stateAsLanes.offset(8 as ::core::ffi::c_int as isize) = Ago;
    *stateAsLanes.offset(9 as ::core::ffi::c_int as isize) = Agu;
    *stateAsLanes.offset(10 as ::core::ffi::c_int as isize) = Aka;
    *stateAsLanes.offset(11 as ::core::ffi::c_int as isize) = Ake;
    *stateAsLanes.offset(12 as ::core::ffi::c_int as isize) = Aki;
    *stateAsLanes.offset(13 as ::core::ffi::c_int as isize) = Ako;
    *stateAsLanes.offset(14 as ::core::ffi::c_int as isize) = Aku;
    *stateAsLanes.offset(15 as ::core::ffi::c_int as isize) = Ama;
    *stateAsLanes.offset(16 as ::core::ffi::c_int as isize) = Ame;
    *stateAsLanes.offset(17 as ::core::ffi::c_int as isize) = Ami;
    *stateAsLanes.offset(18 as ::core::ffi::c_int as isize) = Amo;
    *stateAsLanes.offset(19 as ::core::ffi::c_int as isize) = Amu;
    *stateAsLanes.offset(20 as ::core::ffi::c_int as isize) = Asa;
    *stateAsLanes.offset(21 as ::core::ffi::c_int as isize) = Ase;
    *stateAsLanes.offset(22 as ::core::ffi::c_int as isize) = Asi;
    *stateAsLanes.offset(23 as ::core::ffi::c_int as isize) = Aso;
    *stateAsLanes.offset(24 as ::core::ffi::c_int as isize) = Asu;
    return originalDataByteLen.wrapping_sub(dataByteLen);
}
