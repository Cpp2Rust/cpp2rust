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
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.x) } == { o.with(|__s| __s.x) });
    }
}
operators!(
    P,
    is_equal = |__lhs, __rhs| {
        ({
            P::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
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
    object!(v_begin, (RandomAccessIterator<i32>), |v_begin| (v_begin
        .clone())
    .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
    object!(v_end, (RandomAccessIterator<i32>), |v_end| (v_end.clone())
        .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_1 = Rc::new(RefCell::new(2))),) {
            (__tmp_0,) => {
                let __it = (temporary!(
                    __tmp_2,
                    CopyConstructible::copy_constructor(
                        (__tmp_2.as_pointer()),
                        (v_begin.as_pointer()).bind_lvalue_const()
                    )
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_3,
                    CopyConstructible::copy_constructor(
                        (__tmp_3.as_pointer()),
                        (v_end.as_pointer()).bind_lvalue_const()
                    )
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .bind_lvalue_const(),
                    ((__tmp_0).clone()).clone().bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor((it.clone()), __it.as_pointer().bind_rvalue());
            }
        }
    });
    let mut v_result_true: bool = {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_4,
                (__tmp_4.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
            ))
            .bind_lvalue_const(),
        )
    };
    let m: Value<Map<i32, (Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = std::mem::DropGuard::new(m.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_6 = Rc::new(RefCell::new(1))),) {
            (__tmp_5,) => {
                ({
                    (*m.borrow_mut())
                        .subscript_move((__tmp_5), || 0_f64)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(1_f64)
    };
    {
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_8 = Rc::new(RefCell::new(2))),) {
            (__tmp_7,) => {
                ({
                    (*m.borrow_mut())
                        .subscript_move((__tmp_7), || 0_f64)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(2_f64)
    };
    {
        temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_10 = Rc::new(RefCell::new(3))),) {
            (__tmp_9,) => {
                ({
                    (*m.borrow_mut())
                        .subscript_move((__tmp_9), || 0_f64)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(3_f64)
    };
    object!(
        m_begin,
        (BidirectionalIterator<(Value<i32>, Value<f64>)>),
        |m_begin| (m_begin.clone())
            .write((m.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.begin()))
    );
    object!(
        m_end,
        (BidirectionalIterator<(Value<i32>, Value<f64>)>),
        |m_end| (m_end.clone())
            .write((m.as_pointer()).with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.end()))
    );
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (m_begin.as_pointer()).bind_lvalue_const(),
        (m_end.as_pointer()).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_11,
                        match ((Rc::new(RefCell::new(2))).as_pointer(),) {
                            (__tmp_12,) => {
                                {
                                    let __it = (temporary!(
                                        __tmp_13,
                                        (__tmp_13.as_pointer()).write(CxxVector::begin(
                                            (v.as_pointer()).bind_lvalue()
                                        ))
                                    ))
                                    .bind_parameter_object();
                                    let __last = (temporary!(
                                        __tmp_14,
                                        (__tmp_14.as_pointer()).write(CxxVector::begin(
                                            (v.as_pointer()).bind_lvalue()
                                        ))
                                    ))
                                    .bind_parameter_object();
                                    while NotEqualComparable::is_not_equal(
                                        __it.as_pointer().bind_lvalue_const(),
                                        __last.as_pointer().bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                        ((__tmp_12).clone()).clone().bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            __it.as_pointer().bind_lvalue(),
                                        );
                                    }
                                    MoveConstructible::move_constructor(
                                        (__tmp_11.as_pointer()),
                                        __it.as_pointer().bind_rvalue(),
                                    );
                                }
                            }
                        }
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_15,
                        (__tmp_15.as_pointer())
                            .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                    ))
                    .bind_lvalue_const()
                )))
        )
    };
    object!(w, (CxxVector<i32>), |w| Constructor::constructor(
        (w.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_16,
                    match ((Rc::new(RefCell::new(4))).as_pointer(),) {
                        (__tmp_17,) => {
                            {
                                let __it = (temporary!(__tmp_18, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                                    Addition::addition(
                                        (__tmp_18.as_pointer()),
                                        (temporary!(
                                            __tmp_19,
                                            (__tmp_19.as_pointer()).write(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_20,
                                    (__tmp_20.as_pointer())
                                        .write(CxxVector::end((w.as_pointer()).bind_lvalue()))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    ((__tmp_17).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_16.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(__tmp_21, {
                    let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                    Addition::addition(
                        (__tmp_21.as_pointer()),
                        (temporary!(
                            __tmp_22,
                            (__tmp_22.as_pointer())
                                .write(CxxVector::begin((w.as_pointer()).bind_lvalue()))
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
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_23,
                    match ((Rc::new(RefCell::new(1))).as_pointer(),) {
                        (__tmp_24,) => {
                            {
                                let __it = (temporary!(__tmp_25, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                                    Addition::addition(
                                        (__tmp_25.as_pointer()),
                                        (temporary!(
                                            __tmp_26,
                                            (__tmp_26.as_pointer()).write(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_27,
                                    (__tmp_27.as_pointer())
                                        .write(CxxVector::end((w.as_pointer()).bind_lvalue()))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    ((__tmp_24).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_23.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_28,
                    (__tmp_28.as_pointer()).write(CxxVector::end((w.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_29,
                    match ((Rc::new(RefCell::new(5))).as_pointer(),) {
                        (__tmp_30,) => {
                            {
                                let __it = (temporary!(__tmp_31, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                                    Addition::addition(
                                        (__tmp_31.as_pointer()),
                                        (temporary!(
                                            __tmp_32,
                                            (__tmp_32.as_pointer()).write(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_parameter_object();
                                let __last = (temporary!(__tmp_33, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((4_isize)));
                                    Addition::addition(
                                        (__tmp_33.as_pointer()),
                                        (temporary!(
                                            __tmp_34,
                                            (__tmp_34.as_pointer()).write(CxxVector::begin(
                                                (w.as_pointer()).bind_lvalue()
                                            ))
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
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    ((__tmp_30).clone()).clone().bind_lvalue_const(),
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
                ))
                .bind_lvalue_const(),
                (temporary!(__tmp_35, {
                    let __n: Value<isize> = Rc::new(RefCell::new((4_isize)));
                    Addition::addition(
                        (__tmp_35.as_pointer()),
                        (temporary!(
                            __tmp_36,
                            (__tmp_36.as_pointer())
                                .write(CxxVector::begin((w.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    object!(p, (CxxVector<P>), |p| Constructor::constructor(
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
        temporary!(__tmp_39: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_37,
                    match ((Rc::new(RefCell::new(P { x: 1 }))).as_pointer(),) {
                        (__tmp_38,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_39,
                                    (__tmp_39.as_pointer())
                                        .write(CxxVector::begin((p.as_pointer()).bind_lvalue()))
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_40,
                                    (__tmp_40.as_pointer())
                                        .write(CxxVector::end((p.as_pointer()).bind_lvalue()))
                                ))
                                .bind_parameter_object();
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                        .as_pointer()
                                        .bind_lvalue_const(),
                                    ((__tmp_38).clone()).clone().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                MoveConstructible::move_constructor(
                                    (__tmp_37.as_pointer()),
                                    __it.as_pointer().bind_rvalue(),
                                );
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(__tmp_41, {
                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                    Addition::addition(
                        (__tmp_41.as_pointer()),
                        (temporary!(
                            __tmp_42,
                            (__tmp_42.as_pointer())
                                .write(CxxVector::begin((p.as_pointer()).bind_lvalue()))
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
pub fn __cpp2rust_init_globals() {}
