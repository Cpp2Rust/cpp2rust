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
pub unsafe fn find_and_fill_scalars_0() {
    let mut x: i32 = 6;
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((4_usize),)
    ));
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(__tmp_0 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_1 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                <i32 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&x).bind_lvalue_const(),
                );
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
            }
        }
    };
    (*(v).element((2_usize))) = 1;
    x = 1;
    {
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_2, {
                    let __it = (temporary!(__tmp_3 = (v).begin()))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last = (temporary!(__tmp_4 = (v).end()))
                        .bind_parameter_object()
                        .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&x).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __tmp_2), (__it.bind_rvalue(),));
                }))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_5,
                    Addition::addition(
                        (&raw mut __tmp_5),
                        (&mut ((v).begin())).bind_lvalue_const(),
                        (&(2_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_6,
                    match (
                        (&mut ((v).begin()) as *mut RandomAccessIterator<i32>),
                        (&mut ((v).end()) as *mut RandomAccessIterator<i32>),
                        (&mut *(v).element((3_usize)) as *const i32),
                    ) {
                        (__tmp_7, __tmp_8, __tmp_9) => {
                            {
                                let __it = (__tmp_7).bind_parameter_object().as_ptr();
                                let __last = (__tmp_8).bind_parameter_object().as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_9)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_6), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (&mut ((v).begin())).bind_lvalue_const()
            ))
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));
    CxxVector::push_back((&mut v).bind_lvalue(), (1));
    CxxVector::push_back((&mut v).bind_lvalue(), (2));
    CxxVector::push_back((&mut v).bind_lvalue(), (3));
    let mut v_begin: RandomAccessIterator<i32> = (v).begin();
    let mut v_end: RandomAccessIterator<i32> = (v).end();
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_11 = 2) as *const i32),) {
            (__tmp_10,) => {
                let __it = (temporary!(
                    __tmp_12,
                    Constructor::construct(
                        (&raw mut __tmp_12),
                        ((&mut v_begin).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_13,
                    Constructor::construct(
                        (&raw mut __tmp_13),
                        ((&mut v_end).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(*__tmp_10)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                Constructor::construct((it), (__it.bind_rvalue(),));
            }
        }
    });
    let mut v_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (&mut ((v).end())).bind_lvalue_const(),
    );
    let mut m: Map<i32, (i32, f64)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    (*(m).subscript_move((&mut (1)), || 0_f64)) = 1_f64;
    (*(m).subscript_move((&mut (2)), || 0_f64)) = 2_f64;
    (*(m).subscript_move((&mut (3)), || 0_f64)) = 3_f64;
    let mut m_begin: BidirectionalIterator<(i32, f64)> = (m).begin();
    let mut m_end: BidirectionalIterator<(i32, f64)> = (m).end();
    let mut m_result_true: bool = NotEqualComparable::is_not_equal(
        (&mut m_begin).bind_lvalue_const(),
        (&mut m_end).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (((v_result_true) && (m_result_true))
                && (Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_14,
                        match ((&mut (2) as *const i32),) {
                            (__tmp_15,) => {
                                {
                                    let __it = (temporary!(__tmp_16 = (v).begin()))
                                        .bind_parameter_object()
                                        .as_ptr();
                                    let __last = (temporary!(__tmp_17 = (v).begin()))
                                        .bind_parameter_object()
                                        .as_ptr();
                                    while NotEqualComparable::is_not_equal(
                                        __it.bind_lvalue_const(),
                                        __last.bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                        (&(*__tmp_15)).bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                    }
                                    Constructor::construct(
                                        (&raw mut __tmp_14),
                                        (__it.bind_rvalue(),),
                                    );
                                }
                            }
                        }
                    ))
                    .bind_lvalue_const(),
                    (&mut ((v).begin())).bind_lvalue_const()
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
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_18,
                    match ((&mut (4) as *const i32),) {
                        (__tmp_19,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_20,
                                    Addition::addition(
                                        (&raw mut __tmp_20),
                                        (&mut ((w).begin())).bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(__tmp_21 = (w).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_19)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_18), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_22,
                    Addition::addition(
                        (&raw mut __tmp_22),
                        (&mut ((w).begin())).bind_lvalue_const(),
                        (&(3_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_23,
                    match ((&mut (1) as *const i32),) {
                        (__tmp_24,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_25,
                                    Addition::addition(
                                        (&raw mut __tmp_25),
                                        (&mut ((w).begin())).bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(__tmp_26 = (w).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_24)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_23), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (&mut ((w).end())).bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_27,
                    match ((&mut (5) as *const i32),) {
                        (__tmp_28,) => {
                            {
                                let __it = (temporary!(
                                    __tmp_29,
                                    Addition::addition(
                                        (&raw mut __tmp_29),
                                        (&mut ((w).begin())).bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_parameter_object()
                                .as_ptr();
                                let __last = (temporary!(
                                    __tmp_30,
                                    Addition::addition(
                                        (&raw mut __tmp_30),
                                        (&mut ((w).begin())).bind_lvalue_const(),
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
                                    (&(*__tmp_28)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_27), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_31,
                    Addition::addition(
                        (&raw mut __tmp_31),
                        (&mut ((w).begin())).bind_lvalue_const(),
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
        temporary!(__tmp_34: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(
                    __tmp_32,
                    match ((&mut (P { x: 1 }) as *const P),) {
                        (__tmp_33,) => {
                            {
                                let __it = (temporary!(__tmp_34 = (p).begin()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                let __last = (temporary!(__tmp_35 = (p).end()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_33)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct((&raw mut __tmp_32), (__it.bind_rvalue(),));
                            }
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_36,
                    Addition::addition(
                        (&raw mut __tmp_36),
                        (&mut ((p).begin())).bind_lvalue_const(),
                        (&(1_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    find_and_fill_scalars_0();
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
impl IsNothrowMoveConstructible for P {
    type Type = TrueType;
}
impl IsCopyConstructible for P {
    type Type = TrueType;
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
