extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn add_sizes_0(mut a: usize, mut b: usize) -> usize {
    return (a).wrapping_add(b);
}
pub unsafe fn take_ulong_1(mut x: u64) -> u64 {
    return x;
}
pub unsafe fn sub_signed_2(mut a: isize, mut b: isize) -> isize {
    return ((a) - (b));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: usize = (::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize);
    assert!(((n) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize))));
    let mut ul: u64 = 10_u64;
    let mut sz: usize = 20_usize;
    let mut mixed: usize = ((sz as u64).wrapping_add(ul) as usize);
    assert!(((mixed) == (30_usize)));
    assert!(((sz) > (ul as usize)));
    assert!(((ul as usize) < (sz)));
    assert!(!((sz) == (ul as usize)));
    let mut chain: usize = ((((sz as u64).wrapping_add(ul)).wrapping_add(5_u64))
        .wrapping_add((::std::mem::size_of::<i64>() as u64)) as usize);
    assert!(
        ((chain)
            == (((((20) + (10)) + (5)) as usize)
                .wrapping_add((::std::mem::size_of::<i64>() as usize))))
    );
    let mut acc: usize = 100_usize;
    match ({ ::std::mem::size_of::<f64>() }, &mut (acc)) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = (((*__tmp_1) as u64).wrapping_add((__tmp_0 as u64))) as usize;
        }
    };
    match ({ 2_usize }, &mut (acc)) {
        (__tmp_2, __tmp_3) => {
            (*__tmp_3) = (((*__tmp_3) as usize).wrapping_mul((__tmp_2 as usize))) as usize;
        }
    };
    match ({ ul }, &mut (acc)) {
        (__tmp_4, __tmp_5) => {
            (*__tmp_5) = (((*__tmp_5) as u64).wrapping_sub((__tmp_4 as u64))) as usize;
        }
    };
    assert!(
        ((acc)
            == (((((100_usize).wrapping_add((::std::mem::size_of::<f64>() as usize))) as usize)
                .wrapping_mul(2_usize) as usize)
                .wrapping_sub(10_usize)))
    );
    sz = (sz).wrapping_add(1_usize);
    assert!(((sz) == (21_usize)));
    let mut fr: usize = (unsafe {
        add_sizes_0(
            ((::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)) as usize),
            (ul as usize),
        )
    });
    assert!(
        ((fr)
            == (((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize) as usize)
                .wrapping_add(10_usize)))
    );
    let mut fr2: u64 = (unsafe { take_ulong_1((sz as u64)) });
    assert!(((fr2) == (21_u64)));
    let mut lo: usize = (({
        let mut __tmp_6: u64 = (sz as u64);
        let mut __tmp_7: u64 = (::std::mem::size_of::<i64>() as u64).wrapping_add(ul);
        (*{
            let __a: *const _ = &mut __tmp_6;
            let __b: *const _ = &mut __tmp_7;
            if *__b < *__a { __b } else { __a }
        })
    }) as usize);
    let mut hi: usize = (({
        let mut __tmp_8: u64 = (::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64));
        (*{
            let __a: *const _ = &mut __tmp_8;
            let __b: *const _ = &mut ul;
            if *__a < *__b { __b } else { __a }
        })
    }) as usize);
    assert!(((lo) == ((::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize))));
    assert!(((hi) == ((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize))));
    let mut bound: usize = (({
        let mut __tmp_9: u64 = (sz as u64);
        let mut __tmp_10: u64 = (4_usize as u64);
        (*{
            let __a: *const _ = &mut __tmp_9;
            let __b: *const _ = &mut __tmp_10;
            if *__b < *__a { __b } else { __a }
        })
    }) as usize);
    assert!(((bound) == (4_usize)));
    let mut data: [i32; 8] = [0_i32; 8];
    let mut count: usize = (::std::mem::size_of::<[i32; 8]>() as usize)
        .wrapping_div((::std::mem::size_of::<i32>() as usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (count)) {
            'for_body: {
                data[(i)] = (((i).wrapping_mul(2_usize)) as i32);
            }
            i.postfix_inc();
        }
    }
    let mut total: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (count)) {
            'for_body: {
                match ({ (data[(i)] as usize) }, &mut (total)) {
                    (__tmp_11, __tmp_12) => {
                        (*__tmp_12) =
                            (((*__tmp_12) as usize).wrapping_add((__tmp_11 as usize))) as usize;
                    }
                };
            }
            i.postfix_inc();
        }
    }
    assert!(((total) == (56_usize)));
    let mut cond: usize = (if ((sz) > (ul as usize)) {
        (sz as u64).wrapping_add((::std::mem::size_of::<i32>() as u64))
    } else {
        ul
    } as usize);
    assert!(((cond) == ((21_usize).wrapping_add((::std::mem::size_of::<i32>() as usize)))));
    let mut arr: [usize; 4] = [0_usize, 1_usize, 2_usize, 3_usize];
    let mut idx: usize = (if ((::std::mem::size_of::<i32>()) > (2_usize)) {
        2
    } else {
        0
    } as usize);
    assert!(((arr[(idx)]) == (2_usize)));
    let mut s1: isize = 5_isize;
    let mut s2: isize = 12_isize;
    let mut sd: isize = (unsafe { sub_signed_2(s1, s2) });
    assert!(((sd) == (-7_i32 as isize)));
    assert!(((sd) < (0_isize)));
    let mut l: i64 = 3_i64;
    let mut sm: isize = (((s2 as i64) + (l)) as isize);
    assert!(((sm) == (15_isize)));
    assert!(((sm) > (l as isize)));
    let mut smin: isize = (({
        let mut __tmp_13: i64 = (sd as i64);
        let mut __tmp_14: i64 = (sm as i64);
        (*{
            let __a: *const _ = &mut __tmp_13;
            let __b: *const _ = &mut __tmp_14;
            if *__b < *__a { __b } else { __a }
        })
    }) as isize);
    let mut smax: isize = (({
        let mut __tmp_15: i64 = (sd as i64);
        let mut __tmp_16: i64 = (sm as i64);
        (*{
            let __a: *const _ = &mut __tmp_15;
            let __b: *const _ = &mut __tmp_16;
            if *__a < *__b { __b } else { __a }
        })
    }) as isize);
    assert!(((smin) == (-7_i32 as isize)));
    assert!(((smax) == (15_isize)));
    let mut delta: isize = ((sz as isize) - (ul as isize));
    assert!(((delta) == (11_isize)));
    let mut a64: i64 = 100_i64;
    let mut b: isize = 30_isize;
    a64 -= (b as i64);
    assert!(((a64) == (70_i64)));
    a64 += (b as i64);
    assert!(((a64) == (100_i64)));
    let mut c: isize = (-20_i32 as isize);
    a64 -= (c as i64);
    assert!(((a64) == (120_i64)));
    assert!(((((n).wrapping_rem(7_usize)) as i32) == (1)));
    let mx: usize = 5_usize;
    let mut mins: [usize; 4] = [
        0_usize,
        (({
            let mut __tmp_17: u64 = 1_u64;
            let mut __tmp_18: u64 = (mx as u64);
            (*{
                let __a: *const _ = &mut __tmp_17;
                let __b: *const _ = &mut __tmp_18;
                if *__b < *__a { __b } else { __a }
            })
        }) as usize),
        (({
            let mut __tmp_19: u64 = (mx as u64);
            let mut __tmp_20: u64 = ((mx).wrapping_sub(3_usize) as u64);
            (*{
                let __a: *const _ = &mut __tmp_19;
                let __b: *const _ = &mut __tmp_20;
                if *__b < *__a { __b } else { __a }
            })
        }) as usize),
        mx,
    ];
    assert!(((mins[(1) as usize]) == (1_usize)));
    assert!(((mins[(2) as usize]) == (2_usize)));
    let mut pr: (u64, i32) = ((sz as u64), 1);
    assert!(((pr.0) == (21_u64)));
    let sizes: [usize; 4] = [1_usize, 2_usize, 3_usize, 4_usize];
    let mut sizes_end: *const usize =
        (sizes.as_ptr().add(sizes.len()) as *const u64).cast::<usize>();
    assert!(
        ((((sizes_end as usize - sizes.as_ptr() as usize) / ::std::mem::size_of::<usize>())
            as i64)
            == (4_i64))
    );
    assert!(((*(sizes_end.offset(-((1) as isize)))) == (4_usize)));
    let mut set: ::libc::fd_set = std::mem::zeroed::<::libc::fd_set>();
    libc::FD_ZERO((&mut set as *mut ::libc::fd_set));
    libc::FD_SET(3, (&mut set as *mut ::libc::fd_set));
    assert!((libc::FD_ISSET(3, (&mut set as *mut ::libc::fd_set).cast_const()) as i32 != 0));
    (*libcc2rs::cpp2rust_errno_unsafe()) = 42;
    assert!(((*libcc2rs::cpp2rust_errno_unsafe()) == (42)));
    assert!(((u32::from_be(u32::to_be(7_u32))) == (7_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
