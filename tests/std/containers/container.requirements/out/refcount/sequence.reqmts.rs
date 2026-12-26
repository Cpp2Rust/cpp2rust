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
pub fn test_0() {
    let ratios: Value<Box<[p38_insert_range_by_conversion_function_Ratio]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            p38_insert_range_by_conversion_function_Ratio { num: 1 },
            p38_insert_range_by_conversion_function_Ratio { num: 2 },
        ])));
    object!(longs, (CxxVector<i64>), |longs| Constructor::construct(
        (longs.clone()),
        ()
    ));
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
                    Constructor::construct(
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
            ));
        }
    };
    assert!(
        (((CxxVector::element((longs.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1_i64)
            && ((CxxVector::element((longs.as_pointer()).bind_lvalue(), (1_usize)).read())
                == 2_i64))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    object!(ints, (CxxVector<i32>), |ints| Constructor::construct(
        (ints.clone()),
        ()
    ));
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
                    Constructor::construct(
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
            ));
        }
    };
    assert!(
        (((CxxVector::element((ints.as_pointer()).bind_lvalue(), (0_usize)).read()) == 3)
            && ((CxxVector::element((ints.as_pointer()).bind_lvalue(), (1_usize)).read()) == 4))
    );
}
pub fn test_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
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
                ({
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
                    __this
                })
                .bind_lvalue_const()
            ) == 2_usize)
        )
    };
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 4)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 5))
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
            __this
        }
    };
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 6))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).read()) == 9))
    );
}
pub fn test_3() {
    object!(
        source,
        ((Value<Option<Value<i32>>>, Value<i32>)),
        |source| (source.clone()).write((
            Rc::new(RefCell::new(
                ({
                    let __v: Value<Option<Value<i32>>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write((Ptr::alloc(1)).to_owned_opt());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            )),
            Rc::new(RefCell::new((2)))
        ))
    );
    object!(
        pairs,
        (CxxVector<(Value<Option<Value<i32>>>, Value<i32>)>),
        |pairs| Constructor::construct((pairs.clone()), ())
    );
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<(Value<Option<Value<i32>>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<(Value<Option<Value<i32>>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<(Value<Option<Value<i32>>>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_rvalue(
                (pairs.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_8,
                    Constructor::construct(
                        (__tmp_8.as_pointer()),
                        ((temporary!(
                            __tmp_9,
                            (__tmp_9.as_pointer())
                                .write(CxxVector::end((pairs.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (source.as_pointer()).bind_rvalue(),
            ));
        }
    };
    assert!(
        ((({
            (*(*CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize))
                .upgrade()
                .deref())
            .0
            .borrow())
            .as_pointer()
        })
        .read())
            == 1)
    );
    assert!(({ (*(*source.borrow()).0.borrow()).is_none() }));
    assert!(({ ((*(*source.borrow()).1.borrow()) == 2) }));
}
pub fn test_4() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (it.clone()).write(CxxVector::erase_range(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_10,
                Constructor::construct(
                    (__tmp_10.as_pointer()),
                    ((temporary!(__tmp_11, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_11.as_pointer()),
                            (temporary!(
                                __tmp_12,
                                (__tmp_12.as_pointer())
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
                __tmp_13,
                Constructor::construct(
                    (__tmp_13.as_pointer()),
                    ((temporary!(__tmp_14, {
                        let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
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
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        ))
    });
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((Cpp17EqualityComparable::is_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(__tmp_16, {
                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                    Addition::addition(
                        (__tmp_16.as_pointer()),
                        (temporary!(
                            __tmp_17,
                            (__tmp_17.as_pointer())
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
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 4))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).read()) == 5))
    );
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_18,
                    (__tmp_18.as_pointer()).write(CxxVector::erase_range(
                        (v.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_19,
                            Constructor::construct(
                                (__tmp_19.as_pointer()),
                                ((temporary!(
                                    __tmp_20,
                                    (__tmp_20.as_pointer())
                                        .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                                ))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_21,
                            Constructor::construct(
                                (__tmp_21.as_pointer()),
                                ((temporary!(
                                    __tmp_22,
                                    (__tmp_22.as_pointer())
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
                    __tmp_23,
                    (__tmp_23.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            )) && (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize))
        )
    };
    {
        temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (it.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_24,
                (__tmp_24.as_pointer()).write(CxxVector::erase_range(
                    (v.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_25,
                        Constructor::construct(
                            (__tmp_25.as_pointer()),
                            ((temporary!(__tmp_26, {
                                let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                                Addition::addition(
                                    (__tmp_26.as_pointer()),
                                    (temporary!(
                                        __tmp_27,
                                        (__tmp_27.as_pointer()).write(CxxVector::begin(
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
                        __tmp_28,
                        Constructor::construct(
                            (__tmp_28.as_pointer()),
                            ((temporary!(
                                __tmp_29,
                                (__tmp_29.as_pointer())
                                    .write(CxxVector::end((v.as_pointer()).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object()
                ))
            ))
            .bind_rvalue(),
        )
        .as_pointer()
    };
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((Cpp17EqualityComparable::is_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_30,
                    (__tmp_30.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            )) && (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 1_usize))
        )
    };
}
pub fn test_5() {
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5])));
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([7, 8,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((5) as isize)))).as_pointer())
            .bind_parameter_object(),
    );
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)).read()) == 5))
    );
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(src.decay().offset((1) as isize)))).as_pointer())
            .bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((3) as isize)))).as_pointer())
            .bind_parameter_object(),
    );
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 2))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 3))
    );
    assert!((CxxVector::capacity((v.as_pointer()).bind_lvalue_const()) >= 5_usize));
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((4) as isize)))).as_pointer())
            .bind_parameter_object(),
    );
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).read()) == 4))
    );
    object!(other, (CxxVector<i32>), |other| Constructor::construct(
        (other.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([9, 10, 11,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_31: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_iterators(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_31,
                (__tmp_31.as_pointer()).write(CxxVector::begin((other.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_32,
                (__tmp_32.as_pointer()).write(CxxVector::end((other.as_pointer()).bind_lvalue()))
            ))
            .bind_parameter_object(),
        )
    };
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 9))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).read()) == 11))
    );
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
    );
    assert!((CxxVector::empty((v.as_pointer()).bind_lvalue_const())));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p63_assign_input_iterators_Input {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl p63_assign_input_iterators_Input {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.p.clone()));
    }
    pub fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<p63_assign_input_iterators_Input> {
        let this = this.as_pointer();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_3(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> p63_assign_input_iterators_Input {
        let this = this.as_pointer();
        let mut old: p63_assign_input_iterators_Input = (*this.upgrade().deref()).clone();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p63_assign_input_iterators_Input>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.p.clone()) } == { other.with(|__s| __s.p.clone()) });
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<p63_assign_input_iterators_Input>>,
    ) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.p.clone()) } != { other.with(|__s| __s.p.clone()) });
    }
}
impl IteratorTraits for p63_assign_input_iterators_Input {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = InputIteratorTag;
}
pub fn test_6() {
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5])));
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([7, 8,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay(),
        })))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay().offset((5) as isize),
        })))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)).read()) == 5))
    );
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay().offset((1) as isize),
        })))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay().offset((3) as isize),
        })))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 2))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 3))
    );
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay(),
        })))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(p63_assign_input_iterators_Input {
            p: src.decay(),
        })))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!((CxxVector::empty((v.as_pointer()).bind_lvalue_const())));
}
pub fn test_7() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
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
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 4))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).read()) == 5))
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
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 6))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).read()) == 9))
    );
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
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
pub fn test_8() {
    object!(v, (CxxVector<p67_assign_fill_Element>), |v| {
        Constructor::construct((v.clone()), ())
    });
    {
        temporary!(__tmp_33: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_33,
                p67_assign_fill_Element::constructor_1(__tmp_33.as_pointer(), 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_34: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_34,
                p67_assign_fill_Element::constructor_1(__tmp_34.as_pointer(), 2)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_35: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            (v.as_pointer()).bind_lvalue(),
            (3_usize),
            (temporary!(
                __tmp_35,
                p67_assign_fill_Element::constructor_1(__tmp_35.as_pointer(), 7)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))
                .with(|__s| __s.value)
                == 7))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize))
                .with(|__s| __s.value)
                == 7))
    );
    {
        temporary!(__tmp_36: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            (v.as_pointer()).bind_lvalue(),
            (1_usize),
            (temporary!(
                __tmp_36,
                p67_assign_fill_Element::constructor_1(__tmp_36.as_pointer(), 8)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 1_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))
                .with(|__s| __s.value)
                == 8))
    );
    {
        temporary!(__tmp_37: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            (v.as_pointer()).bind_lvalue(),
            (5_usize),
            (temporary!(
                __tmp_37,
                p67_assign_fill_Element::constructor_1(__tmp_37.as_pointer(), 9)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))
                .with(|__s| __s.value)
                == 9))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize))
                .with(|__s| __s.value)
                == 9))
    );
}
pub fn test_9() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let first: Ptr<i32> = CxxVector::front_const((v.as_pointer()).bind_lvalue_const());
    assert!(
        (((first.read()) == 4)
            && ((CxxVector::front_const((v.as_pointer()).bind_lvalue_const()).read())
                == (CxxVector::element_const((v.as_pointer()).bind_lvalue_const(), (0_usize))
                    .read())))
    );
}
pub fn test_10() {
    object!(
        source,
        ((Value<Option<Value<i32>>>, Value<i32>)),
        |source| (source.clone()).write((
            Rc::new(RefCell::new(
                ({
                    let __v: Value<Option<Value<i32>>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write((Ptr::alloc(1)).to_owned_opt());
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            )),
            Rc::new(RefCell::new((2)))
        ))
    );
    object!(
        pairs,
        (CxxVector<(Value<Option<Value<i32>>>, Value<i32>)>),
        |pairs| Constructor::construct((pairs.clone()), ())
    );
    CxxVector::push_back_rvalue(
        (pairs.as_pointer()).bind_lvalue(),
        (source.as_pointer()).bind_rvalue(),
    );
    assert!(
        ((({
            (*(*CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize))
                .upgrade()
                .deref())
            .0
            .borrow())
            .as_pointer()
        })
        .read())
            == 1)
    );
    assert!(({ (*(*source.borrow()).0.borrow()).is_none() }));
    assert!(({ ((*(*source.borrow()).1.borrow()) == 2) }));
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
    ({ test_7() });
    ({ test_8() });
    ({ test_9() });
    ({ test_10() });
    return 0;
}
impl ConversionFunction<i64> for p38_insert_range_by_conversion_function_Ratio {
    fn convert(__return: Ptr<i64>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write((({ Self::to_i32(LvalueRef::bind((from).clone())) }) as i64));
    }
}
impl ConversionFunction<i32> for p38_insert_range_best_conversion_function_Level {
    fn convert(__return: Ptr<i32>, from: RvalueRef<Self>) {
        let from = from.as_pointer();
        __return.write((({ Self::to_i16(LvalueRef::bind((from).clone())) }) as i32));
    }
}
impl Swappable for p63_assign_input_iterators_Input {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for p63_assign_input_iterators_Input {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for p63_assign_input_iterators_Input {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_2(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for p63_assign_input_iterators_Input {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_3(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p67_assign_fill_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p67_assign_fill_Element::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p67_assign_fill_Element {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p67_assign_fill_Element::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p63_assign_input_iterators_Input {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p63_assign_input_iterators_Input
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p63_assign_input_iterators_Input
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_ne(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for p63_assign_input_iterators_Input {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
