/*
   +----------------------------------------------------------------------+
   | Copyright (c) The PHP Group                                          |
   +----------------------------------------------------------------------+
   | This source file is subject to version 3.01 of the PHP license,      |
   | that is bundled with this package in the file LICENSE, and is        |
   | available through the world-wide-web at the following url:           |
   | https://www.php.net/license/3_01.txt                                 |
   | If you did not receive a copy of the PHP license and are unable to   |
   | obtain it through the world-wide-web, please send a note to          |
   | license@php.net so we can mail you a copy immediately.               |
   +----------------------------------------------------------------------+
   | Authors: Shane Caraveo             <shane@caraveo.com>               |
   |          Colin Viebrock            <colin@easydns.com>               |
   |          Hartmut Holzgraefe        <hholzgra@php.net>                |
   |          Arne Perschke             <a.perschke@hctec.net>            |
   +----------------------------------------------------------------------+
 */

// Easter arithmetic follows the PHP Calendar extension; timezone handling
// remains at the PHP boundary.
pub const MAX_EASTER_YEAR: i64 = (i64::MAX / 5) * 4;

/// Days after March 21, using PHP's four methods and permissive fallback
/// for unknown method numbers.
pub fn easter_days(year: i64, method: i64) -> Option<i64> {
    if !(1..=MAX_EASTER_YEAR).contains(&year) {
        return None;
    }
    let golden = year % 19 + 1;
    let julian = match method {
        3 => true,
        2 => false,
        1 => year <= 1582,
        _ => year <= 1752,
    };
    let (dominical, full_moon) = if julian {
        // At the largest admitted years the existing 64-bit Julian
        // calculation wraps when adding five. Keep that observable result.
        ((year + year / 4).wrapping_add(5), -4 - 11 * golden)
    } else {
        let solar = (year - 1600) / 100 - (year - 1600) / 400;
        let lunar = ((year - 1400) / 100 * 8) / 25;
        (year + year / 4 - year / 100 + year / 400, 3 - 11 * golden + solar - lunar)
    };
    let dom = dominical.rem_euclid(7);
    let mut moon = full_moon.rem_euclid(30);
    if moon == 29 || (moon == 28 && golden > 11) {
        moon -= 1;
    }
    Some(moon + (4 - moon - dom).rem_euclid(7) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_and_unknown_methods_preserve_historical_cutovers() {
        for year in [1, 1582, 1583, 1752, 1753, 2024] {
            assert_eq!(easter_days(year, 0), easter_days(year, -1));
            assert_eq!(easter_days(year, 0), easter_days(year, i64::MAX));
            assert_eq!(easter_days(year, 0), easter_days(year, if year <= 1752 { 3 } else { 2 }));
            assert_eq!(easter_days(year, 1), easter_days(year, if year <= 1582 { 3 } else { 2 }));
        }
        assert_eq!(easter_days(2024, 0), Some(10));
    }

    #[test]
    fn largest_years_preserve_signed_legacy_addition() {
        assert_eq!(easter_days(0, 0), None);
        assert_eq!(easter_days(MAX_EASTER_YEAR + 1, 3), None);
        assert_eq!(easter_days(MAX_EASTER_YEAR, 3), Some(4));
    }
}
