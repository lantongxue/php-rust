#![forbid(unsafe_code)]
//! Pure intl UTF-16 offset adjustment (ICU calls stay in the adapter).

/// True when a UTF-8 byte offset is out of range for conversion:
/// negative or past the string length (upstream returns success
/// unchanged in that case).
pub fn utf8_offset_out_of_range(position: i32, str_len: usize) -> bool {
    position < 0 || position as usize > str_len
}

/// True when a UTF-16 code-unit offset is out of range.
pub fn utf16_offset_out_of_range(position: i32, str_len: i32) -> bool {
    position < 0 || position > str_len
}

/// Adjust a UTF-16 offset that falls between a high and a low
/// surrogate back by one, so conversion does not split the pair.
/// `prev`/`cur` are the code units at position-1 and position,
/// only consulted when 0 < position < str_len (upstream guard).
pub fn adjust_surrogate_split(position: i32, str_len: i32, prev: u16, cur: u16) -> i32 {
    if position > 0
        && position < str_len
        && (prev as u32 & 0xfffffc00) == 0xd800
        && (cur as u32 & 0xfffffc00) == 0xdc00
    {
        position - 1
    } else {
        position
    }
}

/// ICU status is a real error when it is positive and not the
/// expected buffer-overflow from a length-probe call. Values are
/// passed in (U_ZERO_ERROR / U_BUFFER_OVERFLOW_ERROR) by the adapter.
pub fn icu_probe_failed(status: i32, zero_error: i32, buffer_overflow: i32) -> bool {
    status != buffer_overflow && status > zero_error
}

/// Transliterator::transliterate start/end validation,
/// upstream check order: end below -1 first, then negative
/// start, then start past a bounded end. Returns 0 when
/// valid, else 1/2/3 for those three failures in order.
pub fn transliterate_range_error(start: i64, limit: i64) -> i32 {
    if limit < -1 {
        1
    } else if start < 0 {
        2
    } else if limit != -1 && start > limit {
        3
    } else {
        0
    }
}


/// ICU int32 argument guard shared by the intl adapters:
/// zend_long values outside the i32 range are ValueErrors
/// before the ICU call.
pub fn int32_arg_valid(v: i64) -> bool {
    (i32::MIN as i64..=i32::MAX as i64).contains(&v)
}


/// grapheme_extract $type: GRAPHEME_EXTR_COUNT/MAXBYTES/MAXCHARS.
pub fn grapheme_extract_type_valid(t: i64) -> bool { (0..=2).contains(&t) }
/// grapheme_extract $size must be non-negative.
pub fn grapheme_size_valid(size: i64) -> bool { size >= 0 }
/// grapheme_str_split length and grapheme_levenshtein costs:
/// 1..=UINT32_MAX/4 (allocation headroom upstream).
pub fn grapheme_split_cost_valid(v: i64) -> bool { (1..=(u32::MAX/4) as i64).contains(&v) }


/// idn_to_ascii/utf8 domain length: upstream rejects above
/// INT32_MAX-1 bytes (error text says less than INT32_MAX).
pub fn idn_domain_len_valid(len: usize) -> bool {
    len <= (i32::MAX - 1) as usize
}

/// idn variant must be INTL_IDNA_VARIANT_UTS46 (1).
pub fn idn_variant_valid(variant: i64) -> bool {
    variant == 1
}

/// IntlListFormatter locale length cap (156 characters).
pub fn listfmt_locale_len_valid(len: usize) -> bool {
    len <= 156
}

/// IntlListFormatter type/width are each 0, 1 or 2.
pub fn listfmt_option_valid(v: i64) -> bool {
    (0..=2).contains(&v)
}

/// IntlCalendar minimal days in first week is 1..=7.
pub fn minimal_days_valid(days: i64) -> bool {
    (1..=7).contains(&days)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intl_core_vectors() {
        assert!(utf8_offset_out_of_range(-1, 10));
        assert!(utf8_offset_out_of_range(11, 10));
        assert!(!utf8_offset_out_of_range(10, 10));
        assert!(!utf8_offset_out_of_range(0, 0));
        assert!(utf16_offset_out_of_range(-1, 5));
        assert!(utf16_offset_out_of_range(6, 5));
        assert!(!utf16_offset_out_of_range(5, 5));
        // Split pair: high surrogate before, low at position.
        assert_eq!(adjust_surrogate_split(2, 4, 0xd83d, 0xde00), 1);
        assert_eq!(adjust_surrogate_split(2, 4, 0x0041, 0xde00), 2);
        assert_eq!(adjust_surrogate_split(2, 4, 0xd83d, 0x0041), 2);
        assert_eq!(adjust_surrogate_split(0, 4, 0xd83d, 0xde00), 0);
        assert_eq!(adjust_surrogate_split(4, 4, 0xd83d, 0xde00), 4);
        // U_BUFFER_OVERFLOW_ERROR = 15, U_ZERO_ERROR = 0.
        assert!(!icu_probe_failed(15, 0, 15));
        assert!(!icu_probe_failed(0, 0, 15));
        assert!(!icu_probe_failed(-1, 0, 15));
        assert!(icu_probe_failed(1, 0, 15));
        assert_eq!(transliterate_range_error(0, -1), 0);
        assert_eq!(transliterate_range_error(5, -1), 0);
        assert_eq!(transliterate_range_error(0, 0), 0);
        assert_eq!(transliterate_range_error(2, 2), 0);
        assert_eq!(transliterate_range_error(0, -2), 1);
        assert_eq!(transliterate_range_error(-1, -2), 1);
        assert_eq!(transliterate_range_error(-1, -1), 2);
        assert_eq!(transliterate_range_error(3, 2), 3);
        assert!(int32_arg_valid(-2147483648) && int32_arg_valid(2147483647));
        assert!(!int32_arg_valid(-2147483649) && !int32_arg_valid(2147483648));
        assert!(grapheme_extract_type_valid(0) && grapheme_extract_type_valid(2));
        assert!(!grapheme_extract_type_valid(-1) && !grapheme_extract_type_valid(3));
        assert!(grapheme_size_valid(0) && !grapheme_size_valid(-1));
        assert!(grapheme_split_cost_valid(1) && grapheme_split_cost_valid(1073741823));
        assert!(!grapheme_split_cost_valid(0) && !grapheme_split_cost_valid(1073741824));
        assert!(idn_domain_len_valid(0) && idn_domain_len_valid(2147483646));
        assert!(!idn_domain_len_valid(2147483647));
        assert!(idn_variant_valid(1) && !idn_variant_valid(0) && !idn_variant_valid(2));
        assert!(listfmt_locale_len_valid(156) && !listfmt_locale_len_valid(157));
        assert!(listfmt_option_valid(0) && listfmt_option_valid(2));
        assert!(!listfmt_option_valid(-1) && !listfmt_option_valid(3));
        assert!(minimal_days_valid(1) && minimal_days_valid(7));
        assert!(!minimal_days_valid(0) && !minimal_days_valid(8));
    }
}
