#![forbid(unsafe_code)]
//! Pure timelib day-of-week and solar-position arithmetic
//! for ext/date, extracted on the pure-Rust line. The
//! adapters keep the C ABI entry points and timelib_time
//! handling; this kernel is the exact upstream `dow.c` /
//! `astro.c` math (month tables, leap rule, revolution
//! normalization, sun longitude/radius/RA/dec).

const M_TABLE_COMMON: [i64; 13] = [-1, 0, 3, 3, 6, 1, 4, 6, 2, 5, 0, 3, 5];
const M_TABLE_LEAP: [i64; 13] = [-1, 6, 2, 3, 6, 1, 4, 6, 2, 5, 0, 3, 5];

pub fn positive_mod(x: i64, y: i64) -> i64 {
    let tmp = x % y;
    if tmp < 0 {
        tmp + y
    } else {
        tmp
    }
}

pub fn century_value(j: i64) -> i64 {
    6 - positive_mod(j, 4) * 2
}

/// Day of week, 0 = Sunday; with `iso`, Sunday is 7.
/// Month is 1-based and indexes the tables directly, as
/// upstream (callers normalize first).
pub fn day_of_week_ex(y: i64, m: i64, d: i64, iso: bool) -> i64 {
    let c1 = century_value(positive_mod(y, 400) / 100);
    let y1 = positive_mod(y, 100);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let m1 = if leap {
        M_TABLE_LEAP[m as usize]
    } else {
        M_TABLE_COMMON[m as usize]
    };
    let mut dow = positive_mod(c1 + y1 + m1 + y1 / 4 + d, 7);
    if iso && dow == 0 {
        dow = 7;
    }
    dow
}

const PI: f64 = 3.1415926535897932384;
const RADEG: f64 = 180.0 / PI;
const DEGRAD: f64 = PI / 180.0;
const INV360: f64 = 1.0 / 360.0;

/// Normalize degrees into [0, 360).
pub fn astro_revolution(x: f64) -> f64 {
    x - 360.0 * (x * INV360).floor()
}

/// Normalize degrees into [-180, 180).
pub fn astro_rev180(x: f64) -> f64 {
    x - 360.0 * (x * INV360 + 0.5).floor()
}

/// GMST0 in degrees for day count `d` (days since
/// 2000 Jan 0.0), upstream formula verbatim.
pub fn astro_gmst0(d: f64) -> f64 {
    astro_revolution(180.0 + 356.0470 + 282.9404 + (0.9856002585 + 4.70935e-5) * d)
}

/// Sun ecliptic longitude (degrees, [0,360)) and distance
/// (AU) for day count `d`.
pub fn astro_sunpos(d: f64) -> (f64, f64) {
    let m = astro_revolution(356.0470 + 0.9856002585 * d);
    let w = 282.9404 + 4.70935e-5 * d;
    let e = 0.016709 - 1.151e-9 * d;
    let ecc_anom = m + e * RADEG * (m * DEGRAD).sin() * (1.0 + e * (m * DEGRAD).cos());
    let x = (ecc_anom * DEGRAD).cos() - e;
    let y = (1.0 - e * e).sqrt() * (ecc_anom * DEGRAD).sin();
    let r = (x * x + y * y).sqrt();
    let v = RADEG * y.atan2(x);
    let mut lon = v + w;
    if lon >= 360.0 {
        lon -= 360.0;
    }
    (lon, r)
}

/// Sun right ascension, declination (degrees) and distance.
pub fn astro_sun_ra_dec(d: f64) -> (f64, f64, f64) {
    let (lon, r) = astro_sunpos(d);
    let x = r * (lon * DEGRAD).cos();
    let mut y = r * (lon * DEGRAD).sin();
    let obl_ecl = 23.4393 - 3.563e-7 * d;
    let z = y * (obl_ecl * DEGRAD).sin();
    y *= (obl_ecl * DEGRAD).cos();
    let ra = RADEG * y.atan2(x);
    let dec = RADEG * z.atan2((x * x + y * y).sqrt());
    (ra, dec, r)
}


