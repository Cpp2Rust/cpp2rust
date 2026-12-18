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
pub struct p38_insert_range_by_conversion_function_Ratio {
    #[offset(0)]
    pub num: i32,
}
impl p38_insert_range_by_conversion_function_Ratio {
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.num);
    }
}
operators!(
    p38_insert_range_by_conversion_function_Ratio,
    is_equal = |__lhs, __rhs| {
        ({
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__lhs).clone(),
                ))
            })
        } == {
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__rhs).clone(),
                ))
            })
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__lhs).clone(),
                ))
            })
        } != {
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__rhs).clone(),
                ))
            })
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__lhs).clone(),
                ))
            })
        } < {
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__rhs).clone(),
                ))
            })
        })
    },
    is_greater = |__lhs, __rhs| {
        ({
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__lhs).clone(),
                ))
            })
        } > {
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__rhs).clone(),
                ))
            })
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__lhs).clone(),
                ))
            })
        } <= {
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__rhs).clone(),
                ))
            })
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__lhs).clone(),
                ))
            })
        } >= {
            ({
                p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                    (__rhs).clone(),
                ))
            })
        })
    },
);
pub fn test_0() {
    let ratios: Value<Box<[p38_insert_range_by_conversion_function_Ratio]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            p38_insert_range_by_conversion_function_Ratio { num: 1 },
            p38_insert_range_by_conversion_function_Ratio { num: 2 },
        ])));
    object!(longs, (CxxVector<i64>), |longs| {
        DefaultConstructible::default_constructor((longs.clone()))
    });
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (longs.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    Constructor::constructor(
                        (__tmp_0.as_pointer()),
                        ((temporary!(
                            __tmp_1,
                            (__tmp_1.as_pointer())
                                .write(CxxVector::end((longs.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(ratios.decay()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(ratios.decay().offset((2) as isize)))).as_pointer())
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write(
                        (({
                            p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                                (__arg0).clone(),
                            ))
                        }) as i64),
                    );
                },
            ));
        }
    };
    assert!(
        ((((CxxVector::element((longs.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 1_i64)
            && (((CxxVector::element((longs.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 2_i64))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p38_insert_range_best_conversion_function_Level {
    #[offset(0)]
    pub raw_: i32,
}
impl p38_insert_range_best_conversion_function_Level {
    pub fn to_i16(this: LvalueRef<Const<Self>>) -> i16 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.raw_) as i16);
    }
    pub fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.raw_) as i64) * 100_i64);
    }
}
pub fn test_1() {
    let levels: Value<Box<[p38_insert_range_best_conversion_function_Level]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            p38_insert_range_best_conversion_function_Level { raw_: 3 },
            p38_insert_range_best_conversion_function_Level { raw_: 4 },
        ])));
    object!(ints, (CxxVector<i32>), |ints| {
        DefaultConstructible::default_constructor((ints.clone()))
    });
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_iterators(
                (ints.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    Constructor::constructor(
                        (__tmp_2.as_pointer()),
                        ((temporary!(
                            __tmp_3,
                            (__tmp_3.as_pointer())
                                .write(CxxVector::end((ints.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(levels.decay()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(levels.decay().offset((2) as isize)))).as_pointer())
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write(
                        (({
                            p38_insert_range_best_conversion_function_Level::to_i16(
                                LvalueRef::bind((__arg0).clone()),
                            )
                        }) as i32),
                    );
                },
            ));
        }
    };
    assert!(
        ((((CxxVector::element((ints.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 3)
            && (((CxxVector::element((ints.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 4))
    );
}
pub fn test_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_5: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_4: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (CxxVector::size(
                (({
                    let __this = (v.as_pointer()).bind_lvalue().as_pointer();
                    CxxVector::assign_list(
                        LvalueRef::bind(__this.clone()),
                        (temporary!(
                            __tmp_4 = Rc::new(RefCell::new(CxxInitializerList::new(
                                (temporary!(
                                    __tmp_5 = Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))
                                )
                                .decay()),
                                2
                            )))
                        ))
                        .bind_parameter_object(),
                    );
                    __this.bind_lvalue()
                })
                .as_pointer())
                .bind_lvalue_const()
            ) == 2_usize)
        )
    };
    assert!(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 4)
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 5))
    );
    {
        temporary!(__tmp_7: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_6: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __this = (v.as_pointer()).bind_lvalue().as_pointer();
            CxxVector::assign_list(
                LvalueRef::bind(__this.clone()),
                (temporary!(
                    __tmp_6 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_7 = Rc::new(RefCell::new(Box::<[_]>::from([6, 7, 8, 9,])))
                        )
                        .decay()),
                        4
                    )))
                ))
                .bind_parameter_object(),
            );
            __this.bind_lvalue()
        }
    };
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 6))
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 9))
    );
}
pub fn test_3() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (it.clone()).write(CxxVector::erase_range(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_8,
                Constructor::constructor(
                    (__tmp_8.as_pointer()),
                    ((temporary!(__tmp_9, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_9.as_pointer()),
                            (temporary!(
                                __tmp_10,
                                (__tmp_10.as_pointer())
                                    .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_11,
                Constructor::constructor(
                    (__tmp_11.as_pointer()),
                    ((temporary!(__tmp_12, {
                        let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                        Addition::addition(
                            (__tmp_12.as_pointer()),
                            (temporary!(
                                __tmp_13,
                                (__tmp_13.as_pointer())
                                    .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        ))
    });
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((Cpp17EqualityComparable::is_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(__tmp_14, {
                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                    Addition::addition(
                        (__tmp_14.as_pointer()),
                        (temporary!(
                            __tmp_15,
                            (__tmp_15.as_pointer())
                                .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            )) && (((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read())
                == 4))
        )
    };
    assert!(
        ((((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 1))
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 4))
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 5))
    );
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_16,
                    (__tmp_16.as_pointer()).write(CxxVector::erase_range(
                        (v.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_17,
                            Constructor::constructor(
                                (__tmp_17.as_pointer()),
                                ((temporary!(
                                    __tmp_18,
                                    (__tmp_18.as_pointer())
                                        .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_19,
                            Constructor::constructor(
                                (__tmp_19.as_pointer()),
                                ((temporary!(
                                    __tmp_20,
                                    (__tmp_20.as_pointer())
                                        .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_21,
                    (__tmp_21.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            )) && (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize))
        )
    };
    {
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_22,
                    (__tmp_22.as_pointer()).write(CxxVector::erase_range(
                        (v.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_23,
                            Constructor::constructor(
                                (__tmp_23.as_pointer()),
                                ((temporary!(__tmp_24, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                                    Addition::addition(
                                        (__tmp_24.as_pointer()),
                                        (temporary!(
                                            __tmp_25,
                                            (__tmp_25.as_pointer()).write(CxxVector::begin(
                                                (v.as_pointer()).bind_lvalue()
                                            ))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_26,
                            Constructor::constructor(
                                (__tmp_26.as_pointer()),
                                ((temporary!(
                                    __tmp_27,
                                    (__tmp_27.as_pointer())
                                        .write(CxxVector::end((v.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_28,
                    (__tmp_28.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            )) && (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 1_usize))
        )
    };
}
pub fn test_4() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::assign_list(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5])))).decay()),
            2,
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize)
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 4))
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 5))
    );
    CxxVector::assign_list(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([6, 7, 8, 9])))).decay()),
            4,
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 6))
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 9))
    );
}
#[derive(
    TypeTraits,
    CppRecord,
    DefaultInitializable,
    TriviallyDestructible,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Constructors,
)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<p67_assign_fill_Element >>)]
#[byte_size(4)]
pub struct p67_assign_fill_Element {
    #[offset(0)]
    pub value: i32,
}
impl p67_assign_fill_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<p67_assign_fill_Element>>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
    }
}
impl CopyAssignable for p67_assign_fill_Element {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<p67_assign_fill_Element>>,
    ) -> LvalueRef<p67_assign_fill_Element> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        return LvalueRef::bind((this).clone());
    }
}
pub fn test_5() {
    object!(v, (CxxVector<p67_assign_fill_Element>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    {
        temporary!(__tmp_29: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_29,
                p67_assign_fill_Element::constructor_1(__tmp_29.as_pointer(), 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_30: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_30,
                p67_assign_fill_Element::constructor_1(__tmp_30.as_pointer(), 2)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_31: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            (v.as_pointer()).bind_lvalue(),
            (3_usize),
            (temporary!(
                __tmp_31,
                p67_assign_fill_Element::constructor_1(__tmp_31.as_pointer(), 7)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.value)
                == 7))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.value)
                == 7))
    );
    {
        temporary!(__tmp_32: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            (v.as_pointer()).bind_lvalue(),
            (1_usize),
            (temporary!(
                __tmp_32,
                p67_assign_fill_Element::constructor_1(__tmp_32.as_pointer(), 8)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 1_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.value)
                == 8))
    );
    {
        temporary!(__tmp_33: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            (v.as_pointer()).bind_lvalue(),
            (5_usize),
            (temporary!(
                __tmp_33,
                p67_assign_fill_Element::constructor_1(__tmp_33.as_pointer(), 9)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.value)
                == 9))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.value)
                == 9))
    );
}
pub fn test_6() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let first: Ptr<i32> = (CxxVector::front_const((v.as_pointer()).bind_lvalue_const())
        .bind_lvalue_const())
    .as_pointer();
    assert!(
        (((first.read()) == 4)
            && (((CxxVector::front_const((v.as_pointer()).bind_lvalue_const())
                .bind_lvalue_const())
            .as_pointer()
            .read())
                == ((CxxVector::element_const((v.as_pointer()).bind_lvalue_const(), (0_usize))
                    .bind_lvalue_const())
                .as_pointer()
                .read())))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    ({ test_5() });
    ({ test_6() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
