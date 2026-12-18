#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p38_insert_range_by_conversion_function_Ratio {
    pub num: i32,
}
impl p38_insert_range_by_conversion_function_Ratio {
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const p38_insert_range_by_conversion_function_Ratio);
        return (*this).num;
    }
}
operators!(
    p38_insert_range_by_conversion_function_Ratio,
    is_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__lhs),
        ))) == (p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__rhs),
        ))))
    },
    is_not_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__lhs),
        ))) != (p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__rhs),
        ))))
    },
    is_less = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__lhs),
        ))) < (p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__rhs),
        ))))
    },
    is_greater = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__lhs),
        ))) > (p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__rhs),
        ))))
    },
    is_less_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__lhs),
        ))) <= (p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__rhs),
        ))))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__lhs),
        ))) >= (p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
            &raw const (*__rhs),
        ))))
    },
);
pub unsafe fn test_0() {
    let mut ratios: [p38_insert_range_by_conversion_function_Ratio; 2] = [
        p38_insert_range_by_conversion_function_Ratio { num: 1 },
        p38_insert_range_by_conversion_function_Ratio { num: 2 },
    ];
    object!(longs, (CxxVector<i64>), |longs| {
        DefaultConstructible::default_constructor((longs))
    });
    {
        temporary!(__tmp_1: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut longs).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_0),
                        (temporary!(
                            __tmp_1,
                            (&raw mut __tmp_1).write(CxxVector::end((&mut longs).bind_lvalue()))
                        ))
                        .bind_lvalue_const()
                    )
                ))
                .bind_parameter_object(),
                (&mut (ratios.as_mut_ptr())).bind_parameter_object(),
                (&mut (ratios.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 =
                        (__arg0.as_ptr() as *mut p38_insert_range_by_conversion_function_Ratio);
                    __return.write(
                        (p38_insert_range_by_conversion_function_Ratio::to_i32(LvalueRef::bind(
                            &raw const (*__arg0),
                        )) as i64),
                    );
                },
            ));
        }
    };
    assert!(
        ((*((CxxVector::element((&mut longs).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut i64))
            == (1_i64))
            && ((*((CxxVector::element((&mut longs).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut i64))
                == (2_i64))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p38_insert_range_best_conversion_function_Level {
    pub raw_: i32,
}
impl p38_insert_range_best_conversion_function_Level {
    pub unsafe fn to_i16(this: LvalueRef<Const<Self>>) -> i16 {
        let this = (this.as_ptr() as *const p38_insert_range_best_conversion_function_Level);
        return ((*this).raw_ as i16);
    }
    pub unsafe fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = (this.as_ptr() as *const p38_insert_range_best_conversion_function_Level);
        return (((*this).raw_ as i64) * (100_i64));
    }
}
pub unsafe fn test_1() {
    let mut levels: [p38_insert_range_best_conversion_function_Level; 2] = [
        p38_insert_range_best_conversion_function_Level { raw_: 3 },
        p38_insert_range_best_conversion_function_Level { raw_: 4 },
    ];
    object!(ints, (CxxVector<i32>), |ints| {
        DefaultConstructible::default_constructor((ints))
    });
    {
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_iterators(
                (&mut ints).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_2),
                        (temporary!(
                            __tmp_3,
                            (&raw mut __tmp_3).write(CxxVector::end((&mut ints).bind_lvalue()))
                        ))
                        .bind_lvalue_const()
                    )
                ))
                .bind_parameter_object(),
                (&mut (levels.as_mut_ptr())).bind_parameter_object(),
                (&mut (levels.as_mut_ptr().offset((2) as isize))).bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 =
                        (__arg0.as_ptr() as *mut p38_insert_range_best_conversion_function_Level);
                    __return.write(
                        (p38_insert_range_best_conversion_function_Level::to_i16(LvalueRef::bind(
                            &raw const (*__arg0),
                        )) as i32),
                    );
                },
            ));
        }
    };
    assert!(
        ((*((CxxVector::element((&mut ints).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut i32))
            == (3))
            && ((*((CxxVector::element((&mut ints).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (4))
    );
}
pub unsafe fn test_2() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_5: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_4: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        assert!(
            ((CxxVector::size(
                (({
                    let __this = (&mut v).bind_lvalue().as_ptr();
                    CxxVector::assign_list(
                        LvalueRef::<CxxVector<i32, CxxAllocator<i32>>>::bind(__this),
                        (temporary!(
                            __tmp_4 = CxxInitializerList::new(
                                (temporary!(__tmp_5 = [4, 5,]) as *const i32),
                                2
                            )
                        ))
                        .bind_parameter_object(),
                    );
                    __this.bind_lvalue()
                })
                .as_ptr() as *mut CxxVector<i32>)
                    .bind_lvalue_const()
            )) == (2_usize))
        )
    };
    assert!(
        ((*((CxxVector::element((&mut v).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut i32))
            == (4))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (5))
    );
    {
        temporary!(__tmp_7: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_6: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            let __this = (&mut v).bind_lvalue().as_ptr();
            CxxVector::assign_list(
                LvalueRef::<CxxVector<i32, CxxAllocator<i32>>>::bind(__this),
                (temporary!(
                    __tmp_6 = CxxInitializerList::new(
                        (temporary!(__tmp_7 = [6, 7, 8, 9,]) as *const i32),
                        4
                    )
                ))
                .bind_parameter_object(),
            );
            __this.bind_lvalue()
        }
    };
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (6)))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), 3_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (9))
    );
}
pub unsafe fn test_3() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4, 5,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        (it).write(CxxVector::erase_range(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_8,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_8),
                    (temporary!(
                        __tmp_9,
                        Addition::addition(
                            (&raw mut __tmp_9),
                            (temporary!(
                                __tmp_10,
                                (&raw mut __tmp_10).write(CxxVector::begin((&mut v).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),
                            (&1_isize).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const()
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_11,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_11),
                    (temporary!(
                        __tmp_12,
                        Addition::addition(
                            (&raw mut __tmp_12),
                            (temporary!(
                                __tmp_13,
                                (&raw mut __tmp_13).write(CxxVector::begin((&mut v).bind_lvalue()))
                            ))
                            .bind_lvalue_const(),
                            (&3_isize).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const()
                )
            ))
            .bind_parameter_object(),
        ))
    });
    {
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_14,
                    Addition::addition(
                        (&raw mut __tmp_14),
                        (temporary!(
                            __tmp_15,
                            (&raw mut __tmp_15).write(CxxVector::begin((&mut v).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),
                        (&1_isize).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            )) && ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                as *mut i32))
                == (4))
        )
    };
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (1)))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (4)))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), 2_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (5))
    );
    {
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_16,
                    (&raw mut __tmp_16).write(CxxVector::erase_range(
                        (&mut v).bind_lvalue(),
                        (temporary!(
                            __tmp_17,
                            CopyConstructible::copy_constructor(
                                (&raw mut __tmp_17),
                                (temporary!(
                                    __tmp_18,
                                    (&raw mut __tmp_18)
                                        .write(CxxVector::begin((&mut v).bind_lvalue()))
                                ))
                                .bind_lvalue_const()
                            )
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_19,
                            CopyConstructible::copy_constructor(
                                (&raw mut __tmp_19),
                                (temporary!(
                                    __tmp_20,
                                    (&raw mut __tmp_20)
                                        .write(CxxVector::begin((&mut v).bind_lvalue()))
                                ))
                                .bind_lvalue_const()
                            )
                        ))
                        .bind_parameter_object()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_21,
                    (&raw mut __tmp_21).write(CxxVector::begin((&mut v).bind_lvalue()))
                ))
                .bind_lvalue_const()
            )) && ((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
        )
    };
    {
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_22,
                    (&raw mut __tmp_22).write(CxxVector::erase_range(
                        (&mut v).bind_lvalue(),
                        (temporary!(
                            __tmp_23,
                            CopyConstructible::copy_constructor(
                                (&raw mut __tmp_23),
                                (temporary!(
                                    __tmp_24,
                                    Addition::addition(
                                        (&raw mut __tmp_24),
                                        (temporary!(
                                            __tmp_25,
                                            (&raw mut __tmp_25)
                                                .write(CxxVector::begin((&mut v).bind_lvalue()))
                                        ))
                                        .bind_lvalue_const(),
                                        (&1_isize).bind_lvalue_const()
                                    )
                                ))
                                .bind_lvalue_const()
                            )
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_26,
                            CopyConstructible::copy_constructor(
                                (&raw mut __tmp_26),
                                (temporary!(
                                    __tmp_27,
                                    (&raw mut __tmp_27)
                                        .write(CxxVector::end((&mut v).bind_lvalue()))
                                ))
                                .bind_lvalue_const()
                            )
                        ))
                        .bind_parameter_object()
                    ))
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_28,
                    (&raw mut __tmp_28).write(CxxVector::end((&mut v).bind_lvalue()))
                ))
                .bind_lvalue_const()
            )) && ((CxxVector::size((&mut v).bind_lvalue_const())) == (1_usize))
        )
    };
}
pub unsafe fn test_4() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    CxxVector::assign_list(
        (&mut v).bind_lvalue(),
        (&mut (CxxInitializerList::new((&mut ([4, 5]) as *const i32), 2))).bind_parameter_object(),
    );
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (4)))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (5))
    );
    CxxVector::assign_list(
        (&mut v).bind_lvalue(),
        (&mut (CxxInitializerList::new((&mut ([6, 7, 8, 9]) as *const i32), 4)))
            .bind_parameter_object(),
    );
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (6)))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), 3_usize).bind_lvalue()).as_ptr()
                as *mut i32))
                == (9))
    );
}
#[repr(C)]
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
pub struct p67_assign_fill_Element {
    pub value: i32,
}
impl p67_assign_fill_Element {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<p67_assign_fill_Element>>) {
        let other = (other.as_ptr() as *const p67_assign_fill_Element);
        (&raw mut (*this).value).write((*other).value);
    }
}
impl CopyAssignable for p67_assign_fill_Element {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<p67_assign_fill_Element>>,
    ) -> LvalueRef<p67_assign_fill_Element> {
        let this = (this.as_ptr() as *mut p67_assign_fill_Element);
        let other = (other.as_ptr() as *const p67_assign_fill_Element);
        (*this).value = (*other).value;
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn test_5() {
    object!(v, (CxxVector<p67_assign_fill_Element>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    {
        temporary!(__tmp_29: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_29,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_29, 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_30: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_30,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_30, 2)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_31: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            3_usize,
            (temporary!(
                __tmp_31,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_31, 7)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
                as *mut p67_assign_fill_Element))
                .value)
                == (7)))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), 2_usize).bind_lvalue()).as_ptr()
                as *mut p67_assign_fill_Element))
                .value)
                == (7))
    );
    {
        temporary!(__tmp_32: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            1_usize,
            (temporary!(
                __tmp_32,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_32, 8)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        ((CxxVector::size((&mut v).bind_lvalue_const())) == (1_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
                as *mut p67_assign_fill_Element))
                .value)
                == (8))
    );
    {
        temporary!(__tmp_33: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            5_usize,
            (temporary!(
                __tmp_33,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_33, 9)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
                as *mut p67_assign_fill_Element))
                .value)
                == (9)))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), 4_usize).bind_lvalue()).as_ptr()
                as *mut p67_assign_fill_Element))
                .value)
                == (9))
    );
}
pub unsafe fn test_6() {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([4, 5,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    let first: *const i32 = ((CxxVector::front_const((&v).bind_lvalue_const()).bind_lvalue_const())
        .as_ptr() as *const i32);
    assert!(
        ((*first) == (4))
            && ((*((CxxVector::front_const((&v).bind_lvalue_const()).bind_lvalue_const()).as_ptr()
                as *const i32))
                == (*((CxxVector::element_const((&v).bind_lvalue_const(), 0_usize)
                    .bind_lvalue_const())
                .as_ptr() as *const i32)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    test_3();
    test_4();
    test_5();
    test_6();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
