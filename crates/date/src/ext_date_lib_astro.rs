// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _ttinfo {
    _private: [u8; 0],
}

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
#[repr(C)]
pub struct _tlinfo {
    _private: [u8; 0],
}

extern "C" {
    fn acos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn atan2(__y: ::core::ffi::c_double, __x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn timelib_update_ts(time: *mut timelib_time, tzi: *mut timelib_tzinfo);
    fn timelib_time_ctor() -> *mut timelib_time;
    fn timelib_time_dtor(t: *mut timelib_time);
}
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type timelib_sll = ::core::ffi::c_longlong;
pub type ttinfo = _ttinfo;
pub type tlinfo = _tlinfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _tlocinfo {
    pub country_code: [::core::ffi::c_char; 3],
    pub latitude: ::core::ffi::c_double,
    pub longitude: ::core::ffi::c_double,
    pub comments: *mut ::core::ffi::c_char,
}
pub type tlocinfo = _tlocinfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_posix_trans_info {
    pub type_0: ::core::ffi::c_int,
    pub c2rust_unnamed: C2RustUnnamed,
    pub hour: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub days: ::core::ffi::c_int,
    pub mwd: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub month: ::core::ffi::c_int,
    pub week: ::core::ffi::c_int,
    pub dow: ::core::ffi::c_int,
}
pub type timelib_posix_trans_info = _timelib_posix_trans_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_posix_str {
    pub std: *mut ::core::ffi::c_char,
    pub std_offset: timelib_sll,
    pub dst: *mut ::core::ffi::c_char,
    pub dst_offset: timelib_sll,
    pub dst_begin: *mut timelib_posix_trans_info,
    pub dst_end: *mut timelib_posix_trans_info,
    pub type_index_std_type: ::core::ffi::c_int,
    pub type_index_dst_type: ::core::ffi::c_int,
}
pub type timelib_posix_str = _timelib_posix_str;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_tzinfo {
    pub name: *mut ::core::ffi::c_char,
    pub _bit32: C2RustUnnamed_2,
    pub bit64: C2RustUnnamed_1,
    pub trans: *mut int64_t,
    pub trans_idx: *mut ::core::ffi::c_uchar,
    pub type_0: *mut ttinfo,
    pub timezone_abbr: *mut ::core::ffi::c_char,
    pub leap_times: *mut tlinfo,
    pub bc: ::core::ffi::c_uchar,
    pub location: tlocinfo,
    pub posix_string: *mut ::core::ffi::c_char,
    pub posix_info: *mut timelib_posix_str,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub ttisgmtcnt: uint64_t,
    pub ttisstdcnt: uint64_t,
    pub leapcnt: uint64_t,
    pub timecnt: uint64_t,
    pub typecnt: uint64_t,
    pub charcnt: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub ttisgmtcnt: uint32_t,
    pub ttisstdcnt: uint32_t,
    pub leapcnt: uint32_t,
    pub timecnt: uint32_t,
    pub typecnt: uint32_t,
    pub charcnt: uint32_t,
}
pub type timelib_tzinfo = _timelib_tzinfo;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_rel_time {
    pub y: timelib_sll,
    pub m: timelib_sll,
    pub d: timelib_sll,
    pub h: timelib_sll,
    pub i: timelib_sll,
    pub s: timelib_sll,
    pub us: timelib_sll,
    pub weekday: ::core::ffi::c_int,
    pub weekday_behavior: ::core::ffi::c_int,
    pub first_last_day_of: ::core::ffi::c_int,
    pub invert: ::core::ffi::c_int,
    pub days: timelib_sll,
    pub special: C2RustUnnamed_3,
    pub have_weekday_relative: ::core::ffi::c_uint,
    pub have_special_relative: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub type_0: ::core::ffi::c_uint,
    pub amount: timelib_sll,
}
pub type timelib_rel_time = _timelib_rel_time;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_time {
    pub y: timelib_sll,
    pub m: timelib_sll,
    pub d: timelib_sll,
    pub h: timelib_sll,
    pub i: timelib_sll,
    pub s: timelib_sll,
    pub us: timelib_sll,
    pub z: ::core::ffi::c_int,
    pub tz_abbr: *mut ::core::ffi::c_char,
    pub tz_info: *mut timelib_tzinfo,
    pub dst: ::core::ffi::c_int,
    pub relative: timelib_rel_time,
    pub sse: timelib_sll,
    pub have_time: ::core::ffi::c_uint,
    pub have_date: ::core::ffi::c_uint,
    pub have_zone: ::core::ffi::c_uint,
    pub have_relative: ::core::ffi::c_uint,
    pub have_weeknr_day: ::core::ffi::c_uint,
    pub sse_uptodate: ::core::ffi::c_uint,
    pub tim_uptodate: ::core::ffi::c_uint,
    pub is_localtime: ::core::ffi::c_uint,
    pub zone_type: ::core::ffi::c_uint,
}
pub type timelib_time = _timelib_time;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384f64;
pub const RADEG: ::core::ffi::c_double = 180.0f64 / PI;
pub const DEGRAD: ::core::ffi::c_double = PI / 180.0f64;
pub const INV360: ::core::ffi::c_double = 1.0f64 / 360.0f64;
unsafe extern "C" fn astro_revolution(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    return x - 360.0f64 * floor(x * INV360);
}
unsafe extern "C" fn astro_rev180(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    return x - 360.0f64 * floor(x * INV360 + 0.5f64);
}
unsafe extern "C" fn astro_GMST0(mut d: ::core::ffi::c_double) -> ::core::ffi::c_double {
    let mut sidtim0: ::core::ffi::c_double = 0.;
    sidtim0 = astro_revolution(
        180.0f64 + 356.0470f64 + 282.9404f64 + (0.9856002585f64 + 4.70935E-5f64) * d,
    );
    return sidtim0;
}
unsafe extern "C" fn astro_sunpos(
    mut d: ::core::ffi::c_double,
    mut lon: *mut ::core::ffi::c_double,
    mut r: *mut ::core::ffi::c_double,
) {
    let mut M: ::core::ffi::c_double = 0.;
    let mut w: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut E: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut v: ::core::ffi::c_double = 0.;
    M = astro_revolution(356.0470f64 + 0.9856002585f64 * d);
    w = 282.9404f64 + 4.70935E-5f64 * d;
    e = 0.016709f64 - 1.151E-9f64 * d;
    E = M + e * RADEG * sin(M * DEGRAD) * (1.0f64 + e * cos(M * DEGRAD));
    x = cos(E * DEGRAD) - e;
    y = sqrt(1.0f64 - e * e) * sin(E * DEGRAD);
    *r = sqrt(x * x + y * y);
    v = RADEG * atan2(y, x);
    *lon = v + w;
    if *lon >= 360.0f64 {
        *lon -= 360.0f64;
    }
}
unsafe extern "C" fn astro_sun_RA_dec(
    mut d: ::core::ffi::c_double,
    mut RA: *mut ::core::ffi::c_double,
    mut dec: *mut ::core::ffi::c_double,
    mut r: *mut ::core::ffi::c_double,
) {
    let mut lon: ::core::ffi::c_double = 0.;
    let mut obl_ecl: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    astro_sunpos(d, &raw mut lon, r);
    x = *r * cos(lon * DEGRAD);
    y = *r * sin(lon * DEGRAD);
    obl_ecl = 23.4393f64 - 3.563E-7f64 * d;
    z = y * sin(obl_ecl * DEGRAD);
    y = y * cos(obl_ecl * DEGRAD);
    *RA = RADEG * atan2(y, x);
    *dec = RADEG * atan2(z, sqrt(x * x + y * y));
}
#[no_mangle]
pub unsafe extern "C" fn timelib_astro_rise_set_altitude(
    mut t_loc: *mut timelib_time,
    mut lon: ::core::ffi::c_double,
    mut lat: ::core::ffi::c_double,
    mut altit: ::core::ffi::c_double,
    mut upper_limb: ::core::ffi::c_int,
    mut h_rise: *mut ::core::ffi::c_double,
    mut h_set: *mut ::core::ffi::c_double,
    mut ts_rise: *mut timelib_sll,
    mut ts_set: *mut timelib_sll,
    mut ts_transit: *mut timelib_sll,
) -> ::core::ffi::c_int {
    let mut d: ::core::ffi::c_double = 0.;
    let mut sr: ::core::ffi::c_double = 0.;
    let mut sRA: ::core::ffi::c_double = 0.;
    let mut sdec: ::core::ffi::c_double = 0.;
    let mut sradius: ::core::ffi::c_double = 0.;
    let mut t: ::core::ffi::c_double = 0.;
    let mut tsouth: ::core::ffi::c_double = 0.;
    let mut sidtime: ::core::ffi::c_double = 0.;
    let mut t_utc: *mut timelib_time = ::core::ptr::null_mut::<timelib_time>();
    let mut timestamp: timelib_sll = 0;
    let mut old_sse: timelib_sll = 0;
    let mut rc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    old_sse = (*t_loc).sse;
    (*t_loc).h = 12 as timelib_sll;
    (*t_loc).s = 0 as timelib_sll;
    (*t_loc).i = (*t_loc).s;
    timelib_update_ts(t_loc, ::core::ptr::null_mut::<timelib_tzinfo>());
    t_utc = timelib_time_ctor();
    (*t_utc).y = (*t_loc).y;
    (*t_utc).m = (*t_loc).m;
    (*t_utc).d = (*t_loc).d;
    (*t_utc).s = 0 as timelib_sll;
    (*t_utc).i = (*t_utc).s;
    (*t_utc).h = (*t_utc).i;
    timelib_update_ts(t_utc, ::core::ptr::null_mut::<timelib_tzinfo>());
    timestamp = (*t_utc).sse;
    d = timelib_ts_to_j2000(timestamp) + 2 as ::core::ffi::c_int as ::core::ffi::c_double
        - lon / 360.0f64;
    sidtime = astro_revolution(astro_GMST0(d) + 180.0f64 + lon);
    astro_sun_RA_dec(d, &raw mut sRA, &raw mut sdec, &raw mut sr);
    tsouth = 12.0f64 - astro_rev180(sidtime - sRA) / 15.0f64;
    sradius = 0.2666f64 / sr;
    if php_zend_type_core::value_is_nonzero(upper_limb) {
        altit -= sradius;
    }
    let mut cost: ::core::ffi::c_double = 0.;
    cost = (sin(altit * DEGRAD) - sin(lat * DEGRAD) * sin(sdec * DEGRAD))
        / (cos(lat * DEGRAD) * cos(sdec * DEGRAD));
    *ts_transit = ((*t_utc).sse as ::core::ffi::c_double
        + tsouth * 3600 as ::core::ffi::c_int as ::core::ffi::c_double)
        as timelib_sll;
    if cost >= 1.0f64 {
        rc = -(1 as ::core::ffi::c_int);
        t = 0.0f64;
        *ts_set = ((*t_utc).sse as ::core::ffi::c_double
            + tsouth * 3600 as ::core::ffi::c_int as ::core::ffi::c_double)
            as timelib_sll;
        *ts_rise = *ts_set;
    } else if cost <= -1.0f64 {
        rc = 1 as ::core::ffi::c_int;
        t = 12.0f64;
        *ts_rise =
            (*t_loc).sse - (12 as ::core::ffi::c_int * 3600 as ::core::ffi::c_int) as timelib_sll;
        *ts_set =
            (*t_loc).sse + (12 as ::core::ffi::c_int * 3600 as ::core::ffi::c_int) as timelib_sll;
    } else {
        t = RADEG * acos(cost) / 15.0f64;
        *ts_rise = ((tsouth - t) * 3600 as ::core::ffi::c_int as ::core::ffi::c_double
            + (*t_utc).sse as ::core::ffi::c_double) as timelib_sll;
        *ts_set = ((tsouth + t) * 3600 as ::core::ffi::c_int as ::core::ffi::c_double
            + (*t_utc).sse as ::core::ffi::c_double) as timelib_sll;
        *h_rise = tsouth - t;
        *h_set = tsouth + t;
    }
    timelib_time_dtor(t_utc);
    (*t_loc).sse = old_sse;
    return rc;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_ts_to_julianday(mut ts: timelib_sll) -> ::core::ffi::c_double {
    let mut tmp: ::core::ffi::c_double = 0.;
    tmp = ts as ::core::ffi::c_double;
    tmp /= 86400 as ::core::ffi::c_int as ::core::ffi::c_double;
    tmp += 2440587.5f64;
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_ts_to_j2000(mut ts: timelib_sll) -> ::core::ffi::c_double {
    return timelib_ts_to_julianday(ts) - 2451545 as ::core::ffi::c_int as ::core::ffi::c_double;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
