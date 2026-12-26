#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Text {
    pub value: *mut Vec<libc::c_char>,
}
pub unsafe fn receiver_0(
    s: LvalueRef<Vec<libc::c_char>>,
    calls: LvalueRef<i32>,
) -> LvalueRef<Vec<libc::c_char>> {
    let s = (s.as_ptr() as *mut Vec<libc::c_char>);
    let calls = (calls.as_ptr() as *mut i32);
    (*calls).prefix_inc();
    return LvalueRef::bind(s);
}
pub unsafe fn temporary_1(__return: *mut Vec<libc::c_char>, calls: LvalueRef<i32>) {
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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"hello".as_ptr()),
        (0..)
            .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut calls: i32 = 0;
    let mut out: Vec<libc::c_char> = match (
        (((receiver_0(LvalueRef::bind(&mut s), LvalueRef::bind(&mut calls))).as_ptr()
            as *mut Vec<libc::c_char>) as *const Vec<libc::c_char>),
        { (calls as usize) },
    ) {
        (__tmp_0, mut __tmp_1) => {
            let __range = (__tmp_1)
                ..::std::cmp::min(
                    (__tmp_1) + (2_usize),
                    (*(__tmp_0 as *const Vec<libc::c_char>)).len() - 1,
                );
            let mut __tmp1 = (&*(__tmp_0 as *const Vec<libc::c_char>))[__range].to_vec();
            __tmp1.push(0);
            __tmp1
        }
    };
    let _dtor_out = DestroyGuard::new(&raw mut out);
    libc::printf(
        c"receiver: %s %d\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        (calls),
    );
    calls = 0;
    {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (out) = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_2 = match ((temporary!(
                        __tmp_4,
                        temporary_1(&raw mut __tmp_4, LvalueRef::bind(&mut calls),)
                    ) as *const Vec<libc::c_char>),)
                    {
                        (__tmp_3,) => {
                            {
                                let __range = (1_usize)
                                    ..::std::cmp::min(
                                        (1_usize) + (2_usize),
                                        (*(__tmp_3 as *const Vec<libc::c_char>)).len() - 1,
                                    );
                                let mut __tmp1 =
                                    (&*(__tmp_3 as *const Vec<libc::c_char>))[__range].to_vec();
                                __tmp1.push(0);
                                __tmp1
                            }
                        }
                    }
                ))),
                vec![0],
            );
        }
    };
    libc::printf(
        c"temporary: %s %d\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        (calls),
    );
    {
        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (out) = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_5 = {
                        let mut __tmp_6 = {
                            ({
                                s[(0_usize)] = ('j' as libc::c_char);
                                0
                            } as usize)
                        };
                        let __range = (__tmp_6)
                            ..::std::cmp::min(
                                (__tmp_6) + (2_usize),
                                (*(&mut s as *const Vec<libc::c_char>)).len() - 1,
                            );
                        let mut __tmp1 = (&*(&mut s as *const Vec<libc::c_char>))[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                ))),
                vec![0],
            );
        }
    };
    libc::printf(
        c"position mutation: %s %s\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        ((s).as_ptr()),
    );
    {
        temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (out) = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_7 = {
                        let __range = (0_usize)
                            ..::std::cmp::min(
                                (0_usize)
                                    + ({
                                        s[(1_usize)] = ('a' as libc::c_char);
                                        2
                                    } as usize),
                                (*(&mut s as *const Vec<libc::c_char>)).len() - 1,
                            );
                        let mut __tmp1 = (&*(&mut s as *const Vec<libc::c_char>))[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                ))),
                vec![0],
            );
        }
    };
    libc::printf(
        c"count mutation: %s %s\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        ((s).as_ptr()),
    );
    out[(0_usize)] = ('X' as libc::c_char);
    s[(1_usize)] = ('b' as libc::c_char);
    libc::printf(
        c"independent: %s %s\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        ((s).as_ptr()),
    );
    let mut p: *const Vec<libc::c_char> = (&mut s as *mut Vec<libc::c_char>).cast_const();
    {
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (out) = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_8 = {
                        let __range = (1_usize)
                            ..::std::cmp::min(
                                (1_usize) + (2_usize),
                                (*(p as *const Vec<libc::c_char>)).len() - 1,
                            );
                        let mut __tmp1 = (&*(p as *const Vec<libc::c_char>))[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                ))),
                vec![0],
            );
        }
    };
    libc::printf(
        c"pointer: %s\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
    );
    {
        temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (out) = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_9 = match ((temporary!(
                        __tmp_11 = match ((temporary!(
                            __tmp_13 = std::slice::from_raw_parts(
                                (c"hello".as_ptr()),
                                (0..)
                                    .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        ) as *const Vec<libc::c_char>),)
                        {
                            (__tmp_12,) => {
                                {
                                    let __range = (1_usize)
                                        ..::std::cmp::min(
                                            (1_usize) + (3_usize),
                                            (*(__tmp_12 as *const Vec<libc::c_char>)).len() - 1,
                                        );
                                    let mut __tmp1 = (&*(__tmp_12 as *const Vec<libc::c_char>))
                                        [__range]
                                        .to_vec();
                                    __tmp1.push(0);
                                    __tmp1
                                }
                            }
                        }
                    ) as *const Vec<libc::c_char>),)
                    {
                        (__tmp_10,) => {
                            {
                                let __range = (1_usize)
                                    ..::std::cmp::min(
                                        (1_usize) + (1_usize),
                                        (*(__tmp_10 as *const Vec<libc::c_char>)).len() - 1,
                                    );
                                let mut __tmp1 =
                                    (&*(__tmp_10 as *const Vec<libc::c_char>))[__range].to_vec();
                                __tmp1.push(0);
                                __tmp1
                            }
                        }
                    }
                ))),
                vec![0],
            );
        }
    };
    libc::printf(
        c"nested: %s\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
    );
    {
        temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (out) = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_14 = {
                        let mut __tmp_15 = { ((s).len() - 1) };
                        let __range = (__tmp_15)
                            ..::std::cmp::min(
                                (__tmp_15) + (0_usize),
                                (*(&mut s as *const Vec<libc::c_char>)).len() - 1,
                            );
                        let mut __tmp1 = (&*(&mut s as *const Vec<libc::c_char>))[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                ))),
                vec![0],
            );
        }
    };
    libc::printf(
        c"empty: %zu\n".as_ptr() as *const libc::c_char,
        ((out).len() - 1),
    );
    let mut field: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"hello".as_ptr()),
        (0..)
            .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_field = DestroyGuard::new(&raw mut field);
    let mut text: Text = Text { value: &mut field };
    {
        temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (out) = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_16 = {
                        let __range = (1_usize)
                            ..::std::cmp::min(
                                (1_usize) + (2_usize),
                                (*(text.value as *const Vec<libc::c_char>)).len() - 1,
                            );
                        let mut __tmp1 =
                            (&*(text.value as *const Vec<libc::c_char>))[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                ))),
                vec![0],
            );
        }
    };
    libc::printf(
        c"field: %s %s\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        ((*text.value).as_ptr()),
    );
    object!(strings, (CxxVector<Vec<libc::c_char>>), |strings| {
        temporary!(__tmp_17: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            (strings),
            ((&mut (CxxInitializerList::new(
                (temporary!(
                    __tmp_17 = [
                        std::slice::from_raw_parts(
                            (c"hello".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"world".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"world".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    let mut index: usize = 0_usize;
    {
        temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (out) = std::mem::replace(
                &mut (*(temporary!(
                    __tmp_18 = match ((&mut *CxxVector::element(
                        (&mut strings).bind_lvalue(),
                        (index.postfix_inc())
                    ) as *const Vec<libc::c_char>),)
                    {
                        (__tmp_19,) => {
                            {
                                let __range = (1_usize)
                                    ..::std::cmp::min(
                                        (1_usize) + (2_usize),
                                        (*(__tmp_19 as *const Vec<libc::c_char>)).len() - 1,
                                    );
                                let mut __tmp1 =
                                    (&*(__tmp_19 as *const Vec<libc::c_char>))[__range].to_vec();
                                __tmp1.push(0);
                                __tmp1
                            }
                        }
                    }
                ))),
                vec![0],
            );
        }
    };
    libc::printf(
        c"element: %s %zu\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        (index),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
