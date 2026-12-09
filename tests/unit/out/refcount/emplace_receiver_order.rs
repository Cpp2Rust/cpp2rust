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
                    let __tmp_1: Value<CxxInitializerList<i32>>;
                    let __tmp_0: Value<CxxInitializerList<CxxVector<i32>>>;
                    Constructor::constructor(
                        (rows.clone()),
                        (({
                            __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new({
                                let __v: Value<Box<[CxxVector<i32>]>> = Rc::new(RefCell::new(
                                    (0..1).map(|_| ZeroInitialization::zero_init()).collect(),
                                ));
                                {
                                    Constructor::constructor(
                                        (__v.as_pointer().decay().offset(0)),
                                        (({
                                            __tmp_1 =
                                                Rc::new(RefCell::new(CxxInitializerList::new([
                                                    1, 2, 3,
                                                ])));
                                            __tmp_1.as_pointer()
                                        })
                                        .bind_parameter_object(),),
                                    );
                                };
                                *Box::<[_; 1]>::try_from(
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner(),
                                )
                                .ok()
                                .unwrap()
                            })));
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
                        let __tmp_2: Value<Ptr<i32>>;
                        let __tmp_3: Value<Ptr<i32>>;
                        {
                            let __init: Value<CxxVector<i32>> = Rc::new(RefCell::new({
                                let __v: Value<CxxVector<i32>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    DefaultConstructible::default_constructor((__v.as_pointer()));
                                    let __pos: Value<RandomAccessIterator<i32>> =
                                        Rc::new(RefCell::new(CxxVector::end(
                                            (__v.as_pointer()).bind_lvalue(),
                                        )));
                                    CxxVector::insert_iterators(
                                        (__v.as_pointer()).bind_lvalue(),
                                        ParameterObject::bind(__pos.as_pointer()),
                                        ({
                                            __tmp_2 = Rc::new(RefCell::new(CxxVector::data(
                                                (CxxVector::element(
                                                    (rows.as_pointer()).bind_lvalue(),
                                                    0_usize,
                                                ))
                                                .bind_lvalue(),
                                            )));
                                            __tmp_2.as_pointer()
                                        })
                                        .bind_parameter_object(),
                                        ({
                                            __tmp_3 = Rc::new(RefCell::new(
                                                CxxVector::data(
                                                    (CxxVector::element(
                                                        (rows.as_pointer()).bind_lvalue(),
                                                        0_usize,
                                                    ))
                                                    .bind_lvalue(),
                                                )
                                                .offset((3) as isize),
                                            ));
                                            __tmp_3.as_pointer()
                                        })
                                        .bind_parameter_object(),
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
                        let __tmp_5: Value<Ptr<i32>>;
                        let __tmp_6: Value<Ptr<i32>>;
                        {
                            let mut __tmp_4 =
                                { ({ select_rows_0((rows.as_pointer()), (calls.as_pointer())) }) };
                            let __init: Value<CxxVector<i32>> = Rc::new(RefCell::new({
                                let __v: Value<CxxVector<i32>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    DefaultConstructible::default_constructor((__v.as_pointer()));
                                    let __pos: Value<RandomAccessIterator<i32>> =
                                        Rc::new(RefCell::new(CxxVector::end(
                                            (__v.as_pointer()).bind_lvalue(),
                                        )));
                                    CxxVector::insert_iterators(
                                        (__v.as_pointer()).bind_lvalue(),
                                        ParameterObject::bind(__pos.as_pointer()),
                                        ({
                                            __tmp_5 = Rc::new(RefCell::new(CxxVector::data(
                                                (CxxVector::element(
                                                    (rows.as_pointer()).bind_lvalue(),
                                                    0_usize,
                                                ))
                                                .bind_lvalue(),
                                            )));
                                            __tmp_5.as_pointer()
                                        })
                                        .bind_parameter_object(),
                                        ({
                                            __tmp_6 = Rc::new(RefCell::new(
                                                CxxVector::data(
                                                    (CxxVector::element(
                                                        (rows.as_pointer()).bind_lvalue(),
                                                        0_usize,
                                                    ))
                                                    .bind_lvalue(),
                                                )
                                                .offset((3) as isize),
                                            ));
                                            __tmp_6.as_pointer()
                                        })
                                        .bind_parameter_object(),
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
                                ((__tmp_4).clone()).bind_lvalue(),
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
