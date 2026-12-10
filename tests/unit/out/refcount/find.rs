extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub x: i32,
}
impl P {
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<P>) -> bool {
        return ({ this.with(|__s| __s.x) } == { o.with(|__s| __s.x) });
    }
}
operators!(
    P,
    is_equal = |__lhs, __rhs| { ({ P::operator_eq((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_0.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_1.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_2.as_pointer()).bind_rvalue(),
        )
    });
    let v_begin: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind_lvalue(),
    )));
    let v_end: Value<RandomAccessIterator<i32>> =
        Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())));
    object!(it, (RandomAccessIterator<i32>), |it| ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(2));
        {
            let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CopyConstructible::copy_constructor(
                    (__v.as_pointer()),
                    (v_begin.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            let __last: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CopyConstructible::copy_constructor(
                    (__v.as_pointer()),
                    (v_end.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) && !Cpp17EqualityComparable::is_equal(
                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                    .as_pointer()
                    .bind_lvalue_const(),
                __tmp_3.as_pointer().clone().bind_lvalue_const(),
            ) {
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
            MoveConstructible::move_constructor((it.clone()), __it.as_pointer().bind_rvalue());
        }
    }));
    let mut v_result_true: bool =
        match (Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue()))).as_pointer(),)
        {
            (__tmp_4,) => NotEqualComparable::is_not_equal(
                (it.as_pointer()).bind_lvalue_const(),
                ((__tmp_4).clone()).bind_lvalue_const(),
            ),
        };
    let m: Value<Map<i32, (Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(1)).as_pointer(),) {
        (__tmp_5,) => ({ (*m.borrow_mut()).subscript_move(__tmp_5, || 0_f64) }),
    }
    .write(1_f64);
    match (Rc::new(RefCell::new(2)).as_pointer(),) {
        (__tmp_6,) => ({ (*m.borrow_mut()).subscript_move(__tmp_6, || 0_f64) }),
    }
    .write(2_f64);
    match (Rc::new(RefCell::new(3)).as_pointer(),) {
        (__tmp_7,) => ({ (*m.borrow_mut()).subscript_move(__tmp_7, || 0_f64) }),
    }
    .write(3_f64);
    let m_begin: Value<BidirectionalIterator<(Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(
        m.as_pointer()
            .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.begin()),
    ));
    let m_end: Value<BidirectionalIterator<(Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(
        m.as_pointer()
            .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.end()),
    ));
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (m_begin.as_pointer()).bind_lvalue_const(),
        (m_end.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        ((v_result_true) && (m_result_true))
            && ({
                let __tmp_9: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                match (
                    {
                        ({
                            let __tmp_10: Value<i32> = Rc::new(RefCell::new(2));
                            {
                                let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                                    CxxVector::begin((v.as_pointer()).bind_lvalue()),
                                ));
                                let __last: Value<RandomAccessIterator<i32>> = Rc::new(
                                    RefCell::new(CxxVector::begin((v.as_pointer()).bind_lvalue())),
                                );
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    __tmp_10.as_pointer().clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_9.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        });
                        __tmp_9.as_pointer()
                    },
                    Rc::new(RefCell::new(CxxVector::begin(
                        (v.as_pointer()).bind_lvalue(),
                    )))
                    .as_pointer(),
                ) {
                    (__tmp_8, __tmp_11) => Cpp17EqualityComparable::is_equal(
                        ((__tmp_8).clone()).bind_lvalue_const(),
                        ((__tmp_11).clone()).bind_lvalue_const(),
                    ),
                }
            })
    );
    object!(w, (CxxVector<i32>), |w| Constructor::constructor(
        (w.clone()),
        (
            (Rc::new(RefCell::new(CxxInitializerList::new([1, 2, 3, 4, 5,]))).as_pointer())
                .bind_parameter_object(),
        )
    ));
    {
        let __tmp_13: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_16: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_14: Value<i32> = Rc::new(RefCell::new(4));
                    {
                        let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
                            let __v: Value<RandomAccessIterator<i32>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                Addition::addition(
                                    (__v.as_pointer()),
                                    (Rc::new(RefCell::new(CxxVector::begin(
                                        (w.as_pointer()).bind_lvalue(),
                                    )))
                                    .as_pointer())
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                        let __last: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(CxxVector::end((w.as_pointer()).bind_lvalue())));
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            __tmp_14.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_13.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    }
                });
                __tmp_13.as_pointer()
            },
            {
                {
                    let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                    Addition::addition(
                        (__tmp_16.as_pointer()),
                        (Rc::new(RefCell::new(CxxVector::begin(
                            (w.as_pointer()).bind_lvalue(),
                        )))
                        .as_pointer())
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                };
                __tmp_16.as_pointer()
            },
        ) {
            (__tmp_12, __tmp_15) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_12).clone()).bind_lvalue_const(),
                    ((__tmp_15).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    {
        let __tmp_18: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_19: Value<i32> = Rc::new(RefCell::new(1));
                    {
                        let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
                            let __v: Value<RandomAccessIterator<i32>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                Addition::addition(
                                    (__v.as_pointer()),
                                    (Rc::new(RefCell::new(CxxVector::begin(
                                        (w.as_pointer()).bind_lvalue(),
                                    )))
                                    .as_pointer())
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                        let __last: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(CxxVector::end((w.as_pointer()).bind_lvalue())));
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            __tmp_19.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_18.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    }
                });
                __tmp_18.as_pointer()
            },
            Rc::new(RefCell::new(CxxVector::end((w.as_pointer()).bind_lvalue()))).as_pointer(),
        ) {
            (__tmp_17, __tmp_20) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_17).clone()).bind_lvalue_const(),
                    ((__tmp_20).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    {
        let __tmp_22: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_25: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_23: Value<i32> = Rc::new(RefCell::new(5));
                    {
                        let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
                            let __v: Value<RandomAccessIterator<i32>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                Addition::addition(
                                    (__v.as_pointer()),
                                    (Rc::new(RefCell::new(CxxVector::begin(
                                        (w.as_pointer()).bind_lvalue(),
                                    )))
                                    .as_pointer())
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                        let __last: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
                            let __v: Value<RandomAccessIterator<i32>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(4_isize));
                                Addition::addition(
                                    (__v.as_pointer()),
                                    (Rc::new(RefCell::new(CxxVector::begin(
                                        (w.as_pointer()).bind_lvalue(),
                                    )))
                                    .as_pointer())
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            __tmp_23.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_22.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    }
                });
                __tmp_22.as_pointer()
            },
            {
                {
                    let __n: Value<isize> = Rc::new(RefCell::new(4_isize));
                    Addition::addition(
                        (__tmp_25.as_pointer()),
                        (Rc::new(RefCell::new(CxxVector::begin(
                            (w.as_pointer()).bind_lvalue(),
                        )))
                        .as_pointer())
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                };
                __tmp_25.as_pointer()
            },
        ) {
            (__tmp_21, __tmp_24) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_21).clone()).bind_lvalue_const(),
                    ((__tmp_24).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    object!(p, (CxxVector<P>), |p| Constructor::constructor(
        (p.clone()),
        ((Rc::new(RefCell::new(CxxInitializerList::new([
            P { x: 0 },
            P { x: 1 },
            P { x: 2 },
        ])))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        let __tmp_27: Value<RandomAccessIterator<P>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_30: Value<RandomAccessIterator<P>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_28: Value<P> = Rc::new(RefCell::new(P { x: 1 }));
                    {
                        let __it: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new(
                            CxxVector::begin((p.as_pointer()).bind_lvalue()),
                        ));
                        let __last: Value<RandomAccessIterator<P>> =
                            Rc::new(RefCell::new(CxxVector::end((p.as_pointer()).bind_lvalue())));
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            (__tmp_28.as_pointer()).clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_27.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    }
                });
                __tmp_27.as_pointer()
            },
            {
                {
                    let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                    Addition::addition(
                        (__tmp_30.as_pointer()),
                        (Rc::new(RefCell::new(CxxVector::begin(
                            (p.as_pointer()).bind_lvalue(),
                        )))
                        .as_pointer())
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                };
                __tmp_30.as_pointer()
            },
        ) {
            (__tmp_26, __tmp_29) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_26).clone()).bind_lvalue_const(),
                    ((__tmp_29).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
