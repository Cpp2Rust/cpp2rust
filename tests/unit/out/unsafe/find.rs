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
        let mut __tmp_5: i32;
        match (
            {
                {
                    let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                    CopyConstructible::copy_constructor(
                        (&raw mut __v),
                        (&mut v_end).bind_lvalue_const(),
                    );
                    __v
                }
            },
            ({
                __tmp_5 = 2;
                &mut __tmp_5
            } as *const i32),
        ) {
            (mut __tmp_3, __tmp_4) => {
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
                    (&(*__tmp_4)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        }
    };
    let mut v_result_true: bool = {
        let mut __tmp_6: RandomAccessIterator<i32>;
        NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            ({
                __tmp_6 = CxxVector::end((&mut v).bind_lvalue());
                &mut __tmp_6
            })
            .bind_lvalue_const(),
        )
    };
    let mut m: Map<i32, (i32, f64)> = Map::new();
    {
        let mut __tmp_7: i32;
        (*m.subscript_move(
            {
                __tmp_7 = 1;
                &mut __tmp_7
            },
            || 0_f64,
        )) = 1_f64
    };
    {
        let mut __tmp_8: i32;
        (*m.subscript_move(
            {
                __tmp_8 = 2;
                &mut __tmp_8
            },
            || 0_f64,
        )) = 2_f64
    };
    {
        let mut __tmp_9: i32;
        (*m.subscript_move(
            {
                __tmp_9 = 3;
                &mut __tmp_9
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
    {
        let mut __tmp_14: i32;
        let mut __tmp_10: RandomAccessIterator<i32>;
        let mut __tmp_15: RandomAccessIterator<i32>;
        assert!(
            ((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    ({
                        __tmp_10 = match (
                            { CxxVector::begin((&mut v).bind_lvalue()) },
                            { CxxVector::begin((&mut v).bind_lvalue()) },
                            ({
                                __tmp_14 = 2;
                                &mut __tmp_14
                            } as *const i32),
                        ) {
                            (mut __tmp_11, mut __tmp_12, __tmp_13) => {
                                let mut __it = (__tmp_11).clone();
                                while NotEqualComparable::is_not_equal(
                                    (&__it).bind_lvalue_const(),
                                    (&__tmp_12).bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection((&__it).bind_lvalue_const())
                                        .as_ptr()
                                        .bind_lvalue_const(),
                                    (&(*__tmp_13)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        (&raw mut __it).bind_lvalue(),
                                    );
                                }
                                __it
                            }
                        };
                        &mut __tmp_10
                    })
                    .bind_lvalue_const(),
                    ({
                        __tmp_15 = CxxVector::begin((&mut v).bind_lvalue());
                        &mut __tmp_15
                    })
                    .bind_lvalue_const()
                ))
        )
    };
    object!(w, CxxVector<i32>, |w| {
        let mut __tmp_17: [i32; 5];
        let mut __tmp_16: CxxInitializerList<i32>;
        Constructor::constructor(
            (w),
            (({
                __tmp_16 = CxxInitializerList::new(
                    ({
                        __tmp_17 = [1, 2, 3, 4, 5];
                        &mut __tmp_17
                    } as *const i32),
                    5,
                );
                &mut __tmp_16
            })
            .bind_parameter_object(),),
        )
    });
    {
        let mut __tmp_20: RandomAccessIterator<i32>;
        let mut __tmp_23: i32;
        let mut __tmp_18: RandomAccessIterator<i32>;
        let mut __tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_25: RandomAccessIterator<i32>;
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                __tmp_18 = match (
                    {
                        {
                            let mut __v: RandomAccessIterator<i32> =
                                ZeroInitialization::zero_init();
                            Addition::addition(
                                (&raw mut __v),
                                ({
                                    __tmp_20 = CxxVector::begin((&mut w).bind_lvalue());
                                    &mut __tmp_20
                                })
                                .bind_lvalue_const(),
                                (&2_isize).bind_lvalue_const(),
                            );
                            __v
                        }
                    },
                    { CxxVector::end((&mut w).bind_lvalue()) },
                    ({
                        __tmp_23 = 4;
                        &mut __tmp_23
                    } as *const i32),
                ) {
                    (mut __tmp_19, mut __tmp_21, __tmp_22) => {
                        let mut __it = (__tmp_19).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_21).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*__tmp_22)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                };
                &mut __tmp_18
            })
            .bind_lvalue_const(),
            ({
                Addition::addition(
                    (&raw mut __tmp_24),
                    ({
                        __tmp_25 = CxxVector::begin((&mut w).bind_lvalue());
                        &mut __tmp_25
                    })
                    .bind_lvalue_const(),
                    (&3_isize).bind_lvalue_const(),
                );
                &mut __tmp_24
            })
            .bind_lvalue_const()
        ))
    };
    {
        let mut __tmp_28: RandomAccessIterator<i32>;
        let mut __tmp_31: i32;
        let mut __tmp_26: RandomAccessIterator<i32>;
        let mut __tmp_32: RandomAccessIterator<i32>;
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                __tmp_26 = match (
                    {
                        {
                            let mut __v: RandomAccessIterator<i32> =
                                ZeroInitialization::zero_init();
                            Addition::addition(
                                (&raw mut __v),
                                ({
                                    __tmp_28 = CxxVector::begin((&mut w).bind_lvalue());
                                    &mut __tmp_28
                                })
                                .bind_lvalue_const(),
                                (&2_isize).bind_lvalue_const(),
                            );
                            __v
                        }
                    },
                    { CxxVector::end((&mut w).bind_lvalue()) },
                    ({
                        __tmp_31 = 1;
                        &mut __tmp_31
                    } as *const i32),
                ) {
                    (mut __tmp_27, mut __tmp_29, __tmp_30) => {
                        let mut __it = (__tmp_27).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_29).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*__tmp_30)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                };
                &mut __tmp_26
            })
            .bind_lvalue_const(),
            ({
                __tmp_32 = CxxVector::end((&mut w).bind_lvalue());
                &mut __tmp_32
            })
            .bind_lvalue_const()
        ))
    };
    {
        let mut __tmp_35: RandomAccessIterator<i32>;
        let mut __tmp_37: RandomAccessIterator<i32>;
        let mut __tmp_39: i32;
        let mut __tmp_33: RandomAccessIterator<i32>;
        let mut __tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_41: RandomAccessIterator<i32>;
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                __tmp_33 = match (
                    {
                        {
                            let mut __v: RandomAccessIterator<i32> =
                                ZeroInitialization::zero_init();
                            Addition::addition(
                                (&raw mut __v),
                                ({
                                    __tmp_35 = CxxVector::begin((&mut w).bind_lvalue());
                                    &mut __tmp_35
                                })
                                .bind_lvalue_const(),
                                (&2_isize).bind_lvalue_const(),
                            );
                            __v
                        }
                    },
                    {
                        {
                            let mut __v: RandomAccessIterator<i32> =
                                ZeroInitialization::zero_init();
                            Addition::addition(
                                (&raw mut __v),
                                ({
                                    __tmp_37 = CxxVector::begin((&mut w).bind_lvalue());
                                    &mut __tmp_37
                                })
                                .bind_lvalue_const(),
                                (&4_isize).bind_lvalue_const(),
                            );
                            __v
                        }
                    },
                    ({
                        __tmp_39 = 5;
                        &mut __tmp_39
                    } as *const i32),
                ) {
                    (mut __tmp_34, mut __tmp_36, __tmp_38) => {
                        let mut __it = (__tmp_34).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_36).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*__tmp_38)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                };
                &mut __tmp_33
            })
            .bind_lvalue_const(),
            ({
                Addition::addition(
                    (&raw mut __tmp_40),
                    ({
                        __tmp_41 = CxxVector::begin((&mut w).bind_lvalue());
                        &mut __tmp_41
                    })
                    .bind_lvalue_const(),
                    (&4_isize).bind_lvalue_const(),
                );
                &mut __tmp_40
            })
            .bind_lvalue_const()
        ))
    };
    object!(p, CxxVector<P>, |p| {
        let mut __tmp_43: [P; 3];
        let mut __tmp_42: CxxInitializerList<P>;
        Constructor::constructor(
            (p),
            (({
                __tmp_42 = CxxInitializerList::new(
                    ({
                        __tmp_43 = [P { x: 0 }, P { x: 1 }, P { x: 2 }];
                        &mut __tmp_43
                    } as *const P),
                    3,
                );
                &mut __tmp_42
            })
            .bind_parameter_object(),),
        )
    });
    {
        let mut __tmp_48: P;
        let mut __tmp_44: RandomAccessIterator<P>;
        let mut __tmp_49: RandomAccessIterator<P> = ZeroInitialization::zero_init();
        let mut __tmp_50: RandomAccessIterator<P>;
        assert!(Cpp17EqualityComparable::is_equal(
            ({
                __tmp_44 = match (
                    { CxxVector::begin((&mut p).bind_lvalue()) },
                    { CxxVector::end((&mut p).bind_lvalue()) },
                    ({
                        __tmp_48 = P { x: 1 };
                        &mut __tmp_48
                    } as *const P),
                ) {
                    (mut __tmp_45, mut __tmp_46, __tmp_47) => {
                        let mut __it = (__tmp_45).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_46).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*__tmp_47)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                };
                &mut __tmp_44
            })
            .bind_lvalue_const(),
            ({
                Addition::addition(
                    (&raw mut __tmp_49),
                    ({
                        __tmp_50 = CxxVector::begin((&mut p).bind_lvalue());
                        &mut __tmp_50
                    })
                    .bind_lvalue_const(),
                    (&1_isize).bind_lvalue_const(),
                );
                &mut __tmp_49
            })
            .bind_lvalue_const()
        ))
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
