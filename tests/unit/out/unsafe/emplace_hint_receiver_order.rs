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
    (*CxxVector::element((v).bind_lvalue(), (2_usize))) = 9;
    return m;
}
pub unsafe fn hint_1(
    __return: *mut BidirectionalIterator<(i32, CxxVector<i32>)>,
    mut m: *mut Map<i32, (i32, CxxVector<i32>)>,
    mut v: *mut CxxVector<i32>,
    mut calls: *mut i32,
) {
    (*calls).prefix_inc();
    (*CxxVector::element((v).bind_lvalue(), (2_usize))) = 7;
    (__return).write((*m).end());
    return;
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
                object!(m, (Map<i32, (i32, CxxVector<i32>)>), |m| (m)
                    .write(Map::new()));
                object!(v, (CxxVector<i32>), |v| Constructor::constructor(
                    (v),
                    (
                        (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                            .bind_parameter_object(),
                    )
                ));
                let mut a: i32 = 0;
                let mut b: i32 = 0;
                if (select_receiver != 0) {
                    {
                        temporary!(__tmp_3: BidirectionalIterator<(i32, CxxVector<i32>)> = ZeroInitialization::zero_init());
                        temporary!(__tmp_2: BidirectionalIterator<(i32, CxxVector<i32>)> = ZeroInitialization::zero_init());
                        {
                            let mut __v: BidirectionalIterator<(i32, CxxVector<i32>)> =
                                ZeroInitialization::zero_init();
                            match (
                                {
                                    receiver_0(
                                        (&mut m as *mut Map<i32, (i32, CxxVector<i32>)>),
                                        (&mut v as *mut CxxVector<i32>),
                                        (&mut a as *mut i32),
                                    )
                                },
                                (temporary!(
                                    __tmp_2,
                                    CopyConstructible::copy_constructor(
                                        (&raw mut __tmp_2),
                                        (temporary!(
                                            __tmp_3,
                                            hint_1(
                                                &raw mut __tmp_3,
                                                (&mut m as *mut Map<i32, (i32, CxxVector<i32>)>),
                                                (&mut v as *mut CxxVector<i32>),
                                                (&mut b as *mut i32),
                                            )
                                        ))
                                        .bind_lvalue_const()
                                    )
                                )
                                    as *mut BidirectionalIterator<(i32, CxxVector<i32>)>),
                                {
                                    {
                                        let mut __v: (i32, CxxVector<i32>) =
                                            ZeroInitialization::zero_init();
                                        (&raw mut __v).write(((1), ((v).clone())));
                                        __v
                                    }
                                },
                            ) {
                                (mut __tmp_0, __tmp_1, mut __tmp_4) => {
                                    let _ = (__tmp_1).bind_parameter_object();
                                    (&raw mut __v).write((*__tmp_0).emplace(__tmp_4).0)
                                }
                            };
                        }
                    };
                } else {
                    {
                        temporary!(__tmp_6: BidirectionalIterator<(i32, CxxVector<i32>)> = ZeroInitialization::zero_init());
                        temporary!(__tmp_5: BidirectionalIterator<(i32, CxxVector<i32>)> = ZeroInitialization::zero_init());
                        {
                            let mut __v: BidirectionalIterator<(i32, CxxVector<i32>)> =
                                ZeroInitialization::zero_init();
                            {
                                let _ = (temporary!(
                                    __tmp_5,
                                    CopyConstructible::copy_constructor(
                                        (&raw mut __tmp_5),
                                        (temporary!(
                                            __tmp_6,
                                            hint_1(
                                                &raw mut __tmp_6,
                                                (&mut m as *mut Map<i32, (i32, CxxVector<i32>)>),
                                                (&mut v as *mut CxxVector<i32>),
                                                (&mut b as *mut i32),
                                            )
                                        ))
                                        .bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object();
                                (&raw mut __v).write(
                                    (m).emplace({
                                        let mut __v: (i32, CxxVector<i32>) =
                                            ZeroInitialization::zero_init();
                                        (&raw mut __v).write(((1), ((v).clone())));
                                        __v
                                    })
                                    .0,
                                )
                            };
                        }
                    };
                }
                let inserted: *const CxxVector<i32> =
                    &raw const (*(m).get(&(1)).expect("out of range!")).1;
                libc::printf(
                    c"receiver=%d hint=%d source=%d inserted=%d\n".as_ptr() as *const libc::c_char,
                    (a),
                    (b),
                    (*CxxVector::element((&mut v).bind_lvalue(), (2_usize))),
                    (*CxxVector::element_const((inserted).bind_lvalue_const(), (2_usize))),
                );
            }
            select_receiver.prefix_dec();
        }
    }
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
