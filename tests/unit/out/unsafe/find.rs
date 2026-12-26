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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub x: i32,
}
impl P {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        let o = (o.as_ptr() as *const P);
        return (((*this).x) == ((*o).x));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (3)).bind_rvalue());
    let mut v_begin: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
    let mut v_end: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_1 = 2) as *const i32),) {
            (__tmp_0,) => {
                let __it = (temporary!(
                    __tmp_2,
                    Constructor::construct(
                        (&raw mut __tmp_2),
                        ((&mut v_begin).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_3,
                    Constructor::construct((&raw mut __tmp_3), ((&mut v_end).bind_lvalue_const(),))
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(*__tmp_0)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                Constructor::construct((it), (__it.bind_rvalue(),));
            }
        }
    });
    let mut v_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (&mut (CxxVector::end((&mut v).bind_lvalue()))).bind_lvalue_const(),
    );
    let mut m: Map<i32, (i32, f64)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    (*(((m).subscript_move((&mut (1)), || 0_f64)).as_ptr() as *mut f64)) = 1_f64;
    (*(((m).subscript_move((&mut (2)), || 0_f64)).as_ptr() as *mut f64)) = 2_f64;
    (*(((m).subscript_move((&mut (3)), || 0_f64)).as_ptr() as *mut f64)) = 3_f64;
    let mut m_begin: BidirectionalIterator<(i32, f64)> = (m).begin();
    let mut m_end: BidirectionalIterator<(i32, f64)> = (m).end();
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut m_begin).bind_lvalue_const(),
        (&mut m_end).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_4,
                        match ((&mut (2) as *const i32),) {
                            (__tmp_5,) => {
                                {
                                    let __it = (temporary!(
                                        __tmp_6 = CxxVector::begin((&mut v).bind_lvalue())
                                    ))
                                    .bind_parameter_object()
                                    .as_ptr();
                                    let __last = (temporary!(
                                        __tmp_7 = CxxVector::begin((&mut v).bind_lvalue())
                                    ))
                                    .bind_parameter_object()
                                    .as_ptr();
                                    while NotEqualComparable::is_not_equal(
                                        __it.bind_lvalue_const(),
                                        __last.bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                        (&(*__tmp_5)).bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                    }
                                    Constructor::construct(
                                        (&raw mut __tmp_4),
                                        (__it.bind_rvalue(),),
                                    );
                                }
                            }
                        }
                    ))
                    .bind_lvalue_const(),
                    (&mut (CxxVector::begin((&mut v).bind_lvalue()))).bind_lvalue_const()
                )))
        )
    };
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4, 5,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_8,
                    match ((&mut (4) as *const i32),) {
                        (__tmp_9,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_10,
                                    Addition::addition(
                                        (&raw mut __tmp_10),
                                        (&mut (CxxVector::begin((&mut w).bind_lvalue())))
                                            .bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last =
                                    (temporary!(__tmp_11 = CxxVector::end((&mut w).bind_lvalue())))
                                        .bind_parameter_object()
                                        .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_9)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_8), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_12,
                    Addition::addition(
                        (&raw mut __tmp_12),
                        (&mut (CxxVector::begin((&mut w).bind_lvalue()))).bind_lvalue_const(),
                        (&(3_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_13,
                    match ((&mut (1) as *const i32),) {
                        (__tmp_14,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_15,
                                    Addition::addition(
                                        (&raw mut __tmp_15),
                                        (&mut (CxxVector::begin((&mut w).bind_lvalue())))
                                            .bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last =
                                    (temporary!(__tmp_16 = CxxVector::end((&mut w).bind_lvalue())))
                                        .bind_parameter_object()
                                        .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_14)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_13), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (&mut (CxxVector::end((&mut w).bind_lvalue()))).bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_17,
                    match ((&mut (5) as *const i32),) {
                        (__tmp_18,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_19,
                                    Addition::addition(
                                        (&raw mut __tmp_19),
                                        (&mut (CxxVector::begin((&mut w).bind_lvalue())))
                                            .bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_20,
                                    Addition::addition(
                                        (&raw mut __tmp_20),
                                        (&mut (CxxVector::begin((&mut w).bind_lvalue())))
                                            .bind_lvalue_const(),
                                        (&(4_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_18)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_17), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_21,
                    Addition::addition(
                        (&raw mut __tmp_21),
                        (&mut (CxxVector::begin((&mut w).bind_lvalue()))).bind_lvalue_const(),
                        (&(4_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(p, (CxxVector<P>), |p| Constructor::construct(
        (p),
        ((&mut (CxxInitializerList::new(
            (&mut ([P { x: 0 }, P { x: 1 }, P { x: 2 },]) as *const P),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_24: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_22,
                    match ((&mut (P { x: 1 }) as *const P),) {
                        (__tmp_23,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_24 = CxxVector::begin((&mut p).bind_lvalue())
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last =
                                    (temporary!(__tmp_25 = CxxVector::end((&mut p).bind_lvalue())))
                                        .bind_parameter_object()
                                        .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_23)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_22), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_26,
                    Addition::addition(
                        (&raw mut __tmp_26),
                        (&mut (CxxVector::begin((&mut p).bind_lvalue()))).bind_lvalue_const(),
                        (&(1_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for P {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
