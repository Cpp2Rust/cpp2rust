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
    object!(v_begin, (RandomAccessIterator<i32>), |v_begin| (v_begin)
        .write(CxxVector::begin((&mut v).bind_lvalue())));
    object!(v_end, (RandomAccessIterator<i32>), |v_end| (v_end)
        .write(CxxVector::end((&mut v).bind_lvalue())));
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_1 = 2) as *const i32),) {
            (__tmp_0,) => {
                let __it = (&mut v_begin).bind_parameter_object().as_ptr();
                let __last = (&mut v_end).bind_parameter_object().as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&(*__tmp_0)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                MoveConstructible::move_constructor((it), __it.bind_rvalue());
            }
        }
    });
    let mut v_result_true: bool = {
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_lvalue_const(),
        )
    };
    let mut m: Map<i32, (i32, f64)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe { Destructible::destroy(__p) });
    (*m.subscript_move(&mut (1), || 0_f64)) = 1_f64;
    (*m.subscript_move(&mut (2), || 0_f64)) = 2_f64;
    (*m.subscript_move(&mut (3), || 0_f64)) = 3_f64;
    object!(m_begin, (BidirectionalIterator<(i32, f64)>), |m_begin| {
        (m_begin).write(m.begin())
    });
    object!(m_end, (BidirectionalIterator<(i32, f64)>), |m_end| (m_end)
        .write(m.end()));
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut m_begin).bind_lvalue_const(),
        (&mut m_end).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            ((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_3,
                        match ((&mut (2) as *const i32),) {
                            (__tmp_4,) => {
                                {
                                    let __it = (temporary!(
                                        __tmp_5,
                                        (&raw mut __tmp_5)
                                            .write(CxxVector::begin((&mut v).bind_lvalue()))
                                    ))
                                    .bind_parameter_object()
                                    .as_ptr();
                                    let __last = (temporary!(
                                        __tmp_6,
                                        (&raw mut __tmp_6)
                                            .write(CxxVector::begin((&mut v).bind_lvalue()))
                                    ))
                                    .bind_parameter_object()
                                    .as_ptr();
                                    while NotEqualComparable::is_not_equal(
                                        __it.bind_lvalue_const(),
                                        __last.bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(__it.bind_lvalue_const())
                                            .as_ptr()
                                            .bind_lvalue_const(),
                                        (&(*__tmp_4)).bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                    }
                                    MoveConstructible::move_constructor(
                                        (&raw mut __tmp_3),
                                        __it.bind_rvalue(),
                                    );
                                }
                            }
                        }
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_7,
                        (&raw mut __tmp_7).write(CxxVector::begin((&mut v).bind_lvalue()))
                    ))
                    .bind_lvalue_const()
                ))
        )
    };
    object!(w, (CxxVector<i32>), |w| Constructor::constructor(
        (w),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4, 5,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_8,
                match ((&mut (4) as *const i32),) {
                    (__tmp_9,) => {
                        {
                            let __it = (temporary!(
                                __tmp_10,
                                Addition::addition(
                                    (&raw mut __tmp_10),
                                    (temporary!(
                                        __tmp_11,
                                        (&raw mut __tmp_11)
                                            .write(CxxVector::begin((&mut w).bind_lvalue()))
                                    ))
                                    .bind_lvalue_const(),
                                    (&2_isize).bind_lvalue_const()
                                )
                            ))
                            .bind_parameter_object()
                            .as_ptr();
                            let __last = (temporary!(
                                __tmp_12,
                                (&raw mut __tmp_12).write(CxxVector::end((&mut w).bind_lvalue()))
                            ))
                            .bind_parameter_object()
                            .as_ptr();
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.bind_lvalue_const())
                                    .as_ptr()
                                    .bind_lvalue_const(),
                                (&(*__tmp_9)).bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (&raw mut __tmp_8),
                                __it.bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            (temporary!(
                __tmp_13,
                Addition::addition(
                    (&raw mut __tmp_13),
                    (temporary!(
                        __tmp_14,
                        (&raw mut __tmp_14).write(CxxVector::begin((&mut w).bind_lvalue()))
                    ))
                    .bind_lvalue_const(),
                    (&3_isize).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_15,
                match ((&mut (1) as *const i32),) {
                    (__tmp_16,) => {
                        {
                            let __it = (temporary!(
                                __tmp_17,
                                Addition::addition(
                                    (&raw mut __tmp_17),
                                    (temporary!(
                                        __tmp_18,
                                        (&raw mut __tmp_18)
                                            .write(CxxVector::begin((&mut w).bind_lvalue()))
                                    ))
                                    .bind_lvalue_const(),
                                    (&2_isize).bind_lvalue_const()
                                )
                            ))
                            .bind_parameter_object()
                            .as_ptr();
                            let __last = (temporary!(
                                __tmp_19,
                                (&raw mut __tmp_19).write(CxxVector::end((&mut w).bind_lvalue()))
                            ))
                            .bind_parameter_object()
                            .as_ptr();
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.bind_lvalue_const())
                                    .as_ptr()
                                    .bind_lvalue_const(),
                                (&(*__tmp_16)).bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (&raw mut __tmp_15),
                                __it.bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            (temporary!(
                __tmp_20,
                (&raw mut __tmp_20).write(CxxVector::end((&mut w).bind_lvalue()))
            ))
            .bind_lvalue_const()
        ))
    };
    {
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_21,
                match ((&mut (5) as *const i32),) {
                    (__tmp_22,) => {
                        {
                            let __it = (temporary!(
                                __tmp_23,
                                Addition::addition(
                                    (&raw mut __tmp_23),
                                    (temporary!(
                                        __tmp_24,
                                        (&raw mut __tmp_24)
                                            .write(CxxVector::begin((&mut w).bind_lvalue()))
                                    ))
                                    .bind_lvalue_const(),
                                    (&2_isize).bind_lvalue_const()
                                )
                            ))
                            .bind_parameter_object()
                            .as_ptr();
                            let __last = (temporary!(
                                __tmp_25,
                                Addition::addition(
                                    (&raw mut __tmp_25),
                                    (temporary!(
                                        __tmp_26,
                                        (&raw mut __tmp_26)
                                            .write(CxxVector::begin((&mut w).bind_lvalue()))
                                    ))
                                    .bind_lvalue_const(),
                                    (&4_isize).bind_lvalue_const()
                                )
                            ))
                            .bind_parameter_object()
                            .as_ptr();
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.bind_lvalue_const())
                                    .as_ptr()
                                    .bind_lvalue_const(),
                                (&(*__tmp_22)).bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (&raw mut __tmp_21),
                                __it.bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            (temporary!(
                __tmp_27,
                Addition::addition(
                    (&raw mut __tmp_27),
                    (temporary!(
                        __tmp_28,
                        (&raw mut __tmp_28).write(CxxVector::begin((&mut w).bind_lvalue()))
                    ))
                    .bind_lvalue_const(),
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
        temporary!(__tmp_31: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_29,
                match ((&mut (P { x: 1 }) as *const P),) {
                    (__tmp_30,) => {
                        {
                            let __it = (temporary!(
                                __tmp_31,
                                (&raw mut __tmp_31).write(CxxVector::begin((&mut p).bind_lvalue()))
                            ))
                            .bind_parameter_object()
                            .as_ptr();
                            let __last = (temporary!(
                                __tmp_32,
                                (&raw mut __tmp_32).write(CxxVector::end((&mut p).bind_lvalue()))
                            ))
                            .bind_parameter_object()
                            .as_ptr();
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.bind_lvalue_const())
                                    .as_ptr()
                                    .bind_lvalue_const(),
                                (&(*__tmp_30)).bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (&raw mut __tmp_29),
                                __it.bind_rvalue(),
                            );
                        }
                    }
                }
            ))
            .bind_lvalue_const(),
            (temporary!(
                __tmp_33,
                Addition::addition(
                    (&raw mut __tmp_33),
                    (temporary!(
                        __tmp_34,
                        (&raw mut __tmp_34).write(CxxVector::begin((&mut p).bind_lvalue()))
                    ))
                    .bind_lvalue_const(),
                    (&1_isize).bind_lvalue_const()
                )
            ))
            .bind_lvalue_const()
        ))
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
