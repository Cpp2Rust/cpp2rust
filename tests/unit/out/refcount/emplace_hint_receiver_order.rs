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
    CxxVector::element(((v).clone()).bind_lvalue(), 2_usize).write(9);
    return m;
}
pub fn hint_1(
    mut m: Ptr<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>>,
    mut v: Ptr<CxxVector<i32>>,
    mut calls: Ptr<i32>,
) -> BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    CxxVector::element(((v).clone()).bind_lvalue(), 2_usize).write(7);
    return m.with(|__m: &Map<i32, (Value<i32>, Value<CxxVector<i32>>)>| __m.end());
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
                let m: Value<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>> =
                    Rc::new(RefCell::new(Map::new()));
                object!(v, CxxVector<i32>, |v| {
                    temporary!(__tmp_1: Value<Box<[ i32 ]> > );
                    temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
                    Constructor::constructor(
                        (v.clone()),
                        (({
                            temporary!(
                                __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                                    {
                                        temporary!(
                                            __tmp_1 = Rc::new(RefCell::new(Box::new([1, 2, 3,])))
                                        );
                                        __tmp_1.decay()
                                    },
                                    3
                                )))
                            );
                            __tmp_0.as_pointer()
                        })
                        .bind_parameter_object(),),
                    )
                });
                let a: Value<i32> = Rc::new(RefCell::new(0));
                let b: Value<i32> = Rc::new(RefCell::new(0));
                if (select_receiver != 0) {
                    {
                        temporary!(__tmp_4: Value<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> >);
                        {
                            let mut __tmp_2 = {
                                ({
                                    receiver_0((m.as_pointer()), (v.as_pointer()), (a.as_pointer()))
                                })
                            };
                            let mut __tmp_3 = {
                                {
                                    let __v: Value<
                                        BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    CopyConstructible::copy_constructor(
                                        (__v.as_pointer()),
                                        ({
                                            temporary!(
                                                __tmp_4 = Rc::new(RefCell::new(
                                                    ({
                                                        hint_1(
                                                            (m.as_pointer()),
                                                            (v.as_pointer()),
                                                            (b.as_pointer()),
                                                        )
                                                    })
                                                ))
                                            );
                                            __tmp_4.as_pointer()
                                        })
                                        .bind_lvalue_const(),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }
                            };
                            let mut __tmp_5 = {
                                (
                                    Rc::new(RefCell::new(1)),
                                    Rc::new(RefCell::new(({ (*v.borrow()).clone() }))),
                                )
                            };
                            let _ = (__tmp_3).clone();
                            Map::emplace((__tmp_2).clone(), &__tmp_5.0.as_pointer(), || __tmp_5).0
                        }
                    };
                } else {
                    {
                        temporary!(__tmp_7: Value<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)> >);
                        {
                            let mut __tmp_6 = {
                                {
                                    let __v: Value<
                                        BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    CopyConstructible::copy_constructor(
                                        (__v.as_pointer()),
                                        ({
                                            temporary!(
                                                __tmp_7 = Rc::new(RefCell::new(
                                                    ({
                                                        hint_1(
                                                            (m.as_pointer()),
                                                            (v.as_pointer()),
                                                            (b.as_pointer()),
                                                        )
                                                    })
                                                ))
                                            );
                                            __tmp_7.as_pointer()
                                        })
                                        .bind_lvalue_const(),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }
                            };
                            let mut __tmp_8 = {
                                (
                                    Rc::new(RefCell::new(1)),
                                    Rc::new(RefCell::new(({ (*v.borrow()).clone() }))),
                                )
                            };
                            let _ = (__tmp_6).clone();
                            Map::emplace(m.as_pointer(), &__tmp_8.0.as_pointer(), || __tmp_8).0
                        }
                    };
                }
                let inserted: Ptr<CxxVector<i32>> = {
                    temporary!(__tmp_9: Value<i32 >);
                    (*m.borrow())
                        .get(&{
                            temporary!(__tmp_9 = Rc::new(RefCell::new(1)));
                            __tmp_9.as_pointer()
                        })
                        .expect("out of range!")
                        .borrow()
                        .1
                        .as_pointer()
                };
                printf!(
                    b"receiver=%d hint=%d source=%d inserted=%d\n",
                    (*a.borrow()),
                    (*b.borrow()),
                    (CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).read()),
                    (CxxVector::element_const(((inserted).clone()).bind_lvalue_const(), 2_usize)
                        .read())
                );
            }
            select_receiver.prefix_dec();
        }
    }
    0
}
pub fn __cpp2rust_init_globals() {}
