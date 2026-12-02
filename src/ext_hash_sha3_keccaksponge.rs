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
    fn KeccakP1600_Initialize(state: *mut ::core::ffi::c_void);
    fn KeccakP1600_AddBytes(
        state: *mut ::core::ffi::c_void,
        data: *const ::core::ffi::c_uchar,
        offset: ::core::ffi::c_uint,
        length: ::core::ffi::c_uint,
    );
    fn KeccakP1600_Permute_12rounds(state: *mut ::core::ffi::c_void);
    fn KeccakP1600_Permute_24rounds(state: *mut ::core::ffi::c_void);
    fn KeccakP1600_ExtractBytes(
        state: *const ::core::ffi::c_void,
        data: *mut ::core::ffi::c_uchar,
        offset: ::core::ffi::c_uint,
        length: ::core::ffi::c_uint,
    );
    fn KeccakF1600_FastLoop_Absorb(
        state: *mut ::core::ffi::c_void,
        laneCount: ::core::ffi::c_uint,
        data: *const ::core::ffi::c_uchar,
        dataByteLen: size_t,
    ) -> size_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct KeccakWidth1600_12rounds_SpongeInstanceStruct {
    pub state: [::core::ffi::c_uchar; 200],
    pub rate: ::core::ffi::c_uint,
    pub byteIOIndex: ::core::ffi::c_uint,
    pub squeezing: ::core::ffi::c_int,
}
pub type KeccakWidth1600_12rounds_SpongeInstance = KeccakWidth1600_12rounds_SpongeInstanceStruct;
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_Sponge(
    mut rate: ::core::ffi::c_uint,
    mut capacity: ::core::ffi::c_uint,
    mut input: *const ::core::ffi::c_uchar,
    mut inputByteLen: size_t,
    mut suffix: ::core::ffi::c_uchar,
    mut output: *mut ::core::ffi::c_uchar,
    mut outputByteLen: size_t,
) -> ::core::ffi::c_int {
    let mut state: [::core::ffi::c_uchar; 200] = [0; 200];
    let mut partialBlock: ::core::ffi::c_uint = 0;
    let mut curInput: *const ::core::ffi::c_uchar = input;
    let mut curOutput: *mut ::core::ffi::c_uchar = output;
    let mut rateInBytes: ::core::ffi::c_uint = rate.wrapping_div(8 as ::core::ffi::c_uint);
    if rate.wrapping_add(capacity) != SnP_width as ::core::ffi::c_uint {
        return 1 as ::core::ffi::c_int;
    }
    if rate <= 0 as ::core::ffi::c_uint
        || rate > SnP_width as ::core::ffi::c_uint
        || rate.wrapping_rem(8 as ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint
    {
        return 1 as ::core::ffi::c_int;
    }
    if suffix as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }
    KeccakP1600_Initialize(&raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void);
    if rateInBytes.wrapping_rem((SnP_width / 200 as ::core::ffi::c_int) as ::core::ffi::c_uint)
        == 0 as ::core::ffi::c_uint
        && inputByteLen >= rateInBytes as size_t
    {
        let mut j: size_t = 0;
        j = KeccakF1600_FastLoop_Absorb(
            &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            rateInBytes
                .wrapping_div((SnP_width / 200 as ::core::ffi::c_int) as ::core::ffi::c_uint),
            curInput,
            inputByteLen,
        );
        curInput = curInput.offset(j as isize);
        inputByteLen = inputByteLen.wrapping_sub(j);
    }
    while inputByteLen >= rateInBytes as size_t {
        KeccakP1600_AddBytes(
            &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            curInput,
            0 as ::core::ffi::c_uint,
            rateInBytes,
        );
        KeccakP1600_Permute_24rounds(
            &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        );
        curInput = curInput.offset(rateInBytes as isize);
        inputByteLen = inputByteLen.wrapping_sub(rateInBytes as size_t);
    }
    partialBlock = inputByteLen as ::core::ffi::c_uint;
    KeccakP1600_AddBytes(
        &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        curInput,
        0 as ::core::ffi::c_uint,
        partialBlock,
    );
    let ref mut fresh0 =
        *(&raw mut state as *mut ::core::ffi::c_uchar).offset(partialBlock as isize);
    *fresh0 =
        (*fresh0 as ::core::ffi::c_int ^ suffix as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    if suffix as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int
        && partialBlock == rateInBytes.wrapping_sub(1 as ::core::ffi::c_uint)
    {
        KeccakP1600_Permute_24rounds(
            &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        );
    }
    let ref mut fresh1 = *(&raw mut state as *mut ::core::ffi::c_uchar)
        .offset(rateInBytes.wrapping_sub(1 as ::core::ffi::c_uint) as isize);
    *fresh1 = (*fresh1 as ::core::ffi::c_int ^ 0x80 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    KeccakP1600_Permute_24rounds(
        &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    while outputByteLen > rateInBytes as size_t {
        KeccakP1600_ExtractBytes(
            &raw mut state as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            curOutput,
            0 as ::core::ffi::c_uint,
            rateInBytes,
        );
        KeccakP1600_Permute_24rounds(
            &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        );
        curOutput = curOutput.offset(rateInBytes as isize);
        outputByteLen = outputByteLen.wrapping_sub(rateInBytes as size_t);
    }
    partialBlock = outputByteLen as ::core::ffi::c_uint;
    KeccakP1600_ExtractBytes(
        &raw mut state as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        curOutput,
        0 as ::core::ffi::c_uint,
        partialBlock,
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_SpongeInitialize(
    mut instance: *mut KeccakWidth1600_SpongeInstance,
    mut rate: ::core::ffi::c_uint,
    mut capacity: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    if rate.wrapping_add(capacity) != SnP_width as ::core::ffi::c_uint {
        return 1 as ::core::ffi::c_int;
    }
    if rate <= 0 as ::core::ffi::c_uint
        || rate > SnP_width as ::core::ffi::c_uint
        || rate.wrapping_rem(8 as ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint
    {
        return 1 as ::core::ffi::c_int;
    }
    KeccakP1600_Initialize(
        &raw mut (*instance).state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    (*instance).rate = rate;
    (*instance).byteIOIndex = 0 as ::core::ffi::c_uint;
    (*instance).squeezing = 0 as ::core::ffi::c_int;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_SpongeAbsorb(
    mut instance: *mut KeccakWidth1600_SpongeInstance,
    mut data: *const ::core::ffi::c_uchar,
    mut dataByteLen: size_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut partialBlock: ::core::ffi::c_uint = 0;
    let mut curData: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut rateInBytes: ::core::ffi::c_uint =
        (*instance).rate.wrapping_div(8 as ::core::ffi::c_uint);
    if (*instance).squeezing != 0 {
        return 1 as ::core::ffi::c_int;
    }
    i = 0 as size_t;
    curData = data;
    while i < dataByteLen {
        if (*instance).byteIOIndex == 0 as ::core::ffi::c_uint
            && dataByteLen.wrapping_sub(i) >= rateInBytes as size_t
        {
            if rateInBytes
                .wrapping_rem((SnP_width / 200 as ::core::ffi::c_int) as ::core::ffi::c_uint)
                == 0 as ::core::ffi::c_uint
            {
                j = KeccakF1600_FastLoop_Absorb(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_void,
                    rateInBytes.wrapping_div(
                        (SnP_width / 200 as ::core::ffi::c_int) as ::core::ffi::c_uint,
                    ),
                    curData,
                    dataByteLen.wrapping_sub(i),
                );
                i = i.wrapping_add(j);
                curData = curData.offset(j as isize);
            } else {
                j = dataByteLen.wrapping_sub(i);
                while j >= rateInBytes as size_t {
                    KeccakP1600_AddBytes(
                        &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                            as *mut ::core::ffi::c_void,
                        curData,
                        0 as ::core::ffi::c_uint,
                        rateInBytes,
                    );
                    KeccakP1600_Permute_24rounds(
                        &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                            as *mut ::core::ffi::c_void,
                    );
                    curData = curData.offset(rateInBytes as isize);
                    j = j.wrapping_sub(rateInBytes as size_t);
                }
                i = dataByteLen.wrapping_sub(j);
            }
        } else {
            if dataByteLen.wrapping_sub(i)
                > rateInBytes.wrapping_sub((*instance).byteIOIndex) as size_t
            {
                partialBlock = rateInBytes.wrapping_sub((*instance).byteIOIndex);
            } else {
                partialBlock = dataByteLen.wrapping_sub(i) as ::core::ffi::c_uint;
            }
            i = i.wrapping_add(partialBlock as size_t);
            KeccakP1600_AddBytes(
                &raw mut (*instance).state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
                curData,
                (*instance).byteIOIndex,
                partialBlock,
            );
            curData = curData.offset(partialBlock as isize);
            (*instance).byteIOIndex = (*instance).byteIOIndex.wrapping_add(partialBlock);
            if (*instance).byteIOIndex == rateInBytes {
                KeccakP1600_Permute_24rounds(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_void,
                );
                (*instance).byteIOIndex = 0 as ::core::ffi::c_uint;
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_SpongeAbsorbLastFewBits(
    mut instance: *mut KeccakWidth1600_SpongeInstance,
    mut delimitedData: ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    let mut rateInBytes: ::core::ffi::c_uint =
        (*instance).rate.wrapping_div(8 as ::core::ffi::c_uint);
    if delimitedData as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }
    if (*instance).squeezing != 0 {
        return 1 as ::core::ffi::c_int;
    }
    let ref mut fresh2 = *(&raw mut (*instance).state as *mut ::core::ffi::c_uchar)
        .offset((*instance).byteIOIndex as isize);
    *fresh2 = (*fresh2 as ::core::ffi::c_int ^ delimitedData as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    if delimitedData as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int
        && (*instance).byteIOIndex == rateInBytes.wrapping_sub(1 as ::core::ffi::c_uint)
    {
        KeccakP1600_Permute_24rounds(
            &raw mut (*instance).state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        );
    }
    let ref mut fresh3 = *(&raw mut (*instance).state as *mut ::core::ffi::c_uchar)
        .offset(rateInBytes.wrapping_sub(1 as ::core::ffi::c_uint) as isize);
    *fresh3 = (*fresh3 as ::core::ffi::c_int ^ 0x80 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    KeccakP1600_Permute_24rounds(
        &raw mut (*instance).state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    (*instance).byteIOIndex = 0 as ::core::ffi::c_uint;
    (*instance).squeezing = 1 as ::core::ffi::c_int;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_SpongeSqueeze(
    mut instance: *mut KeccakWidth1600_SpongeInstance,
    mut data: *mut ::core::ffi::c_uchar,
    mut dataByteLen: size_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut partialBlock: ::core::ffi::c_uint = 0;
    let mut rateInBytes: ::core::ffi::c_uint =
        (*instance).rate.wrapping_div(8 as ::core::ffi::c_uint);
    let mut curData: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    if (*instance).squeezing == 0 {
        KeccakWidth1600_SpongeAbsorbLastFewBits(instance, 0x1 as ::core::ffi::c_uchar);
    }
    i = 0 as size_t;
    curData = data;
    while i < dataByteLen {
        if (*instance).byteIOIndex == rateInBytes
            && dataByteLen.wrapping_sub(i) >= rateInBytes as size_t
        {
            j = dataByteLen.wrapping_sub(i);
            while j >= rateInBytes as size_t {
                KeccakP1600_Permute_24rounds(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_void,
                );
                KeccakP1600_ExtractBytes(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    curData,
                    0 as ::core::ffi::c_uint,
                    rateInBytes,
                );
                curData = curData.offset(rateInBytes as isize);
                j = j.wrapping_sub(rateInBytes as size_t);
            }
            i = dataByteLen.wrapping_sub(j);
        } else {
            if (*instance).byteIOIndex == rateInBytes {
                KeccakP1600_Permute_24rounds(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_void,
                );
                (*instance).byteIOIndex = 0 as ::core::ffi::c_uint;
            }
            if dataByteLen.wrapping_sub(i)
                > rateInBytes.wrapping_sub((*instance).byteIOIndex) as size_t
            {
                partialBlock = rateInBytes.wrapping_sub((*instance).byteIOIndex);
            } else {
                partialBlock = dataByteLen.wrapping_sub(i) as ::core::ffi::c_uint;
            }
            i = i.wrapping_add(partialBlock as size_t);
            KeccakP1600_ExtractBytes(
                &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                curData,
                (*instance).byteIOIndex,
                partialBlock,
            );
            curData = curData.offset(partialBlock as isize);
            (*instance).byteIOIndex = (*instance).byteIOIndex.wrapping_add(partialBlock);
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_12rounds_Sponge(
    mut rate: ::core::ffi::c_uint,
    mut capacity: ::core::ffi::c_uint,
    mut input: *const ::core::ffi::c_uchar,
    mut inputByteLen: size_t,
    mut suffix: ::core::ffi::c_uchar,
    mut output: *mut ::core::ffi::c_uchar,
    mut outputByteLen: size_t,
) -> ::core::ffi::c_int {
    let mut state: [::core::ffi::c_uchar; 200] = [0; 200];
    let mut partialBlock: ::core::ffi::c_uint = 0;
    let mut curInput: *const ::core::ffi::c_uchar = input;
    let mut curOutput: *mut ::core::ffi::c_uchar = output;
    let mut rateInBytes: ::core::ffi::c_uint = rate.wrapping_div(8 as ::core::ffi::c_uint);
    if rate.wrapping_add(capacity) != SnP_width_0 as ::core::ffi::c_uint {
        return 1 as ::core::ffi::c_int;
    }
    if rate <= 0 as ::core::ffi::c_uint
        || rate > SnP_width_0 as ::core::ffi::c_uint
        || rate.wrapping_rem(8 as ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint
    {
        return 1 as ::core::ffi::c_int;
    }
    if suffix as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }
    KeccakP1600_Initialize(&raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void);
    while inputByteLen >= rateInBytes as size_t {
        KeccakP1600_AddBytes(
            &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
            curInput,
            0 as ::core::ffi::c_uint,
            rateInBytes,
        );
        KeccakP1600_Permute_12rounds(
            &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        );
        curInput = curInput.offset(rateInBytes as isize);
        inputByteLen = inputByteLen.wrapping_sub(rateInBytes as size_t);
    }
    partialBlock = inputByteLen as ::core::ffi::c_uint;
    KeccakP1600_AddBytes(
        &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        curInput,
        0 as ::core::ffi::c_uint,
        partialBlock,
    );
    let ref mut fresh4 =
        *(&raw mut state as *mut ::core::ffi::c_uchar).offset(partialBlock as isize);
    *fresh4 =
        (*fresh4 as ::core::ffi::c_int ^ suffix as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    if suffix as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int
        && partialBlock == rateInBytes.wrapping_sub(1 as ::core::ffi::c_uint)
    {
        KeccakP1600_Permute_12rounds(
            &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        );
    }
    let ref mut fresh5 = *(&raw mut state as *mut ::core::ffi::c_uchar)
        .offset(rateInBytes.wrapping_sub(1 as ::core::ffi::c_uint) as isize);
    *fresh5 = (*fresh5 as ::core::ffi::c_int ^ 0x80 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    KeccakP1600_Permute_12rounds(
        &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    while outputByteLen > rateInBytes as size_t {
        KeccakP1600_ExtractBytes(
            &raw mut state as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
            curOutput,
            0 as ::core::ffi::c_uint,
            rateInBytes,
        );
        KeccakP1600_Permute_12rounds(
            &raw mut state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        );
        curOutput = curOutput.offset(rateInBytes as isize);
        outputByteLen = outputByteLen.wrapping_sub(rateInBytes as size_t);
    }
    partialBlock = outputByteLen as ::core::ffi::c_uint;
    KeccakP1600_ExtractBytes(
        &raw mut state as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        curOutput,
        0 as ::core::ffi::c_uint,
        partialBlock,
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_12rounds_SpongeInitialize(
    mut instance: *mut KeccakWidth1600_12rounds_SpongeInstance,
    mut rate: ::core::ffi::c_uint,
    mut capacity: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    if rate.wrapping_add(capacity) != SnP_width_0 as ::core::ffi::c_uint {
        return 1 as ::core::ffi::c_int;
    }
    if rate <= 0 as ::core::ffi::c_uint
        || rate > SnP_width_0 as ::core::ffi::c_uint
        || rate.wrapping_rem(8 as ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint
    {
        return 1 as ::core::ffi::c_int;
    }
    KeccakP1600_Initialize(
        &raw mut (*instance).state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    (*instance).rate = rate;
    (*instance).byteIOIndex = 0 as ::core::ffi::c_uint;
    (*instance).squeezing = 0 as ::core::ffi::c_int;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_12rounds_SpongeAbsorb(
    mut instance: *mut KeccakWidth1600_12rounds_SpongeInstance,
    mut data: *const ::core::ffi::c_uchar,
    mut dataByteLen: size_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut partialBlock: ::core::ffi::c_uint = 0;
    let mut curData: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut rateInBytes: ::core::ffi::c_uint =
        (*instance).rate.wrapping_div(8 as ::core::ffi::c_uint);
    if (*instance).squeezing != 0 {
        return 1 as ::core::ffi::c_int;
    }
    i = 0 as size_t;
    curData = data;
    while i < dataByteLen {
        if (*instance).byteIOIndex == 0 as ::core::ffi::c_uint
            && dataByteLen.wrapping_sub(i) >= rateInBytes as size_t
        {
            j = dataByteLen.wrapping_sub(i);
            while j >= rateInBytes as size_t {
                KeccakP1600_AddBytes(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_void,
                    curData,
                    0 as ::core::ffi::c_uint,
                    rateInBytes,
                );
                KeccakP1600_Permute_12rounds(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_void,
                );
                curData = curData.offset(rateInBytes as isize);
                j = j.wrapping_sub(rateInBytes as size_t);
            }
            i = dataByteLen.wrapping_sub(j);
        } else {
            if dataByteLen.wrapping_sub(i)
                > rateInBytes.wrapping_sub((*instance).byteIOIndex) as size_t
            {
                partialBlock = rateInBytes.wrapping_sub((*instance).byteIOIndex);
            } else {
                partialBlock = dataByteLen.wrapping_sub(i) as ::core::ffi::c_uint;
            }
            i = i.wrapping_add(partialBlock as size_t);
            KeccakP1600_AddBytes(
                &raw mut (*instance).state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
                curData,
                (*instance).byteIOIndex,
                partialBlock,
            );
            curData = curData.offset(partialBlock as isize);
            (*instance).byteIOIndex = (*instance).byteIOIndex.wrapping_add(partialBlock);
            if (*instance).byteIOIndex == rateInBytes {
                KeccakP1600_Permute_12rounds(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_void,
                );
                (*instance).byteIOIndex = 0 as ::core::ffi::c_uint;
            }
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_12rounds_SpongeAbsorbLastFewBits(
    mut instance: *mut KeccakWidth1600_12rounds_SpongeInstance,
    mut delimitedData: ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    let mut rateInBytes: ::core::ffi::c_uint =
        (*instance).rate.wrapping_div(8 as ::core::ffi::c_uint);
    if delimitedData as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }
    if (*instance).squeezing != 0 {
        return 1 as ::core::ffi::c_int;
    }
    let ref mut fresh6 = *(&raw mut (*instance).state as *mut ::core::ffi::c_uchar)
        .offset((*instance).byteIOIndex as isize);
    *fresh6 = (*fresh6 as ::core::ffi::c_int ^ delimitedData as ::core::ffi::c_int)
        as ::core::ffi::c_uchar;
    if delimitedData as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int
        && (*instance).byteIOIndex == rateInBytes.wrapping_sub(1 as ::core::ffi::c_uint)
    {
        KeccakP1600_Permute_12rounds(
            &raw mut (*instance).state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        );
    }
    let ref mut fresh7 = *(&raw mut (*instance).state as *mut ::core::ffi::c_uchar)
        .offset(rateInBytes.wrapping_sub(1 as ::core::ffi::c_uint) as isize);
    *fresh7 = (*fresh7 as ::core::ffi::c_int ^ 0x80 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    KeccakP1600_Permute_12rounds(
        &raw mut (*instance).state as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
    );
    (*instance).byteIOIndex = 0 as ::core::ffi::c_uint;
    (*instance).squeezing = 1 as ::core::ffi::c_int;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_12rounds_SpongeSqueeze(
    mut instance: *mut KeccakWidth1600_12rounds_SpongeInstance,
    mut data: *mut ::core::ffi::c_uchar,
    mut dataByteLen: size_t,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    let mut partialBlock: ::core::ffi::c_uint = 0;
    let mut rateInBytes: ::core::ffi::c_uint =
        (*instance).rate.wrapping_div(8 as ::core::ffi::c_uint);
    let mut curData: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    if (*instance).squeezing == 0 {
        KeccakWidth1600_12rounds_SpongeAbsorbLastFewBits(instance, 0x1 as ::core::ffi::c_uchar);
    }
    i = 0 as size_t;
    curData = data;
    while i < dataByteLen {
        if (*instance).byteIOIndex == rateInBytes
            && dataByteLen.wrapping_sub(i) >= rateInBytes as size_t
        {
            j = dataByteLen.wrapping_sub(i);
            while j >= rateInBytes as size_t {
                KeccakP1600_Permute_12rounds(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_void,
                );
                KeccakP1600_ExtractBytes(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *const ::core::ffi::c_void,
                    curData,
                    0 as ::core::ffi::c_uint,
                    rateInBytes,
                );
                curData = curData.offset(rateInBytes as isize);
                j = j.wrapping_sub(rateInBytes as size_t);
            }
            i = dataByteLen.wrapping_sub(j);
        } else {
            if (*instance).byteIOIndex == rateInBytes {
                KeccakP1600_Permute_12rounds(
                    &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                        as *mut ::core::ffi::c_void,
                );
                (*instance).byteIOIndex = 0 as ::core::ffi::c_uint;
            }
            if dataByteLen.wrapping_sub(i)
                > rateInBytes.wrapping_sub((*instance).byteIOIndex) as size_t
            {
                partialBlock = rateInBytes.wrapping_sub((*instance).byteIOIndex);
            } else {
                partialBlock = dataByteLen.wrapping_sub(i) as ::core::ffi::c_uint;
            }
            i = i.wrapping_add(partialBlock as size_t);
            KeccakP1600_ExtractBytes(
                &raw mut (*instance).state as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                curData,
                (*instance).byteIOIndex,
                partialBlock,
            );
            curData = curData.offset(partialBlock as isize);
            (*instance).byteIOIndex = (*instance).byteIOIndex.wrapping_add(partialBlock);
        }
    }
    return 0 as ::core::ffi::c_int;
}
pub const SnP_width: ::core::ffi::c_int = 1600 as ::core::ffi::c_int;
pub const SnP_width_0: ::core::ffi::c_int = 1600 as ::core::ffi::c_int;
