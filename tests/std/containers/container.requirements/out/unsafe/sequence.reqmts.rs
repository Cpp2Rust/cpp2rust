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
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).num;
    }
}
operators!(
    p38_insert_range_by_conversion_function_Ratio,
    is_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            == (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
    is_not_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            != (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
    is_less = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            < (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
    is_greater = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            > (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
    is_less_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            <= (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__lhs)))
            >= (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__rhs))))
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
    CxxVector::insert_iterators(
        (&mut longs).bind_lvalue(),
        {
            let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
            CopyConstructible::copy_constructor(
                (&raw mut __v),
                (&mut (CxxVector::end((&mut longs).bind_lvalue()))).bind_lvalue_const(),
            );
            __v
        },
        ratios.as_mut_ptr(),
        ratios.as_mut_ptr().offset((2) as isize),
        |__dst, __src| {
            let (__return, (__arg0,)) = (__dst, (__src,));
            __return.write(
                (p38_insert_range_by_conversion_function_Ratio::to_i32(&raw const (*__arg0))
                    as i64),
            );
        },
    );
    assert!(
        ((*CxxVector::element((&mut longs).bind_lvalue(), 0_usize)) == (1_i64))
            && ((*CxxVector::element((&mut longs).bind_lvalue(), 1_usize)) == (2_i64))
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
    pub unsafe fn to_i16(this: *const Self) -> i16 {
        return ((*this).raw_ as i16);
    }
    pub unsafe fn to_i64(this: *const Self) -> i64 {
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
    CxxVector::insert_iterators(
        (&mut ints).bind_lvalue(),
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            CopyConstructible::copy_constructor(
                (&raw mut __v),
                (&mut (CxxVector::end((&mut ints).bind_lvalue()))).bind_lvalue_const(),
            );
            __v
        },
        levels.as_mut_ptr(),
        levels.as_mut_ptr().offset((2) as isize),
        |__dst, __src| {
            let (__return, (__arg0,)) = (__dst, (__src,));
            __return.write(
                (p38_insert_range_best_conversion_function_Level::to_i16(&raw const (*__arg0))
                    as i32),
            );
        },
    );
    assert!(
        ((*CxxVector::element((&mut ints).bind_lvalue(), 0_usize)) == (3))
            && ((*CxxVector::element((&mut ints).bind_lvalue(), 1_usize)) == (4))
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
        temporary!(__tmp_1: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        assert!(
            ((CxxVector::size(
                ({
                    let __this = (&mut v).bind_lvalue().as_ptr();
                    CxxVector::assign_list(
                        LvalueRef::<CxxVector<i32, CxxAllocator<i32>>>::bind(__this),
                        (temporary!(
                            __tmp_0 = CxxInitializerList::new(
                                (temporary!(__tmp_1 = [4, 5,]) as *const i32),
                                2
                            )
                        ))
                        .bind_parameter_object(),
                    );
                    &mut *__this
                })
                .bind_lvalue_const()
            )) == (2_usize))
        )
    };
    assert!(
        ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (4))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (5))
    );
    {
        temporary!(__tmp_3: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_2: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            let __this = (&mut v).bind_lvalue().as_ptr();
            CxxVector::assign_list(
                LvalueRef::<CxxVector<i32, CxxAllocator<i32>>>::bind(__this),
                (temporary!(
                    __tmp_2 = CxxInitializerList::new(
                        (temporary!(__tmp_3 = [6, 7, 8, 9,]) as *const i32),
                        4
                    )
                ))
                .bind_parameter_object(),
            );
            &mut *__this
        }
    };
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (6)))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 3_usize)) == (9))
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
    let mut it: RandomAccessIterator<i32> = {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (&mut v).bind_lvalue(),
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    (temporary!(
                        __tmp_4,
                        Addition::addition(
                            (&raw mut __tmp_4),
                            (&mut (CxxVector::begin((&mut v).bind_lvalue()))).bind_lvalue_const(),
                            (&1_isize).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),
                );
                __v
            },
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                CopyConstructible::copy_constructor(
                    (&raw mut __v),
                    (temporary!(
                        __tmp_5,
                        Addition::addition(
                            (&raw mut __tmp_5),
                            (&mut (CxxVector::begin((&mut v).bind_lvalue()))).bind_lvalue_const(),
                            (&3_isize).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),
                );
                __v
            },
        )
    };
    {
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(
                    __tmp_6,
                    Addition::addition(
                        (&raw mut __tmp_6),
                        (&mut (CxxVector::begin((&mut v).bind_lvalue()))).bind_lvalue_const(),
                        (&1_isize).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            )) && ((*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()) == (4))
        )
    };
    assert!(
        ((((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (1)))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (4)))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 2_usize)) == (5))
    );
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut (CxxVector::erase_range(
                (&mut v).bind_lvalue(),
                {
                    let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                    CopyConstructible::copy_constructor(
                        (&raw mut __v),
                        (&mut (CxxVector::begin((&mut v).bind_lvalue()))).bind_lvalue_const(),
                    );
                    __v
                },
                {
                    let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                    CopyConstructible::copy_constructor(
                        (&raw mut __v),
                        (&mut (CxxVector::begin((&mut v).bind_lvalue()))).bind_lvalue_const(),
                    );
                    __v
                }
            )))
                .bind_lvalue_const(),
            (&mut (CxxVector::begin((&mut v).bind_lvalue()))).bind_lvalue_const()
        )) && ((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
    );
    {
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (&mut (CxxVector::erase_range(
                    (&mut v).bind_lvalue(),
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        CopyConstructible::copy_constructor(
                            (&raw mut __v),
                            (temporary!(
                                __tmp_7,
                                Addition::addition(
                                    (&raw mut __tmp_7),
                                    (&mut (CxxVector::begin((&mut v).bind_lvalue())))
                                        .bind_lvalue_const(),
                                    (&1_isize).bind_lvalue_const()
                                )
                            ))
                            .bind_lvalue_const(),
                        );
                        __v
                    },
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        CopyConstructible::copy_constructor(
                            (&raw mut __v),
                            (&mut (CxxVector::end((&mut v).bind_lvalue()))).bind_lvalue_const(),
                        );
                        __v
                    }
                )))
                    .bind_lvalue_const(),
                (&mut (CxxVector::end((&mut v).bind_lvalue()))).bind_lvalue_const()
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
            && ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (4)))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (5))
    );
    CxxVector::assign_list(
        (&mut v).bind_lvalue(),
        (&mut (CxxInitializerList::new((&mut ([6, 7, 8, 9]) as *const i32), 4)))
            .bind_parameter_object(),
    );
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (6)))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 3_usize)) == (9))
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
        this: *mut Self,
        other: LvalueRef<Const<p67_assign_fill_Element>>,
    ) -> *mut p67_assign_fill_Element {
        let other = (other.as_ptr() as *const p67_assign_fill_Element);
        (*this).value = (*other).value;
        return &mut (*this);
    }
}
pub unsafe fn test_5() {
    object!(v, (CxxVector<p67_assign_fill_Element>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    {
        temporary!(__tmp_8: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_8,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_8, 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_9: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_9,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_9, 2)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_10: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            3_usize,
            (temporary!(
                __tmp_10,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_10, 7)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (3_usize))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).value) == (7)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 2_usize)).value) == (7))
    );
    {
        temporary!(__tmp_11: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            1_usize,
            (temporary!(
                __tmp_11,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_11, 8)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        ((CxxVector::size((&mut v).bind_lvalue_const())) == (1_usize))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).value) == (8))
    );
    {
        temporary!(__tmp_12: p67_assign_fill_Element = ZeroInitialization::zero_init());
        CxxVector::assign_fill(
            (&mut v).bind_lvalue(),
            5_usize,
            (temporary!(
                __tmp_12,
                p67_assign_fill_Element::constructor_1(&raw mut __tmp_12, 9)
            ))
            .bind_lvalue_const(),
        )
    };
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).value) == (9)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 4_usize)).value) == (9))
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
    let first: *const i32 = &*CxxVector::front_const((&v).bind_lvalue_const());
    assert!(
        ((*first) == (4))
            && ((*CxxVector::front_const((&v).bind_lvalue_const()))
                == (*CxxVector::element_const((&v).bind_lvalue_const(), 0_usize)))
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
