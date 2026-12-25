#![forbid(unsafe_code)]

const CLASSES: &[u8; 26] = b"01230120022455012623010202";

/// Encode values that the caller has already normalized using its case rules.
pub fn encode(normalized: impl IntoIterator<Item = i32>) -> [u8; 4] {
    let mut output = *b"0000";
    let mut used = 0;
    let mut previous = b'0';
    for value in normalized {
        if !(i32::from(b'A')..=i32::from(b'Z')).contains(&value) {
            continue;
        }
        let letter = value as u8;
        let class = CLASSES[usize::from(letter - b'A')];
        if php_zend_type_core::value_is_zero(used) {
            output[0] = letter;
            used = 1;
        } else if class != b'0' && class != previous {
            output[used] = class;
            used += 1;
            if used == output.len() {
                break;
            }
        }
        previous = class;
    }
    output
}
