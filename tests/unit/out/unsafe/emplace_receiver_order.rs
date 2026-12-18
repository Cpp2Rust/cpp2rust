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
    (*((CxxVector::element(
        ((CxxVector::element((rows).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut CxxVector<i32>)
            .bind_lvalue(),
        (2_usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32)) = 9;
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
                object!(rows, (CxxVector<CxxVector<i32>>), |rows| {
                    temporary!(__tmp_0: [ CxxVector<i32> ; 1] = ZeroInitialization::zero_init());
                    Constructor::constructor(
                        (rows),
                        ((&mut (CxxInitializerList::new(
                            (temporary!(__tmp_0, {
                                Constructor::constructor(
                                    (&raw mut (*&raw mut __tmp_0)[0]),
                                    ((&mut (CxxInitializerList::new(
                                        (&mut ([1, 2, 3]) as *const i32),
                                        3,
                                    )))
                                        .bind_parameter_object(),),
                                );
                            }) as *const CxxVector<i32>),
                            1,
                        )))
                            .bind_parameter_object(),),
                    )
                });
                CxxVector::reserve((&mut rows).bind_lvalue(), (2_usize));
                let mut calls: i32 = 0;
                if (bound != 0) {
                    let mut receiver: *mut CxxVector<CxxVector<i32>> = select_rows_0(
                        (&mut rows as *mut CxxVector<CxxVector<i32>>),
                        (&mut calls as *mut i32),
                    );
                    {
                        temporary!(__tmp_1: *mut i32 = ZeroInitialization::zero_init());
                        temporary!(__tmp_2: *mut i32 = ZeroInitialization::zero_init());
                        {
                            let mut __init: CxxVector<i32> = {
                                let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                                {
                                    Constructor::constructor((&raw mut __v), ());
                                    let mut __pos = CxxVector::<i32, CxxAllocator<i32>>::end(
                                        (&raw mut __v).bind_lvalue(),
                                    );
                                    CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                                        (&raw mut __v).bind_lvalue(),
                                        ParameterObject::bind(&raw mut __pos),
                                        (temporary!(
                                            __tmp_1 = CxxVector::data(
                                                ((CxxVector::element(
                                                    (&mut rows).bind_lvalue(),
                                                    (0_usize)
                                                )
                                                .bind_lvalue())
                                                .as_ptr()
                                                    as *mut CxxVector<i32>)
                                                    .bind_lvalue()
                                            )
                                        ))
                                        .bind_parameter_object(),
                                        (temporary!(
                                            __tmp_2 = CxxVector::data(
                                                ((CxxVector::element(
                                                    (&mut rows).bind_lvalue(),
                                                    (0_usize)
                                                )
                                                .bind_lvalue())
                                                .as_ptr()
                                                    as *mut CxxVector<i32>)
                                                    .bind_lvalue()
                                            )
                                            .offset((3) as isize)
                                        ))
                                        .bind_parameter_object(),
                                        |__dst, __src| {
                                            let (__return, (__arg0,)) = (__dst, (__src,));
                                            let __arg0 = (__arg0.as_ptr() as *mut i32);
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
                            Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
                        }
                    };
                } else {
                    {
                        temporary!(__tmp_4: *mut i32 = ZeroInitialization::zero_init());
                        temporary!(__tmp_5: *mut i32 = ZeroInitialization::zero_init());
                        {
                            let mut __tmp_3 = {
                                select_rows_0(
                                    (&mut rows as *mut CxxVector<CxxVector<i32>>),
                                    (&mut calls as *mut i32),
                                )
                            };
                            let mut __init: CxxVector<i32> = {
                                let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                                {
                                    Constructor::constructor((&raw mut __v), ());
                                    let mut __pos = CxxVector::<i32, CxxAllocator<i32>>::end(
                                        (&raw mut __v).bind_lvalue(),
                                    );
                                    CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                                        (&raw mut __v).bind_lvalue(),
                                        ParameterObject::bind(&raw mut __pos),
                                        (temporary!(
                                            __tmp_4 = CxxVector::data(
                                                ((CxxVector::element(
                                                    (&mut rows).bind_lvalue(),
                                                    (0_usize)
                                                )
                                                .bind_lvalue())
                                                .as_ptr()
                                                    as *mut CxxVector<i32>)
                                                    .bind_lvalue()
                                            )
                                        ))
                                        .bind_parameter_object(),
                                        (temporary!(
                                            __tmp_5 = CxxVector::data(
                                                ((CxxVector::element(
                                                    (&mut rows).bind_lvalue(),
                                                    (0_usize)
                                                )
                                                .bind_lvalue())
                                                .as_ptr()
                                                    as *mut CxxVector<i32>)
                                                    .bind_lvalue()
                                            )
                                            .offset((3) as isize)
                                        ))
                                        .bind_parameter_object(),
                                        |__dst, __src| {
                                            let (__return, (__arg0,)) = (__dst, (__src,));
                                            let __arg0 = (__arg0.as_ptr() as *mut i32);
                                            __return.write((*__arg0));
                                        },
                                    );
                                };
                                __v
                            };
                            CxxVector::push_back_rvalue(
                                (__tmp_3).bind_lvalue(),
                                RvalueRef::<CxxVector<i32>>::bind(&raw mut __init),
                            );
                            Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
                        }
                    };
                }
                libc::printf(
                    c"source=%d inserted=%d calls=%d\n".as_ptr() as *const libc::c_char,
                    (*((CxxVector::element(
                        ((CxxVector::element((&mut rows).bind_lvalue(), (0_usize)).bind_lvalue())
                            .as_ptr() as *mut CxxVector<i32>)
                            .bind_lvalue(),
                        (2_usize),
                    )
                    .bind_lvalue())
                    .as_ptr() as *mut i32)),
                    (*((CxxVector::element(
                        ((CxxVector::element((&mut rows).bind_lvalue(), (1_usize)).bind_lvalue())
                            .as_ptr() as *mut CxxVector<i32>)
                            .bind_lvalue(),
                        (2_usize),
                    )
                    .bind_lvalue())
                    .as_ptr() as *mut i32)),
                    (calls),
                );
            }
            bound.prefix_inc();
        }
    }
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
