#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn receiver_0(
    mut m: *mut Map<i32, (i32, CxxVector<i32>)>,
    mut v: *mut CxxVector<i32>,
    mut calls: *mut i32,
) -> *mut Map<i32, (i32, CxxVector<i32>)> {
    (*calls).prefix_inc();
    (*CxxVector::element((v).bind_lvalue(), 2_usize)) = 9;
    return m;
}
pub unsafe fn hint_1(
    mut m: *mut Map<i32, (i32, CxxVector<i32>)>,
    mut v: *mut CxxVector<i32>,
    mut calls: *mut i32,
) -> BidirectionalIterator<(i32, CxxVector<i32>)> {
    (*calls).prefix_inc();
    (*CxxVector::element((v).bind_lvalue(), 2_usize)) = 7;
    return (*m).end();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut select_receiver: i32 = 1;
        'loop_: while ((select_receiver) >= (0)) {
            'for_body: {
                let mut m: Map<i32, (i32, CxxVector<i32>)> = Map::new();
                object!(v, CxxVector<i32>, |v| {
                    temporary!(__tmp_1: [ i32 ; 3] );
                    temporary!(__tmp_0: CxxInitializerList<i32> );
                    Constructor::constructor(
                        (v),
                        (({
                            temporary!(
                                __tmp_0 = CxxInitializerList::new(
                                    ({
                                        temporary!(__tmp_1 = [1, 2, 3,]);
                                        &mut __tmp_1
                                    } as *const i32),
                                    3
                                )
                            );
                            &mut __tmp_0
                        })
                        .bind_parameter_object(),),
                    )
                });
                let mut a: i32 = 0;
                let mut b: i32 = 0;
                if (select_receiver != 0) {
                    {
                        temporary!(__tmp_4: BidirectionalIterator<(i32, CxxVector<i32>)> );
                        {
                            let mut __tmp_2 = {
                                receiver_0(
                                    (&mut m as *mut Map<i32, (i32, CxxVector<i32>)>),
                                    (&mut v as *mut CxxVector<i32>),
                                    (&mut a as *mut i32),
                                )
                            };
                            let mut __tmp_3 = {
                                {
                                    let mut __v: BidirectionalIterator<(i32, CxxVector<i32>)> =
                                        ZeroInitialization::zero_init();
                                    CopyConstructible::copy_constructor(
                                        (&raw mut __v),
                                        ({
                                            temporary!(
                                                __tmp_4 = hint_1(
                                                    (&mut m
                                                        as *mut Map<i32, (i32, CxxVector<i32>)>),
                                                    (&mut v as *mut CxxVector<i32>),
                                                    (&mut b as *mut i32),
                                                )
                                            );
                                            &mut __tmp_4
                                        })
                                        .bind_lvalue_const(),
                                    );
                                    __v
                                }
                            };
                            let mut __tmp_5 = { (1, (v).clone()) };
                            let _ = (__tmp_3).clone();
                            (*__tmp_2).emplace(__tmp_5).0
                        }
                    };
                } else {
                    {
                        temporary!(__tmp_6: BidirectionalIterator<(i32, CxxVector<i32>)> );
                        {
                            let _ = {
                                let mut __v: BidirectionalIterator<(i32, CxxVector<i32>)> =
                                    ZeroInitialization::zero_init();
                                CopyConstructible::copy_constructor(
                                    (&raw mut __v),
                                    ({
                                        temporary!(
                                            __tmp_6 = hint_1(
                                                (&mut m as *mut Map<i32, (i32, CxxVector<i32>)>),
                                                (&mut v as *mut CxxVector<i32>),
                                                (&mut b as *mut i32),
                                            )
                                        );
                                        &mut __tmp_6
                                    })
                                    .bind_lvalue_const(),
                                );
                                __v
                            };
                            m.emplace((1, (v).clone())).0
                        }
                    };
                }
                let inserted: *const CxxVector<i32> = {
                    temporary!(__tmp_7: i32 );
                    &raw const (*m
                        .get(
                            &(*{
                                temporary!(__tmp_7 = 1);
                                &mut __tmp_7
                            }),
                        )
                        .expect("out of range!"))
                    .1
                };
                libc::printf(
                    c"receiver=%d hint=%d source=%d inserted=%d\n".as_ptr() as *const libc::c_char,
                    (a),
                    (b),
                    (*CxxVector::element((&mut v).bind_lvalue(), 2_usize)),
                    (*CxxVector::element_const((inserted).bind_lvalue_const(), 2_usize)),
                );
            }
            select_receiver.prefix_dec();
        }
    }
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
