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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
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
    let mut v: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 1).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 2).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 3).bind_rvalue());
    let mut v_begin: UnsafeRandomAccessIterator<i32> =
        UnsafeCxxVector::begin((&mut v).bind_lvalue());
    let mut v_end: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::end((&mut v).bind_lvalue());
    let mut it: UnsafeRandomAccessIterator<i32> = {
        let mut __tmp_3 = { (v_end).clone() };
        let mut __it = (v_begin).clone();
        while NotEqualComparable::is_not_equal(
            (&__it).bind_lvalue_const(),
            (&__tmp_3).bind_lvalue_const(),
        ) && !Cpp17EqualityComparable::is_equal(
            Indirection::indirection((&__it).bind_lvalue_const())
                .as_ptr()
                .bind_lvalue_const(),
            (&2).bind_lvalue_const(),
        ) {
            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
        }
        __it
    };
    let mut v_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (&mut { UnsafeCxxVector::end((&mut v).bind_lvalue()) }).bind_lvalue_const(),
    );
    let mut m: UnsafeMap<i32, (i32, f64)> = UnsafeMap::new();
    {
        let mut __tmp_5: i32;
        (*{
            __tmp_5 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_5, |__k| cpp_move!(__k), || 0_f64))
        }) = 1_f64
    };
    {
        let mut __tmp_6: i32;
        (*{
            __tmp_6 = 2;
            &raw mut (*m.subscript_move(&mut __tmp_6, |__k| cpp_move!(__k), || 0_f64))
        }) = 2_f64
    };
    {
        let mut __tmp_7: i32;
        (*{
            __tmp_7 = 3;
            &raw mut (*m.subscript_move(&mut __tmp_7, |__k| cpp_move!(__k), || 0_f64))
        }) = 3_f64
    };
    let mut m_begin: UnsafeBidirectionalIterator<(i32, f64)> = m.begin();
    let mut m_end: UnsafeBidirectionalIterator<(i32, f64)> = m.end();
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut m_begin).bind_lvalue_const(),
        (&mut m_end).bind_lvalue_const(),
    );
    assert!(
        ((v_result_true) && (m_result_true))
            && (Cpp17EqualityComparable::is_equal(
                (&mut {
                    {
                        let mut __tmp_9 = { UnsafeCxxVector::begin((&mut v).bind_lvalue()) };
                        let mut __tmp_10 = { UnsafeCxxVector::begin((&mut v).bind_lvalue()) };
                        let mut __it = (__tmp_9).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_10).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&2).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                })
                    .bind_lvalue_const(),
                (&mut { UnsafeCxxVector::begin((&mut v).bind_lvalue()) }).bind_lvalue_const()
            ))
    );
    let mut w: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut { UnsafeCxxInitializerList::new([1, 2, 3, 4, 5]) }).bind_parameter_object(),),
        );
        __v
    };
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_13 = {
                    {
                        object!(__r, UnsafeRandomAccessIterator<i32>, |__this| {
                            Addition::addition(
                                __this,
                                (&mut { UnsafeCxxVector::begin((&mut w).bind_lvalue()) })
                                    .bind_lvalue_const(),
                                (&2_isize).bind_lvalue_const(),
                            )
                        });
                        move_constructed(&raw mut __r)
                    }
                };
                let mut __tmp_14 = { UnsafeCxxVector::end((&mut w).bind_lvalue()) };
                let mut __it = (__tmp_13).clone();
                while NotEqualComparable::is_not_equal(
                    (&__it).bind_lvalue_const(),
                    (&__tmp_14).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&4).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        })
            .bind_lvalue_const(),
        (&mut {
            {
                object!(__r, UnsafeRandomAccessIterator<i32>, |__this| {
                    Addition::addition(
                        __this,
                        (&mut { UnsafeCxxVector::begin((&mut w).bind_lvalue()) })
                            .bind_lvalue_const(),
                        (&3_isize).bind_lvalue_const(),
                    )
                });
                move_constructed(&raw mut __r)
            }
        })
            .bind_lvalue_const()
    ));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_17 = {
                    {
                        object!(__r, UnsafeRandomAccessIterator<i32>, |__this| {
                            Addition::addition(
                                __this,
                                (&mut { UnsafeCxxVector::begin((&mut w).bind_lvalue()) })
                                    .bind_lvalue_const(),
                                (&2_isize).bind_lvalue_const(),
                            )
                        });
                        move_constructed(&raw mut __r)
                    }
                };
                let mut __tmp_18 = { UnsafeCxxVector::end((&mut w).bind_lvalue()) };
                let mut __it = (__tmp_17).clone();
                while NotEqualComparable::is_not_equal(
                    (&__it).bind_lvalue_const(),
                    (&__tmp_18).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&1).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        })
            .bind_lvalue_const(),
        (&mut { UnsafeCxxVector::end((&mut w).bind_lvalue()) }).bind_lvalue_const()
    ));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_21 = {
                    {
                        object!(__r, UnsafeRandomAccessIterator<i32>, |__this| {
                            Addition::addition(
                                __this,
                                (&mut { UnsafeCxxVector::begin((&mut w).bind_lvalue()) })
                                    .bind_lvalue_const(),
                                (&2_isize).bind_lvalue_const(),
                            )
                        });
                        move_constructed(&raw mut __r)
                    }
                };
                let mut __tmp_22 = {
                    {
                        object!(__r, UnsafeRandomAccessIterator<i32>, |__this| {
                            Addition::addition(
                                __this,
                                (&mut { UnsafeCxxVector::begin((&mut w).bind_lvalue()) })
                                    .bind_lvalue_const(),
                                (&4_isize).bind_lvalue_const(),
                            )
                        });
                        move_constructed(&raw mut __r)
                    }
                };
                let mut __it = (__tmp_21).clone();
                while NotEqualComparable::is_not_equal(
                    (&__it).bind_lvalue_const(),
                    (&__tmp_22).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&5).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        })
            .bind_lvalue_const(),
        (&mut {
            {
                object!(__r, UnsafeRandomAccessIterator<i32>, |__this| {
                    Addition::addition(
                        __this,
                        (&mut { UnsafeCxxVector::begin((&mut w).bind_lvalue()) })
                            .bind_lvalue_const(),
                        (&4_isize).bind_lvalue_const(),
                    )
                });
                move_constructed(&raw mut __r)
            }
        })
            .bind_lvalue_const()
    ));
    let mut p: UnsafeCxxVector<P> = {
        let mut __v: UnsafeCxxVector<P, UnsafeCxxStdAllocator<P>> = ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (
                (&mut { UnsafeCxxInitializerList::new([P { x: 0 }, P { x: 1 }, P { x: 2 }]) })
                    .bind_parameter_object(),
            ),
        );
        __v
    };
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_25 = { UnsafeCxxVector::begin((&mut p).bind_lvalue()) };
                let mut __tmp_26 = { UnsafeCxxVector::end((&mut p).bind_lvalue()) };
                let mut __it = (__tmp_25).clone();
                while NotEqualComparable::is_not_equal(
                    (&__it).bind_lvalue_const(),
                    (&__tmp_26).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&(P { x: 1 })).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        })
            .bind_lvalue_const(),
        (&mut {
            {
                object!(__r, UnsafeRandomAccessIterator<P>, |__this| {
                    Addition::addition(
                        __this,
                        (&mut { UnsafeCxxVector::begin((&mut p).bind_lvalue()) })
                            .bind_lvalue_const(),
                        (&1_isize).bind_lvalue_const(),
                    )
                });
                move_constructed(&raw mut __r)
            }
        })
            .bind_lvalue_const()
    ));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
