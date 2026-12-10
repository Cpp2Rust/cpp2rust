#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn select_rows_0(
    mut rows: *mut CxxVector<CxxVector<i32>>,
    mut calls: *mut i32,
) -> *mut CxxVector<CxxVector<i32>> {
    (*calls).prefix_inc();
    (*CxxVector::element(
        (&mut *CxxVector::element((rows).bind_lvalue(), 0_usize)).bind_lvalue(),
        2_usize,
    )) = 9;
    return rows;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut bound: i32 = 0;
        'loop_: while ((bound) < (2)) {
            'for_body: {
                object!(rows, CxxVector<CxxVector<i32>>, |rows| {
                    temporary!(__tmp_3: [ i32 ; 3] );
                    temporary!(__tmp_2: CxxInitializerList<i32> );
                    temporary!(__tmp_1: [ CxxVector<i32> ; 1]  = ZeroInitialization::zero_init());
                    temporary!(__tmp_0: CxxInitializerList<CxxVector<i32>> );
                    Constructor::constructor(
                        (rows),
                        (({
                            temporary!(
                                __tmp_0 = CxxInitializerList::new(
                                    ({
                                        temporary!(__tmp_1, {
                                            Constructor::constructor(
                                                (&raw mut (*&raw mut __tmp_1)[0]),
                                                (({
                                                    temporary!(
                                                        __tmp_2 = CxxInitializerList::new(
                                                            ({
                                                                temporary!(__tmp_3 = [1, 2, 3,]);
                                                                &mut __tmp_3
                                                            }
                                                                as *const i32),
                                                            3
                                                        )
                                                    );
                                                    &mut __tmp_2
                                                })
                                                .bind_parameter_object(),),
                                            );
                                        });
                                        &mut __tmp_1
                                    }
                                        as *const CxxVector<i32>),
                                    1
                                )
                            );
                            &mut __tmp_0
                        })
                        .bind_parameter_object(),),
                    )
                });
                CxxVector::reserve((&mut rows).bind_lvalue(), 2_usize);
                let mut calls: i32 = 0;
                if (bound != 0) {
                    let mut receiver: *mut CxxVector<CxxVector<i32>> = select_rows_0(
                        (&mut rows as *mut CxxVector<CxxVector<i32>>),
                        (&mut calls as *mut i32),
                    );
                    {
                        temporary!(__tmp_4: *mut i32 );
                        temporary!(__tmp_5: *mut i32 );
                        {
                            let mut __init: CxxVector<i32> = {
                                let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                                {
                                    Constructor::constructor((&raw mut __v), ());
                                    CxxVector::<i32, CxxStdAllocator<i32>>::insert_iterators(
                                        (&raw mut __v).bind_lvalue(),
                                        CxxVector::<i32, CxxStdAllocator<i32>>::end(
                                            (&raw mut __v).bind_lvalue(),
                                        ),
                                        (*{
                                            temporary!(
                                                __tmp_4 = CxxVector::data(
                                                    (&mut *CxxVector::element(
                                                        (&mut rows).bind_lvalue(),
                                                        0_usize
                                                    ))
                                                        .bind_lvalue()
                                                )
                                            );
                                            &mut __tmp_4
                                        }),
                                        (*{
                                            temporary!(
                                                __tmp_5 = CxxVector::data(
                                                    (&mut *CxxVector::element(
                                                        (&mut rows).bind_lvalue(),
                                                        0_usize
                                                    ))
                                                        .bind_lvalue()
                                                )
                                                .offset((3) as isize)
                                            );
                                            &mut __tmp_5
                                        }),
                                        |__dst, __src| {
                                            let (__return, (__arg0,)) = (__dst, (__src,));
                                            __return.write((*__arg0));
                                        },
                                    );
                                };
                                __v
                            };
                            CxxVector::push_back_rvalue(
                                (receiver).bind_lvalue(),
                                RvalueRef::<CxxVector<i32>>::bind(&raw mut __init),
                            );
                            Destructible::destroy(&raw mut __init);
                        }
                    };
                } else {
                    {
                        temporary!(__tmp_7: *mut i32 );
                        temporary!(__tmp_8: *mut i32 );
                        {
                            let mut __tmp_6 = {
                                select_rows_0(
                                    (&mut rows as *mut CxxVector<CxxVector<i32>>),
                                    (&mut calls as *mut i32),
                                )
                            };
                            let mut __init: CxxVector<i32> = {
                                let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                                {
                                    Constructor::constructor((&raw mut __v), ());
                                    CxxVector::<i32, CxxStdAllocator<i32>>::insert_iterators(
                                        (&raw mut __v).bind_lvalue(),
                                        CxxVector::<i32, CxxStdAllocator<i32>>::end(
                                            (&raw mut __v).bind_lvalue(),
                                        ),
                                        (*{
                                            temporary!(
                                                __tmp_7 = CxxVector::data(
                                                    (&mut *CxxVector::element(
                                                        (&mut rows).bind_lvalue(),
                                                        0_usize
                                                    ))
                                                        .bind_lvalue()
                                                )
                                            );
                                            &mut __tmp_7
                                        }),
                                        (*{
                                            temporary!(
                                                __tmp_8 = CxxVector::data(
                                                    (&mut *CxxVector::element(
                                                        (&mut rows).bind_lvalue(),
                                                        0_usize
                                                    ))
                                                        .bind_lvalue()
                                                )
                                                .offset((3) as isize)
                                            );
                                            &mut __tmp_8
                                        }),
                                        |__dst, __src| {
                                            let (__return, (__arg0,)) = (__dst, (__src,));
                                            __return.write((*__arg0));
                                        },
                                    );
                                };
                                __v
                            };
                            CxxVector::push_back_rvalue(
                                (__tmp_6).bind_lvalue(),
                                RvalueRef::<CxxVector<i32>>::bind(&raw mut __init),
                            );
                            Destructible::destroy(&raw mut __init);
                        }
                    };
                }
                libc::printf(
                    c"source=%d inserted=%d calls=%d\n".as_ptr() as *const libc::c_char,
                    (*CxxVector::element(
                        (&mut *CxxVector::element((&mut rows).bind_lvalue(), 0_usize))
                            .bind_lvalue(),
                        2_usize,
                    )),
                    (*CxxVector::element(
                        (&mut *CxxVector::element((&mut rows).bind_lvalue(), 1_usize))
                            .bind_lvalue(),
                        2_usize,
                    )),
                    (calls),
                );
            }
            bound.prefix_inc();
        }
    }
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
