pub type size_t = usize;
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;
#[inline]
unsafe extern "C" fn zend_sort_2(
    mut a: *mut ::core::ffi::c_void,
    mut b: *mut ::core::ffi::c_void,
    mut cmp: compare_func_t,
    mut swp: swap_func_t,
) {
    if cmp.expect("non-null function pointer")(a, b) > 0 as ::core::ffi::c_int {
        swp.expect("non-null function pointer")(a, b);
    }
}
#[inline]
unsafe extern "C" fn zend_sort_3(
    mut a: *mut ::core::ffi::c_void,
    mut b: *mut ::core::ffi::c_void,
    mut c: *mut ::core::ffi::c_void,
    mut cmp: compare_func_t,
    mut swp: swap_func_t,
) {
    if !(cmp.expect("non-null function pointer")(a, b) > 0 as ::core::ffi::c_int) {
        if !(cmp.expect("non-null function pointer")(b, c) > 0 as ::core::ffi::c_int) {
            return;
        }
        swp.expect("non-null function pointer")(b, c);
        if cmp.expect("non-null function pointer")(a, b) > 0 as ::core::ffi::c_int {
            swp.expect("non-null function pointer")(a, b);
        }
        return;
    }
    if !(cmp.expect("non-null function pointer")(c, b) > 0 as ::core::ffi::c_int) {
        swp.expect("non-null function pointer")(a, c);
        return;
    }
    swp.expect("non-null function pointer")(a, b);
    if cmp.expect("non-null function pointer")(b, c) > 0 as ::core::ffi::c_int {
        swp.expect("non-null function pointer")(b, c);
    }
}
unsafe extern "C" fn zend_sort_4(
    mut a: *mut ::core::ffi::c_void,
    mut b: *mut ::core::ffi::c_void,
    mut c: *mut ::core::ffi::c_void,
    mut d: *mut ::core::ffi::c_void,
    mut cmp: compare_func_t,
    mut swp: swap_func_t,
) {
    zend_sort_3(a, b, c, cmp, swp);
    if cmp.expect("non-null function pointer")(c, d) > 0 as ::core::ffi::c_int {
        swp.expect("non-null function pointer")(c, d);
        if cmp.expect("non-null function pointer")(b, c) > 0 as ::core::ffi::c_int {
            swp.expect("non-null function pointer")(b, c);
            if cmp.expect("non-null function pointer")(a, b) > 0 as ::core::ffi::c_int {
                swp.expect("non-null function pointer")(a, b);
            }
        }
    }
}
unsafe extern "C" fn zend_sort_5(
    mut a: *mut ::core::ffi::c_void,
    mut b: *mut ::core::ffi::c_void,
    mut c: *mut ::core::ffi::c_void,
    mut d: *mut ::core::ffi::c_void,
    mut e: *mut ::core::ffi::c_void,
    mut cmp: compare_func_t,
    mut swp: swap_func_t,
) {
    zend_sort_4(a, b, c, d, cmp, swp);
    if cmp.expect("non-null function pointer")(d, e) > 0 as ::core::ffi::c_int {
        swp.expect("non-null function pointer")(d, e);
        if cmp.expect("non-null function pointer")(c, d) > 0 as ::core::ffi::c_int {
            swp.expect("non-null function pointer")(c, d);
            if cmp.expect("non-null function pointer")(b, c) > 0 as ::core::ffi::c_int {
                swp.expect("non-null function pointer")(b, c);
                if cmp.expect("non-null function pointer")(a, b) > 0 as ::core::ffi::c_int {
                    swp.expect("non-null function pointer")(a, b);
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn zend_insert_sort(
    mut base: *mut ::core::ffi::c_void,
    mut nmemb: size_t,
    mut siz: size_t,
    mut cmp: compare_func_t,
    mut swp: swap_func_t,
) {
    match nmemb {
        0 | 1 => {}
        2 => {
            zend_sort_2(
                base,
                (base as *mut ::core::ffi::c_char).offset(siz as isize) as *mut ::core::ffi::c_void,
                cmp,
                swp,
            );
        }
        3 => {
            zend_sort_3(
                base,
                (base as *mut ::core::ffi::c_char).offset(siz as isize) as *mut ::core::ffi::c_void,
                (base as *mut ::core::ffi::c_char)
                    .offset(siz as isize)
                    .offset(siz as isize) as *mut ::core::ffi::c_void,
                cmp,
                swp,
            );
        }
        4 => {
            let mut siz2: size_t = siz.wrapping_add(siz);
            zend_sort_4(
                base,
                (base as *mut ::core::ffi::c_char).offset(siz as isize) as *mut ::core::ffi::c_void,
                (base as *mut ::core::ffi::c_char).offset(siz2 as isize)
                    as *mut ::core::ffi::c_void,
                (base as *mut ::core::ffi::c_char)
                    .offset(siz as isize)
                    .offset(siz2 as isize) as *mut ::core::ffi::c_void,
                cmp,
                swp,
            );
        }
        5 => {
            let mut siz2_0: size_t = siz.wrapping_add(siz);
            zend_sort_5(
                base,
                (base as *mut ::core::ffi::c_char).offset(siz as isize) as *mut ::core::ffi::c_void,
                (base as *mut ::core::ffi::c_char).offset(siz2_0 as isize)
                    as *mut ::core::ffi::c_void,
                (base as *mut ::core::ffi::c_char)
                    .offset(siz as isize)
                    .offset(siz2_0 as isize) as *mut ::core::ffi::c_void,
                (base as *mut ::core::ffi::c_char)
                    .offset(siz2_0 as isize)
                    .offset(siz2_0 as isize) as *mut ::core::ffi::c_void,
                cmp,
                swp,
            );
        }
        _ => {
            let mut i: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut j: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut k: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut start: *mut ::core::ffi::c_char = base as *mut ::core::ffi::c_char;
            let mut end: *mut ::core::ffi::c_char = start.offset(nmemb.wrapping_mul(siz) as isize);
            let mut siz2_1: size_t = siz.wrapping_add(siz);
            let mut sentry: *mut ::core::ffi::c_char =
                start.offset((6 as size_t).wrapping_mul(siz) as isize);
            i = start.offset(siz as isize);
            while i < sentry {
                j = i.offset(-(siz as isize));
                if cmp.expect("non-null function pointer")(
                    j as *const ::core::ffi::c_void,
                    i as *const ::core::ffi::c_void,
                ) > 0 as ::core::ffi::c_int
                {
                    while j != start {
                        j = j.offset(-(siz as isize));
                        if cmp.expect("non-null function pointer")(
                            j as *const ::core::ffi::c_void,
                            i as *const ::core::ffi::c_void,
                        ) > 0 as ::core::ffi::c_int
                        {
                            continue;
                        }
                        j = j.offset(siz as isize);
                        break;
                    }
                    k = i;
                    while k > j {
                        swp.expect("non-null function pointer")(
                            k as *mut ::core::ffi::c_void,
                            k.offset(-(siz as isize)) as *mut ::core::ffi::c_void,
                        );
                        k = k.offset(-(siz as isize));
                    }
                }
                i = i.offset(siz as isize);
            }
            i = sentry;
            while i < end {
                j = i.offset(-(siz as isize));
                if cmp.expect("non-null function pointer")(
                    j as *const ::core::ffi::c_void,
                    i as *const ::core::ffi::c_void,
                ) > 0 as ::core::ffi::c_int
                {
                    loop {
                        j = j.offset(-(siz2_1 as isize));
                        if !(cmp.expect("non-null function pointer")(
                            j as *const ::core::ffi::c_void,
                            i as *const ::core::ffi::c_void,
                        ) > 0 as ::core::ffi::c_int)
                        {
                            j = j.offset(siz as isize);
                            if !(cmp.expect("non-null function pointer")(
                                j as *const ::core::ffi::c_void,
                                i as *const ::core::ffi::c_void,
                            ) > 0 as ::core::ffi::c_int)
                            {
                                j = j.offset(siz as isize);
                            }
                            break;
                        } else {
                            if j == start {
                                break;
                            }
                            if !(j == start.offset(siz as isize)) {
                                continue;
                            }
                            j = j.offset(-(siz as isize));
                            if cmp.expect("non-null function pointer")(
                                i as *const ::core::ffi::c_void,
                                j as *const ::core::ffi::c_void,
                            ) > 0 as ::core::ffi::c_int
                            {
                                j = j.offset(siz as isize);
                            }
                            break;
                        }
                    }
                    k = i;
                    while k > j {
                        swp.expect("non-null function pointer")(
                            k as *mut ::core::ffi::c_void,
                            k.offset(-(siz as isize)) as *mut ::core::ffi::c_void,
                        );
                        k = k.offset(-(siz as isize));
                    }
                }
                i = i.offset(siz as isize);
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn zend_sort(
    mut base: *mut ::core::ffi::c_void,
    mut nmemb: size_t,
    mut siz: size_t,
    mut cmp: compare_func_t,
    mut swp: swap_func_t,
) {
    loop {
        if nmemb <= 16 as size_t {
            zend_insert_sort(base, nmemb, siz, cmp, swp);
            return;
        } else {
            let mut i: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut j: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut start: *mut ::core::ffi::c_char = base as *mut ::core::ffi::c_char;
            let mut end: *mut ::core::ffi::c_char = start.offset(nmemb.wrapping_mul(siz) as isize);
            let mut offset: size_t = nmemb >> 1 as ::core::ffi::c_long;
            let mut pivot: *mut ::core::ffi::c_char =
                start.offset(offset.wrapping_mul(siz) as isize);
            if nmemb >> 10 as ::core::ffi::c_long != 0 {
                let mut delta: size_t = (offset >> 1 as ::core::ffi::c_long).wrapping_mul(siz);
                zend_sort_5(
                    start as *mut ::core::ffi::c_void,
                    start.offset(delta as isize) as *mut ::core::ffi::c_void,
                    pivot as *mut ::core::ffi::c_void,
                    pivot.offset(delta as isize) as *mut ::core::ffi::c_void,
                    end.offset(-(siz as isize)) as *mut ::core::ffi::c_void,
                    cmp,
                    swp,
                );
            } else {
                zend_sort_3(
                    start as *mut ::core::ffi::c_void,
                    pivot as *mut ::core::ffi::c_void,
                    end.offset(-(siz as isize)) as *mut ::core::ffi::c_void,
                    cmp,
                    swp,
                );
            }
            swp.expect("non-null function pointer")(
                start.offset(siz as isize) as *mut ::core::ffi::c_void,
                pivot as *mut ::core::ffi::c_void,
            );
            pivot = start.offset(siz as isize);
            i = pivot.offset(siz as isize);
            j = end.offset(-(siz as isize));
            's_65: loop {
                if cmp.expect("non-null function pointer")(
                    pivot as *const ::core::ffi::c_void,
                    i as *const ::core::ffi::c_void,
                ) > 0 as ::core::ffi::c_int
                {
                    i = i.offset(siz as isize);
                    if (i == j) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        break;
                    }
                } else {
                    j = j.offset(-(siz as isize));
                    if (j == i) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        break;
                    }
                    while cmp.expect("non-null function pointer")(
                        j as *const ::core::ffi::c_void,
                        pivot as *const ::core::ffi::c_void,
                    ) > 0 as ::core::ffi::c_int
                    {
                        j = j.offset(-(siz as isize));
                        if (j == i) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                            break 's_65;
                        }
                    }
                    swp.expect("non-null function pointer")(
                        i as *mut ::core::ffi::c_void,
                        j as *mut ::core::ffi::c_void,
                    );
                    i = i.offset(siz as isize);
                    if (i == j) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
                        break;
                    }
                }
            }
            swp.expect("non-null function pointer")(
                pivot as *mut ::core::ffi::c_void,
                i.offset(-(siz as isize)) as *mut ::core::ffi::c_void,
            );
            if (i.offset(-(siz as isize)).offset_from(start) as ::core::ffi::c_long)
                < end.offset_from(i) as ::core::ffi::c_long
            {
                zend_sort(
                    start as *mut ::core::ffi::c_void,
                    (i.offset_from(start) as ::core::ffi::c_long as size_t)
                        .wrapping_div(siz)
                        .wrapping_sub(1 as size_t),
                    siz,
                    cmp,
                    swp,
                );
                base = i as *mut ::core::ffi::c_void;
                nmemb = (end.offset_from(i) as ::core::ffi::c_long as size_t).wrapping_div(siz);
            } else {
                zend_sort(
                    i as *mut ::core::ffi::c_void,
                    (end.offset_from(i) as ::core::ffi::c_long as size_t).wrapping_div(siz),
                    siz,
                    cmp,
                    swp,
                );
                nmemb = (i.offset_from(start) as ::core::ffi::c_long as size_t)
                    .wrapping_div(siz)
                    .wrapping_sub(1 as size_t);
            }
        }
    }
}
