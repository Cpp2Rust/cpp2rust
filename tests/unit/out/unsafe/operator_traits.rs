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
pub struct Lt {
    pub v: i32,
}
impl Lt {
    pub unsafe fn operator_lt(this: *const Self, o: *const Lt) -> bool {
        return (((*this).v) < ((*o).v));
    }
}
operators!(
    Lt,
    is_less = |__lhs, __rhs| { Lt::operator_lt(&raw const (*__lhs), __rhs,) },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Eq {
    pub v: i32,
}
impl Eq {
    pub unsafe fn operator_eq(this: *const Self, o: *const Eq) -> bool {
        return (((*this).v) == ((*o).v));
    }
}
operators!(
    Eq,
    is_equal = |__lhs, __rhs| { Eq::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal = |__lhs, __rhs| { !(Eq::operator_eq(&raw const (*__lhs), __rhs,)) },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Cmp {
    pub v: i32,
}
impl Cmp {
    pub unsafe fn operator_cmp(this: *const Self, o: *const Cmp) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).v), &((*o).v)));
    }
    pub unsafe fn operator_eq(this: *const Self, o: *const Cmp) -> bool {
        return (((*this).v) == ((*o).v));
    }
}
operators!(
    Cmp,
    is_equal = |__lhs, __rhs| { Cmp::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal = |__lhs, __rhs| { !(Cmp::operator_eq(&raw const (*__lhs), __rhs,)) },
    is_less = |__lhs, __rhs| { libcc2rs::is_lt(Cmp::operator_cmp(&raw const (*__lhs), __rhs,)) },
    is_greater = |__lhs, __rhs| { libcc2rs::is_gt(Cmp::operator_cmp(&raw const (*__lhs), __rhs,)) },
    is_less_equal =
        |__lhs, __rhs| { libcc2rs::is_lteq(Cmp::operator_cmp(&raw const (*__lhs), __rhs,)) },
    is_greater_equal =
        |__lhs, __rhs| { libcc2rs::is_gteq(Cmp::operator_cmp(&raw const (*__lhs), __rhs,)) },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        Cmp::operator_cmp(&raw const (*__lhs), __rhs)
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Free {
    pub v: i32,
}
operators!(
    Free,
    is_equal = |__lhs, __rhs| {
        ({
            let _a: *const Free = __lhs;
            operator_eq_0(_a, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _a: *const Free = __lhs;
            operator_eq_0(_a, __rhs)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _a: *const Free = __lhs;
            operator_lt_1(_a, __rhs)
        })
    },
);
pub unsafe fn operator_lt_1(a: *const Free, b: *const Free) -> bool {
    return (((*a).v) < ((*b).v));
}
pub unsafe fn operator_eq_0(a: *const Free, b: *const Free) -> bool {
    return (((*a).v) == ((*b).v));
}
pub unsafe fn operator_eq_2(a: *const Wrapped_int_, b: *const Wrapped_int_) -> bool {
    return (((*a).v) == ((*b).v));
}
pub unsafe fn operator_lt_3(a: *const Wrapped_int_, b: *const Wrapped_int_) -> bool {
    return (((*a).v) < ((*b).v));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Wrapped_int_ {
    pub v: i32,
}
operators!(
    Wrapped_int_,
    is_equal = |__lhs, __rhs| {
        ({
            let _a: *const Wrapped_int_ = __lhs;
            operator_eq_2(_a, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _a: *const Wrapped_int_ = __lhs;
            operator_eq_2(_a, __rhs)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _a: *const Wrapped_int_ = __lhs;
            operator_lt_3(_a, __rhs)
        })
    },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut w: Wrapped_int_ = Wrapped_int_ { v: 2 };
    assert!(((w.v) == (2)));
    object!(lts, CxxVector<Lt>, |lts| {
        let mut __tmp_0: CxxInitializerList<Lt>;
        Constructor::constructor(
            (lts),
            (({
                __tmp_0 = CxxInitializerList::new([Lt { v: 3 }, Lt { v: 1 }, Lt { v: 2 }]);
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    {
        let mut __tmp_1: RandomAccessIterator<Lt> = ZeroInitialization::zero_init();
        let mut __tmp_2: RandomAccessIterator<Lt> = ZeroInitialization::zero_init();
        {
            let __first = ({
                (&raw mut __tmp_1).write(CxxVector::begin((&mut lts).bind_lvalue()));
                &mut __tmp_1
            })
            .bind_parameter_object()
            .as_ptr();
            let __last = ({
                (&raw mut __tmp_2).write(CxxVector::end((&mut lts).bind_lvalue()));
                &mut __tmp_2
            })
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Lt {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Lt;
                let __b = __at(__y) as *const Lt;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!(
        ((((*CxxVector::element((&mut lts).bind_lvalue(), 0_usize)).v) == (1))
            && (((*CxxVector::element((&mut lts).bind_lvalue(), 1_usize)).v) == (2)))
            && (((*CxxVector::element((&mut lts).bind_lvalue(), 2_usize)).v) == (3))
    );
    object!(eqs, CxxVector<Eq>, |eqs| {
        let mut __tmp_3: CxxInitializerList<Eq>;
        Constructor::constructor(
            (eqs),
            (({
                __tmp_3 = CxxInitializerList::new([Eq { v: 1 }, Eq { v: 2 }, Eq { v: 3 }]);
                &mut __tmp_3
            })
            .bind_parameter_object(),),
        )
    });
    let mut two: Eq = Eq { v: 2 };
    let mut nine: Eq = Eq { v: 9 };
    {
        let mut __tmp_5: RandomAccessIterator<Eq> = ZeroInitialization::zero_init();
        let mut __tmp_6: RandomAccessIterator<Eq> = ZeroInitialization::zero_init();
        let mut __tmp_4: RandomAccessIterator<Eq> = ZeroInitialization::zero_init();
        assert!(
            (((*Indirection::indirection(
                ({
                    {
                        let __it = ({
                            (&raw mut __tmp_5).write(CxxVector::begin((&mut eqs).bind_lvalue()));
                            &mut __tmp_5
                        })
                        .bind_parameter_object()
                        .as_ptr();
                        let __last = ({
                            (&raw mut __tmp_6).write(CxxVector::end((&mut eqs).bind_lvalue()));
                            &mut __tmp_6
                        })
                        .bind_parameter_object()
                        .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&two).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        MoveConstructible::move_constructor((&raw mut __tmp_4), __it.bind_rvalue());
                    };
                    &mut __tmp_4
                })
                .bind_lvalue_const()
            )
            .as_ptr())
            .v) == (2))
        )
    };
    {
        let mut __tmp_8: RandomAccessIterator<Eq> = ZeroInitialization::zero_init();
        let mut __tmp_9: RandomAccessIterator<Eq> = ZeroInitialization::zero_init();
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(RandomAccessIterator<Eq>, |__this| {
                let __it = ({
                    (&raw mut __tmp_8).write(CxxVector::begin((&mut eqs).bind_lvalue()));
                    &mut __tmp_8
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    (&raw mut __tmp_9).write(CxxVector::end((&mut eqs).bind_lvalue()));
                    &mut __tmp_9
                })
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&nine).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                MoveConstructible::move_constructor((__this), __it.bind_rvalue());
            }))
            .bind_lvalue_const(),
            (temporary!(RandomAccessIterator<Eq>, |__this| (__this)
                .write(CxxVector::end((&mut eqs).bind_lvalue()))))
            .bind_lvalue_const()
        ))
    };
    object!(cmps, CxxVector<Cmp>, |cmps| {
        let mut __tmp_11: CxxInitializerList<Cmp>;
        Constructor::constructor(
            (cmps),
            (({
                __tmp_11 = CxxInitializerList::new([Cmp { v: 3 }, Cmp { v: 1 }, Cmp { v: 2 }]);
                &mut __tmp_11
            })
            .bind_parameter_object(),),
        )
    });
    {
        let mut __tmp_12: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init();
        let mut __tmp_13: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init();
        {
            let __first = ({
                (&raw mut __tmp_12).write(CxxVector::begin((&mut cmps).bind_lvalue()));
                &mut __tmp_12
            })
            .bind_parameter_object()
            .as_ptr();
            let __last = ({
                (&raw mut __tmp_13).write(CxxVector::end((&mut cmps).bind_lvalue()));
                &mut __tmp_13
            })
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Cmp {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Cmp;
                let __b = __at(__y) as *const Cmp;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!(
        (((*CxxVector::element((&mut cmps).bind_lvalue(), 0_usize)).v) == (1))
            && (((*CxxVector::element((&mut cmps).bind_lvalue(), 2_usize)).v) == (3))
    );
    let mut three: Cmp = Cmp { v: 3 };
    {
        let mut __tmp_15: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init();
        let mut __tmp_16: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init();
        let mut __tmp_14: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init();
        assert!(
            (((*Indirection::indirection(
                ({
                    {
                        let __it = ({
                            (&raw mut __tmp_15).write(CxxVector::begin((&mut cmps).bind_lvalue()));
                            &mut __tmp_15
                        })
                        .bind_parameter_object()
                        .as_ptr();
                        let __last = ({
                            (&raw mut __tmp_16).write(CxxVector::end((&mut cmps).bind_lvalue()));
                            &mut __tmp_16
                        })
                        .bind_parameter_object()
                        .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&three).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (&raw mut __tmp_14),
                            __it.bind_rvalue(),
                        );
                    };
                    &mut __tmp_14
                })
                .bind_lvalue_const()
            )
            .as_ptr())
            .v) == (3))
        )
    };
    object!(frees, CxxVector<Free>, |frees| {
        let mut __tmp_17: CxxInitializerList<Free>;
        Constructor::constructor(
            (frees),
            (({
                __tmp_17 = CxxInitializerList::new([Free { v: 2 }, Free { v: 1 }]);
                &mut __tmp_17
            })
            .bind_parameter_object(),),
        )
    });
    {
        let mut __tmp_18: RandomAccessIterator<Free> = ZeroInitialization::zero_init();
        let mut __tmp_19: RandomAccessIterator<Free> = ZeroInitialization::zero_init();
        {
            let __first = ({
                (&raw mut __tmp_18).write(CxxVector::begin((&mut frees).bind_lvalue()));
                &mut __tmp_18
            })
            .bind_parameter_object()
            .as_ptr();
            let __last = ({
                (&raw mut __tmp_19).write(CxxVector::end((&mut frees).bind_lvalue()));
                &mut __tmp_19
            })
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Free {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Free;
                let __b = __at(__y) as *const Free;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    assert!((((*CxxVector::element((&mut frees).bind_lvalue(), 0_usize)).v) == (1)));
    let mut ftwo: Free = Free { v: 2 };
    {
        let mut __tmp_21: RandomAccessIterator<Free> = ZeroInitialization::zero_init();
        let mut __tmp_22: RandomAccessIterator<Free> = ZeroInitialization::zero_init();
        let mut __tmp_20: RandomAccessIterator<Free> = ZeroInitialization::zero_init();
        assert!(
            (((*Indirection::indirection(
                ({
                    {
                        let __it = ({
                            (&raw mut __tmp_21).write(CxxVector::begin((&mut frees).bind_lvalue()));
                            &mut __tmp_21
                        })
                        .bind_parameter_object()
                        .as_ptr();
                        let __last = ({
                            (&raw mut __tmp_22).write(CxxVector::end((&mut frees).bind_lvalue()));
                            &mut __tmp_22
                        })
                        .bind_parameter_object()
                        .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&ftwo).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        MoveConstructible::move_constructor(
                            (&raw mut __tmp_20),
                            __it.bind_rvalue(),
                        );
                    };
                    &mut __tmp_20
                })
                .bind_lvalue_const()
            )
            .as_ptr())
            .v) == (2))
        )
    };
    let mut m: Map<Lt, (Lt, i32)> = Map::new();
    {
        let mut __tmp_23: Lt;
        (*{
            __tmp_23 = Lt { v: 2 };
            &raw mut (*m.subscript_move((&mut __tmp_23), || 0_i32))
        }) = 20
    };
    {
        let mut __tmp_24: Lt;
        (*{
            __tmp_24 = Lt { v: 1 };
            &raw mut (*m.subscript_move((&mut __tmp_24), || 0_i32))
        }) = 10
    };
    {
        let mut __tmp_25: BidirectionalIterator<(Lt, i32)> = ZeroInitialization::zero_init();
        assert!(
            (((*Indirection::indirection(
                ({
                    (&raw mut __tmp_25).write(m.begin());
                    &mut __tmp_25
                })
                .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (10))
        )
    };
    {
        let mut __tmp_26: Lt;
        assert!(
            ((*{
                __tmp_26 = Lt { v: 2 };
                &raw mut (*m.subscript_move((&mut __tmp_26), || 0_i32))
            }) == (20))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
