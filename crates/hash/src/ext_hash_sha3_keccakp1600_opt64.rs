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
pub type UINT8 = ::core::ffi::c_uchar;
pub type UINT64 = ::core::ffi::c_ulonglong;
static KeccakF1600RoundConstants: php_zend_helpers::SyncStatic<[UINT64; 24]> = php_zend_helpers::SyncStatic([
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
]);


















