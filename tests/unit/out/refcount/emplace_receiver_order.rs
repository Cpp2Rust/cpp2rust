extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn select_rows_0(
    mut rows: Ptr<CxxVector<CxxVector<i32>>>,
    mut calls: Ptr<i32>,
) -> Ptr<CxxVector<CxxVector<i32>>> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    CxxVector::element(
        (CxxVector::element(((rows).clone()).bind_lvalue(), 0_usize)).bind_lvalue(),
        2_usize,
    )
    .write(9);
    return rows;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut bound: i32 = 0;
        'loop_: while (bound < 2) {
            'for_body: {
                object!(rows, CxxVector<CxxVector<i32>>, |rows| {
                    temporary!(__tmp_3: Value<Box<[ i32 ]> > );
                    temporary!(__tmp_2: Value<CxxInitializerList<i32> >);
                    temporary!(__tmp_1: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
                    temporary!(__tmp_0: Value<CxxInitializerList<CxxVector<i32>> >);
                    Constructor::constructor(
                        (rows.clone()),
                        (({
                            temporary!(
                                __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                                    {
                                        temporary!(__tmp_1, {
                                            Constructor::constructor(
                                                (__tmp_1.as_pointer().decay().offset(0)),
                                                (({
                                                    temporary!(
                                                        __tmp_2 = Rc::new(RefCell::new(
                                                            CxxInitializerList::new(
                                                                {
                                                                    temporary!(
                                                                        __tmp_3 = Rc::new(
                                                                            RefCell::new(Box::new(
                                                                                [1, 2, 3,]
                                                                            ))
                                                                        )
                                                                    );
                                                                    __tmp_3.decay()
                                                                },
                                                                3
                                                            )
                                                        ))
                                                    );
                                                    __tmp_2.as_pointer()
                                                })
                                                .bind_parameter_object(),),
                                            );
                                        });
                                        __tmp_1.decay()
                                    },
                                    1
                                )))
                            );
                            __tmp_0.as_pointer()
                        })
                        .bind_parameter_object(),),
                    )
                });
                CxxVector::reserve((rows.as_pointer()).bind_lvalue(), 2_usize);
                let calls: Value<i32> = Rc::new(RefCell::new(0));
                if (bound != 0) {
                    let mut receiver: Ptr<CxxVector<CxxVector<i32>>> =
                        ({ select_rows_0((rows.as_pointer()), (calls.as_pointer())) });
                    {
                        temporary!(__tmp_4: Ptr< i32 > );
                        temporary!(__tmp_5: Ptr< i32 > );
                        {
                            let __init: Value<CxxVector<i32>> = Rc::new(RefCell::new({
                                let __v: Value<CxxVector<i32>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    DefaultConstructible::default_constructor((__v.as_pointer()));
                                    CxxVector::insert_iterators(
                                        (__v.as_pointer()).bind_lvalue(),
                                        CxxVector::end((__v.as_pointer()).bind_lvalue()),
                                        (*{
                                            temporary!(
                                                __tmp_4 = CxxVector::data(
                                                    (CxxVector::element(
                                                        (rows.as_pointer()).bind_lvalue(),
                                                        0_usize
                                                    ))
                                                    .bind_lvalue()
                                                )
                                            );
                                            &mut __tmp_4
                                        })
                                        .clone(),
                                        (*{
                                            temporary!(
                                                __tmp_5 = CxxVector::data(
                                                    (CxxVector::element(
                                                        (rows.as_pointer()).bind_lvalue(),
                                                        0_usize
                                                    ))
                                                    .bind_lvalue()
                                                )
                                                .offset((3) as isize)
                                            );
                                            &mut __tmp_5
                                        })
                                        .clone(),
                                        |__dst, __src| {
                                            let (__return, (__arg0,)) = (__dst, (__src,));
                                            __return.write((__arg0.read()));
                                        },
                                    );
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }));
                            object!(@guard __init);
                            CxxVector::push_back_rvalue(
                                ((receiver).clone()).bind_lvalue(),
                                RvalueRef::<CxxVector<i32>>::bind(__init.as_pointer()),
                            )
                        }
                    };
                } else {
                    {
                        temporary!(__tmp_7: Ptr< i32 > );
                        temporary!(__tmp_8: Ptr< i32 > );
                        {
                            let mut __tmp_6 =
                                { ({ select_rows_0((rows.as_pointer()), (calls.as_pointer())) }) };
                            let __init: Value<CxxVector<i32>> = Rc::new(RefCell::new({
                                let __v: Value<CxxVector<i32>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    DefaultConstructible::default_constructor((__v.as_pointer()));
                                    CxxVector::insert_iterators(
                                        (__v.as_pointer()).bind_lvalue(),
                                        CxxVector::end((__v.as_pointer()).bind_lvalue()),
                                        (*{
                                            temporary!(
                                                __tmp_7 = CxxVector::data(
                                                    (CxxVector::element(
                                                        (rows.as_pointer()).bind_lvalue(),
                                                        0_usize
                                                    ))
                                                    .bind_lvalue()
                                                )
                                            );
                                            &mut __tmp_7
                                        })
                                        .clone(),
                                        (*{
                                            temporary!(
                                                __tmp_8 = CxxVector::data(
                                                    (CxxVector::element(
                                                        (rows.as_pointer()).bind_lvalue(),
                                                        0_usize
                                                    ))
                                                    .bind_lvalue()
                                                )
                                                .offset((3) as isize)
                                            );
                                            &mut __tmp_8
                                        })
                                        .clone(),
                                        |__dst, __src| {
                                            let (__return, (__arg0,)) = (__dst, (__src,));
                                            __return.write((__arg0.read()));
                                        },
                                    );
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }));
                            object!(@guard __init);
                            CxxVector::push_back_rvalue(
                                ((__tmp_6).clone()).bind_lvalue(),
                                RvalueRef::<CxxVector<i32>>::bind(__init.as_pointer()),
                            )
                        }
                    };
                }
                printf!(
                    b"source=%d inserted=%d calls=%d\n",
                    (CxxVector::element(
                        (CxxVector::element((rows.as_pointer()).bind_lvalue(), 0_usize))
                            .bind_lvalue(),
                        2_usize
                    )
                    .read()),
                    (CxxVector::element(
                        (CxxVector::element((rows.as_pointer()).bind_lvalue(), 1_usize))
                            .bind_lvalue(),
                        2_usize
                    )
                    .read()),
                    (*calls.borrow())
                );
            }
            bound.prefix_inc();
        }
    }
    0
}
pub fn __cpp2rust_init_globals() {}
