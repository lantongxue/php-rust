#![forbid(unsafe_code)]

use core::{mem::MaybeUninit, num::NonZeroUsize};

pub(super) fn write(
    source: &[u8],
    width: NonZeroUsize,
    separator: &[u8],
    destination: &mut [MaybeUninit<u8>],
) {
    let (nul, output) = destination.split_last_mut().expect("Zend string terminator");
    if width.get() > source.len() || separator.is_empty() {
        let (body, ending) = output.split_at_mut(source.len());
        body.write_copy_of_slice(source);
        ending.write_copy_of_slice(separator);
    } else {
        let mut remaining = output;
        for chunk in source.chunks(width.get()) {
            let (body, tail) = remaining.split_at_mut(chunk.len());
            let (ending, tail) = tail.split_at_mut(separator.len());
            body.write_copy_of_slice(chunk);
            ending.write_copy_of_slice(separator);
            remaining = tail;
        }
        debug_assert!(remaining.is_empty());
    }
    nul.write(0);
}