const ML_TABLE_COMMON: [i64; 13] = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const ML_TABLE_LEAP: [i64; 13] = [0, 31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

fn is_leap(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

/// timelib_days_in_month: month is 1-based and indexes the
/// tables directly, as upstream (callers normalize first).
pub fn days_in_month(y: i64, m: i64) -> i64 {
    if is_leap(y) {
        ML_TABLE_LEAP[m as usize]
    } else {
        ML_TABLE_COMMON[m as usize]
    }
}

/// timelib_valid_date: month range is checked before the
/// days-in-month lookup, preserving upstream short-circuit.
pub fn valid_date(y: i64, m: i64, d: i64) -> bool {
    !(m < 1 || m > 12 || d < 1 || d > days_in_month(y, m))
}

/// timelib_valid_time: 0..=23 / 0..=59 / 0..=59.
pub fn valid_time(h: i64, i: i64, s: i64) -> bool {
    !(h < 0 || h > 23 || i < 0 || i > 59 || s < 0 || s > 59)
}

/// php_idate format dispatch: adapter supplies broken-down
/// fields plus timelib-derived dow/doy/iso values and the
/// zone offset/dst (0 for GMT); unknown format yields -1,
/// 'B' swatch beats and 'U' truncate through c_int as
/// upstream.
#[allow(clippy::too_many_arguments)]
pub fn idate_value(
    format: u8,
    d: i64,
    m: i64,
    y: i64,
    h: i64,
    i: i64,
    s: i64,
    iso_dow: i64,
    dow: i64,
    doy: i64,
    isoweek: i64,
    isoyear: i64,
    dim: i64,
    is_dst: i64,
    offset: i64,
    sse: i64,
) -> i64 {
    match format {
        b'd' | b'j' => d,
        b'N' => iso_dow,
        b'w' => dow,
        b'z' => doy,
        b'W' => isoweek,
        b'm' | b'n' => m,
        b't' => dim,
        b'L' => is_leap(y) as i64,
        b'y' => y % 100,
        b'Y' => y,
        b'o' => isoyear,
        b'B' => {
            let mut v = ((sse % 86400 + 3600) * 10) as i32;
            if v < 0 {
                v += 864000;
            }
            (v / 864 % 1000) as i64
        }
        b'g' | b'h' => {
            if h % 12 != 0 {
                h % 12
            } else {
                12
            }
        }
        b'H' | b'G' => h,
        b'i' => i,
        b's' => s,
        b'I' => is_dst,
        b'Z' => offset,
        b'U' => sse as i32 as i64,
        _ => -1,
    }
}

/// Upstream DateTime::setMicrosecond/withMicrosecond
/// range: 0..=999999.
pub fn microsecond_valid(us: i64) -> bool {
    (0..=999999).contains(&us)
}

#[derive(Debug, PartialEq, Eq)]
pub enum PeriodError {
    Count,
    /// Carries the include flags upstream had already
    /// stored on the object before this check.
    CountWithOptions(bool, bool),
}

/// Upstream date_period_init_finish recurrence accounting:
/// without an end date the count must be 1..=INT_MAX-8;
/// the include-start (unless EXCLUDE_START_DATE 0x1) and
/// include-end (INCLUDE_END_DATE 0x2) options then add to
/// the count, which must still fit INT_MAX-8. Returns
/// (include_start, include_end, adjusted count).
pub fn period_recurrences(
    options: i64,
    recurrences: i64,
    has_end: bool,
) -> Result<(bool, bool, i64), PeriodError> {
    const MAX: i64 = 2147483647 - 8;
    if !has_end && !(1..=MAX).contains(&recurrences) {
        return Err(PeriodError::Count);
    }
    let include_start = options & 0x1 == 0;
    let include_end = options & 0x2 != 0;
    let adjusted = recurrences
        .wrapping_add(include_start as i64 + include_end as i64);
    if adjusted > MAX {
        return Err(PeriodError::CountWithOptions(include_start, include_end));
    }
    Ok((include_start, include_end, adjusted))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        // 2026-12-29 is a Tuesday; 2000-01-01 a Saturday;
        // 1970-01-01 a Thursday; 2024-02-29 a Thursday.
        assert_eq!(day_of_week_ex(2026, 12, 29, false), 2);
        assert_eq!(day_of_week_ex(2000, 1, 1, false), 6);
        assert_eq!(day_of_week_ex(1970, 1, 1, false), 4);
        assert_eq!(day_of_week_ex(2024, 2, 29, false), 4);
        // 2023-01-01 Sunday: 0 plain, 7 iso.
        assert_eq!(day_of_week_ex(2023, 1, 1, false), 0);
        assert_eq!(day_of_week_ex(2023, 1, 1, true), 7);
        assert_eq!(positive_mod(-1, 7), 6);
        assert_eq!(positive_mod(8, 7), 1);
        assert_eq!(astro_revolution(370.0), 10.0);
        assert_eq!(astro_revolution(-10.0), 350.0);
        assert_eq!(astro_rev180(190.0), -170.0);
        assert_eq!(astro_rev180(-190.0), 170.0);
        let (lon, r) = astro_sunpos(0.0);
        assert!((0.0..360.0).contains(&lon));
        assert!((0.98..1.02).contains(&r));
        let (ra, dec, r2) = astro_sun_ra_dec(0.0);
        assert_eq!(r, r2);
        assert!((-23.5..=23.5).contains(&dec));
        assert!((-180.0..=180.0).contains(&ra));
        assert!((0.0..360.0).contains(&astro_gmst0(0.0)));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28);
        assert!(valid_date(2024, 2, 29));
        assert!(!valid_date(2023, 2, 29));
        assert!(!valid_date(2024, 13, 1));
        assert!(!valid_date(2024, 0, 1));
        assert!(!valid_date(2024, 1, 0));
        assert!(!valid_date(2024, 4, 31));
        assert!(valid_time(23, 59, 59));
        assert!(valid_time(0, 0, 0));
        assert!(!valid_time(24, 0, 0));
        assert!(!valid_time(0, 60, 0));
        assert!(!valid_time(0, 0, -1));
        // idate dispatch: 2026-12-29 13:05:09 fields.
        let f = |fmt: u8| idate_value(fmt, 29, 12, 2026, 13, 5, 9, 2, 2, 362, 1, 2026, 31, 0, 28800, 1798527909);
        assert_eq!(f(b'd'), 29);
        assert_eq!(f(b'j'), 29);
        assert_eq!(f(b'N'), 2);
        assert_eq!(f(b'w'), 2);
        assert_eq!(f(b'z'), 362);
        assert_eq!(f(b'W'), 1);
        assert_eq!(f(b'm'), 12);
        assert_eq!(f(b'n'), 12);
        assert_eq!(f(b't'), 31);
        assert_eq!(f(b'L'), 0);
        assert_eq!(f(b'y'), 26);
        assert_eq!(f(b'Y'), 2026);
        assert_eq!(f(b'o'), 2026);
        assert_eq!(f(b'g'), 1);
        assert_eq!(f(b'h'), 1);
        assert_eq!(f(b'H'), 13);
        assert_eq!(f(b'G'), 13);
        assert_eq!(f(b'i'), 5);
        assert_eq!(f(b's'), 9);
        assert_eq!(f(b'I'), 0);
        assert_eq!(f(b'Z'), 28800);
        assert_eq!(f(b'U'), 1798527909);
        assert_eq!(f(b'x'), -1);
        assert_eq!(idate_value(b'L', 1, 1, 2024, 0, 0, 0, 1, 1, 0, 1, 2024, 31, 0, 0, 0), 1);
        assert_eq!(idate_value(b'g', 1, 1, 2024, 0, 0, 0, 1, 1, 0, 1, 2024, 31, 0, 0, 0), 12);
        assert_eq!(idate_value(b'B', 1, 1, 1970, 0, 0, 0, 4, 4, 0, 1, 1970, 31, 0, 0, 0), 41);
        assert!(microsecond_valid(0));
        assert!(microsecond_valid(999999));
        assert!(!microsecond_valid(-1));
        assert!(!microsecond_valid(1000000));
        assert_eq!(period_recurrences(0, 3, false), Ok((true, false, 4)));
        assert_eq!(period_recurrences(1, 3, false), Ok((false, false, 3)));
        assert_eq!(period_recurrences(2, 3, false), Ok((true, true, 5)));
        assert_eq!(period_recurrences(3, 3, false), Ok((false, true, 4)));
        assert_eq!(period_recurrences(0, 0, false), Err(PeriodError::Count));
        assert_eq!(period_recurrences(0, -1, false), Err(PeriodError::Count));
        assert_eq!(period_recurrences(0, 0, true), Ok((true, false, 1)));
        assert_eq!(
            period_recurrences(0, 2147483639, false),
            Err(PeriodError::CountWithOptions(true, false))
        );
        assert_eq!(
            period_recurrences(1, 2147483639, false),
            Ok((false, false, 2147483639))
        );
        assert_eq!(
            period_recurrences(0, 2147483640, false),
            Err(PeriodError::Count)
        );
    }
}
