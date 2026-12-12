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
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    let v_begin: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind_lvalue(),
    )));
    let v_end: Value<RandomAccessIterator<i32>> =
        Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())));
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_1 = Rc::new(RefCell::new(2))),) {
            (__tmp_0,) => {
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
                    (__tmp_0).clone().clone().bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor((it.clone()), __it.as_pointer().bind_rvalue());
            }
        }
    });
    let mut v_result_true: bool = NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())))).as_pointer())
            .bind_lvalue_const(),
    );
    let m: Value<Map<i32, (Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m =
        std::mem::DropGuard::new(m.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_3 = Rc::new(RefCell::new(1))),) {
            (__tmp_2,) => ({ (*m.borrow_mut()).subscript_move(__tmp_2, || 0_f64) }),
        }
        .write(1_f64)
    };
    {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_5 = Rc::new(RefCell::new(2))),) {
            (__tmp_4,) => ({ (*m.borrow_mut()).subscript_move(__tmp_4, || 0_f64) }),
        }
        .write(2_f64)
    };
    {
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_7 = Rc::new(RefCell::new(3))),) {
            (__tmp_6,) => ({ (*m.borrow_mut()).subscript_move(__tmp_6, || 0_f64) }),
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
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_8,
                        match ((Rc::new(RefCell::new(2))).as_pointer(),) {
                            (__tmp_9,) => {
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
                                        (__tmp_9).clone().clone().bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            __it.as_pointer().bind_lvalue(),
                                        );
                                    }
                                    MoveConstructible::move_constructor(
                                        (__tmp_8.as_pointer()),
                                        __it.as_pointer().bind_rvalue(),
                                    );
                                }
                            }
                        }
                    ))
                    .bind_lvalue_const(),
                    ((Rc::new(RefCell::new(CxxVector::begin(
                        (v.as_pointer()).bind_lvalue()
                    ))))
                    .as_pointer())
                    .bind_lvalue_const()
                ))
        )
    };
    object!(w, (CxxVector<i32>), |w| Constructor::constructor(
        (w.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).decay(),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_10,
                match ((Rc::new(RefCell::new(4))).as_pointer(),) {
                    (__tmp_11,) => {
                        {
                            let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
                                let __v: Value<RandomAccessIterator<i32>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                    Addition::addition(
                                        (__v.as_pointer()),
                                        (temporary!(
                                            __tmp_12 = Rc::new(RefCell::new(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            )))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }));
                            let __last: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                                CxxVector::end((w.as_pointer()).bind_lvalue()),
                            ));
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (__tmp_11).clone().clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_10.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            (temporary!(__tmp_13, {
                let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                Addition::addition(
                    (__tmp_13.as_pointer()),
                    (temporary!(
                        __tmp_14 = Rc::new(RefCell::new(CxxVector::begin(
                            (w.as_pointer()).bind_lvalue()
                        )))
                    ))
                    .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            }))
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_15,
                match ((Rc::new(RefCell::new(1))).as_pointer(),) {
                    (__tmp_16,) => {
                        {
                            let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
                                let __v: Value<RandomAccessIterator<i32>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                    Addition::addition(
                                        (__v.as_pointer()),
                                        (temporary!(
                                            __tmp_17 = Rc::new(RefCell::new(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            )))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }));
                            let __last: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                                CxxVector::end((w.as_pointer()).bind_lvalue()),
                            ));
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (__tmp_16).clone().clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_15.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            ((Rc::new(RefCell::new(CxxVector::end((w.as_pointer()).bind_lvalue())))).as_pointer())
                .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_18,
                match ((Rc::new(RefCell::new(5))).as_pointer(),) {
                    (__tmp_19,) => {
                        {
                            let __it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
                                let __v: Value<RandomAccessIterator<i32>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                                    Addition::addition(
                                        (__v.as_pointer()),
                                        (temporary!(
                                            __tmp_20 = Rc::new(RefCell::new(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            )))
                                        ))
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
                                        (temporary!(
                                            __tmp_21 = Rc::new(RefCell::new(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            )))
                                        ))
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
                                (__tmp_19).clone().clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_18.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            (temporary!(__tmp_22, {
                let __n: Value<isize> = Rc::new(RefCell::new(4_isize));
                Addition::addition(
                    (__tmp_22.as_pointer()),
                    (temporary!(
                        __tmp_23 = Rc::new(RefCell::new(CxxVector::begin(
                            (w.as_pointer()).bind_lvalue()
                        )))
                    ))
                    .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            }))
            .bind_lvalue_const()
        ))
    };
    object!(p, (CxxVector<P>), |p| Constructor::constructor(
        (p.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                P { x: 0 },
                P { x: 1 },
                P { x: 2 },
            ]))))
            .decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_24: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_24,
                match ((Rc::new(RefCell::new(P { x: 1 }))).as_pointer(),) {
                    (__tmp_25,) => {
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
                                (__tmp_25).clone().clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_24.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            (temporary!(__tmp_26, {
                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                Addition::addition(
                    (__tmp_26.as_pointer()),
                    (temporary!(
                        __tmp_27 = Rc::new(RefCell::new(CxxVector::begin(
                            (p.as_pointer()).bind_lvalue()
                        )))
                    ))
                    .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            }))
            .bind_lvalue_const()
        ))
    };
    return 0;
}
impl Cpp17EqualityComparable<P> for P {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<P>>, b: LvalueRef<Const<P>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(({ P::operator_eq((a).clone(), (b).clone()) }));
    }
    fn is_equal(a: LvalueRef<Const<P>>, b: LvalueRef<Const<P>>) -> bool {
        let a = a.as_pointer();
        let b = b.as_pointer();
        {
            temporary!(__tmp_28: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<bool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_28 = Rc::new(RefCell::new(
                            ({ P::operator_eq((a).clone(), (b).clone(),) })
                        ))
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        __v.as_pointer(),
                        RvalueRef::bind(__tmp_28.as_pointer()),
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn __cpp2rust_init_globals() {}
