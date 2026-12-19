/*

  Modified for PHP by Andrei Zmievski <andrei@ispi.net>

  strnatcmp.c -- Perform 'natural order' comparisons of strings in C.
  Copyright (C) 2000 by Martin Pool <mbp@humbug.org.au>

  This software is provided 'as-is', without any express or implied
  warranty.  In no event will the authors be held liable for any damages
  arising from the use of this software.

  Permission is granted to anyone to use this software for any purpose,
  including commercial applications, and to alter it and redistribute it
  freely, subject to the following restrictions:

  1. The origin of this software must not be misrepresented; you must not
     claim that you wrote the original software. If you use this software
     in a product, an acknowledgment in the product documentation would be
     appreciated but is not required.
  2. Altered source versions must be plainly marked as such, and must not be
     misrepresented as being the original software.
  3. This notice may not be removed or altered from any source distribution.
*/

// Altered version: safe Rust over bounded byte slices.
#![forbid(unsafe_code)]

use core::cmp::Ordering;

pub(super) fn compare(
    mut a: &[u8],
    mut b: &[u8],
    digit: impl Fn(u8) -> bool,
    space: impl Fn(u8) -> bool,
    fold: impl Fn(u8) -> u8,
) -> Ordering {
    if a.is_empty() || b.is_empty() {
        return a.len().cmp(&b.len());
    }

    // Only leading zeros at the very start of the original string are ignored.
    while let [b'0', next, ..] = a {
        if !digit(*next) {
            break;
        }
        a = &a[1..];
    }
    while let [b'0', next, ..] = b {
        if !digit(*next) {
            break;
        }
        b = &b[1..];
    }

    loop {
        a = &a[a.iter().take_while(|&&c| space(c)).count()..];
        b = &b[b.iter().take_while(|&&c| space(c)).count()..];

        if let (Some(&first_a), Some(&first_b)) = (a.first(), b.first()) {
            if digit(first_a) && digit(first_b) {
                let a_len = a.iter().take_while(|&&c| digit(c)).count();
                let b_len = b.iter().take_while(|&&c| digit(c)).count();
                let (a_digits, a_rest) = a.split_at(a_len);
                let (b_digits, b_rest) = b.split_at(b_len);
                let order = if first_a == b'0' || first_b == b'0' {
                    a_digits.cmp(b_digits)
                } else {
                    a_len.cmp(&b_len).then_with(|| a_digits.cmp(b_digits))
                };
                if order != Ordering::Equal {
                    return order;
                }
                a = a_rest;
                b = b_rest;
                if a.is_empty() || b.is_empty() {
                    return a.len().cmp(&b.len());
                }
            }
        }

        // After skipping trailing whitespace, the C comparator treats the
        // terminating NUL like a byte for this comparison only.
        let order = fold(a.first().copied().unwrap_or(0))
            .cmp(&fold(b.first().copied().unwrap_or(0)));
        if order != Ordering::Equal {
            return order;
        }
        a = a.get(1..).unwrap_or_default();
        b = b.get(1..).unwrap_or_default();
        if a.is_empty() || b.is_empty() {
            return a.len().cmp(&b.len());
        }
    }
}
