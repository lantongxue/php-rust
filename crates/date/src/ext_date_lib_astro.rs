// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _ttinfo = php_zend_layout::TtinfoV2;

// Opaque forward declaration (c2rust emitted this as an extern type,
// which is unstable on stable Rust; an empty repr(C) struct is equivalent
// for the pointer-only uses in this translation).
pub type _tlinfo = php_zend_layout::TlinfoV2;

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
pub type _tlocinfo = php_zend_layout::Tlocinfo;
pub type tlocinfo = _tlocinfo;
pub type _timelib_posix_trans_info = php_zend_layout::TimelibPosixTransInfo<C2RustUnnamed>;
pub type C2RustUnnamed = php_zend_layout::C2rustunnamedV2<C2RustUnnamed_0>;
pub type C2RustUnnamed_0 = php_zend_layout::C2rustunnamed0V3;
pub type timelib_posix_trans_info = _timelib_posix_trans_info;
pub type _timelib_posix_str = php_zend_layout::TimelibPosixStr<timelib_sll, timelib_posix_trans_info>;
pub type timelib_posix_str = _timelib_posix_str;
pub type _timelib_tzinfo = php_zend_layout::TimelibTzinfo<C2RustUnnamed_2, C2RustUnnamed_1, ttinfo, tlinfo, tlocinfo, timelib_posix_str>;
pub type C2RustUnnamed_1 = php_zend_layout::C2rustunnamed1;
pub type C2RustUnnamed_2 = php_zend_layout::C2rustunnamed2;
pub type timelib_tzinfo = _timelib_tzinfo;
pub type _timelib_rel_time = php_zend_layout::TimelibRelTime<C2RustUnnamed_3, timelib_sll>;
pub type C2RustUnnamed_3 = php_zend_layout::C2rustunnamed3<timelib_sll>;
pub type timelib_rel_time = _timelib_rel_time;
pub type _timelib_time = php_zend_layout::TimelibTime<timelib_sll, timelib_tzinfo, timelib_rel_time>;
pub type timelib_time = _timelib_time;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384f64;
pub const RADEG: ::core::ffi::c_double = 180.0f64 / PI;
pub const DEGRAD: ::core::ffi::c_double = PI / 180.0f64;
pub const INV360: ::core::ffi::c_double = 1.0f64 / 360.0f64;
unsafe fn astro_revolution(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    return crate::date_core::astro_revolution(x);
}
unsafe fn astro_rev180(mut x: ::core::ffi::c_double) -> ::core::ffi::c_double {
    return crate::date_core::astro_rev180(x);
}
unsafe fn astro_GMST0(mut d: ::core::ffi::c_double) -> ::core::ffi::c_double {
    return crate::date_core::astro_gmst0(d);
}
unsafe fn astro_sunpos(
    mut d: ::core::ffi::c_double,
    mut lon: *mut ::core::ffi::c_double,
    mut r: *mut ::core::ffi::c_double,
) {
    let (lon_v, r_v) = crate::date_core::astro_sunpos(d);
    *lon = lon_v;
    *r = r_v;
}
unsafe fn astro_sun_RA_dec(
    mut d: ::core::ffi::c_double,
    mut RA: *mut ::core::ffi::c_double,
    mut dec: *mut ::core::ffi::c_double,
    mut r: *mut ::core::ffi::c_double,
) {
    let (ra_v, dec_v, r_v) = crate::date_core::astro_sun_ra_dec(d);
    *RA = ra_v;
    *dec = dec_v;
    *r = r_v;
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
pub extern "C" fn timelib_ts_to_julianday(mut ts: timelib_sll) -> ::core::ffi::c_double {
    let mut tmp: ::core::ffi::c_double = 0.;
    tmp = ts as ::core::ffi::c_double;
    tmp /= 86400 as ::core::ffi::c_int as ::core::ffi::c_double;
    tmp += 2440587.5f64;
    return tmp;
}
#[no_mangle]
pub extern "C" fn timelib_ts_to_j2000(mut ts: timelib_sll) -> ::core::ffi::c_double {
    return timelib_ts_to_julianday(ts) - 2451545 as ::core::ffi::c_int as ::core::ffi::c_double;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
