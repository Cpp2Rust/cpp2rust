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
    pub fn to_i32(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.num);
    }
}
operators!(
    p38_insert_range_by_conversion_function_Ratio,
    is_equal = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } == {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } != {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
    is_less = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } < {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } > {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } <= {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__lhs).clone()) }) } >= {
            ({ p38_insert_range_by_conversion_function_Ratio::to_i32((__rhs).clone()) })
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
    CxxVector::insert_iterators(
        (longs.as_pointer()).bind_lvalue(),
        {
            let __v: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CopyConstructible::copy_constructor(
                (__v.as_pointer()),
                ((Rc::new(RefCell::new(CxxVector::end(
                    (longs.as_pointer()).bind_lvalue(),
                ))))
                .as_pointer())
                .bind_lvalue_const(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        ratios.decay(),
        ratios.decay().offset((2) as isize),
        |__dst, __src| {
            let (__return, (__arg0,)) = (__dst, (__src,));
            __return.write(
                (({ p38_insert_range_by_conversion_function_Ratio::to_i32((__arg0).clone()) })
                    as i64),
            );
        },
    );
    assert!(
        ((CxxVector::element((longs.as_pointer()).bind_lvalue(), 0_usize).read()) == 1_i64)
            && ((CxxVector::element((longs.as_pointer()).bind_lvalue(), 1_usize).read()) == 2_i64)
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
    pub fn to_i16(this: Ptr<Self>) -> i16 {
        return (this.with(|__s| __s.raw_) as i16);
    }
    pub fn to_i64(this: Ptr<Self>) -> i64 {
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
    CxxVector::insert_iterators(
        (ints.as_pointer()).bind_lvalue(),
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CopyConstructible::copy_constructor(
                (__v.as_pointer()),
                ((Rc::new(RefCell::new(CxxVector::end(
                    (ints.as_pointer()).bind_lvalue(),
                ))))
                .as_pointer())
                .bind_lvalue_const(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        levels.decay(),
        levels.decay().offset((2) as isize),
        |__dst, __src| {
            let (__return, (__arg0,)) = (__dst, (__src,));
            __return.write(
                (({ p38_insert_range_best_conversion_function_Level::to_i16((__arg0).clone()) })
                    as i32),
            );
        },
    );
    assert!(
        ((CxxVector::element((ints.as_pointer()).bind_lvalue(), 0_usize).read()) == 3)
            && ((CxxVector::element((ints.as_pointer()).bind_lvalue(), 1_usize).read()) == 4)
    );
}
pub fn test_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (CxxVector::size(
                ({
                    let __this = (v.as_pointer()).bind_lvalue().as_pointer();
                    CxxVector::assign_list(
                        LvalueRef::bind(__this.clone()),
                        (temporary!(
                            __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                                temporary!(
                                    __tmp_1 = Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))
                                )
                                .decay(),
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
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 4)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 5)
    );
    {
        temporary!(__tmp_3: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_2: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __this = (v.as_pointer()).bind_lvalue().as_pointer();
            CxxVector::assign_list(
                LvalueRef::bind(__this.clone()),
                (temporary!(
                    __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_3 = Rc::new(RefCell::new(Box::<[_]>::from([6, 7, 8, 9,])))
                        )
                        .decay(),
                        4
                    )))
                ))
                .bind_parameter_object(),
            );
            __this
        }
    };
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 6))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 3_usize).read()) == 9)
    );
}
pub fn test_3() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5,])))).decay(),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            (v.as_pointer()).bind_lvalue(),
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CopyConstructible::copy_constructor(
                    (__v.as_pointer()),
                    (temporary!(__tmp_4, {
                        let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                        Addition::addition(
                            (__tmp_4.as_pointer()),
                            (temporary!(
                                __tmp_5 = Rc::new(RefCell::new(CxxVector::begin(
                                    (v.as_pointer()).bind_lvalue()
                                )))
                            ))
                            .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CopyConstructible::copy_constructor(
                    (__v.as_pointer()),
                    (temporary!(__tmp_6, {
                        let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                        Addition::addition(
                            (__tmp_6.as_pointer()),
                            (temporary!(
                                __tmp_7 = Rc::new(RefCell::new(CxxVector::begin(
                                    (v.as_pointer()).bind_lvalue()
                                )))
                            ))
                            .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        )
    }));
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (it.as_pointer()).bind_lvalue_const(),
                (temporary!(__tmp_8, {
                    let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                    Addition::addition(
                        (__tmp_8.as_pointer()),
                        (temporary!(
                            __tmp_9 = Rc::new(RefCell::new(CxxVector::begin(
                                (v.as_pointer()).bind_lvalue()
                            )))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            )) && ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .read())
                == 4)
        )
    };
    assert!(
        (((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 1))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 4))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).read()) == 5)
    );
    assert!(
        (Cpp17EqualityComparable::is_equal(
            ((Rc::new(RefCell::new(CxxVector::erase_range(
                (v.as_pointer()).bind_lvalue(),
                {
                    let __v: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    CopyConstructible::copy_constructor(
                        (__v.as_pointer()),
                        ((Rc::new(RefCell::new(CxxVector::begin(
                            (v.as_pointer()).bind_lvalue(),
                        ))))
                        .as_pointer())
                        .bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<RandomAccessIterator<i32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    CopyConstructible::copy_constructor(
                        (__v.as_pointer()),
                        ((Rc::new(RefCell::new(CxxVector::begin(
                            (v.as_pointer()).bind_lvalue(),
                        ))))
                        .as_pointer())
                        .bind_lvalue_const(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            ))))
            .as_pointer())
            .bind_lvalue_const(),
            ((Rc::new(RefCell::new(CxxVector::begin(
                (v.as_pointer()).bind_lvalue()
            ))))
            .as_pointer())
            .bind_lvalue_const()
        )) && (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
    );
    {
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                ((Rc::new(RefCell::new(CxxVector::erase_range(
                    (v.as_pointer()).bind_lvalue(),
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        CopyConstructible::copy_constructor(
                            (__v.as_pointer()),
                            (temporary!(__tmp_10, {
                                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                                Addition::addition(
                                    (__tmp_10.as_pointer()),
                                    (temporary!(
                                        __tmp_11 = Rc::new(RefCell::new(CxxVector::begin(
                                            (v.as_pointer()).bind_lvalue()
                                        )))
                                    ))
                                    .bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            }))
                            .bind_lvalue_const(),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        CopyConstructible::copy_constructor(
                            (__v.as_pointer()),
                            ((Rc::new(RefCell::new(CxxVector::end(
                                (v.as_pointer()).bind_lvalue(),
                            ))))
                            .as_pointer())
                            .bind_lvalue_const(),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                ))))
                .as_pointer())
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue()))))
                    .as_pointer())
                .bind_lvalue_const()
            )) && (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 1_usize)
        )
    };
}
pub fn test_4() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::assign_list(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([4, 5])))).decay(),
            2,
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 4))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 5)
    );
    CxxVector::assign_list(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([6, 7, 8, 9])))).decay(),
            4,
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 6))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 3_usize).read()) == 9)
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
        this: Ptr<Self>,
        other: LvalueRef<Const<p67_assign_fill_Element>>,
    ) -> Ptr<p67_assign_fill_Element> {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        return (this).clone();
    }
}
pub fn test_5() {
    object!(v, (CxxVector<p67_assign_fill_Element>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    {
        temporary!(__tmp_12: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_12,
                p67_assign_fill_Element::constructor_1(__tmp_12.as_pointer(), 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_13: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_13,
                p67_assign_fill_Element::constructor_1(__tmp_13.as_pointer(), 2)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_14: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            (v.as_pointer()).bind_lvalue(),
            3_usize,
            (temporary!(
                __tmp_14,
                p67_assign_fill_Element::constructor_1(__tmp_14.as_pointer(), 7)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.value)
                == 7))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.value)
                == 7)
    );
    {
        temporary!(__tmp_15: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            (v.as_pointer()).bind_lvalue(),
            1_usize,
            (temporary!(
                __tmp_15,
                p67_assign_fill_Element::constructor_1(__tmp_15.as_pointer(), 8)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 1_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.value)
                == 8)
    );
    {
        temporary!(__tmp_16: Value<p67_assign_fill_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_fill(
            (v.as_pointer()).bind_lvalue(),
            5_usize,
            (temporary!(
                __tmp_16,
                p67_assign_fill_Element::constructor_1(__tmp_16.as_pointer(), 9)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 5_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.value)
                == 9))
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 4_usize).with(|__s| __s.value)
                == 9)
    );
}
pub fn test_6() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let first: Ptr<i32> = CxxVector::front_const((v.as_pointer()).bind_lvalue_const());
    assert!(
        ((first.read()) == 4)
            && ((CxxVector::front_const((v.as_pointer()).bind_lvalue_const()).read())
                == (CxxVector::element_const((v.as_pointer()).bind_lvalue_const(), 0_usize)
                    .read()))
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
