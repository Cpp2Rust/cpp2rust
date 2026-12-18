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
    let _dtor_s = std::mem::DropGuard::new(&raw mut s, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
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
    let _dtor_out = std::mem::DropGuard::new(&raw mut out, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    libc::printf(
        c"receiver: %s %d\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        (calls),
    );
    calls = 0;
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (out) = (match ((temporary!(
                __tmp_3,
                temporary_1(&raw mut __tmp_3, LvalueRef::bind(&mut calls),)
            ) as *const Vec<libc::c_char>),)
            {
                (__tmp_2,) => {
                    let __range = (1_usize)
                        ..::std::cmp::min(
                            (1_usize) + (2_usize),
                            (*(__tmp_2 as *const Vec<libc::c_char>)).len() - 1,
                        );
                    let mut __tmp1 = (&*(__tmp_2 as *const Vec<libc::c_char>))[__range].to_vec();
                    __tmp1.push(0);
                    __tmp1
                }
            });
            (&raw mut (out)).bind_lvalue()
        }
    };
    libc::printf(
        c"temporary: %s %d\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        (calls),
    );
    {
        (out) = ({
            let mut __tmp_4 = {
                ({
                    s[(0_usize)] = ('j' as libc::c_char);
                    0
                } as usize)
            };
            let __range = (__tmp_4)
                ..::std::cmp::min(
                    (__tmp_4) + (2_usize),
                    (*(&mut s as *const Vec<libc::c_char>)).len() - 1,
                );
            let mut __tmp1 = (&*(&mut s as *const Vec<libc::c_char>))[__range].to_vec();
            __tmp1.push(0);
            __tmp1
        });
        (&raw mut (out)).bind_lvalue()
    };
    libc::printf(
        c"position mutation: %s %s\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        ((s).as_ptr()),
    );
    {
        (out) = ({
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
        });
        (&raw mut (out)).bind_lvalue()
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
        (out) = ({
            let __range = (1_usize)
                ..::std::cmp::min(
                    (1_usize) + (2_usize),
                    (*(p as *const Vec<libc::c_char>)).len() - 1,
                );
            let mut __tmp1 = (&*(p as *const Vec<libc::c_char>))[__range].to_vec();
            __tmp1.push(0);
            __tmp1
        });
        (&raw mut (out)).bind_lvalue()
    };
    libc::printf(
        c"pointer: %s\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
    );
    {
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (out) = (match ((temporary!(
                __tmp_6 = match ((temporary!(
                    __tmp_8 = std::slice::from_raw_parts(
                        (c"hello".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ) as *const Vec<libc::c_char>),)
                {
                    (__tmp_7,) => {
                        {
                            let __range = (1_usize)
                                ..::std::cmp::min(
                                    (1_usize) + (3_usize),
                                    (*(__tmp_7 as *const Vec<libc::c_char>)).len() - 1,
                                );
                            let mut __tmp1 =
                                (&*(__tmp_7 as *const Vec<libc::c_char>))[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    }
                }
            ) as *const Vec<libc::c_char>),)
            {
                (__tmp_5,) => {
                    let __range = (1_usize)
                        ..::std::cmp::min(
                            (1_usize) + (1_usize),
                            (*(__tmp_5 as *const Vec<libc::c_char>)).len() - 1,
                        );
                    let mut __tmp1 = (&*(__tmp_5 as *const Vec<libc::c_char>))[__range].to_vec();
                    __tmp1.push(0);
                    __tmp1
                }
            });
            (&raw mut (out)).bind_lvalue()
        }
    };
    libc::printf(
        c"nested: %s\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
    );
    {
        (out) = ({
            let mut __tmp_9 = { ((s).len() - 1) };
            let __range = (__tmp_9)
                ..::std::cmp::min(
                    (__tmp_9) + (0_usize),
                    (*(&mut s as *const Vec<libc::c_char>)).len() - 1,
                );
            let mut __tmp1 = (&*(&mut s as *const Vec<libc::c_char>))[__range].to_vec();
            __tmp1.push(0);
            __tmp1
        });
        (&raw mut (out)).bind_lvalue()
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
    let _dtor_field = std::mem::DropGuard::new(&raw mut field, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut text: Text = Text { value: &mut field };
    {
        (out) = ({
            let __range = (1_usize)
                ..::std::cmp::min(
                    (1_usize) + (2_usize),
                    (*(text.value as *const Vec<libc::c_char>)).len() - 1,
                );
            let mut __tmp1 = (&*(text.value as *const Vec<libc::c_char>))[__range].to_vec();
            __tmp1.push(0);
            __tmp1
        });
        (&raw mut (out)).bind_lvalue()
    };
    libc::printf(
        c"field: %s %s\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        ((*text.value).as_ptr()),
    );
    object!(strings, (CxxVector<Vec<libc::c_char>>), |strings| {
        temporary!(__tmp_10: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
        Constructor::constructor(
            (strings),
            ((&mut (CxxInitializerList::new(
                (temporary!(
                    __tmp_10 = [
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
        (out) = (match (
            (((CxxVector::element((&mut strings).bind_lvalue(), (index.postfix_inc()))
                .bind_lvalue())
            .as_ptr() as *mut Vec<libc::c_char>) as *const Vec<libc::c_char>),
        ) {
            (__tmp_11,) => {
                let __range = (1_usize)
                    ..::std::cmp::min(
                        (1_usize) + (2_usize),
                        (*(__tmp_11 as *const Vec<libc::c_char>)).len() - 1,
                    );
                let mut __tmp1 = (&*(__tmp_11 as *const Vec<libc::c_char>))[__range].to_vec();
                __tmp1.push(0);
                __tmp1
            }
        });
        (&raw mut (out)).bind_lvalue()
    };
    libc::printf(
        c"element: %s %zu\n".as_ptr() as *const libc::c_char,
        ((out).as_ptr()),
        (index),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
