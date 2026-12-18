#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<Vec<CxxVector<Vec<libc::c_char>>>>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    {
        let mut __init: Vec<CxxVector<Vec<libc::c_char>>> = Vec::new();
        let __elem = CxxVector::emplace_back(
            (&mut v).bind_lvalue(),
            (RvalueRef::<Vec<CxxVector<Vec<libc::c_char>>>>::bind(
                &raw mut __init,
            ),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem.bind_lvalue()
    };
    {
        let mut __init: Vec<CxxVector<Vec<libc::c_char>>> = Vec::new();
        let __elem = CxxVector::emplace_back(
            (&mut v).bind_lvalue(),
            (RvalueRef::<Vec<CxxVector<Vec<libc::c_char>>>>::bind(
                &raw mut __init,
            ),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem.bind_lvalue()
    };
    object!(row, (CxxVector<Vec<libc::c_char>>), |row| {
        DefaultConstructible::default_constructor((row))
    });
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_0 = std::slice::from_raw_parts(
                    (c"a".as_ptr()),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_1 = std::slice::from_raw_parts(
                    (c"bc".as_ptr()),
                    (0..).take_while(|&i| *(c"bc".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            ))
            .bind_rvalue(),
        )
    };
    (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut Vec<CxxVector<Vec<libc::c_char>>>))
        .push(((row).clone()));
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_2 = std::slice::from_raw_parts(
                    (c"def".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"def".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            ))
            .bind_rvalue(),
        )
    };
    (*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
        as *mut Vec<CxxVector<Vec<libc::c_char>>>))
        .push(((row).clone()));
    (*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
        as *mut Vec<CxxVector<Vec<libc::c_char>>>))
        .push_mut({
            let mut __v: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor((&raw mut __v));
            __v
        })
        .bind_lvalue();
    {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            ((match (
                (((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>),
            ) {
                (__tmp_3,) => {
                    let __n = (*__tmp_3).len() - 1;
                    (&mut (&mut (*__tmp_3))[__n]).bind_lvalue()
                }
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (temporary!(
                __tmp_4 = {
                    let mut __tmp2 = ((*((CxxVector::element(
                        (((&mut (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))
                            .bind_lvalue())
                        .as_ptr()
                            as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                            .bind_lvalue())
                        .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                            .bind_lvalue(),
                        (1_usize),
                    )
                    .bind_lvalue())
                    .as_ptr() as *mut Vec<libc::c_char>))
                        .clone());
                    __tmp2.pop();
                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                        (c"x".as_ptr()),
                        (0..).position(|i| *(c"x".as_ptr()).add(i) == 0).unwrap(),
                    ));
                    __tmp2.push(0);
                    __tmp2
                }
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        ((CxxVector::size(
            (((&mut (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_ptr()
                as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                .bind_lvalue())
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue_const()
        )) == (2_usize))
    );
    assert!(
        (((CxxVector::size(
            (((&mut (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_ptr()
                as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                .bind_lvalue())
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue_const()
        )) == (3_usize))
            && ((*((CxxVector::element(
                (((&mut (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))
                    .bind_lvalue())
                .as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                    .bind_lvalue())
                .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                    .bind_lvalue(),
                (2_usize)
            )
            .bind_lvalue())
            .as_ptr() as *mut Vec<libc::c_char>))
                == {
                    std::slice::from_raw_parts(
                        (c"def".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"def".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
    );
    assert!(
        ((*((CxxVector::element(
            ((match (
                (((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>),
            ) {
                (__tmp_5,) => {
                    {
                        let __n = (*__tmp_5).len() - 1;
                        (&mut (&mut (*__tmp_5))[__n]).bind_lvalue()
                    }
                }
            })
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (0_usize)
        )
        .bind_lvalue())
        .as_ptr() as *mut Vec<libc::c_char>))
            == {
                std::slice::from_raw_parts(
                    (c"bcx".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"bcx".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
    );
    object!(
        copy,
        (CxxVector<Vec<CxxVector<Vec<libc::c_char>>>>),
        |copy| CopyConstructible::copy_constructor((copy), (&mut v).bind_lvalue_const())
    );
    {
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (
            (((CxxVector::element(
                (((&mut (&mut (*((CxxVector::element((&mut copy).bind_lvalue(), (0_usize))
                    .bind_lvalue())
                .as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                    .bind_lvalue())
                .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                    .bind_lvalue(),
                (0_usize),
            )
            .bind_lvalue())
            .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
            (temporary!(
                __tmp_8 = std::slice::from_raw_parts(
                    (c"z".as_ptr()),
                    (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            ) as *mut Vec<libc::c_char>),
        ) {
            (__tmp_6, __tmp_7) => {
                (*__tmp_6) = (std::mem::replace(&mut (*__tmp_7), vec![0]));
                (&raw mut (*__tmp_6)).bind_lvalue()
            }
        }
    };
    (*((match ((((CxxVector::element(
        (((&mut (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_ptr() as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
            .bind_lvalue())
        .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
            .bind_lvalue(),
        (1_usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),)
    {
        (__tmp_9,) => {
            if (0_usize) >= (*__tmp_9).len() - 1 {
                panic!("out of bounds access")
            }
            (&mut (&mut (*__tmp_9))[(0_usize)]).bind_lvalue()
        }
    })
    .as_ptr() as *mut libc::c_char)) = ('B' as libc::c_char);
    assert!(
        (((*((CxxVector::element(
            (((&mut (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_ptr()
                as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                .bind_lvalue())
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (0_usize)
        )
        .bind_lvalue())
        .as_ptr() as *mut Vec<libc::c_char>))
            == {
                std::slice::from_raw_parts(
                    (c"a".as_ptr()),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
            && ((*((CxxVector::element(
                (((&mut (&mut (*((CxxVector::element((&mut copy).bind_lvalue(), (0_usize))
                    .bind_lvalue())
                .as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                    .bind_lvalue())
                .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                    .bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_ptr() as *mut Vec<libc::c_char>))
                == {
                    std::slice::from_raw_parts(
                        (c"z".as_ptr()),
                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }))
    );
    assert!(
        (((*((CxxVector::element(
            (((&mut (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_ptr()
                as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                .bind_lvalue())
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (1_usize)
        )
        .bind_lvalue())
        .as_ptr() as *mut Vec<libc::c_char>))
            == {
                std::slice::from_raw_parts(
                    (c"Bc".as_ptr()),
                    (0..).take_while(|&i| *(c"Bc".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
            && ((*((CxxVector::element(
                (((&mut (&mut (*((CxxVector::element((&mut copy).bind_lvalue(), (0_usize))
                    .bind_lvalue())
                .as_ptr()
                    as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                    .bind_lvalue())
                .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                    .bind_lvalue(),
                (1_usize)
            )
            .bind_lvalue())
            .as_ptr() as *mut Vec<libc::c_char>))
                == {
                    std::slice::from_raw_parts(
                        (c"bc".as_ptr()),
                        (0..).take_while(|&i| *(c"bc".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }))
    );
    (*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
        as *mut Vec<CxxVector<Vec<libc::c_char>>>))
        .remove(0);
    assert!(
        ((*((CxxVector::element(
            (((&mut (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_ptr()
                as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                .bind_lvalue())
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue(),
            (0_usize)
        )
        .bind_lvalue())
        .as_ptr() as *mut Vec<libc::c_char>))
            == {
                std::slice::from_raw_parts(
                    (c"bcx".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"bcx".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
    );
    assert!(
        ((CxxVector::size(
            (((&mut (&mut (*((CxxVector::element((&mut copy).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_ptr() as *mut Vec<CxxVector<Vec<libc::c_char>>>)))[0])
                .bind_lvalue())
            .as_ptr() as *mut CxxVector<Vec<libc::c_char>>)
                .bind_lvalue_const()
        )) == (3_usize))
    );
    assert!(((CxxVector::size((&mut row).bind_lvalue_const())) == (3_usize)));
    let mut d: Vec<i32> = Vec::new();
    let _dtor_d = std::mem::DropGuard::new(&raw mut d, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut first: i32 = 1;
    let mut last: i32 = 2;
    (d).push((first));
    (d).push((last));
    let r: *mut i32 = (((&mut (d)[0]).bind_lvalue()).as_ptr() as *mut i32);
    (*r) = 5;
    let c: *const i32 = (({
        let __n = (d).len() - 1;
        (&mut (d)[__n]).bind_lvalue()
    })
    .as_ptr() as *mut i32);
    assert!((((*(((&mut (d)[0]).bind_lvalue()).as_ptr() as *mut i32)) == (5)) && ((*c) == (2))));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
