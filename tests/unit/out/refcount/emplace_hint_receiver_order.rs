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
    __return: Ptr<BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>>,
    mut m: Ptr<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>>,
    mut v: Ptr<CxxVector<i32>>,
    mut calls: Ptr<i32>,
) {
    calls.with_mut(|__v| {
        __v.prefix_inc();
    });
    CxxVector::element(((v).clone()).bind_lvalue(), 2_usize).write(7);
    (__return.clone())
        .write(m.with(|__m: &Map<i32, (Value<i32>, Value<CxxVector<i32>>)>| __m.end()));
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
                let m: Value<Map<i32, (Value<i32>, Value<CxxVector<i32>>)>> =
                    Rc::new(RefCell::new(Map::new()));
                object!(v, CxxVector<i32>, |v| {
                    let __tmp_0: Value<CxxInitializerList<i32>>;
                    Constructor::constructor(
                        (v.clone()),
                        (({
                            __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new([1, 2, 3])));
                            __tmp_0.as_pointer()
                        })
                        .bind_parameter_object(),),
                    )
                });
                let a: Value<i32> = Rc::new(RefCell::new(0));
                let b: Value<i32> = Rc::new(RefCell::new(0));
                if (select_receiver != 0) {
                    {
                        let __tmp_4: Value<
                            BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        let __tmp_3: Value<
                            BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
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
                                {
                                    CopyConstructible::copy_constructor(
                                        (__tmp_3.as_pointer()),
                                        ({
                                            ({
                                                hint_1(
                                                    __tmp_4.as_pointer(),
                                                    (m.as_pointer()),
                                                    (v.as_pointer()),
                                                    (b.as_pointer()),
                                                )
                                            });
                                            __tmp_4.as_pointer()
                                        })
                                        .bind_lvalue_const(),
                                    );
                                    __tmp_3.as_pointer()
                                },
                                {
                                    (
                                        Rc::new(RefCell::new(1)),
                                        Rc::new(RefCell::new(({ (*v.borrow()).clone() }))),
                                    )
                                },
                            ) {
                                (mut __tmp_1, __tmp_2, mut __tmp_5) => {
                                    let _ = ((__tmp_2).clone()).bind_parameter_object();
                                    (__v.as_pointer()).write(
                                        Map::emplace(
                                            (__tmp_1).clone(),
                                            &__tmp_5.0.as_pointer(),
                                            || __tmp_5,
                                        )
                                        .0,
                                    )
                                }
                            };
                        }
                    };
                } else {
                    {
                        let __tmp_8: Value<
                            BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        let __tmp_7: Value<
                            BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            let __v: Value<
                                BidirectionalIterator<(Value<i32>, Value<CxxVector<i32>>)>,
                            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            match (
                                {
                                    CopyConstructible::copy_constructor(
                                        (__tmp_7.as_pointer()),
                                        ({
                                            ({
                                                hint_1(
                                                    __tmp_8.as_pointer(),
                                                    (m.as_pointer()),
                                                    (v.as_pointer()),
                                                    (b.as_pointer()),
                                                )
                                            });
                                            __tmp_8.as_pointer()
                                        })
                                        .bind_lvalue_const(),
                                    );
                                    __tmp_7.as_pointer()
                                },
                                {
                                    (
                                        Rc::new(RefCell::new(1)),
                                        Rc::new(RefCell::new(({ (*v.borrow()).clone() }))),
                                    )
                                },
                            ) {
                                (__tmp_6, mut __tmp_9) => {
                                    let _ = ((__tmp_6).clone()).bind_parameter_object();
                                    (__v.as_pointer()).write(
                                        Map::emplace(
                                            m.as_pointer(),
                                            &__tmp_9.0.as_pointer(),
                                            || __tmp_9,
                                        )
                                        .0,
                                    )
                                }
                            };
                        }
                    };
                }
                let inserted: Ptr<CxxVector<i32>> = ({
                    let __tmp_10: Value<i32> = Rc::new(RefCell::new(1));
                    (*m.borrow())
                        .get(&__tmp_10.as_pointer())
                        .expect("out of range!")
                        .borrow()
                        .1
                        .as_pointer()
                });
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
