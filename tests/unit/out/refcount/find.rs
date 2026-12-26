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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub x: i32,
}
impl P {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.x) } == { o.with(|__s| __s.x) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        ()
    ));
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
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_1 = Rc::new(RefCell::new(2))),) {
            (__tmp_0,) => {
                let __it = (temporary!(
                    __tmp_2,
                    Constructor::construct(
                        (__tmp_2.as_pointer()),
                        ((v_begin.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_3,
                    Constructor::construct(
                        (__tmp_3.as_pointer()),
                        ((v_end.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    ((__tmp_0).clone()).clone().bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                Constructor::construct((it.clone()), (__it.as_pointer().bind_rvalue(),));
            }
        }
    });
    let mut v_result_true: bool = NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())))).as_pointer())
            .bind_lvalue_const(),
    );
    let m: Value<Map<i32, (Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_5 = Rc::new(RefCell::new(1))),) {
            (__tmp_4,) => ({ (*m.borrow_mut()).subscript_move((__tmp_4), || 0_f64) }),
        })
        .as_pointer()
        .write(1_f64)
    };
    {
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_7 = Rc::new(RefCell::new(2))),) {
            (__tmp_6,) => ({ (*m.borrow_mut()).subscript_move((__tmp_6), || 0_f64) }),
        })
        .as_pointer()
        .write(2_f64)
    };
    {
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_9 = Rc::new(RefCell::new(3))),) {
            (__tmp_8,) => ({ (*m.borrow_mut()).subscript_move((__tmp_8), || 0_f64) }),
        })
        .as_pointer()
        .write(3_f64)
    };
    let m_begin: Value<BidirectionalIterator<(Value<i32>, Value<f64>)>> =
        Rc::new(RefCell::new(Map::begin((m.as_pointer()))));
    let m_end: Value<BidirectionalIterator<(Value<i32>, Value<f64>)>> =
        Rc::new(RefCell::new(Map::end((m.as_pointer()))));
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (m_begin.as_pointer()).bind_lvalue_const(),
        (m_end.as_pointer()).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_10,
                        match ((Rc::new(RefCell::new(2))).as_pointer(),) {
                            (__tmp_11,) => {
                                {
                                    let __it = (temporary!(
                                        __tmp_12 = Rc::new(RefCell::new(CxxVector::begin(
                                            (v.as_pointer()).bind_lvalue()
                                        )))
                                    ))
                                    .bind_parameter_object();
                                    let __last = (temporary!(
                                        __tmp_13 = Rc::new(RefCell::new(CxxVector::begin(
                                            (v.as_pointer()).bind_lvalue()
                                        )))
                                    ))
                                    .bind_parameter_object();
                                    while NotEqualComparable::is_not_equal(
                                        __it.as_pointer().bind_lvalue_const(),
                                        __last.as_pointer().bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                        ((__tmp_11).clone()).clone().bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            __it.as_pointer().bind_lvalue(),
                                        );
                                    }
                                    Constructor::construct(
                                        (__tmp_10.as_pointer()),
                                        (__it.as_pointer().bind_rvalue(),),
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
                )))
        )
    };
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_14,
                    match ((Rc::new(RefCell::new(4))).as_pointer(),) {
                        (__tmp_15,) => {
                            {
                                let __it = (temporary!(__tmp_16, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                                    Addition::addition(
                                        (__tmp_16.as_pointer()),
                                        (temporary!(
                                            __tmp_17 = Rc::new(RefCell::new(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            )))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_18 = Rc::new(RefCell::new(CxxVector::end(
                                        (w.as_pointer()).bind_lvalue()
                                    )))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    ((__tmp_15).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    (__tmp_14.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(__tmp_19, {
                    let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                    Addition::addition(
                        (__tmp_19.as_pointer()),
                        (temporary!(
                            __tmp_20 = Rc::new(RefCell::new(CxxVector::begin(
                                (w.as_pointer()).bind_lvalue()
                            )))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_21,
                    match ((Rc::new(RefCell::new(1))).as_pointer(),) {
                        (__tmp_22,) => {
                            {
                                let __it = (temporary!(__tmp_23, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                                    Addition::addition(
                                        (__tmp_23.as_pointer()),
                                        (temporary!(
                                            __tmp_24 = Rc::new(RefCell::new(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            )))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_25 = Rc::new(RefCell::new(CxxVector::end(
                                        (w.as_pointer()).bind_lvalue()
                                    )))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    ((__tmp_22).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    (__tmp_21.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new(CxxVector::end((w.as_pointer()).bind_lvalue()))))
                    .as_pointer())
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_26,
                    match ((Rc::new(RefCell::new(5))).as_pointer(),) {
                        (__tmp_27,) => {
                            {
                                let __it = (temporary!(__tmp_28, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                                    Addition::addition(
                                        (__tmp_28.as_pointer()),
                                        (temporary!(
                                            __tmp_29 = Rc::new(RefCell::new(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            )))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_parameter_object();
                                let __last = (temporary!(__tmp_30, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((4_isize)));
                                    Addition::addition(
                                        (__tmp_30.as_pointer()),
                                        (temporary!(
                                            __tmp_31 = Rc::new(RefCell::new(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            )))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    ((__tmp_27).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    (__tmp_26.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(__tmp_32, {
                    let __n: Value<isize> = Rc::new(RefCell::new((4_isize)));
                    Addition::addition(
                        (__tmp_32.as_pointer()),
                        (temporary!(
                            __tmp_33 = Rc::new(RefCell::new(CxxVector::begin(
                                (w.as_pointer()).bind_lvalue()
                            )))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    object!(p, (CxxVector<P>), |p| Constructor::construct(
        (p.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                P { x: 0 },
                P { x: 1 },
                P { x: 2 },
            ]))))
            .decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_36: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_34,
                    match ((Rc::new(RefCell::new(P { x: 1 }))).as_pointer(),) {
                        (__tmp_35,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_36 = Rc::new(RefCell::new(CxxVector::begin(
                                        (p.as_pointer()).bind_lvalue()
                                    )))
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_37 = Rc::new(RefCell::new(CxxVector::end(
                                        (p.as_pointer()).bind_lvalue()
                                    )))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    ((__tmp_35).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    (__tmp_34.as_pointer()),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(__tmp_38, {
                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                    Addition::addition(
                        (__tmp_38.as_pointer()),
                        (temporary!(
                            __tmp_39 = Rc::new(RefCell::new(CxxVector::begin(
                                (p.as_pointer()).bind_lvalue()
                            )))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for P {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
