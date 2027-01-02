#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn append_to_reference_0(s: LvalueRef<Vec<libc::c_char>>) {
    let s = (s.as_ptr() as *mut Vec<libc::c_char>);
    {
        (*s).splice(
            (*s).len() - 1..(*s).len() - 1,
            ::std::vec::from_elem(('r' as libc::c_char), (1_usize) as usize),
        );
    };
}
pub unsafe fn append_and_get_1(s: LvalueRef<Vec<libc::c_char>>) -> libc::c_char {
    let s = (s.as_ptr() as *mut Vec<libc::c_char>);
    {
        (*s).pop();
        (*s).push(('n' as libc::c_char));
        (*s).push(0)
    };
    return ('q' as libc::c_char);
}
pub unsafe fn modify_from_own_size_2() {
    let mut s: Vec<libc::c_char> = vec![0];
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        let mut __tmp_0 =
            { (((('a' as libc::c_char) as usize).wrapping_add(((s).len() - 1))) as libc::c_char) };
        (s).pop();
        (s).push((__tmp_0));
        (s).push(0)
    };
    {
        let mut __tmp_1 =
            { (((('a' as libc::c_char) as usize).wrapping_add(((s).len() - 1))) as libc::c_char) };
        (s).pop();
        (s).push((__tmp_1));
        (s).push(0)
    };
    {
        let mut __tmp_2 = { s[(0_usize)] };
        (s).pop();
        (s).push((__tmp_2));
        (s).push(0)
    };
    assert!(
        ((s) == {
            std::slice::from_raw_parts(
                (c"aba".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"aba".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    {
        let mut __tmp_3 = { ((s).len() - 1).wrapping_sub(1_usize) };
        (s).pop();
        (s).resize((__tmp_3) as usize, 0);
        (s).push(0)
    };
    assert!(
        (((s) == {
            std::slice::from_raw_parts(
                (c"ab".as_ptr()),
                (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        }) && (((s).len() - 1) == (2_usize)))
    );
    let mut p: *mut Vec<libc::c_char> = (&mut s as *mut Vec<libc::c_char>);
    {
        let mut __tmp_4 = {
            (((('a' as libc::c_char) as usize).wrapping_add(((*(p).cast_const()).len() - 1)))
                as libc::c_char)
        };
        (*p).pop();
        (*p).push((__tmp_4));
        (*p).push(0)
    };
    {
        let mut __tmp_5 = { ((*(p).cast_const()).len() - 1).wrapping_sub(1_usize) };
        (*p).pop();
        (*p).resize((__tmp_5) as usize, 0);
        (*p).push(0)
    };
    assert!(
        ((s) == {
            std::slice::from_raw_parts(
                (c"ab".as_ptr()),
                (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        })
    );
    {
        let mut __tmp_6 = { append_and_get_1(LvalueRef::bind(&mut s)) };
        (s).pop();
        (s).push((__tmp_6));
        (s).push(0)
    };
    assert!(
        ((s) == {
            std::slice::from_raw_parts(
                (c"abnq".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abnq".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let lengths: [usize; 10] = [
        0_usize, 1_usize, 2_usize, 3_usize, 7_usize, 8_usize, 15_usize, 16_usize, 31_usize,
        64_usize,
    ];
    let counts: [usize; 6] = [0_usize, 1_usize, 2_usize, 3_usize, 8_usize, 33_usize];
    let characters: [libc::c_char; 20] = [
        (0 as libc::c_char),
        (1 as libc::c_char),
        (2 as libc::c_char),
        (7 as libc::c_char),
        (9 as libc::c_char),
        (10 as libc::c_char),
        (13 as libc::c_char),
        (31 as libc::c_char),
        (32 as libc::c_char),
        (42 as libc::c_char),
        (65 as libc::c_char),
        (90 as libc::c_char),
        (97 as libc::c_char),
        (100 as libc::c_char),
        (127 as libc::c_char),
        (-128_i32 as libc::c_char),
        (-127_i32 as libc::c_char),
        (-64_i32 as libc::c_char),
        (-2_i32 as libc::c_char),
        (-1_i32 as libc::c_char),
    ];
    let initial: [libc::c_char; 5] = [
        ('a' as libc::c_char),
        (0 as libc::c_char),
        ('b' as libc::c_char),
        (-128_i32 as libc::c_char),
        (-1_i32 as libc::c_char),
    ];
    let mut cases: usize = 0_usize;
    {
        let mut __begin1: *const usize = lengths.as_ptr();
        let mut __end1: *const usize = lengths.as_ptr().offset((10_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut length: usize = (*__begin1);
            {
                let mut __begin2: *const usize = counts.as_ptr();
                let mut __end2: *const usize = counts.as_ptr().offset((6_i64) as isize);
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let mut count: usize = (*__begin2);
                    {
                        let mut __begin3: *const libc::c_char = characters.as_ptr();
                        let mut __end3: *const libc::c_char =
                            characters.as_ptr().offset((20_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut character: libc::c_char = (*__begin3);
                            {
                                let mut shrink: i32 = 0;
                                'loop_: while ((shrink) < (2)) {
                                    'for_body: {
                                        let mut s: Vec<libc::c_char> =
                                            vec![('x' as libc::c_char); (length) as usize]
                                                .iter()
                                                .cloned()
                                                .chain(std::iter::once(0))
                                                .collect();
                                        let _dtor_s = DestroyGuard::new(&raw mut s);
                                        {
                                            let mut i: usize = 0_usize;
                                            'loop_: while ((i) < (length)) {
                                                'for_body: {
                                                    s[(i)] =
                                                        initial
                                                            [((i).wrapping_rem(
                                                                (::std::mem::size_of::<
                                                                    [libc::c_char; 5],
                                                                >(
                                                                )
                                                                    as usize),
                                                            ))];
                                                }
                                                i.prefix_inc();
                                            }
                                        }
                                        if (shrink != 0) {
                                            (s).shrink_to_fit();
                                        }
                                        {
                                            (s).splice(
                                                (s).len() - 1..(s).len() - 1,
                                                ::std::vec::from_elem(
                                                    (character),
                                                    (count) as usize,
                                                ),
                                            );
                                        };
                                        assert!(
                                            (((s).len() - 1) == ((length).wrapping_add(count)))
                                        );
                                        let mut data: *const libc::c_char =
                                            ((s).as_mut_ptr()).cast_const();
                                        {
                                            let mut i: usize = 0_usize;
                                            'loop_: while ((i) < ((length).wrapping_add(count))) {
                                                'for_body: {
                                                    assert!(
                                                        (((*data.offset((i) as isize)) as i32)
                                                            == ((if ((i) < (length)) {
                                                                initial[((i).wrapping_rem(
                                                                    (::std::mem::size_of::<
                                                                        [libc::c_char; 5],
                                                                    >(
                                                                    )
                                                                        as usize),
                                                                ))]
                                                            } else {
                                                                character
                                                            })
                                                                as i32))
                                                    );
                                                }
                                                i.prefix_inc();
                                            }
                                        }
                                        assert!(
                                            (((*data.offset(((s).len() - 1) as isize)) as i32)
                                                == (0))
                                        );
                                        cases.prefix_inc();
                                    }
                                    shrink.prefix_inc();
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut unboxed: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"a".as_ptr()),
        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_unboxed = DestroyGuard::new(&raw mut unboxed);
    {
        (unboxed).splice(
            (unboxed).len() - 1..(unboxed).len() - 1,
            ::std::vec::from_elem(('b' as libc::c_char), (2_usize) as usize),
        );
    };
    assert!(
        ((unboxed) == {
            std::slice::from_raw_parts(
                (c"abb".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abb".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    let mut indirect: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"c".as_ptr()),
        (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_indirect = DestroyGuard::new(&raw mut indirect);
    append_to_reference_0(LvalueRef::bind(&mut indirect));
    assert!(
        ((indirect) == {
            std::slice::from_raw_parts(
                (c"cr".as_ptr()),
                (0..).take_while(|&i| *(c"cr".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        })
    );
    let mut pointer: *mut Vec<libc::c_char> = (&mut indirect as *mut Vec<libc::c_char>);
    {
        (*pointer).splice(
            (*pointer).len() - 1..(*pointer).len() - 1,
            ::std::vec::from_elem(('\0' as libc::c_char), (0_usize) as usize),
        );
    };
    assert!(
        ((indirect) == {
            std::slice::from_raw_parts(
                (c"cr".as_ptr()),
                (0..).take_while(|&i| *(c"cr".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        })
    );
    let mut chained: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"a".as_ptr()),
        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_chained = DestroyGuard::new(&raw mut chained);
    {
        {
            (chained).splice(
                (chained).len() - 1..(chained).len() - 1,
                ::std::vec::from_elem(('x' as libc::c_char), (3_usize) as usize),
            );
        };
        {
            (chained).splice(
                (chained).len() - 1..(chained).len() - 1,
                ::std::vec::from_elem(('y' as libc::c_char), (2_usize) as usize),
            );
        }
    };
    assert!(
        ((chained) == {
            std::slice::from_raw_parts(
                (c"axxxyy".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"axxxyy".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    let mut own: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"abcd".as_ptr()),
        (0..)
            .take_while(|&i| *(c"abcd".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_own = DestroyGuard::new(&raw mut own);
    {
        (own).splice((own).len().saturating_sub(1)..(own).len(), {
            let mut v =
                ::std::slice::from_raw_parts(((own).as_ptr().offset((1) as isize)), (2_usize))
                    .to_vec();
            v.push(0);
            v
        });
    };
    assert!(
        ((own) == {
            std::slice::from_raw_parts(
                (c"abcdbc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abcdbc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    {
        (own).splice(
            (0_usize)..(0_usize) + (1_usize),
            ::std::slice::from_raw_parts(((own).as_ptr().offset((2) as isize)), (2_usize)).to_vec(),
        );
    };
    assert!(
        ((own) == {
            std::slice::from_raw_parts(
                (c"cdbcdbc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"cdbcdbc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    libc::printf(
        c"checked %zu appends\n".as_ptr() as *const libc::c_char,
        (cases),
    );
    modify_from_own_size_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
