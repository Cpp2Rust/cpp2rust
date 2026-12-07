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
    let mut v: UnsafeCxxVector<
        Vec<UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>>,
        UnsafeCxxStdAllocator<
            Vec<UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>>,
        >,
    > = {
        let mut __v: UnsafeCxxVector<
            Vec<UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>>,
            UnsafeCxxStdAllocator<
                Vec<UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>>,
            >,
        > = ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut __init = Vec::new();
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        Vec<
                            UnsafeCxxVector<
                                Vec<libc::c_char>,
                                UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                            >,
                        >,
                        UnsafeCxxStdAllocator<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                        >,
                    >,
                >)
                .bind(),
            (RvalueRef::<
                Vec<UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>>,
            >::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init = Vec::new();
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        Vec<
                            UnsafeCxxVector<
                                Vec<libc::c_char>,
                                UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                            >,
                        >,
                        UnsafeCxxStdAllocator<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                        >,
                    >,
                >)
                .bind(),
            (RvalueRef::<
                Vec<UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>>,
            >::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    let mut row: UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>> = {
        let mut __v: UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut row
            as LvalueRef<
                UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
            >)
            .bind(),
        (&mut {
            std::slice::from_raw_parts(
                c"a".as_ptr(),
                (0..).take_while(|&i| *c"a".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        })
            .bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut row
            as LvalueRef<
                UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
            >)
            .bind(),
        (&mut {
            std::slice::from_raw_parts(
                c"bc".as_ptr(),
                (0..).take_while(|&i| *c"bc".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        })
            .bind(),
    );
    *UnsafeCxxVector::element(
        (&mut v
            as LvalueRef<
                UnsafeCxxVector<
                    Vec<
                        UnsafeCxxVector<
                            Vec<libc::c_char>,
                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                        >,
                    >,
                    UnsafeCxxStdAllocator<
                        Vec<
                            UnsafeCxxVector<
                                Vec<libc::c_char>,
                                UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                            >,
                        >,
                    >,
                >,
            >)
            .bind(),
        0_usize,
    )
    .push((row).clone());
    UnsafeCxxVector::push_back(
        (&mut row
            as LvalueRef<
                UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
            >)
            .bind(),
        (&mut {
            std::slice::from_raw_parts(
                c"def".as_ptr(),
                (0..).take_while(|&i| *c"def".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        })
            .bind(),
    );
    *UnsafeCxxVector::element(
        (&mut v
            as LvalueRef<
                UnsafeCxxVector<
                    Vec<
                        UnsafeCxxVector<
                            Vec<libc::c_char>,
                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                        >,
                    >,
                    UnsafeCxxStdAllocator<
                        Vec<
                            UnsafeCxxVector<
                                Vec<libc::c_char>,
                                UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                            >,
                        >,
                    >,
                >,
            >)
            .bind(),
        1_usize,
    )
    .push((row).clone());
    *UnsafeCxxVector::element(
        (&mut v
            as LvalueRef<
                UnsafeCxxVector<
                    Vec<
                        UnsafeCxxVector<
                            Vec<libc::c_char>,
                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                        >,
                    >,
                    UnsafeCxxStdAllocator<
                        Vec<
                            UnsafeCxxVector<
                                Vec<libc::c_char>,
                                UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                            >,
                        >,
                    >,
                >,
            >)
            .bind(),
        1_usize,
    )
    .push_mut({
        let mut __v: UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    });
    UnsafeCxxVector::push_back(
        (match ((&mut *UnsafeCxxVector::element(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        Vec<
                            UnsafeCxxVector<
                                Vec<libc::c_char>,
                                UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                            >,
                        >,
                        UnsafeCxxStdAllocator<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                        >,
                    >,
                >)
                .bind(),
            1_usize,
        )
            as *mut Vec<
                UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
            >),)
        {
            (__tmp_3,) => {
                let __n = (*__tmp_3).len() - 1;
                &raw mut (&mut (*__tmp_3))[__n]
            }
        }
            as LvalueRef<
                UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
            >)
            .bind(),
        (&mut {
            {
                let mut __tmp2 = (*UnsafeCxxVector::element(
                    (&raw mut *UnsafeCxxVector::element(
                        (&mut v
                            as LvalueRef<
                                UnsafeCxxVector<
                                    Vec<
                                        UnsafeCxxVector<
                                            Vec<libc::c_char>,
                                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                        >,
                                    >,
                                    UnsafeCxxStdAllocator<
                                        Vec<
                                            UnsafeCxxVector<
                                                Vec<libc::c_char>,
                                                UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                            >,
                                        >,
                                    >,
                                >,
                            >)
                            .bind(),
                        0_usize,
                    )[0]
                        as LvalueRef<
                            UnsafeCxxVector<
                                Vec<libc::c_char>,
                                UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                            >,
                        >)
                        .bind(),
                    1_usize,
                ))
                .clone();
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    c"x".as_ptr(),
                    (0..).position(|i| *c"x".as_ptr().add(i) == 0).unwrap(),
                ));
                __tmp2.push(0);
                __tmp2
            }
        })
            .bind(),
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&raw mut *UnsafeCxxVector::element(
                (&mut v
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                            UnsafeCxxStdAllocator<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                            >,
                        >,
                    >)
                    .bind(),
                0_usize
            )[0]
                as LvalueRef<
                    Const<
                        UnsafeCxxVector<
                            Vec<libc::c_char>,
                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                        >,
                    >,
                >)
                .bind()
        )) == (2_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&raw mut *UnsafeCxxVector::element(
                (&mut v
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                            UnsafeCxxStdAllocator<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                            >,
                        >,
                    >)
                    .bind(),
                1_usize
            )[0]
                as LvalueRef<
                    Const<
                        UnsafeCxxVector<
                            Vec<libc::c_char>,
                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                        >,
                    >,
                >)
                .bind()
        )) == (3_usize))
            && (*UnsafeCxxVector::element(
                (&raw mut *UnsafeCxxVector::element(
                    (&mut v
                        as LvalueRef<
                            UnsafeCxxVector<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                                UnsafeCxxStdAllocator<
                                    Vec<
                                        UnsafeCxxVector<
                                            Vec<libc::c_char>,
                                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                        >,
                                    >,
                                >,
                            >,
                        >)
                        .bind(),
                    1_usize
                )[0]
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<libc::c_char>,
                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                        >,
                    >)
                    .bind(),
                2_usize
            ) == {
                std::slice::from_raw_parts(
                    c"def".as_ptr(),
                    (0..).take_while(|&i| *c"def".as_ptr().add(i) != 0).count() + 1,
                )
                .to_vec()
            })
    );
    assert!(
        *UnsafeCxxVector::element(
            (match ((&mut *UnsafeCxxVector::element(
                (&mut v
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                            UnsafeCxxStdAllocator<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                            >,
                        >,
                    >)
                    .bind(),
                1_usize
            )
                as *mut Vec<
                    UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
                >),)
            {
                (__tmp_5,) => {
                    {
                        let __n = (*__tmp_5).len() - 1;
                        &raw mut (&mut (*__tmp_5))[__n]
                    }
                }
            }
                as LvalueRef<
                    UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
                >)
                .bind(),
            0_usize
        ) == {
            std::slice::from_raw_parts(
                c"bcx".as_ptr(),
                (0..).take_while(|&i| *c"bcx".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        }
    );
    let mut copy: UnsafeCxxVector<
        Vec<UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>>,
        UnsafeCxxStdAllocator<
            Vec<UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>>,
        >,
    > = {
        let mut __v: UnsafeCxxVector<
            Vec<UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>>,
            UnsafeCxxStdAllocator<
                Vec<UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>>,
            >,
        > = ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(&raw mut __v, (&mut v).bind());
        __v
    };
    match (
        (&mut *UnsafeCxxVector::element(
            (&raw mut *UnsafeCxxVector::element(
                (&mut copy
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                            UnsafeCxxStdAllocator<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                            >,
                        >,
                    >)
                    .bind(),
                0_usize,
            )[0]
                as LvalueRef<
                    UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
                >)
                .bind(),
            0_usize,
        ) as *mut Vec<libc::c_char>),
        (&mut {
            std::slice::from_raw_parts(
                c"z".as_ptr(),
                (0..).take_while(|&i| *c"z".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        } as *mut Vec<libc::c_char>),
    ) {
        (__tmp_6, __tmp_7) => {
            (*__tmp_6) = std::mem::replace(&mut (*__tmp_7), vec![0]);
        }
    };
    (*match ((&mut *UnsafeCxxVector::element(
        (&raw mut *UnsafeCxxVector::element(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        Vec<
                            UnsafeCxxVector<
                                Vec<libc::c_char>,
                                UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                            >,
                        >,
                        UnsafeCxxStdAllocator<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                        >,
                    >,
                >)
                .bind(),
            0_usize,
        )[0]
            as LvalueRef<
                UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
            >)
            .bind(),
        1_usize,
    ) as *mut Vec<libc::c_char>),)
    {
        (__tmp_8,) => {
            if 0_usize >= (*__tmp_8).len() - 1 {
                panic!("out of bounds access")
            }
            &mut (&mut (*__tmp_8))[0_usize]
        }
    }) = ('B' as libc::c_char);
    assert!(
        (*UnsafeCxxVector::element(
            (&raw mut *UnsafeCxxVector::element(
                (&mut v
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                            UnsafeCxxStdAllocator<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                            >,
                        >,
                    >)
                    .bind(),
                0_usize
            )[0]
                as LvalueRef<
                    UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
                >)
                .bind(),
            0_usize
        ) == {
            std::slice::from_raw_parts(
                c"a".as_ptr(),
                (0..).take_while(|&i| *c"a".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        }) && (*UnsafeCxxVector::element(
            (&raw mut *UnsafeCxxVector::element(
                (&mut copy
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                            UnsafeCxxStdAllocator<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                            >,
                        >,
                    >)
                    .bind(),
                0_usize
            )[0]
                as LvalueRef<
                    UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
                >)
                .bind(),
            0_usize
        ) == {
            std::slice::from_raw_parts(
                c"z".as_ptr(),
                (0..).take_while(|&i| *c"z".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        })
    );
    assert!(
        (*UnsafeCxxVector::element(
            (&raw mut *UnsafeCxxVector::element(
                (&mut v
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                            UnsafeCxxStdAllocator<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                            >,
                        >,
                    >)
                    .bind(),
                0_usize
            )[0]
                as LvalueRef<
                    UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
                >)
                .bind(),
            1_usize
        ) == {
            std::slice::from_raw_parts(
                c"Bc".as_ptr(),
                (0..).take_while(|&i| *c"Bc".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        }) && (*UnsafeCxxVector::element(
            (&raw mut *UnsafeCxxVector::element(
                (&mut copy
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                            UnsafeCxxStdAllocator<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                            >,
                        >,
                    >)
                    .bind(),
                0_usize
            )[0]
                as LvalueRef<
                    UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
                >)
                .bind(),
            1_usize
        ) == {
            std::slice::from_raw_parts(
                c"bc".as_ptr(),
                (0..).take_while(|&i| *c"bc".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        })
    );
    *UnsafeCxxVector::element(
        (&mut v
            as LvalueRef<
                UnsafeCxxVector<
                    Vec<
                        UnsafeCxxVector<
                            Vec<libc::c_char>,
                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                        >,
                    >,
                    UnsafeCxxStdAllocator<
                        Vec<
                            UnsafeCxxVector<
                                Vec<libc::c_char>,
                                UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                            >,
                        >,
                    >,
                >,
            >)
            .bind(),
        1_usize,
    )
    .remove(0);
    assert!(
        *UnsafeCxxVector::element(
            (&raw mut *UnsafeCxxVector::element(
                (&mut v
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                            UnsafeCxxStdAllocator<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                            >,
                        >,
                    >)
                    .bind(),
                1_usize
            )[0]
                as LvalueRef<
                    UnsafeCxxVector<Vec<libc::c_char>, UnsafeCxxStdAllocator<Vec<libc::c_char>>>,
                >)
                .bind(),
            0_usize
        ) == {
            std::slice::from_raw_parts(
                c"bcx".as_ptr(),
                (0..).take_while(|&i| *c"bcx".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        }
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&raw mut *UnsafeCxxVector::element(
                (&mut copy
                    as LvalueRef<
                        UnsafeCxxVector<
                            Vec<
                                UnsafeCxxVector<
                                    Vec<libc::c_char>,
                                    UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                >,
                            >,
                            UnsafeCxxStdAllocator<
                                Vec<
                                    UnsafeCxxVector<
                                        Vec<libc::c_char>,
                                        UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                                    >,
                                >,
                            >,
                        >,
                    >)
                    .bind(),
                1_usize
            )[0]
                as LvalueRef<
                    Const<
                        UnsafeCxxVector<
                            Vec<libc::c_char>,
                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                        >,
                    >,
                >)
                .bind()
        )) == (3_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut row
                as LvalueRef<
                    Const<
                        UnsafeCxxVector<
                            Vec<libc::c_char>,
                            UnsafeCxxStdAllocator<Vec<libc::c_char>>,
                        >,
                    >,
                >)
                .bind()
        )) == (3_usize))
    );
    let mut d: Vec<i32> = Vec::new();
    let mut first: i32 = 1;
    let mut last: i32 = 2;
    d.push(first);
    d.push(last);
    let r: *mut i32 = &raw mut d[0];
    (*r) = 5;
    let c: *const i32 = {
        let __n = d.len() - 1;
        &raw mut d[__n]
    };
    assert!(((d[0]) == (5)) && ((*c) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
