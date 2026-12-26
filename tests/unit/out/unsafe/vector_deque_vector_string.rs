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
        Constructor::construct((v), ())
    });
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), ());
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), ());
    object!(row, (CxxVector<Vec<libc::c_char>>), |row| {
        Constructor::construct((row), ())
    });
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(
                    std::slice::from_raw_parts(
                        (c"a".as_ptr()),
                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec(),
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_1,
                (&raw mut __tmp_1).write(
                    std::slice::from_raw_parts(
                        (c"bc".as_ptr()),
                        (0..).take_while(|&i| *(c"bc".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec(),
                )
            ))
            .bind_rvalue(),
        )
    };
    (*CxxVector::element((&mut v).bind_lvalue(), (0_usize))).push(((row).clone()));
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(
                    std::slice::from_raw_parts(
                        (c"def".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"def".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec(),
                )
            ))
            .bind_rvalue(),
        )
    };
    (*CxxVector::element((&mut v).bind_lvalue(), (1_usize))).push(((row).clone()));
    deque_emplace_back::<
        CxxVector<Vec<libc::c_char>>,
        CxxAllocator<CxxVector<Vec<libc::c_char>>>,
        _,
        _,
    >(
        (*CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_mut(),
        (),
    );
    {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (match ((&mut *CxxVector::element((&mut v).bind_lvalue(), (1_usize))
                as *mut Vec<CxxVector<Vec<libc::c_char>>>),)
            {
                (__tmp_3,) => {
                    let __n = (*__tmp_3).len() - 1;
                    &raw mut (&mut (*__tmp_3))[__n]
                }
            })
            .bind_lvalue(),
            (temporary!(__tmp_4, {
                let mut __tmp2 = ((*CxxVector::element(
                    (&raw mut (&mut (*CxxVector::element((&mut v).bind_lvalue(), (0_usize))))[0])
                        .bind_lvalue(),
                    (1_usize),
                ))
                .clone());
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).position(|i| *(c"x".as_ptr()).add(i) == 0).unwrap(),
                ));
                __tmp2.push(0);
                (&raw mut __tmp_4).write(__tmp2)
            }))
            .bind_rvalue(),
        )
    };
    assert!(
        ((CxxVector::size(
            (&raw mut (&mut (*CxxVector::element((&mut v).bind_lvalue(), (0_usize))))[0])
                .bind_lvalue_const()
        )) == (2_usize))
    );
    assert!(
        (((CxxVector::size(
            (&raw mut (&mut (*CxxVector::element((&mut v).bind_lvalue(), (1_usize))))[0])
                .bind_lvalue_const()
        )) == (3_usize))
            && ((*CxxVector::element(
                (&raw mut (&mut (*CxxVector::element((&mut v).bind_lvalue(), (1_usize))))[0])
                    .bind_lvalue(),
                (2_usize)
            )) == {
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
        ((*CxxVector::element(
            (match ((&mut *CxxVector::element((&mut v).bind_lvalue(), (1_usize))
                as *mut Vec<CxxVector<Vec<libc::c_char>>>),)
            {
                (__tmp_5,) => {
                    {
                        let __n = (*__tmp_5).len() - 1;
                        &raw mut (&mut (*__tmp_5))[__n]
                    }
                }
            })
            .bind_lvalue(),
            (0_usize)
        )) == {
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
        |copy| Constructor::construct((copy), ((&mut v).bind_lvalue_const(),))
    );
    {
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (
            (&mut *CxxVector::element(
                (&raw mut (&mut (*CxxVector::element((&mut copy).bind_lvalue(), (0_usize))))[0])
                    .bind_lvalue(),
                (0_usize),
            ) as *mut Vec<libc::c_char>),
            (temporary!(
                __tmp_8,
                (&raw mut __tmp_8).write(
                    std::slice::from_raw_parts(
                        (c"z".as_ptr()),
                        (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec(),
                )
            ) as *mut Vec<libc::c_char>),
        ) {
            (__tmp_6, __tmp_7) => {
                (*__tmp_6) = (std::mem::replace(&mut (*__tmp_7), vec![0]));
            }
        }
    };
    (*match ((&mut *CxxVector::element(
        (&raw mut (&mut (*CxxVector::element((&mut v).bind_lvalue(), (0_usize))))[0]).bind_lvalue(),
        (1_usize),
    ) as *mut Vec<libc::c_char>),)
    {
        (__tmp_9,) => {
            if (0_usize) >= (*__tmp_9).len() - 1 {
                panic!("out of bounds access")
            }
            &mut (&mut (*__tmp_9))[(0_usize)]
        }
    }) = ('B' as libc::c_char);
    assert!(
        (((*CxxVector::element(
            (&raw mut (&mut (*CxxVector::element((&mut v).bind_lvalue(), (0_usize))))[0])
                .bind_lvalue(),
            (0_usize)
        )) == {
            std::slice::from_raw_parts(
                (c"a".as_ptr()),
                (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        }) && ((*CxxVector::element(
            (&raw mut (&mut (*CxxVector::element((&mut copy).bind_lvalue(), (0_usize))))[0])
                .bind_lvalue(),
            (0_usize)
        )) == {
            std::slice::from_raw_parts(
                (c"z".as_ptr()),
                (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        }))
    );
    assert!(
        (((*CxxVector::element(
            (&raw mut (&mut (*CxxVector::element((&mut v).bind_lvalue(), (0_usize))))[0])
                .bind_lvalue(),
            (1_usize)
        )) == {
            std::slice::from_raw_parts(
                (c"Bc".as_ptr()),
                (0..).take_while(|&i| *(c"Bc".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        }) && ((*CxxVector::element(
            (&raw mut (&mut (*CxxVector::element((&mut copy).bind_lvalue(), (0_usize))))[0])
                .bind_lvalue(),
            (1_usize)
        )) == {
            std::slice::from_raw_parts(
                (c"bc".as_ptr()),
                (0..).take_while(|&i| *(c"bc".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        }))
    );
    (*CxxVector::element((&mut v).bind_lvalue(), (1_usize))).remove(0);
    assert!(
        ((*CxxVector::element(
            (&raw mut (&mut (*CxxVector::element((&mut v).bind_lvalue(), (1_usize))))[0])
                .bind_lvalue(),
            (0_usize)
        )) == {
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
            (&raw mut (&mut (*CxxVector::element((&mut copy).bind_lvalue(), (1_usize))))[0])
                .bind_lvalue_const()
        )) == (3_usize))
    );
    assert!(((CxxVector::size((&mut row).bind_lvalue_const())) == (3_usize)));
    object!(d, (Vec<i32>), |d| (d).write(Vec::new()));
    let mut first: i32 = 1;
    let mut last: i32 = 2;
    (d).push((first));
    (d).push((last));
    let r: *mut i32 = &raw mut (d)[0];
    (*r) = 5;
    let c: *const i32 = {
        let __n = (d).len() - 1;
        &raw mut (d)[__n]
    };
    assert!(((((d)[0]) == (5)) && ((*c) == (2))));
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<CxxAllocator<Vec<CxxVector<Vec<libc::c_char>>>>, (), OrphanRuleMarker>
    for Vec<CxxVector<Vec<libc::c_char>>>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<CxxVector<Vec<libc::c_char>>>>>,
        p: *mut Vec<CxxVector<Vec<libc::c_char>>>,
        __args: (),
    ) {
        let () = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<CxxVector<Vec<libc::c_char>>>>);
        &({
            let __p: *mut Vec<CxxVector<Vec<libc::c_char>>> = (p as *mut ::libc::c_void).cast();
            (__p).write(Vec::new());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<CxxVector<Vec<libc::c_char>>>, (), OrphanRuleMarker>
    for CxxVector<Vec<libc::c_char>>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<Vec<libc::c_char>>>>,
        p: *mut CxxVector<Vec<libc::c_char>>,
        __args: (),
    ) {
        let () = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<CxxVector<Vec<libc::c_char>>>);
        &({
            let __p: *mut CxxVector<Vec<libc::c_char>> = (p as *mut ::libc::c_void).cast();
            Constructor::construct((__p), ());
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
