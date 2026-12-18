#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn counted_string_0(__return: *mut Vec<libc::c_char>, calls: LvalueRef<i32>) {
    let calls = (calls.as_ptr() as *mut i32);
    (*calls).prefix_inc();
    __return.write(
        std::slice::from_raw_parts(
            (c"hello".as_ptr()),
            (0..)
                .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec(),
    );
    return;
}
pub unsafe fn counted_ref_1(
    s: LvalueRef<Vec<libc::c_char>>,
    calls: LvalueRef<i32>,
) -> LvalueRef<Vec<libc::c_char>> {
    let s = (s.as_ptr() as *mut Vec<libc::c_char>);
    let calls = (calls.as_ptr() as *mut i32);
    (*calls).prefix_inc();
    return LvalueRef::bind(s);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut empty: Vec<libc::c_char> = vec![0];
    let _dtor_empty = std::mem::DropGuard::new(&raw mut empty, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((empty).len() - 1) == (0_usize)));
    let mut s1: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"hello".as_ptr()),
        (0..)
            .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s1 = std::mem::DropGuard::new(&raw mut s1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((s1).len() - 1) == (5_usize)));
    assert!((((s1).len() - 1) == ((s1).len() - 1)));
    assert!(((s1[(0_usize)] as i32) == (('h' as libc::c_char) as i32)));
    assert!(((s1[(1_usize)] as i32) == (('e' as libc::c_char) as i32)));
    assert!(((s1[(2_usize)] as i32) == (('l' as libc::c_char) as i32)));
    assert!(((s1[(3_usize)] as i32) == (('l' as libc::c_char) as i32)));
    assert!(((s1[(4_usize)] as i32) == (('o' as libc::c_char) as i32)));
    assert!(
        ((s1) == {
            std::slice::from_raw_parts(
                (c"hello".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    assert!(
        ((s1) != {
            std::slice::from_raw_parts(
                (c"world".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"world".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    assert!(
        (!((s1) != {
            std::slice::from_raw_parts(
                (c"hello".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        }))
    );
    let mut p1: *const libc::c_char = ((s1).as_mut_ptr()).cast_const();
    assert!((((*p1.offset((0) as isize)) as i32) == (('h' as libc::c_char) as i32)));
    assert!((((*p1.offset((1) as isize)) as i32) == (('e' as libc::c_char) as i32)));
    assert!((((*p1.offset((2) as isize)) as i32) == (('l' as libc::c_char) as i32)));
    assert!((((*p1.offset((3) as isize)) as i32) == (('l' as libc::c_char) as i32)));
    assert!((((*p1.offset((4) as isize)) as i32) == (('o' as libc::c_char) as i32)));
    let mut s2: Vec<libc::c_char> = vec![('a' as libc::c_char); (10_usize) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect();
    let _dtor_s2 = std::mem::DropGuard::new(&raw mut s2, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut p2: *const libc::c_char = ((s2).as_mut_ptr()).cast_const();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((s2).len() - 1)) {
            'for_body: {
                assert!(
                    ((((*p2.offset((i) as isize)) as i32) == (('a' as libc::c_char) as i32))
                        && ((s2[(i as usize)] as i32) == (('a' as libc::c_char) as i32)))
                );
            }
            i.prefix_inc();
        }
    }
    assert!((((s2).len() - 1) == (10_usize)));
    assert!((((s2).len() - 1) == ((s2).len() - 1)));
    s2[(0_usize)] = ('b' as libc::c_char);
    s2[(1_usize)] = ('c' as libc::c_char);
    assert!(((s2[(0_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((s2[(1_usize)] as i32) == (('c' as libc::c_char) as i32)));
    {
        let mut i: u32 = 2_u32;
        'loop_: while ((i as usize) < ((s2).len() - 1)) {
            'for_body: {
                assert!(
                    ((((*p2.offset((i) as isize)) as i32) == (('a' as libc::c_char) as i32))
                        && ((s2[(i as usize)] as i32) == (('a' as libc::c_char) as i32)))
                );
            }
            i.prefix_inc();
        }
    }
    let mut s3: Vec<libc::c_char> = {
        let __range = (2_usize)
            ..::std::cmp::min(
                (2_usize) + (5_usize),
                (*(&mut s2 as *const Vec<libc::c_char>)).len() - 1,
            );
        let mut __tmp1 = (&*(&mut s2 as *const Vec<libc::c_char>))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    };
    let _dtor_s3 = std::mem::DropGuard::new(&raw mut s3, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((s3).len() - 1) == (5_usize)));
    assert!((((s3).len() - 1) == ((s3).len() - 1)));
    let mut p3: *const libc::c_char = ((s3).as_mut_ptr()).cast_const();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((s3).len() - 1)) {
            'for_body: {
                assert!((((*p3.offset((i) as isize)) as i32) == (s3[(i as usize)] as i32)));
            }
            i.prefix_inc();
        }
    }
    let mut s4: Vec<libc::c_char> = {
        let __range = (1_usize)
            ..::std::cmp::min(
                (1_usize)
                    + (match (s1).iter().rposition(|&c| {
                        ::std::ffi::CStr::from_ptr((c"l".as_ptr()))
                            .to_bytes()
                            .contains(&(c as u8))
                    }) {
                        Some(idx) => idx,
                        None => usize::MAX,
                    }),
                (*(&mut s1 as *const Vec<libc::c_char>)).len() - 1,
            );
        let mut __tmp1 = (&*(&mut s1 as *const Vec<libc::c_char>))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    };
    let _dtor_s4 = std::mem::DropGuard::new(&raw mut s4, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((s4).len() - 1) == (3_usize)));
    assert!((((s4).len() - 1) == ((s4).len() - 1)));
    let mut p4: *const libc::c_char = ((s4).as_mut_ptr()).cast_const();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((s4).len() - 1)) {
            'for_body: {
                assert!((((*p4.offset((i) as isize)) as i32) == (s4[(i as usize)] as i32)));
            }
            i.prefix_inc();
        }
    }
    let mut s5: Vec<libc::c_char> = {
        let mut __tmp2 = ((s1).clone());
        __tmp2.pop();
        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
            (c", world".as_ptr()),
            (0..)
                .position(|i| *(c", world".as_ptr()).add(i) == 0)
                .unwrap(),
        ));
        __tmp2.push(0);
        __tmp2
    };
    let _dtor_s5 = std::mem::DropGuard::new(&raw mut s5, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((s5).len() - 1) == (12_usize)));
    assert!((((s5).len() - 1) == ((s5).len() - 1)));
    let mut p5: *const libc::c_char = ((s5).as_mut_ptr()).cast_const();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((s5).len() - 1)) {
            'for_body: {
                assert!((((*p5.offset((i) as isize)) as i32) == (s5[(i as usize)] as i32)));
            }
            i.prefix_inc();
        }
    }
    let mut arr: [libc::c_char; 7] = [
        ('b' as libc::c_char),
        ('a' as libc::c_char),
        ('r' as libc::c_char),
        (' ' as libc::c_char),
        ('f' as libc::c_char),
        ('o' as libc::c_char),
        ('o' as libc::c_char),
    ];
    let mut string: Vec<libc::c_char> =
        std::slice::from_raw_parts(((arr.as_mut_ptr()).cast_const()), (3_usize))
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect();
    let _dtor_string = std::mem::DropGuard::new(&raw mut string, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((string).len() - 1) == (3_usize)));
    assert!(((string[(0_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((string[(1_usize)] as i32) == (('a' as libc::c_char) as i32)));
    assert!(((string[(2_usize)] as i32) == (('r' as libc::c_char) as i32)));
    assert!(
        ((string) == {
            std::slice::from_raw_parts(
                (c"bar".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"bar".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    {
        (string).pop();
        (string).resize((3_usize) as usize, 0);
        (string).push(0)
    };
    assert!((((string).len() - 1) == (3_usize)));
    assert!(((string[(0_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((string[(1_usize)] as i32) == (('a' as libc::c_char) as i32)));
    assert!(((string[(2_usize)] as i32) == (('r' as libc::c_char) as i32)));
    assert!(
        ((string) == {
            std::slice::from_raw_parts(
                (c"bar".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"bar".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    {
        (string).pop();
        (string).resize((5_usize) as usize, 0);
        (string).push(0)
    };
    assert!((((string).len() - 1) == (5_usize)));
    assert!(((string[(0_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((string[(1_usize)] as i32) == (('a' as libc::c_char) as i32)));
    assert!(((string[(2_usize)] as i32) == (('r' as libc::c_char) as i32)));
    assert!(((string[(3_usize)] as i32) == (0)));
    assert!(((string[(4_usize)] as i32) == (0)));
    string[(3_usize)] = ('a' as libc::c_char);
    string[(4_usize)] = ('b' as libc::c_char);
    assert!(((string[(3_usize)] as i32) == (('a' as libc::c_char) as i32)));
    assert!(((string[(4_usize)] as i32) == (('b' as libc::c_char) as i32)));
    string[(3_usize)] = (0 as libc::c_char);
    string[(4_usize)] = (0 as libc::c_char);
    {
        (string).pop();
        (string).resize((4_usize) as usize, 0);
        (string).push(0)
    };
    assert!((((string).len() - 1) == (4_usize)));
    assert!(((string[(0_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((string[(1_usize)] as i32) == (('a' as libc::c_char) as i32)));
    assert!(((string[(2_usize)] as i32) == (('r' as libc::c_char) as i32)));
    assert!(((string[(3_usize)] as i32) == (0)));
    let mut result: Vec<libc::c_char> = {
        let mut __tmp2 = ((string).clone());
        __tmp2.pop();
        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
            (c" foo".as_ptr()),
            (0..).position(|i| *(c" foo".as_ptr()).add(i) == 0).unwrap(),
        ));
        __tmp2.push(0);
        __tmp2
    };
    let _dtor_result = std::mem::DropGuard::new(&raw mut result, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((result).len() - 1) == (8_usize)));
    assert!(((result[(0_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((result[(1_usize)] as i32) == (('a' as libc::c_char) as i32)));
    assert!(((result[(2_usize)] as i32) == (('r' as libc::c_char) as i32)));
    assert!(((result[(3_usize)] as i32) == (0)));
    assert!(((result[(4_usize)] as i32) == ((' ' as libc::c_char) as i32)));
    assert!(((result[(5_usize)] as i32) == (('f' as libc::c_char) as i32)));
    assert!(((result[(6_usize)] as i32) == (('o' as libc::c_char) as i32)));
    assert!(((result[(7_usize)] as i32) == (('o' as libc::c_char) as i32)));
    let mut substr_0: Vec<libc::c_char> = {
        let __range = (5_usize)
            ..::std::cmp::min(
                (5_usize) + (3_usize),
                (*(&mut result as *const Vec<libc::c_char>)).len() - 1,
            );
        let mut __tmp1 = (&*(&mut result as *const Vec<libc::c_char>))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    };
    let _dtor_substr_0 = std::mem::DropGuard::new(&raw mut substr_0, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((substr_0).len() - 1) == (3_usize)));
    assert!(((substr_0[(0_usize)] as i32) == (('f' as libc::c_char) as i32)));
    assert!(((substr_0[(1_usize)] as i32) == (('o' as libc::c_char) as i32)));
    assert!(((substr_0[(2_usize)] as i32) == (('o' as libc::c_char) as i32)));
    let mut substr_1: Vec<libc::c_char> = {
        let __range = (0_usize)
            ..::std::cmp::min(
                (0_usize) + (5_usize),
                (*(&mut result as *const Vec<libc::c_char>)).len() - 1,
            );
        let mut __tmp1 = (&*(&mut result as *const Vec<libc::c_char>))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    };
    let _dtor_substr_1 = std::mem::DropGuard::new(&raw mut substr_1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((substr_1).len() - 1) == (5_usize)));
    assert!(((substr_1[(0_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((substr_1[(1_usize)] as i32) == (('a' as libc::c_char) as i32)));
    assert!(((substr_1[(2_usize)] as i32) == (('r' as libc::c_char) as i32)));
    assert!(((substr_1[(3_usize)] as i32) == (0)));
    assert!(((substr_1[(4_usize)] as i32) == ((' ' as libc::c_char) as i32)));
    let mut substr_2: Vec<libc::c_char> = {
        let __range = (0_usize)
            ..::std::cmp::min(
                (0_usize) + (15_usize),
                (*(&mut result as *const Vec<libc::c_char>)).len() - 1,
            );
        let mut __tmp1 = (&*(&mut result as *const Vec<libc::c_char>))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    };
    let _dtor_substr_2 = std::mem::DropGuard::new(&raw mut substr_2, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!((((substr_2).len() - 1) == (8_usize)));
    assert!(((substr_2[(0_usize)] as i32) == (('b' as libc::c_char) as i32)));
    assert!(((substr_2[(1_usize)] as i32) == (('a' as libc::c_char) as i32)));
    assert!(((substr_2[(2_usize)] as i32) == (('r' as libc::c_char) as i32)));
    assert!(((substr_2[(3_usize)] as i32) == (0)));
    assert!(((substr_2[(4_usize)] as i32) == ((' ' as libc::c_char) as i32)));
    assert!(((substr_2[(5_usize)] as i32) == (('f' as libc::c_char) as i32)));
    assert!(((substr_2[(6_usize)] as i32) == (('o' as libc::c_char) as i32)));
    assert!(((substr_2[(7_usize)] as i32) == (('o' as libc::c_char) as i32)));
    let mut pos: usize = match (result).iter().rposition(|&c| {
        ::std::ffi::CStr::from_ptr((c"b".as_ptr()))
            .to_bytes()
            .contains(&(c as u8))
    }) {
        Some(idx) => idx,
        None => usize::MAX,
    };
    assert!(((pos) == (0_usize)));
    pos = match (result).iter().rposition(|&c| {
        ::std::ffi::CStr::from_ptr((c"f".as_ptr()))
            .to_bytes()
            .contains(&(c as u8))
    }) {
        Some(idx) => idx,
        None => usize::MAX,
    };
    assert!(((pos) == (5_usize)));
    pos = match (result).iter().rposition(|&c| {
        ::std::ffi::CStr::from_ptr((c"o".as_ptr()))
            .to_bytes()
            .contains(&(c as u8))
    }) {
        Some(idx) => idx,
        None => usize::MAX,
    };
    assert!(((pos) == (7_usize)));
    pos = match (result).iter().rposition(|&c| {
        ::std::ffi::CStr::from_ptr((c"x".as_ptr()))
            .to_bytes()
            .contains(&(c as u8))
    }) {
        Some(idx) => idx,
        None => usize::MAX,
    };
    assert!(((pos) == ((-1_i64 as u64) as usize)));
    let mut bytes: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"a\xe9".as_ptr()),
        (0..)
            .take_while(|&i| *(c"a\xe9".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_bytes = std::mem::DropGuard::new(&raw mut bytes, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        ((match (bytes).iter().rposition(|&c| {
            ::std::ffi::CStr::from_ptr((c"\xe9".as_ptr()))
                .to_bytes()
                .contains(&(c as u8))
        }) {
            Some(idx) => idx,
            None => usize::MAX,
        }) == (1_usize))
    );
    assert!(
        ((match (bytes).iter().rposition(|&c| {
            ::std::ffi::CStr::from_ptr((c"\xc3".as_ptr()))
                .to_bytes()
                .contains(&(c as u8))
        }) {
            Some(idx) => idx,
            None => usize::MAX,
        }) == ((-1_i64 as u64) as usize))
    );
    pos = {
        let __hay = &(result)[..(result).len() - 1];
        let __needle = ::std::slice::from_raw_parts((c"f".as_ptr()), libc::strlen((c"f".as_ptr())));
        ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
            .find(|&__i| __hay[__i..].starts_with(__needle))
            .unwrap_or(usize::MAX)
    };
    assert!(((pos) == (5_usize)));
    pos = {
        let __hay = &(result)[..(result).len() - 1];
        let __needle =
            ::std::slice::from_raw_parts((c"oo".as_ptr()), libc::strlen((c"oo".as_ptr())));
        ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
            .find(|&__i| __hay[__i..].starts_with(__needle))
            .unwrap_or(usize::MAX)
    };
    assert!(((pos) == (6_usize)));
    pos = {
        let __hay = &(result)[..(result).len() - 1];
        let __needle = ::std::slice::from_raw_parts((c"x".as_ptr()), libc::strlen((c"x".as_ptr())));
        ((0_usize)..=__hay.len().saturating_sub(__needle.len()))
            .find(|&__i| __hay[__i..].starts_with(__needle))
            .unwrap_or(usize::MAX)
    };
    assert!(((pos) == ((-1_i64 as u64) as usize)));
    let mut string_to_cast: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"cast".as_ptr()),
        (0..)
            .take_while(|&i| *(c"cast".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_string_to_cast = std::mem::DropGuard::new(&raw mut string_to_cast, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut output_data: *mut u8 =
        ((&mut string_to_cast[(0_usize)] as *mut libc::c_char) as *mut libc::c_char as *mut u8);
    assert!((((*output_data) as i32) == (('c' as libc::c_char) as i32)));
    assert!((((*output_data.offset((1) as isize)) as i32) == (('a' as libc::c_char) as i32)));
    assert!((((*output_data.offset((2) as isize)) as i32) == (('s' as libc::c_char) as i32)));
    assert!((((*output_data.offset((3) as isize)) as i32) == (('t' as libc::c_char) as i32)));
    let mut diff: i64 = (-3_i32 as i64);
    assert!(((diff) < (0_i64)));
    diff += 6_i64;
    assert!(((diff) == (3_i64)));
    let mut substr_pos: usize = 1_usize;
    let mut once: Vec<libc::c_char> = {
        let mut __tmp_0 = { substr_pos.postfix_inc() };
        let __range = (__tmp_0)
            ..::std::cmp::min(
                (__tmp_0) + (2_usize),
                (*(&mut s1 as *const Vec<libc::c_char>)).len() - 1,
            );
        let mut __tmp1 = (&*(&mut s1 as *const Vec<libc::c_char>))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    };
    let _dtor_once = std::mem::DropGuard::new(&raw mut once, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    libc::printf(
        c"position: %s %zu\n".as_ptr() as *const libc::c_char,
        ((once).as_ptr()),
        (substr_pos),
    );
    let mut substr_count: usize = 2_usize;
    {
        (once) = ({
            let __range = (1_usize)
                ..::std::cmp::min(
                    (1_usize) + (substr_count.postfix_inc()),
                    (*(&mut s1 as *const Vec<libc::c_char>)).len() - 1,
                );
            let mut __tmp1 = (&*(&mut s1 as *const Vec<libc::c_char>))[__range].to_vec();
            __tmp1.push(0);
            __tmp1
        });
        (&raw mut (once)).bind_lvalue()
    };
    libc::printf(
        c"count: %s %zu\n".as_ptr() as *const libc::c_char,
        ((once).as_ptr()),
        (substr_count),
    );
    let mut receiver_calls: i32 = 0;
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (once) = (match ((temporary!(
                __tmp_2,
                counted_string_0(&raw mut __tmp_2, LvalueRef::bind(&mut receiver_calls),)
            ) as *const Vec<libc::c_char>),)
            {
                (__tmp_1,) => {
                    let __range = (1_usize)
                        ..::std::cmp::min(
                            (1_usize) + (2_usize),
                            (*(__tmp_1 as *const Vec<libc::c_char>)).len() - 1,
                        );
                    let mut __tmp1 = (&*(__tmp_1 as *const Vec<libc::c_char>))[__range].to_vec();
                    __tmp1.push(0);
                    __tmp1
                }
            });
            (&raw mut (once)).bind_lvalue()
        }
    };
    libc::printf(
        c"receiver: %s %d\n".as_ptr() as *const libc::c_char,
        ((once).as_ptr()),
        (receiver_calls),
    );
    let mut ref_calls: i32 = 0;
    let mut target: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"ab".as_ptr()),
        (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_target = std::mem::DropGuard::new(&raw mut target, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    match ((((counted_ref_1(
        LvalueRef::bind(&mut target),
        LvalueRef::bind(&mut ref_calls),
    ))
    .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),)
    {
        (__tmp_3,) => {
            (*__tmp_3).pop();
            (*__tmp_3).resize((1_usize) as usize, 0);
            (*__tmp_3).push(0)
        }
    };
    (*((match ((((counted_ref_1(
        LvalueRef::bind(&mut target),
        LvalueRef::bind(&mut ref_calls),
    ))
    .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),)
    {
        (__tmp_4,) => {
            if (0_usize) >= (*__tmp_4).len() - 1 {
                panic!("out of bounds access")
            }
            (&mut (&mut (*__tmp_4))[(0_usize)]).bind_lvalue()
        }
    })
    .as_ptr() as *mut libc::c_char)) = ('A' as libc::c_char);
    libc::printf(
        c"reference receiver: %s %d\n".as_ptr() as *const libc::c_char,
        ((target).as_ptr()),
        (ref_calls),
    );
    {
        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"copy: %s\n".as_ptr() as *const libc::c_char,
            ((*temporary!(__tmp_5 = (target).clone())).as_ptr()),
        )
    };
    let mut targets: [Vec<libc::c_char>; 2] = [
        std::slice::from_raw_parts(
            (c"cd".as_ptr()),
            (0..).take_while(|&i| *(c"cd".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
        std::slice::from_raw_parts(
            (c"ef".as_ptr()),
            (0..).take_while(|&i| *(c"ef".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
    ];
    let _dtor_targets = std::mem::DropGuard::new(&raw mut targets, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut target_index: i32 = 0;
    match ((&mut targets[(target_index.postfix_inc()) as usize] as *mut Vec<libc::c_char>),) {
        (__tmp_6,) => {
            (*__tmp_6).pop();
            (*__tmp_6).resize((1_usize) as usize, 0);
            (*__tmp_6).push(0)
        }
    };
    libc::printf(
        c"element receiver: %s %s %d\n".as_ptr() as *const libc::c_char,
        ((targets[(0) as usize]).as_ptr()),
        ((targets[(1) as usize]).as_ptr()),
        (target_index),
    );
    let mut chained: Vec<libc::c_char> = vec![0];
    let _dtor_chained = std::mem::DropGuard::new(&raw mut chained, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    match ((((match (((({
        (chained) = ((target).clone());
        (&raw mut (chained)).bind_lvalue()
    })
    .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),)
    {
        (__tmp_8,) => {
            (*__tmp_8).splice((*__tmp_8).len().saturating_sub(1)..(*__tmp_8).len(), {
                let mut v = ::std::slice::from_raw_parts((c"bc".as_ptr()), (2_usize)).to_vec();
                v.push(0);
                v
            });
            (&raw mut (*__tmp_8)).bind_lvalue()
        }
    })
    .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),)
    {
        (__tmp_7,) => {
            (*__tmp_7).splice(
                (0_usize)..(0_usize) + (1_usize),
                ::std::slice::from_raw_parts((c"X".as_ptr()), (1_usize)).to_vec(),
            );
            (&raw mut (*__tmp_7)).bind_lvalue()
        }
    };
    assert!(
        (((chained) == {
            std::slice::from_raw_parts(
                (c"Xbc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"Xbc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        }) && ((target) == {
            std::slice::from_raw_parts(
                (c"A".as_ptr()),
                (0..).take_while(|&i| *(c"A".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        }))
    );
    match (((({
        (chained) = (std::mem::replace(&mut once, vec![0]));
        (&raw mut (chained)).bind_lvalue()
    })
    .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),)
    {
        (__tmp_9,) => {
            (*__tmp_9).splice((*__tmp_9).len().saturating_sub(1)..(*__tmp_9).len(), {
                let mut v = ::std::slice::from_raw_parts((c"!".as_ptr()), (1_usize)).to_vec();
                v.push(0);
                v
            });
            (&raw mut (*__tmp_9)).bind_lvalue()
        }
    };
    assert!(
        ((chained) == {
            std::slice::from_raw_parts(
                (c"el!".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"el!".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    let mut self_: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"ab".as_ptr()),
        (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_self_ = std::mem::DropGuard::new(&raw mut self_, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut self_ptr: *mut Vec<libc::c_char> = (&mut self_ as *mut Vec<libc::c_char>);
    {
        (self_).splice(
            (self_).len() - 1..(self_).len() - 1,
            ::std::vec::from_elem((self_[(0_usize)]), (2_usize) as usize),
        );
        (&raw mut (self_)).bind_lvalue()
    };
    {
        (*self_ptr).splice(
            (*self_ptr).len() - 1..(*self_ptr).len() - 1,
            ::std::vec::from_elem(((&mut (*self_ptr))[(1_usize)]), (1_usize) as usize),
        );
        (&raw mut (*self_ptr)).bind_lvalue()
    };
    assert!(
        ((self_) == {
            std::slice::from_raw_parts(
                (c"abaab".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abaab".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    match (((({
        (*self_ptr).splice(
            (*self_ptr).len() - 1..(*self_ptr).len() - 1,
            ::std::vec::from_elem(('c' as libc::c_char), (1_usize) as usize),
        );
        (&raw mut (*self_ptr)).bind_lvalue()
    })
    .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),)
    {
        (__tmp_10,) => {
            (*__tmp_10).splice(
                (*__tmp_10).len() - 1..(*__tmp_10).len() - 1,
                ::std::vec::from_elem(('d' as libc::c_char), (1_usize) as usize),
            );
            (&raw mut (*__tmp_10)).bind_lvalue()
        }
    };
    let self_ref: *mut Vec<libc::c_char> = (({
        (self_).splice(
            (self_).len() - 1..(self_).len() - 1,
            ::std::vec::from_elem(('e' as libc::c_char), (1_usize) as usize),
        );
        (&raw mut (self_)).bind_lvalue()
    })
    .as_ptr() as *mut Vec<libc::c_char>);
    {
        (*self_ref).splice(
            (*self_ref).len() - 1..(*self_ref).len() - 1,
            ::std::vec::from_elem(('f' as libc::c_char), (1_usize) as usize),
        );
        (&raw mut (*self_ref)).bind_lvalue()
    };
    assert!(
        ((self_) == {
            std::slice::from_raw_parts(
                (c"abaabcdef".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abaabcdef".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    let mut local: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"x".as_ptr()),
        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_local = std::mem::DropGuard::new(&raw mut local, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    match (((({
        (local).splice(
            (local).len() - 1..(local).len() - 1,
            ::std::vec::from_elem((local[(0_usize)]), (1_usize) as usize),
        );
        (&raw mut (local)).bind_lvalue()
    })
    .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),)
    {
        (__tmp_11,) => {
            (*__tmp_11).splice(
                (*__tmp_11).len() - 1..(*__tmp_11).len() - 1,
                ::std::vec::from_elem(('y' as libc::c_char), (1_usize) as usize),
            );
            (&raw mut (*__tmp_11)).bind_lvalue()
        }
    };
    {
        (local) = ((local).clone());
        (&raw mut (local)).bind_lvalue()
    };
    assert!(
        ((local) == {
            std::slice::from_raw_parts(
                (c"xxy".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"xxy".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    let mut t0: usize = ((s1).len() - 1);
    let mut t1: usize = (t0).wrapping_add(((*p1) as usize));
    let mut t2: usize = (t1).wrapping_add(((s2).len() - 1));
    let mut t3: usize = (t2).wrapping_add(((s3).len() - 1));
    let mut t4: usize = (t3).wrapping_add(((s4).len() - 1));
    assert!((((t4).wrapping_add(((s5).len() - 1))) == (139_usize)));
    {
        temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_12 = (-42_i32)
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            )) == {
                std::slice::from_raw_parts(
                    (c"-42".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"-42".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_13 = ((-9223372036854775807_i64) - (1_i64))
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            )) == {
                std::slice::from_raw_parts(
                    (c"-9223372036854775808".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"-9223372036854775808".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_14 = ((1_i64) << (40))
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            )) == {
                std::slice::from_raw_parts(
                    (c"1099511627776".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"1099511627776".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_15 = (4294967295_u32)
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            )) == {
                std::slice::from_raw_parts(
                    (c"4294967295".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"4294967295".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_16 = (18446744073709551615_u64)
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            )) == {
                std::slice::from_raw_parts(
                    (c"18446744073709551615".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"18446744073709551615".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_17 = (0_u64)
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            )) == {
                std::slice::from_raw_parts(
                    (c"0".as_ptr()),
                    (0..).take_while(|&i| *(c"0".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_18 = libcc2rs::format_c(b"%f", &[VaArg::Double((1.5_f32) as f64)])
                    .into_iter()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            )) == {
                std::slice::from_raw_parts(
                    (c"1.500000".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"1.500000".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_19 = libcc2rs::format_c(b"%f", &[VaArg::Double((-0.25_f64) as f64)])
                    .into_iter()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            )) == {
                std::slice::from_raw_parts(
                    (c"-0.250000".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"-0.250000".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    let mut label: Vec<libc::c_char> = (t0 as u64)
        .format_into(&mut std::fmt::NumBuffer::new())
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>();
    let _dtor_label = std::mem::DropGuard::new(&raw mut label, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        ((label) == {
            std::slice::from_raw_parts(
                (c"5".as_ptr()),
                (0..).take_while(|&i| *(c"5".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        })
    );
    let mut five: i32 = (t0 as i32);
    let mut bits: u32 = 4294967280_u32;
    {
        temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_20 = (-five)
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            )) == {
                std::slice::from_raw_parts(
                    (c"-5".as_ptr()),
                    (0..).take_while(|&i| *(c"-5".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }) && ((*temporary!(
                __tmp_21 = (!bits)
                    .format_into(&mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            )) == {
                std::slice::from_raw_parts(
                    (c"15".as_ptr()),
                    (0..).take_while(|&i| *(c"15".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
