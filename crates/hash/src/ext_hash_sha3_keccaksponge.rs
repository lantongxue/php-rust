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














pub const SnP_width: ::core::ffi::c_int = 1600 as ::core::ffi::c_int;
pub const SnP_width_0: ::core::ffi::c_int = 1600 as ::core::ffi::c_int;
