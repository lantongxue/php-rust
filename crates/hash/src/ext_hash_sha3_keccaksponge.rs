#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(raw_ref_op)]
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
    rate: ::core::ffi::c_uint,
    capacity: ::core::ffi::c_uint,
    input: *const ::core::ffi::c_uchar,
    input_len: size_t,
    suffix: ::core::ffi::c_uchar,
    output: *mut ::core::ffi::c_uchar,
    output_len: size_t,
) -> ::core::ffi::c_int {
    use php_hash_algorithms::keccak::{
        sponge24_absorb, sponge24_initialize, sponge24_pad, sponge24_squeeze,
    };

    if php_zend_type_core::value_is_zero(suffix) {
        return 1;
    }
    let Some(mut state) = sponge24_initialize(rate, capacity) else {
        return 1;
    };
    let next = {
        let message = if php_zend_type_core::value_is_zero(input_len) {
            &[]
        } else {
            // The caller supplies initialized readable data.
            unsafe { ::core::slice::from_raw_parts(input, input_len) }
        };
        sponge24_absorb(&mut state, rate, 0, message)
    };
    let Some(next) = next else {
        return 1;
    };
    if !sponge24_pad(&mut state, rate, next, suffix) {
        return 1;
    }
    // Input is no longer borrowed: one-shot callers may reuse its memory
    // for output. Output storage need not already contain initialized bytes.
    let dest = if php_zend_type_core::value_is_zero(output_len) {
        &mut []
    } else {
        unsafe {
            ::core::slice::from_raw_parts_mut(
                output.cast::<::core::mem::MaybeUninit<u8>>(),
                output_len,
            )
        }
    };
    if sponge24_squeeze(&mut state, rate, 0, true, dest, |slot, byte| {
        slot.write(byte);
    }).is_none() {
        return 1;
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_SpongeInitialize(
    instance: *mut KeccakWidth1600_SpongeInstance,
    rate: ::core::ffi::c_uint,
    capacity: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let Some(state) = php_hash_algorithms::keccak::sponge24_initialize(rate, capacity) else {
        return 1;
    };
    // The caller may be initializing uninitialized storage.
    unsafe {
        instance.write(KeccakWidth1600_SpongeInstance {
            state,
            rate,
            byteIOIndex: 0,
            squeezing: 0,
        });
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_SpongeAbsorb(
    instance: *mut KeccakWidth1600_SpongeInstance,
    data: *const ::core::ffi::c_uchar,
    data_byte_len: size_t,
) -> ::core::ffi::c_int {
    let instance = unsafe { &mut *instance };
    if php_zend_type_core::value_is_nonzero(instance.squeezing) {
        return 1;
    }
    let input = if php_zend_type_core::value_is_zero(data_byte_len) {
        &[]
    } else {
        // The caller supplies a readable input buffer disjoint from the context.
        unsafe { ::core::slice::from_raw_parts(data, data_byte_len) }
    };
    let Some(next) = php_hash_algorithms::keccak::sponge24_absorb(
        &mut instance.state,
        instance.rate,
        instance.byteIOIndex,
        input,
    ) else {
        return 1;
    };
    instance.byteIOIndex = next;
    0
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_SpongeAbsorbLastFewBits(
    instance: *mut KeccakWidth1600_SpongeInstance,
    suffix: ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_zero(suffix) {
        return 1;
    }
    let instance = unsafe { &mut *instance };
    if php_zend_type_core::value_is_nonzero(instance.squeezing) || !php_hash_algorithms::keccak::sponge24_pad(
        &mut instance.state,
        instance.rate,
        instance.byteIOIndex,
        suffix,
    ) {
        return 1;
    }
    instance.byteIOIndex = 0;
    instance.squeezing = 1;
    0
}

#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_SpongeSqueeze(
    instance: *mut KeccakWidth1600_SpongeInstance,
    data: *mut ::core::ffi::c_uchar,
    data_byte_len: size_t,
) -> ::core::ffi::c_int {
    let instance = unsafe { &mut *instance };
    let output = if php_zend_type_core::value_is_zero(data_byte_len) {
        &mut []
    } else {
        // The caller supplies writable (not necessarily initialized) storage,
        // disjoint from the context.
        unsafe {
            ::core::slice::from_raw_parts_mut(data.cast::<::core::mem::MaybeUninit<u8>>(), data_byte_len)
        }
    };
    let Some(next) = php_hash_algorithms::keccak::sponge24_squeeze(
        &mut instance.state,
        instance.rate,
        instance.byteIOIndex,
        php_zend_type_core::value_is_nonzero(instance.squeezing),
        output,
        |slot, byte| { slot.write(byte); },
    ) else {
        return 1;
    };
    instance.byteIOIndex = next;
    if php_zend_type_core::value_is_zero(instance.squeezing) {
        instance.squeezing = 1;
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_12rounds_Sponge(
    rate: ::core::ffi::c_uint,
    capacity: ::core::ffi::c_uint,
    input: *const ::core::ffi::c_uchar,
    input_len: size_t,
    suffix: ::core::ffi::c_uchar,
    output: *mut ::core::ffi::c_uchar,
    output_len: size_t,
) -> ::core::ffi::c_int {
    use php_hash_algorithms::keccak::{
        sponge12_absorb, sponge12_initialize, sponge12_pad, sponge12_squeeze,
    };

    if php_zend_type_core::value_is_zero(suffix) {
        return 1;
    }
    let Some(mut state) = sponge12_initialize(rate, capacity) else {
        return 1;
    };
    let next = {
        let message = if php_zend_type_core::value_is_zero(input_len) {
            &[]
        } else {
            // The caller supplies initialized readable data.
            unsafe { ::core::slice::from_raw_parts(input, input_len) }
        };
        sponge12_absorb(&mut state, rate, 0, message)
    };
    let Some(next) = next else {
        return 1;
    };
    if !sponge12_pad(&mut state, rate, next, suffix) {
        return 1;
    }
    // Input is no longer borrowed: one-shot callers may reuse its memory
    // for output. Output storage need not already contain initialized bytes.
    let dest = if php_zend_type_core::value_is_zero(output_len) {
        &mut []
    } else {
        unsafe {
            ::core::slice::from_raw_parts_mut(
                output.cast::<::core::mem::MaybeUninit<u8>>(),
                output_len,
            )
        }
    };
    if sponge12_squeeze(&mut state, rate, 0, true, dest, |slot, byte| {
        slot.write(byte);
    }).is_none() {
        return 1;
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_12rounds_SpongeInitialize(
    instance: *mut KeccakWidth1600_12rounds_SpongeInstance,
    rate: ::core::ffi::c_uint,
    capacity: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let Some(state) = php_hash_algorithms::keccak::sponge12_initialize(rate, capacity) else {
        return 1;
    };
    // The caller may be initializing uninitialized storage.
    unsafe {
        instance.write(KeccakWidth1600_12rounds_SpongeInstance {
            state,
            rate,
            byteIOIndex: 0,
            squeezing: 0,
        });
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_12rounds_SpongeAbsorb(
    instance: *mut KeccakWidth1600_12rounds_SpongeInstance,
    data: *const ::core::ffi::c_uchar,
    data_byte_len: size_t,
) -> ::core::ffi::c_int {
    let instance = unsafe { &mut *instance };
    if php_zend_type_core::value_is_nonzero(instance.squeezing) {
        return 1;
    }
    let input = if php_zend_type_core::value_is_zero(data_byte_len) {
        &[]
    } else {
        // The caller supplies a readable input buffer disjoint from the context.
        unsafe { ::core::slice::from_raw_parts(data, data_byte_len) }
    };
    let Some(next) = php_hash_algorithms::keccak::sponge12_absorb(
        &mut instance.state,
        instance.rate,
        instance.byteIOIndex,
        input,
    ) else {
        return 1;
    };
    instance.byteIOIndex = next;
    0
}
#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_12rounds_SpongeAbsorbLastFewBits(
    instance: *mut KeccakWidth1600_12rounds_SpongeInstance,
    suffix: ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_zero(suffix) {
        return 1;
    }
    let instance = unsafe { &mut *instance };
    if php_zend_type_core::value_is_nonzero(instance.squeezing) || !php_hash_algorithms::keccak::sponge12_pad(
        &mut instance.state,
        instance.rate,
        instance.byteIOIndex,
        suffix,
    ) {
        return 1;
    }
    instance.byteIOIndex = 0;
    instance.squeezing = 1;
    0
}

#[no_mangle]
pub unsafe extern "C" fn KeccakWidth1600_12rounds_SpongeSqueeze(
    instance: *mut KeccakWidth1600_12rounds_SpongeInstance,
    data: *mut ::core::ffi::c_uchar,
    data_byte_len: size_t,
) -> ::core::ffi::c_int {
    let instance = unsafe { &mut *instance };
    let output = if php_zend_type_core::value_is_zero(data_byte_len) {
        &mut []
    } else {
        // The caller supplies writable (not necessarily initialized) storage,
        // disjoint from the context.
        unsafe {
            ::core::slice::from_raw_parts_mut(data.cast::<::core::mem::MaybeUninit<u8>>(), data_byte_len)
        }
    };
    let Some(next) = php_hash_algorithms::keccak::sponge12_squeeze(
        &mut instance.state,
        instance.rate,
        instance.byteIOIndex,
        php_zend_type_core::value_is_nonzero(instance.squeezing),
        output,
        |slot, byte| { slot.write(byte); },
    ) else {
        return 1;
    };
    instance.byteIOIndex = next;
    if php_zend_type_core::value_is_zero(instance.squeezing) {
        instance.squeezing = 1;
    }
    0
}
pub const SnP_width: ::core::ffi::c_int = 1600 as ::core::ffi::c_int;
pub const SnP_width_0: ::core::ffi::c_int = 1600 as ::core::ffi::c_int;
