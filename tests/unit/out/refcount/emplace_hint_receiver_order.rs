extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn receiver_0(
    mut m: Ptr<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>>,
    mut v: Ptr<CxxVector<i32>>,
    mut calls: Ptr<i32>,
) -> Ptr<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    CxxVector::element(((v).clone()).bind_lvalue(), (2_usize)).write(9);
    return m;
}
pub fn hint_1(
    __return: Ptr<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>>,
    mut m: Ptr<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>>,
    mut v: Ptr<CxxVector<i32>>,
    mut calls: Ptr<i32>,
) {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    CxxVector::element(((v).clone()).bind_lvalue(), (2_usize)).write(7);
    (__return.clone())
        .write((m).with(|__m: &Map<i32, (Value<i32>, Value<CxxVector<i32>>)>| __m.end()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut select_receiver: i32 = 1;
        'loop_: while (select_receiver >= 0) {
            'for_body: {
                object!(m, (Map<i32, (Value<i32>, Value<CxxVector<i32>>)>), |m| (m
                    .clone())
                .write(Map::new()));
                object!(v, (CxxVector<i32>), |v| Constructor::constructor(
                    (v.clone()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
                        3
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                ));
                let a: Value<i32> = Rc::new(RefCell::new(0));
                let b: Value<i32> = Rc::new(RefCell::new(0));
                if (select_receiver != 0) {
                    {
                        temporary!(__tmp_3: Value<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_2: Value<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __v: Value<
                                BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            match (
                                {
                                    ({
                                        receiver_0(
                                            (m.as_pointer()),
                                            (v.as_pointer()),
                                            (a.as_pointer()),
                                        )
                                    })
                                },
                                temporary!(
                                    __tmp_2,
                                    CopyConstructible::copy_constructor(
                                        (__tmp_2.as_pointer()),
                                        (temporary!(
                                            __tmp_3,
                                            ({
                                                hint_1(
                                                    __tmp_3.as_pointer(),
                                                    (m.as_pointer()),
                                                    (v.as_pointer()),
                                                    (b.as_pointer()),
                                                )
                                            })
                                        ))
                                        .bind_lvalue_const()
                                    )
                                ),
                                {
                                    {
                                        let __v: Value<(Value<i32>, Value<CxxVector<i32>>)> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        (__v.as_pointer()).write((
                                            Rc::new(RefCell::new((1))),
                                            Rc::new(RefCell::new(({ (*v.borrow()).clone() }))),
                                        ));
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }
                                },
                            ) {
                                (mut __tmp_0, __tmp_1, mut __tmp_4) => {
                                    let _ = ((__tmp_1).clone()).bind_parameter_object();
                                    (__v.as_pointer()).write(
                                        Map::emplace(
                                            ((__tmp_0).clone()).bind_lvalue().as_pointer(),
                                            &__tmp_4.0.as_pointer(),
                                            || __tmp_4,
                                        )
                                        .0,
                                    )
                                }
                            };
                        }
                    };
                } else {
                    {
                        temporary!(__tmp_7: Value<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_6: Value<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __v: Value<
                                BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            match (
                                temporary!(
                                    __tmp_6,
                                    CopyConstructible::copy_constructor(
                                        (__tmp_6.as_pointer()),
                                        (temporary!(
                                            __tmp_7,
                                            ({
                                                hint_1(
                                                    __tmp_7.as_pointer(),
                                                    (m.as_pointer()),
                                                    (v.as_pointer()),
                                                    (b.as_pointer()),
                                                )
                                            })
                                        ))
                                        .bind_lvalue_const()
                                    )
                                ),
                                {
                                    {
                                        let __v: Value<(Value<i32>, Value<CxxVector<i32>>)> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        (__v.as_pointer()).write((
                                            Rc::new(RefCell::new((1))),
                                            Rc::new(RefCell::new(({ (*v.borrow()).clone() }))),
                                        ));
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }
                                },
                            ) {
                                (__tmp_5, mut __tmp_8) => {
                                    let _ = ((__tmp_5).clone()).bind_parameter_object();
                                    (__v.as_pointer()).write(
                                        Map::emplace(
                                            (m.as_pointer()).bind_lvalue().as_pointer(),
                                            &__tmp_8.0.as_pointer(),
                                            || __tmp_8,
                                        )
                                        .0,
                                    )
                                }
                            };
                        }
                    };
                }
                let inserted: Ptr<CxxVector<i32>> = (*m.borrow())
                    .get(&((Rc::new(RefCell::new(1))).as_pointer()))
                    .expect("out of range!")
                    .borrow()
                    .1
                    .as_pointer();
                printf!(
                    b"receiver=%d hint=%d source=%d inserted=%d\n",
                    (*a.borrow()),
                    (*b.borrow()),
                    (CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).read()),
                    (CxxVector::element_const(((inserted).clone()).bind_lvalue_const(), (2_usize))
                        .read())
                );
            }
            select_receiver.prefix_dec();
        }
    }
    0
}
pub fn __cpp2rust_init_globals() {}
