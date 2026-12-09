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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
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
    object!(v, CxxVector<i32>, |v| {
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
    object!(v_begin, RandomAccessIterator<i32>, |v_begin| (v_begin
        .clone())
    .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
    object!(v_end, RandomAccessIterator<i32>, |v_end| (v_end.clone())
        .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
    object!(it, RandomAccessIterator<i32>, |it| ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(2));
        {
            let __it = (v_begin.as_pointer()).bind_parameter_object();
            let __last = (v_end.as_pointer()).bind_parameter_object();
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
    let mut v_result_true: bool = {
        let __tmp_5: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            (__tmp_5.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
            __tmp_5.as_pointer()
        },)
        {
            (__tmp_4,) => NotEqualComparable::is_not_equal(
                (it.as_pointer()).bind_lvalue_const(),
                ((__tmp_4).clone()).bind_lvalue_const(),
            ),
        }
    };
    let m: Value<Map<i32, (Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(1)).as_pointer(),) {
        (__tmp_6,) => ({ (*m.borrow_mut()).subscript_move(__tmp_6, || 0_f64) }),
    }
    .write(1_f64);
    match (Rc::new(RefCell::new(2)).as_pointer(),) {
        (__tmp_7,) => ({ (*m.borrow_mut()).subscript_move(__tmp_7, || 0_f64) }),
    }
    .write(2_f64);
    match (Rc::new(RefCell::new(3)).as_pointer(),) {
        (__tmp_8,) => ({ (*m.borrow_mut()).subscript_move(__tmp_8, || 0_f64) }),
    }
    .write(3_f64);
    object!(
        m_begin,
        BidirectionalIterator<(Value<i32>, Value<f64>)>,
        |m_begin| (m_begin.clone()).write(
            m.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.begin())
        )
    );
    object!(
        m_end,
        BidirectionalIterator<(Value<i32>, Value<f64>)>,
        |m_end| (m_end.clone()).write(
            m.as_pointer()
                .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.end())
        )
    );
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (m_begin.as_pointer()).bind_lvalue_const(),
        (m_end.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        ((v_result_true) && (m_result_true))
            && ({
                let __tmp_11: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let __tmp_12: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let __tmp_10: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                let __tmp_15: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                match (
                    {
                        ({
                            let __tmp_13: Value<i32> = Rc::new(RefCell::new(2));
                            {
                                let __it = ({
                                    (__tmp_11.as_pointer())
                                        .write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                                    __tmp_11.as_pointer()
                                })
                                .bind_parameter_object();
                                let __last = ({
                                    (__tmp_12.as_pointer())
                                        .write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                                    __tmp_12.as_pointer()
                                })
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    __tmp_13.as_pointer().clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_10.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        });
                        __tmp_10.as_pointer()
                    },
                    {
                        (__tmp_15.as_pointer())
                            .write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                        __tmp_15.as_pointer()
                    },
                ) {
                    (__tmp_9, __tmp_14) => Cpp17EqualityComparable::is_equal(
                        ((__tmp_9).clone()).bind_lvalue_const(),
                        ((__tmp_14).clone()).bind_lvalue_const(),
                    ),
                }
            })
    );
    object!(w, CxxVector<i32>, |w| {
        let __tmp_16: Value<CxxInitializerList<i32>>;
        Constructor::constructor(
            (w.clone()),
            (({
                __tmp_16 = Rc::new(RefCell::new(CxxInitializerList::new([1, 2, 3, 4, 5])));
                __tmp_16.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    {
        let __tmp_20: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_19: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_21: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_18: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_25: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_24: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_22: Value<i32> = Rc::new(RefCell::new(4));
                    {
                        let __it = ({
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                Addition::addition(
                                    (__tmp_19.as_pointer()),
                                    ({
                                        (__tmp_20.as_pointer()).write(CxxVector::begin(
                                            (w.as_pointer()).bind_lvalue(),
                                        ));
                                        __tmp_20.as_pointer()
                                    })
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            __tmp_19.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_21.as_pointer())
                                .write(CxxVector::end((w.as_pointer()).bind_lvalue()));
                            __tmp_21.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            __tmp_22.as_pointer().clone().bind_lvalue_const(),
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
            {
                {
                    let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                    Addition::addition(
                        (__tmp_24.as_pointer()),
                        ({
                            (__tmp_25.as_pointer())
                                .write(CxxVector::begin((w.as_pointer()).bind_lvalue()));
                            __tmp_25.as_pointer()
                        })
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                };
                __tmp_24.as_pointer()
            },
        ) {
            (__tmp_17, __tmp_23) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_17).clone()).bind_lvalue_const(),
                    ((__tmp_23).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    {
        let __tmp_29: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_28: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_30: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_27: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_33: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_31: Value<i32> = Rc::new(RefCell::new(1));
                    {
                        let __it = ({
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                Addition::addition(
                                    (__tmp_28.as_pointer()),
                                    ({
                                        (__tmp_29.as_pointer()).write(CxxVector::begin(
                                            (w.as_pointer()).bind_lvalue(),
                                        ));
                                        __tmp_29.as_pointer()
                                    })
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            __tmp_28.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_30.as_pointer())
                                .write(CxxVector::end((w.as_pointer()).bind_lvalue()));
                            __tmp_30.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            __tmp_31.as_pointer().clone().bind_lvalue_const(),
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
                (__tmp_33.as_pointer()).write(CxxVector::end((w.as_pointer()).bind_lvalue()));
                __tmp_33.as_pointer()
            },
        ) {
            (__tmp_26, __tmp_32) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_26).clone()).bind_lvalue_const(),
                    ((__tmp_32).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    {
        let __tmp_37: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_36: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_39: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_38: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_35: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_43: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_42: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_40: Value<i32> = Rc::new(RefCell::new(5));
                    {
                        let __it = ({
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                Addition::addition(
                                    (__tmp_36.as_pointer()),
                                    ({
                                        (__tmp_37.as_pointer()).write(CxxVector::begin(
                                            (w.as_pointer()).bind_lvalue(),
                                        ));
                                        __tmp_37.as_pointer()
                                    })
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            __tmp_36.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(4_isize));
                                Addition::addition(
                                    (__tmp_38.as_pointer()),
                                    ({
                                        (__tmp_39.as_pointer()).write(CxxVector::begin(
                                            (w.as_pointer()).bind_lvalue(),
                                        ));
                                        __tmp_39.as_pointer()
                                    })
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            };
                            __tmp_38.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            __tmp_40.as_pointer().clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_35.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    }
                });
                __tmp_35.as_pointer()
            },
            {
                {
                    let __n: Value<isize> = Rc::new(RefCell::new(4_isize));
                    Addition::addition(
                        (__tmp_42.as_pointer()),
                        ({
                            (__tmp_43.as_pointer())
                                .write(CxxVector::begin((w.as_pointer()).bind_lvalue()));
                            __tmp_43.as_pointer()
                        })
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                };
                __tmp_42.as_pointer()
            },
        ) {
            (__tmp_34, __tmp_41) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_34).clone()).bind_lvalue_const(),
                    ((__tmp_41).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    object!(p, CxxVector<P>, |p| {
        let __tmp_44: Value<CxxInitializerList<P>>;
        Constructor::constructor(
            (p.clone()),
            (({
                __tmp_44 = Rc::new(RefCell::new(CxxInitializerList::new([
                    P { x: 0 },
                    P { x: 1 },
                    P { x: 2 },
                ])));
                __tmp_44.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    {
        let __tmp_47: Value<RandomAccessIterator<P>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_48: Value<RandomAccessIterator<P>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_46: Value<RandomAccessIterator<P>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_52: Value<RandomAccessIterator<P>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let __tmp_51: Value<RandomAccessIterator<P>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        assert!(match (
            {
                ({
                    let __tmp_49: Value<P> = Rc::new(RefCell::new(P { x: 1 }));
                    {
                        let __it = ({
                            (__tmp_47.as_pointer())
                                .write(CxxVector::begin((p.as_pointer()).bind_lvalue()));
                            __tmp_47.as_pointer()
                        })
                        .bind_parameter_object();
                        let __last = ({
                            (__tmp_48.as_pointer())
                                .write(CxxVector::end((p.as_pointer()).bind_lvalue()));
                            __tmp_48.as_pointer()
                        })
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_lvalue_const(),
                            (__tmp_49.as_pointer()).clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (__tmp_46.as_pointer()),
                            __it.as_pointer().bind_rvalue(),
                        );
                    }
                });
                __tmp_46.as_pointer()
            },
            {
                {
                    let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                    Addition::addition(
                        (__tmp_51.as_pointer()),
                        ({
                            (__tmp_52.as_pointer())
                                .write(CxxVector::begin((p.as_pointer()).bind_lvalue()));
                            __tmp_52.as_pointer()
                        })
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                };
                __tmp_51.as_pointer()
            },
        ) {
            (__tmp_45, __tmp_50) => {
                Cpp17EqualityComparable::is_equal(
                    ((__tmp_45).clone()).bind_lvalue_const(),
                    ((__tmp_50).clone()).bind_lvalue_const(),
                )
            }
        })
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
