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
pub struct P {
    pub x: i32,
}
impl P {
    pub unsafe fn operator_eq(this: *const Self, o: *const P) -> bool {
        return (((*this).x) == ((*o).x));
    }
}
operators!(
    P,
    is_equal = |__lhs, __rhs| { P::operator_eq(&raw const (*__lhs), __rhs,) },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    {
        let mut __tmp_0: i32;
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                __tmp_0 = 1;
                &mut __tmp_0
            })
            .bind_rvalue(),
        )
    };
    {
        let mut __tmp_1: i32;
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                __tmp_1 = 2;
                &mut __tmp_1
            })
            .bind_rvalue(),
        )
    };
    {
        let mut __tmp_2: i32;
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                __tmp_2 = 3;
                &mut __tmp_2
            })
            .bind_rvalue(),
        )
    };
    let mut v_begin: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
    let mut v_end: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
    let mut it: RandomAccessIterator<i32> = {
        let mut __tmp_4: i32;
        {
            __tmp_4 = 2;
            {
                let mut __tmp_3 = {
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        CopyConstructible::copy_constructor(
                            (&raw mut __v),
                            (&mut v_end).bind_lvalue_const(),
                        );
                        __v
                    }
                };
                let mut __it = {
                    let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                    CopyConstructible::copy_constructor(
                        (&raw mut __v),
                        (&mut v_begin).bind_lvalue_const(),
                    );
                    __v
                };
                while NotEqualComparable::is_not_equal(
                    (&__it).bind_lvalue_const(),
                    (&__tmp_3).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&(*&mut __tmp_4)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        }
    };
    let mut v_result_true: bool = {
        let mut __tmp_5: RandomAccessIterator<i32>;
        NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            ({
                __tmp_5 = CxxVector::end((&mut v).bind_lvalue());
                &mut __tmp_5
            })
            .bind_lvalue_const(),
        )
    };
    let mut m: Map<i32, (i32, f64)> = Map::new();
    {
        let mut __tmp_6: i32;
        (*m.subscript_move(
            {
                __tmp_6 = 1;
                &mut __tmp_6
            },
            || 0_f64,
        )) = 1_f64
    };
    {
        let mut __tmp_7: i32;
        (*m.subscript_move(
            {
                __tmp_7 = 2;
                &mut __tmp_7
            },
            || 0_f64,
        )) = 2_f64
    };
    {
        let mut __tmp_8: i32;
        (*m.subscript_move(
            {
                __tmp_8 = 3;
                &mut __tmp_8
            },
            || 0_f64,
        )) = 3_f64
    };
    let mut m_begin: BidirectionalIterator<(i32, f64)> = m.begin();
    let mut m_end: BidirectionalIterator<(i32, f64)> = m.end();
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut m_begin).bind_lvalue_const(),
        (&mut m_end).bind_lvalue_const(),
    );
    assert!(
        ((v_result_true) && (m_result_true))
            && ({
                let mut __tmp_12: i32;
                let mut __tmp_9: RandomAccessIterator<i32>;
                let mut __tmp_13: RandomAccessIterator<i32>;
                Cpp17EqualityComparable::is_equal(
                    ({
                        __tmp_9 = {
                            __tmp_12 = 2;
                            {
                                let mut __tmp_10 = { CxxVector::begin((&mut v).bind_lvalue()) };
                                let mut __tmp_11 = { CxxVector::begin((&mut v).bind_lvalue()) };
                                let mut __it = (__tmp_10).clone();
                                while NotEqualComparable::is_not_equal(
                                    (&__it).bind_lvalue_const(),
                                    (&__tmp_11).bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection((&__it).bind_lvalue_const())
                                        .as_ptr()
                                        .bind_lvalue_const(),
                                    (&(*&mut __tmp_12)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __it).bind_lvalue(),
                                    );
                                }
                                __it
                            }
                        };
                        &mut __tmp_9
                    })
                    .bind_lvalue_const(),
                    ({
                        __tmp_13 = CxxVector::begin((&mut v).bind_lvalue());
                        &mut __tmp_13
                    })
                    .bind_lvalue_const(),
                )
            })
    );
    object!(w, CxxVector<i32>, |w| {
        let mut __tmp_14: CxxInitializerList<i32>;
        Constructor::constructor(
            (w),
            (({
                __tmp_14 = CxxInitializerList::new([1, 2, 3, 4, 5]);
                &mut __tmp_14
            })
            .bind_parameter_object(),),
        )
    });
    {
        let mut __tmp_17: RandomAccessIterator<i32>;
        let mut __tmp_19: i32;
        let mut __tmp_15: RandomAccessIterator<i32>;
        let mut __tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_21: RandomAccessIterator<i32>;
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                __tmp_15 = {
                    __tmp_19 = 4;
                    {
                        let mut __tmp_16 = {
                            {
                                let mut __v: RandomAccessIterator<i32> =
                                    ZeroInitialization::zero_init();
                                Addition::addition(
                                    (&raw mut __v),
                                    ({
                                        __tmp_17 = CxxVector::begin((&mut w).bind_lvalue());
                                        &mut __tmp_17
                                    })
                                    .bind_lvalue_const(),
                                    (&2_isize).bind_lvalue_const(),
                                );
                                __v
                            }
                        };
                        let mut __tmp_18 = { CxxVector::end((&mut w).bind_lvalue()) };
                        let mut __it = (__tmp_16).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_18).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*&mut __tmp_19)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                };
                &mut __tmp_15
            })
            .bind_lvalue_const(),
            ({
                Addition::addition(
                    (&raw mut __tmp_20),
                    ({
                        __tmp_21 = CxxVector::begin((&mut w).bind_lvalue());
                        &mut __tmp_21
                    })
                    .bind_lvalue_const(),
                    (&3_isize).bind_lvalue_const(),
                );
                &mut __tmp_20
            })
            .bind_lvalue_const()
        ))
    };
    {
        let mut __tmp_24: RandomAccessIterator<i32>;
        let mut __tmp_26: i32;
        let mut __tmp_22: RandomAccessIterator<i32>;
        let mut __tmp_27: RandomAccessIterator<i32>;
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                __tmp_22 = {
                    __tmp_26 = 1;
                    {
                        let mut __tmp_23 = {
                            {
                                let mut __v: RandomAccessIterator<i32> =
                                    ZeroInitialization::zero_init();
                                Addition::addition(
                                    (&raw mut __v),
                                    ({
                                        __tmp_24 = CxxVector::begin((&mut w).bind_lvalue());
                                        &mut __tmp_24
                                    })
                                    .bind_lvalue_const(),
                                    (&2_isize).bind_lvalue_const(),
                                );
                                __v
                            }
                        };
                        let mut __tmp_25 = { CxxVector::end((&mut w).bind_lvalue()) };
                        let mut __it = (__tmp_23).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_25).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*&mut __tmp_26)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                };
                &mut __tmp_22
            })
            .bind_lvalue_const(),
            ({
                __tmp_27 = CxxVector::end((&mut w).bind_lvalue());
                &mut __tmp_27
            })
            .bind_lvalue_const()
        ))
    };
    {
        let mut __tmp_30: RandomAccessIterator<i32>;
        let mut __tmp_32: RandomAccessIterator<i32>;
        let mut __tmp_33: i32;
        let mut __tmp_28: RandomAccessIterator<i32>;
        let mut __tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_35: RandomAccessIterator<i32>;
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                __tmp_28 = {
                    __tmp_33 = 5;
                    {
                        let mut __tmp_29 = {
                            {
                                let mut __v: RandomAccessIterator<i32> =
                                    ZeroInitialization::zero_init();
                                Addition::addition(
                                    (&raw mut __v),
                                    ({
                                        __tmp_30 = CxxVector::begin((&mut w).bind_lvalue());
                                        &mut __tmp_30
                                    })
                                    .bind_lvalue_const(),
                                    (&2_isize).bind_lvalue_const(),
                                );
                                __v
                            }
                        };
                        let mut __tmp_31 = {
                            {
                                let mut __v: RandomAccessIterator<i32> =
                                    ZeroInitialization::zero_init();
                                Addition::addition(
                                    (&raw mut __v),
                                    ({
                                        __tmp_32 = CxxVector::begin((&mut w).bind_lvalue());
                                        &mut __tmp_32
                                    })
                                    .bind_lvalue_const(),
                                    (&4_isize).bind_lvalue_const(),
                                );
                                __v
                            }
                        };
                        let mut __it = (__tmp_29).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_31).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*&mut __tmp_33)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                };
                &mut __tmp_28
            })
            .bind_lvalue_const(),
            ({
                Addition::addition(
                    (&raw mut __tmp_34),
                    ({
                        __tmp_35 = CxxVector::begin((&mut w).bind_lvalue());
                        &mut __tmp_35
                    })
                    .bind_lvalue_const(),
                    (&4_isize).bind_lvalue_const(),
                );
                &mut __tmp_34
            })
            .bind_lvalue_const()
        ))
    };
    object!(p, CxxVector<P>, |p| {
        let mut __tmp_36: CxxInitializerList<P>;
        Constructor::constructor(
            (p),
            (({
                __tmp_36 = CxxInitializerList::new([P { x: 0 }, P { x: 1 }, P { x: 2 }]);
                &mut __tmp_36
            })
            .bind_parameter_object(),),
        )
    });
    {
        let mut __tmp_40: P;
        let mut __tmp_37: RandomAccessIterator<P>;
        let mut __tmp_41: RandomAccessIterator<P> = ZeroInitialization::zero_init();
        let mut __tmp_42: RandomAccessIterator<P>;
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                __tmp_37 = {
                    __tmp_40 = P { x: 1 };
                    {
                        let mut __tmp_38 = { CxxVector::begin((&mut p).bind_lvalue()) };
                        let mut __tmp_39 = { CxxVector::end((&mut p).bind_lvalue()) };
                        let mut __it = (__tmp_38).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_39).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*&mut __tmp_40)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                };
                &mut __tmp_37
            })
            .bind_lvalue_const(),
            ({
                Addition::addition(
                    (&raw mut __tmp_41),
                    ({
                        __tmp_42 = CxxVector::begin((&mut p).bind_lvalue());
                        &mut __tmp_42
                    })
                    .bind_lvalue_const(),
                    (&1_isize).bind_lvalue_const(),
                );
                &mut __tmp_41
            })
            .bind_lvalue_const()
        ))
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
