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
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 1).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 2).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 3).bind_rvalue());
    object!(v_begin, RandomAccessIterator<i32>, |v_begin| (v_begin)
        .write(CxxVector::begin((&mut v).bind_lvalue())));
    object!(v_end, RandomAccessIterator<i32>, |v_end| (v_end)
        .write(CxxVector::end((&mut v).bind_lvalue())));
    object!(it, RandomAccessIterator<i32>, |it| {
        let __it = (&mut v_begin).bind_parameter_object().as_ptr();
        let __last = (&mut v_end).bind_parameter_object().as_ptr();
        while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const())
            && !Cpp17EqualityComparable::is_equal(
                Indirection::indirection(__it.bind_lvalue_const())
                    .as_ptr()
                    .bind_lvalue_const(),
                (&2).bind_lvalue_const(),
            )
        {
            PrefixIncrement::prefix_increment(__it.bind_lvalue());
        }
        MoveConstructible::move_constructor((it), __it.bind_rvalue());
    });
    let mut v_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (temporary!(RandomAccessIterator<i32>, |__this| (__this)
            .write(CxxVector::end((&mut v).bind_lvalue()))))
        .bind_lvalue_const(),
    );
    let mut m: Map<i32, (i32, f64)> = Map::new();
    {
        let mut __tmp_4: i32;
        (*{
            __tmp_4 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_4, || 0_f64))
        }) = 1_f64
    };
    {
        let mut __tmp_5: i32;
        (*{
            __tmp_5 = 2;
            &raw mut (*m.subscript_move(&mut __tmp_5, || 0_f64))
        }) = 2_f64
    };
    {
        let mut __tmp_6: i32;
        (*{
            __tmp_6 = 3;
            &raw mut (*m.subscript_move(&mut __tmp_6, || 0_f64))
        }) = 3_f64
    };
    object!(m_begin, BidirectionalIterator<(i32, f64)>, |m_begin| {
        (m_begin).write(m.begin())
    });
    object!(m_end, BidirectionalIterator<(i32, f64)>, |m_end| (m_end)
        .write(m.end()));
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut m_begin).bind_lvalue_const(),
        (&mut m_end).bind_lvalue_const(),
    );
    assert!(
        ((v_result_true) && (m_result_true))
            && ({
                let mut __tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                let mut __tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                Cpp17EqualityComparable::is_equal(
                    (temporary!(RandomAccessIterator<i32>, |__this| {
                        let __it = ({
                            (&raw mut __tmp_8).write(CxxVector::begin((&mut v).bind_lvalue()));
                            &mut __tmp_8
                        })
                        .bind_parameter_object()
                        .as_ptr();
                        let __last = ({
                            (&raw mut __tmp_9).write(CxxVector::begin((&mut v).bind_lvalue()));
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
                            (&2).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        MoveConstructible::move_constructor((__this), __it.bind_rvalue());
                    }))
                    .bind_lvalue_const(),
                    (temporary!(RandomAccessIterator<i32>, |__this| (__this)
                        .write(CxxVector::begin((&mut v).bind_lvalue()))))
                    .bind_lvalue_const(),
                )
            })
    );
    object!(w, CxxVector<i32>, |w| {
        let mut __tmp_11: CxxInitializerList<i32>;
        Constructor::constructor(
            (w),
            (({
                __tmp_11 = CxxInitializerList::new([1, 2, 3, 4, 5]);
                &mut __tmp_11
            })
            .bind_parameter_object(),),
        )
    });
    {
        let mut __tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(RandomAccessIterator<i32>, |__this| {
                let __it = ({
                    Addition::addition(
                        (&raw mut __tmp_13),
                        ({
                            (&raw mut __tmp_14).write(CxxVector::begin((&mut w).bind_lvalue()));
                            &mut __tmp_14
                        })
                        .bind_lvalue_const(),
                        (&2_isize).bind_lvalue_const(),
                    );
                    &mut __tmp_13
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    (&raw mut __tmp_15).write(CxxVector::end((&mut w).bind_lvalue()));
                    &mut __tmp_15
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
                    (&4).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                MoveConstructible::move_constructor((__this), __it.bind_rvalue());
            }))
            .bind_lvalue_const(),
            (temporary!(RandomAccessIterator<i32>, |__this| Addition::addition(
                (__this),
                ({
                    (&raw mut __tmp_17).write(CxxVector::begin((&mut w).bind_lvalue()));
                    &mut __tmp_17
                })
                .bind_lvalue_const(),
                (&3_isize).bind_lvalue_const()
            )))
            .bind_lvalue_const()
        ))
    };
    {
        let mut __tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(RandomAccessIterator<i32>, |__this| {
                let __it = ({
                    Addition::addition(
                        (&raw mut __tmp_19),
                        ({
                            (&raw mut __tmp_20).write(CxxVector::begin((&mut w).bind_lvalue()));
                            &mut __tmp_20
                        })
                        .bind_lvalue_const(),
                        (&2_isize).bind_lvalue_const(),
                    );
                    &mut __tmp_19
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    (&raw mut __tmp_21).write(CxxVector::end((&mut w).bind_lvalue()));
                    &mut __tmp_21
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
                    (&1).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                MoveConstructible::move_constructor((__this), __it.bind_rvalue());
            }))
            .bind_lvalue_const(),
            (temporary!(RandomAccessIterator<i32>, |__this| (__this)
                .write(CxxVector::end((&mut w).bind_lvalue()))))
            .bind_lvalue_const()
        ))
    };
    {
        let mut __tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(RandomAccessIterator<i32>, |__this| {
                let __it = ({
                    Addition::addition(
                        (&raw mut __tmp_24),
                        ({
                            (&raw mut __tmp_25).write(CxxVector::begin((&mut w).bind_lvalue()));
                            &mut __tmp_25
                        })
                        .bind_lvalue_const(),
                        (&2_isize).bind_lvalue_const(),
                    );
                    &mut __tmp_24
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    Addition::addition(
                        (&raw mut __tmp_26),
                        ({
                            (&raw mut __tmp_27).write(CxxVector::begin((&mut w).bind_lvalue()));
                            &mut __tmp_27
                        })
                        .bind_lvalue_const(),
                        (&4_isize).bind_lvalue_const(),
                    );
                    &mut __tmp_26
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
                    (&5).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                MoveConstructible::move_constructor((__this), __it.bind_rvalue());
            }))
            .bind_lvalue_const(),
            (temporary!(RandomAccessIterator<i32>, |__this| Addition::addition(
                (__this),
                ({
                    (&raw mut __tmp_29).write(CxxVector::begin((&mut w).bind_lvalue()));
                    &mut __tmp_29
                })
                .bind_lvalue_const(),
                (&4_isize).bind_lvalue_const()
            )))
            .bind_lvalue_const()
        ))
    };
    object!(p, CxxVector<P>, |p| {
        let mut __tmp_30: CxxInitializerList<P>;
        Constructor::constructor(
            (p),
            (({
                __tmp_30 = CxxInitializerList::new([P { x: 0 }, P { x: 1 }, P { x: 2 }]);
                &mut __tmp_30
            })
            .bind_parameter_object(),),
        )
    });
    {
        let mut __tmp_32: RandomAccessIterator<P> = ZeroInitialization::zero_init();
        let mut __tmp_33: RandomAccessIterator<P> = ZeroInitialization::zero_init();
        let mut __tmp_35: RandomAccessIterator<P> = ZeroInitialization::zero_init();
        assert!(Cpp17EqualityComparable::is_equal(
            (temporary!(RandomAccessIterator<P>, |__this| {
                let __it = ({
                    (&raw mut __tmp_32).write(CxxVector::begin((&mut p).bind_lvalue()));
                    &mut __tmp_32
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    (&raw mut __tmp_33).write(CxxVector::end((&mut p).bind_lvalue()));
                    &mut __tmp_33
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
                    (&(P { x: 1 })).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                MoveConstructible::move_constructor((__this), __it.bind_rvalue());
            }))
            .bind_lvalue_const(),
            (temporary!(RandomAccessIterator<P>, |__this| Addition::addition(
                (__this),
                ({
                    (&raw mut __tmp_35).write(CxxVector::begin((&mut p).bind_lvalue()));
                    &mut __tmp_35
                })
                .bind_lvalue_const(),
                (&1_isize).bind_lvalue_const()
            )))
            .bind_lvalue_const()
        ))
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
