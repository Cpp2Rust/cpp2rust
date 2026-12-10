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
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 1).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 2).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 3).bind_rvalue());
    let mut v_begin: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
    let mut v_end: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
    let mut it: RandomAccessIterator<i32> = {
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
            CopyConstructible::copy_constructor((&raw mut __v), (&mut v_begin).bind_lvalue_const());
            __v
        };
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
        (&mut { CxxVector::end((&mut v).bind_lvalue()) }).bind_lvalue_const(),
    );
    let mut m: Map<i32, (i32, f64)> = Map::new();
    {
        let mut __tmp_5: i32;
        (*{
            __tmp_5 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_5, || 0_f64))
        }) = 1_f64
    };
    {
        let mut __tmp_6: i32;
        (*{
            __tmp_6 = 2;
            &raw mut (*m.subscript_move(&mut __tmp_6, || 0_f64))
        }) = 2_f64
    };
    {
        let mut __tmp_7: i32;
        (*{
            __tmp_7 = 3;
            &raw mut (*m.subscript_move(&mut __tmp_7, || 0_f64))
        }) = 3_f64
    };
    let mut m_begin: BidirectionalIterator<(i32, f64)> = m.begin();
    let mut m_end: BidirectionalIterator<(i32, f64)> = m.end();
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut m_begin).bind_lvalue_const(),
        (&mut m_end).bind_lvalue_const(),
    );
    assert!(
        ((v_result_true) && (m_result_true))
            && (Cpp17EqualityComparable::is_equal(
                (&mut {
                    {
                        let mut __tmp_9 = { CxxVector::begin((&mut v).bind_lvalue()) };
                        let mut __tmp_10 = { CxxVector::begin((&mut v).bind_lvalue()) };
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
                (&mut { CxxVector::begin((&mut v).bind_lvalue()) }).bind_lvalue_const()
            ))
    );
    object!(w, (CxxVector<i32>), |w| Constructor::constructor(
        (w),
        ((&mut { CxxInitializerList::new([1, 2, 3, 4, 5,]) }).bind_parameter_object(),)
    ));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_13 = {
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        Addition::addition(
                            (&raw mut __v),
                            (&mut { CxxVector::begin((&mut w).bind_lvalue()) }).bind_lvalue_const(),
                            (&2_isize).bind_lvalue_const(),
                        );
                        __v
                    }
                };
                let mut __tmp_14 = { CxxVector::end((&mut w).bind_lvalue()) };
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
        (temporary!(RandomAccessIterator<i32>, |__this| Addition::addition(
            (__this),
            (&mut { CxxVector::begin((&mut w).bind_lvalue()) }).bind_lvalue_const(),
            (&3_isize).bind_lvalue_const()
        )))
        .bind_lvalue_const()
    ));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_17 = {
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        Addition::addition(
                            (&raw mut __v),
                            (&mut { CxxVector::begin((&mut w).bind_lvalue()) }).bind_lvalue_const(),
                            (&2_isize).bind_lvalue_const(),
                        );
                        __v
                    }
                };
                let mut __tmp_18 = { CxxVector::end((&mut w).bind_lvalue()) };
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
        (&mut { CxxVector::end((&mut w).bind_lvalue()) }).bind_lvalue_const()
    ));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_21 = {
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        Addition::addition(
                            (&raw mut __v),
                            (&mut { CxxVector::begin((&mut w).bind_lvalue()) }).bind_lvalue_const(),
                            (&2_isize).bind_lvalue_const(),
                        );
                        __v
                    }
                };
                let mut __tmp_22 = {
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        Addition::addition(
                            (&raw mut __v),
                            (&mut { CxxVector::begin((&mut w).bind_lvalue()) }).bind_lvalue_const(),
                            (&4_isize).bind_lvalue_const(),
                        );
                        __v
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
        (temporary!(RandomAccessIterator<i32>, |__this| Addition::addition(
            (__this),
            (&mut { CxxVector::begin((&mut w).bind_lvalue()) }).bind_lvalue_const(),
            (&4_isize).bind_lvalue_const()
        )))
        .bind_lvalue_const()
    ));
    object!(p, (CxxVector<P>), |p| Constructor::constructor(
        (p),
        (
            (&mut { CxxInitializerList::new([P { x: 0 }, P { x: 1 }, P { x: 2 },]) })
                .bind_parameter_object(),
        )
    ));
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_25 = { CxxVector::begin((&mut p).bind_lvalue()) };
                let mut __tmp_26 = { CxxVector::end((&mut p).bind_lvalue()) };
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
        (temporary!(RandomAccessIterator<P>, |__this| Addition::addition(
            (__this),
            (&mut { CxxVector::begin((&mut p).bind_lvalue()) }).bind_lvalue_const(),
            (&1_isize).bind_lvalue_const()
        )))
        .bind_lvalue_const()
    ));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
