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
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (3)).bind_rvalue());
    let mut v_begin: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
    let mut v_end: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
    let mut it: RandomAccessIterator<i32> = {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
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
            (temporary!(__tmp_2 = 2) as *const i32),
        ) {
            (mut __tmp_0, __tmp_1) => {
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
                    (&__tmp_0).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&(*__tmp_1)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        }
    };
    let mut v_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (&mut (CxxVector::end((&mut v).bind_lvalue()))).bind_lvalue_const(),
    );
    let mut m: Map<i32, (i32, f64)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe { Destructible::destroy(__p) });
    (*m.subscript_move(&mut (1), || 0_f64)) = 1_f64;
    (*m.subscript_move(&mut (2), || 0_f64)) = 2_f64;
    (*m.subscript_move(&mut (3), || 0_f64)) = 3_f64;
    let mut m_begin: BidirectionalIterator<(i32, f64)> = m.begin();
    let mut m_end: BidirectionalIterator<(i32, f64)> = m.end();
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut m_begin).bind_lvalue_const(),
        (&mut m_end).bind_lvalue_const(),
    );
    assert!(
        ((v_result_true) && (m_result_true))
            && (Cpp17EqualityComparable::is_equal(
                (&mut (match (
                    { CxxVector::begin((&mut v).bind_lvalue()) },
                    { CxxVector::begin((&mut v).bind_lvalue()) },
                    (&mut (2) as *const i32),
                ) {
                    (mut __tmp_3, mut __tmp_4, __tmp_5) => {
                        {
                            let mut __it = (__tmp_3).clone();
                            while NotEqualComparable::is_not_equal(
                                (&__it).bind_lvalue_const(),
                                (&__tmp_4).bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection((&__it).bind_lvalue_const())
                                    .as_ptr()
                                    .bind_lvalue_const(),
                                (&(*__tmp_5)).bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                            }
                            __it
                        }
                    }
                }))
                    .bind_lvalue_const(),
                (&mut (CxxVector::begin((&mut v).bind_lvalue()))).bind_lvalue_const()
            ))
    );
    object!(w, (CxxVector<i32>), |w| Constructor::constructor(
        (w),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4, 5,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (&mut (match (
                {
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        Addition::addition(
                            (&raw mut __v),
                            (&mut (CxxVector::begin((&mut w).bind_lvalue()))).bind_lvalue_const(),
                            (&2_isize).bind_lvalue_const(),
                        );
                        __v
                    }
                },
                { CxxVector::end((&mut w).bind_lvalue()) },
                (&mut (4) as *const i32),
            ) {
                (mut __tmp_6, mut __tmp_7, __tmp_8) => {
                    {
                        let mut __it = (__tmp_6).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_7).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*__tmp_8)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                }
            }))
                .bind_lvalue_const(),
            (temporary!(
                __tmp_9,
                Addition::addition(
                    (&raw mut __tmp_9),
                    (&mut (CxxVector::begin((&mut w).bind_lvalue()))).bind_lvalue_const(),
                    (&3_isize).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const()
        ))
    };
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut (match (
            {
                {
                    let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                    Addition::addition(
                        (&raw mut __v),
                        (&mut (CxxVector::begin((&mut w).bind_lvalue()))).bind_lvalue_const(),
                        (&2_isize).bind_lvalue_const(),
                    );
                    __v
                }
            },
            { CxxVector::end((&mut w).bind_lvalue()) },
            (&mut (1) as *const i32),
        ) {
            (mut __tmp_10, mut __tmp_11, __tmp_12) => {
                {
                    let mut __it = (__tmp_10).clone();
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_11).bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection((&__it).bind_lvalue_const())
                            .as_ptr()
                            .bind_lvalue_const(),
                        (&(*__tmp_12)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                    }
                    __it
                }
            }
        }))
            .bind_lvalue_const(),
        (&mut (CxxVector::end((&mut w).bind_lvalue()))).bind_lvalue_const()
    ));
    {
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (&mut (match (
                {
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        Addition::addition(
                            (&raw mut __v),
                            (&mut (CxxVector::begin((&mut w).bind_lvalue()))).bind_lvalue_const(),
                            (&2_isize).bind_lvalue_const(),
                        );
                        __v
                    }
                },
                {
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        Addition::addition(
                            (&raw mut __v),
                            (&mut (CxxVector::begin((&mut w).bind_lvalue()))).bind_lvalue_const(),
                            (&4_isize).bind_lvalue_const(),
                        );
                        __v
                    }
                },
                (&mut (5) as *const i32),
            ) {
                (mut __tmp_13, mut __tmp_14, __tmp_15) => {
                    {
                        let mut __it = (__tmp_13).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_14).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*__tmp_15)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                }
            }))
                .bind_lvalue_const(),
            (temporary!(
                __tmp_16,
                Addition::addition(
                    (&raw mut __tmp_16),
                    (&mut (CxxVector::begin((&mut w).bind_lvalue()))).bind_lvalue_const(),
                    (&4_isize).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const()
        ))
    };
    object!(p, (CxxVector<P>), |p| Constructor::constructor(
        (p),
        ((&mut (CxxInitializerList::new(
            (&mut ([P { x: 0 }, P { x: 1 }, P { x: 2 },]) as *const P),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_20: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (&mut (match (
                { CxxVector::begin((&mut p).bind_lvalue()) },
                { CxxVector::end((&mut p).bind_lvalue()) },
                (&mut (P { x: 1 }) as *const P),
            ) {
                (mut __tmp_17, mut __tmp_18, __tmp_19) => {
                    {
                        let mut __it = (__tmp_17).clone();
                        while NotEqualComparable::is_not_equal(
                            (&__it).bind_lvalue_const(),
                            (&__tmp_18).bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection((&__it).bind_lvalue_const())
                                .as_ptr()
                                .bind_lvalue_const(),
                            (&(*__tmp_19)).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                        }
                        __it
                    }
                }
            }))
                .bind_lvalue_const(),
            (temporary!(
                __tmp_20,
                Addition::addition(
                    (&raw mut __tmp_20),
                    (&mut (CxxVector::begin((&mut p).bind_lvalue()))).bind_lvalue_const(),
                    (&1_isize).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const()
        ))
    };
    return 0;
}
impl Cpp17EqualityComparable<P> for P {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<P>>, b: LvalueRef<Const<P>>) {
        let a = (a.as_ptr() as *const P);
        let b = (b.as_ptr() as *const P);
        __return.write(P::operator_eq(&raw const (*a), b));
    }
    unsafe fn is_equal(a: LvalueRef<Const<P>>, b: LvalueRef<Const<P>>) -> bool {
        let a = (a.as_ptr() as *const P);
        let b = (b.as_ptr() as *const P);
        {
            temporary!(__tmp_21: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_21 = P::operator_eq(&raw const (*a), b,));
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_21),
                    )
                });
                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
