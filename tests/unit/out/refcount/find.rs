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
    {
        temporary!(__tmp_0: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(1)));
                __tmp_0.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_1 = Rc::new(RefCell::new(2)));
                __tmp_1.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: Value<i32 >);
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            ({
                temporary!(__tmp_2 = Rc::new(RefCell::new(3)));
                __tmp_2.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    let v_begin: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind_lvalue(),
    )));
    let v_end: Value<RandomAccessIterator<i32>> =
        Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())));
    object!(it, RandomAccessIterator<i32>, |it| {
        temporary!(__tmp_4: Value<i32 >);
        match ({
            temporary!(__tmp_4 = Rc::new(RefCell::new(2)));
            __tmp_4.as_pointer()
        },)
        {
            (__tmp_3,) => {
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
                    (__tmp_3).clone().clone().bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor((it.clone()), __it.as_pointer().bind_rvalue());
            }
        }
    });
    let mut v_result_true: bool = {
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> >);
        NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())))
                );
                __tmp_5.as_pointer()
            })
            .bind_lvalue_const(),
        )
    };
    let m: Value<Map<i32, (Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(Map::new()));
    {
        temporary!(__tmp_7: Value<i32 >);
        match ({
            temporary!(__tmp_7 = Rc::new(RefCell::new(1)));
            __tmp_7.as_pointer()
        },)
        {
            (__tmp_6,) => ({ (*m.borrow_mut()).subscript_move(__tmp_6, || 0_f64) }),
        }
        .write(1_f64)
    };
    {
        temporary!(__tmp_9: Value<i32 >);
        match ({
            temporary!(__tmp_9 = Rc::new(RefCell::new(2)));
            __tmp_9.as_pointer()
        },)
        {
            (__tmp_8,) => ({ (*m.borrow_mut()).subscript_move(__tmp_8, || 0_f64) }),
        }
        .write(2_f64)
    };
    {
        temporary!(__tmp_11: Value<i32 >);
        match ({
            temporary!(__tmp_11 = Rc::new(RefCell::new(3)));
            __tmp_11.as_pointer()
        },)
        {
            (__tmp_10,) => ({ (*m.borrow_mut()).subscript_move(__tmp_10, || 0_f64) }),
        }
        .write(3_f64)
    };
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
    {
        temporary!(__tmp_14: Value<i32 >);
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> >);
        assert!(
            ((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    ({
                        temporary!(
                            __tmp_12,
                            match ({
                                temporary!(__tmp_14 = Rc::new(RefCell::new(2)));
                                __tmp_14.as_pointer()
                            },)
                            {
                                (__tmp_13,) => {
                                    {
                                        let __it: Value<RandomAccessIterator<i32>> =
                                            Rc::new(RefCell::new(CxxVector::begin(
                                                (v.as_pointer()).bind_lvalue(),
                                            )));
                                        let __last: Value<RandomAccessIterator<i32>> =
                                            Rc::new(RefCell::new(CxxVector::begin(
                                                (v.as_pointer()).bind_lvalue(),
                                            )));
                                        while NotEqualComparable::is_not_equal(
                                            __it.as_pointer().bind_lvalue_const(),
                                            __last.as_pointer().bind_lvalue_const(),
                                        ) && !Cpp17EqualityComparable::is_equal(
                                            Indirection::indirection(
                                                __it.as_pointer().bind_lvalue_const(),
                                            )
                                            .as_pointer()
                                            .bind_lvalue_const(),
                                            (__tmp_13).clone().clone().bind_lvalue_const(),
                                        ) {
                                            PrefixIncrement::prefix_increment(
                                                __it.as_pointer().bind_lvalue(),
                                            );
                                        }
                                        MoveConstructible::move_constructor(
                                            (__tmp_12.as_pointer()),
                                            __it.as_pointer().bind_rvalue(),
                                        );
                                    }
                                }
                            }
                        );
                        __tmp_12.as_pointer()
                    })
                    .bind_lvalue_const(),
                    ({
                        temporary!(
                            __tmp_15 = Rc::new(RefCell::new(CxxVector::begin(
                                (v.as_pointer()).bind_lvalue()
                            )))
                        );
                        __tmp_15.as_pointer()
                    })
                    .bind_lvalue_const()
                ))
        )
    };
    object!(w, CxxVector<i32>, |w| {
        temporary!(__tmp_17: Value<Box<[ i32 ]> > );
        temporary!(__tmp_16: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (w.clone()),
            (({
                temporary!(
                    __tmp_16 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_17 = Rc::new(RefCell::new(Box::new([1, 2, 3, 4, 5,])))
                            );
                            __tmp_17.decay()
                        },
                        5
                    )))
                );
                __tmp_16.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_20: Value<i32 >);
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> >);
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> >);
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_18,
                    match ({
                        temporary!(__tmp_20 = Rc::new(RefCell::new(4)));
                        __tmp_20.as_pointer()
                    },)
                    {
                        (__tmp_19,) => {
                            {
                                let __it: Value<RandomAccessIterator<i32>> =
                                    Rc::new(RefCell::new({
                                        let __v: Value<RandomAccessIterator<i32>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                            Addition::addition(
                                                (__v.as_pointer()),
                                                ({
                                                    temporary!(
                                                        __tmp_21 = Rc::new(RefCell::new(
                                                            CxxVector::begin(
                                                                (w.as_pointer()).bind_lvalue()
                                                            )
                                                        ))
                                                    );
                                                    __tmp_21.as_pointer()
                                                })
                                                .bind_lvalue_const(),
                                                __n.as_pointer().bind_lvalue_const(),
                                            )
                                        };
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }));
                                let __last: Value<RandomAccessIterator<i32>> = Rc::new(
                                    RefCell::new(CxxVector::end((w.as_pointer()).bind_lvalue())),
                                );
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    (__tmp_19).clone().clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_18.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                );
                __tmp_18.as_pointer()
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_22, {
                    let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                    Addition::addition(
                        (__tmp_22.as_pointer()),
                        ({
                            temporary!(
                                __tmp_23 = Rc::new(RefCell::new(CxxVector::begin(
                                    (w.as_pointer()).bind_lvalue()
                                )))
                            );
                            __tmp_23.as_pointer()
                        })
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                __tmp_22.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_26: Value<i32 >);
        temporary!(__tmp_27: Value<RandomAccessIterator<i32> >);
        temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<i32> >);
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_24,
                    match ({
                        temporary!(__tmp_26 = Rc::new(RefCell::new(1)));
                        __tmp_26.as_pointer()
                    },)
                    {
                        (__tmp_25,) => {
                            {
                                let __it: Value<RandomAccessIterator<i32>> =
                                    Rc::new(RefCell::new({
                                        let __v: Value<RandomAccessIterator<i32>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                            Addition::addition(
                                                (__v.as_pointer()),
                                                ({
                                                    temporary!(
                                                        __tmp_27 = Rc::new(RefCell::new(
                                                            CxxVector::begin(
                                                                (w.as_pointer()).bind_lvalue()
                                                            )
                                                        ))
                                                    );
                                                    __tmp_27.as_pointer()
                                                })
                                                .bind_lvalue_const(),
                                                __n.as_pointer().bind_lvalue_const(),
                                            )
                                        };
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }));
                                let __last: Value<RandomAccessIterator<i32>> = Rc::new(
                                    RefCell::new(CxxVector::end((w.as_pointer()).bind_lvalue())),
                                );
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    (__tmp_25).clone().clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_24.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                );
                __tmp_24.as_pointer()
            })
            .bind_lvalue_const(),
            ({
                temporary!(
                    __tmp_28 =
                        Rc::new(RefCell::new(CxxVector::end((w.as_pointer()).bind_lvalue())))
                );
                __tmp_28.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_31: Value<i32 >);
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> >);
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> >);
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<RandomAccessIterator<i32> >);
        temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_29,
                    match ({
                        temporary!(__tmp_31 = Rc::new(RefCell::new(5)));
                        __tmp_31.as_pointer()
                    },)
                    {
                        (__tmp_30,) => {
                            {
                                let __it: Value<RandomAccessIterator<i32>> =
                                    Rc::new(RefCell::new({
                                        let __v: Value<RandomAccessIterator<i32>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                            Addition::addition(
                                                (__v.as_pointer()),
                                                ({
                                                    temporary!(
                                                        __tmp_32 = Rc::new(RefCell::new(
                                                            CxxVector::begin(
                                                                (w.as_pointer()).bind_lvalue()
                                                            )
                                                        ))
                                                    );
                                                    __tmp_32.as_pointer()
                                                })
                                                .bind_lvalue_const(),
                                                __n.as_pointer().bind_lvalue_const(),
                                            )
                                        };
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }));
                                let __last: Value<RandomAccessIterator<i32>> =
                                    Rc::new(RefCell::new({
                                        let __v: Value<RandomAccessIterator<i32>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            let __n: Value<isize> = Rc::new(RefCell::new(4_isize));
                                            Addition::addition(
                                                (__v.as_pointer()),
                                                ({
                                                    temporary!(
                                                        __tmp_33 = Rc::new(RefCell::new(
                                                            CxxVector::begin(
                                                                (w.as_pointer()).bind_lvalue()
                                                            )
                                                        ))
                                                    );
                                                    __tmp_33.as_pointer()
                                                })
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
                                    (__tmp_30).clone().clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_29.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                );
                __tmp_29.as_pointer()
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_34, {
                    let __n: Value<isize> = Rc::new(RefCell::new(4_isize));
                    Addition::addition(
                        (__tmp_34.as_pointer()),
                        ({
                            temporary!(
                                __tmp_35 = Rc::new(RefCell::new(CxxVector::begin(
                                    (w.as_pointer()).bind_lvalue()
                                )))
                            );
                            __tmp_35.as_pointer()
                        })
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                __tmp_34.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    object!(p, CxxVector<P>, |p| {
        temporary!(__tmp_37: Value<Box<[ P ]> > );
        temporary!(__tmp_36: Value<CxxInitializerList<P> >);
        Constructor::constructor(
            (p.clone()),
            (({
                temporary!(
                    __tmp_36 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_37 = Rc::new(RefCell::new(Box::new([
                                    P { x: 0 },
                                    P { x: 1 },
                                    P { x: 2 },
                                ])))
                            );
                            __tmp_37.decay()
                        },
                        3
                    )))
                );
                __tmp_36.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_40: Value<P >);
        temporary!(__tmp_38: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<P> >);
        temporary!(__tmp_41: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                temporary!(
                    __tmp_38,
                    match ({
                        temporary!(__tmp_40 = Rc::new(RefCell::new(P { x: 1 })));
                        __tmp_40.as_pointer()
                    },)
                    {
                        (__tmp_39,) => {
                            {
                                let __it: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new(
                                    CxxVector::begin((p.as_pointer()).bind_lvalue()),
                                ));
                                let __last: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new(
                                    CxxVector::end((p.as_pointer()).bind_lvalue()),
                                ));
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    (__tmp_39).clone().clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_38.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                );
                __tmp_38.as_pointer()
            })
            .bind_lvalue_const(),
            ({
                temporary!(__tmp_41, {
                    let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                    Addition::addition(
                        (__tmp_41.as_pointer()),
                        ({
                            temporary!(
                                __tmp_42 = Rc::new(RefCell::new(CxxVector::begin(
                                    (p.as_pointer()).bind_lvalue()
                                )))
                            );
                            __tmp_42.as_pointer()
                        })
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                __tmp_41.as_pointer()
            })
            .bind_lvalue_const()
        ))
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
