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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Free {
    pub v: i32,
}
pub unsafe fn operator_lt_0(a: *const Free, b: *const Free) -> bool {
    return (((*a).v) < ((*b).v));
}
pub unsafe fn operator_eq_1(a: *const Free, b: *const Free) -> bool {
    return (((*a).v) == ((*b).v));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Wrapped_int_ {
    pub v: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut w: Wrapped_int_ = Wrapped_int_ { v: 2 };
    assert!(((w.v) == (2)));
    object!(lts, (CxxVector<Lt>), |lts| Constructor::constructor(
        (lts),
        ((&mut (CxxInitializerList::new(
            (&mut ([Lt { v: 3 }, Lt { v: 1 }, Lt { v: 2 },]) as *const Lt),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_0: RandomAccessIterator<Lt> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<Lt> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(CxxVector::begin((&mut lts).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_1,
                (&raw mut __tmp_1).write(CxxVector::end((&mut lts).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Lt {
                ({ let mut __r: <RandomAccessIterator<Lt>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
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
    object!(eqs, (CxxVector<Eq>), |eqs| Constructor::constructor(
        (eqs),
        ((&mut (CxxInitializerList::new(
            (&mut ([Eq { v: 1 }, Eq { v: 2 }, Eq { v: 3 },]) as *const Eq),
            3
        )))
            .bind_parameter_object(),)
    ));
    let mut two: Eq = Eq { v: 2 };
    let mut nine: Eq = Eq { v: 9 };
    {
        temporary!(__tmp_3: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        assert!(( ( ( * {let mut __r: <RandomAccessIterator<Eq>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (temporary!(__tmp_2, {let __it = (temporary!(__tmp_3, (&raw mut __tmp_3).write(CxxVector::begin((& mut eqs ).bind_lvalue())) )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_4, (&raw mut __tmp_4).write(CxxVector::end((& mut eqs ).bind_lvalue())) )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !<Eq  as Cpp17EqualityComparable<_, _>>::is_equal({ let mut __r: <RandomAccessIterator<Eq>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, __it.bind_lvalue_const()); __r }, (&two ).bind_lvalue_const()) { let mut __r: <RandomAccessIterator<Eq>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue()); } MoveConstructible::move_constructor((&raw mut __tmp_2), __it.bind_rvalue());} )).bind_lvalue_const()); __r.as_ptr()} ) . v ) == ( 2 ) ) )
    };
    {
        temporary!(__tmp_6: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        assert!(Cpp17EqualityComparable::is_equal((temporary!(__tmp_5, {let __it = (temporary!(__tmp_6, (&raw mut __tmp_6).write(CxxVector::begin((& mut eqs ).bind_lvalue())) )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_7, (&raw mut __tmp_7).write(CxxVector::end((& mut eqs ).bind_lvalue())) )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !<Eq  as Cpp17EqualityComparable<_, _>>::is_equal({ let mut __r: <RandomAccessIterator<Eq>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, __it.bind_lvalue_const()); __r }, (&nine ).bind_lvalue_const()) { let mut __r: <RandomAccessIterator<Eq>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue()); } MoveConstructible::move_constructor((&raw mut __tmp_5), __it.bind_rvalue());} )).bind_lvalue_const(), (temporary!(__tmp_8, (&raw mut __tmp_8).write(CxxVector::end((& mut eqs ).bind_lvalue())) )).bind_lvalue_const()) )
    };
    object!(cmps, (CxxVector<Cmp>), |cmps| Constructor::constructor(
        (cmps),
        ((&mut (CxxInitializerList::new(
            (&mut ([Cmp { v: 3 }, Cmp { v: 1 }, Cmp { v: 2 },]) as *const Cmp),
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_9: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_9,
                (&raw mut __tmp_9).write(CxxVector::begin((&mut cmps).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_10,
                (&raw mut __tmp_10).write(CxxVector::end((&mut cmps).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Cmp {
                ({ let mut __r: <RandomAccessIterator<Cmp>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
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
        temporary!(__tmp_12: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init());
        assert!(( ( ( * {let mut __r: <RandomAccessIterator<Cmp>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (temporary!(__tmp_11, {let __it = (temporary!(__tmp_12, (&raw mut __tmp_12).write(CxxVector::begin((& mut cmps ).bind_lvalue())) )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_13, (&raw mut __tmp_13).write(CxxVector::end((& mut cmps ).bind_lvalue())) )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !<Cmp  as Cpp17EqualityComparable<_, _>>::is_equal({ let mut __r: <RandomAccessIterator<Cmp>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, __it.bind_lvalue_const()); __r }, (&three ).bind_lvalue_const()) { let mut __r: <RandomAccessIterator<Cmp>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue()); } MoveConstructible::move_constructor((&raw mut __tmp_11), __it.bind_rvalue());} )).bind_lvalue_const()); __r.as_ptr()} ) . v ) == ( 3 ) ) )
    };
    object!(frees, (CxxVector<Free>), |frees| Constructor::constructor(
        (frees),
        ((&mut (CxxInitializerList::new(
            (&mut ([Free { v: 2 }, Free { v: 1 },]) as *const Free),
            2
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_14: RandomAccessIterator<Free> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<Free> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_14,
                (&raw mut __tmp_14).write(CxxVector::begin((&mut frees).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_15,
                (&raw mut __tmp_15).write(CxxVector::end((&mut frees).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Free {
                ({ let mut __r: <RandomAccessIterator<Free>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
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
        temporary!(__tmp_17: RandomAccessIterator<Free> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<Free> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<Free> = ZeroInitialization::zero_init());
        assert!(( ( ( * {let mut __r: <RandomAccessIterator<Free>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, (temporary!(__tmp_16, {let __it = (temporary!(__tmp_17, (&raw mut __tmp_17).write(CxxVector::begin((& mut frees ).bind_lvalue())) )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_18, (&raw mut __tmp_18).write(CxxVector::end((& mut frees ).bind_lvalue())) )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !<Free  as Cpp17EqualityComparable<_, _>>::is_equal({ let mut __r: <RandomAccessIterator<Free>  as Indirection>::IndirectionResult = ZeroInitialization::zero_init(); Indirection::indirection(&raw mut __r, __it.bind_lvalue_const()); __r }, (&ftwo ).bind_lvalue_const()) { let mut __r: <RandomAccessIterator<Free>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init(); PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue()); } MoveConstructible::move_constructor((&raw mut __tmp_16), __it.bind_rvalue());} )).bind_lvalue_const()); __r.as_ptr()} ) . v ) == ( 2 ) ) )
    };
    let mut m: Map<Lt, (Lt, i32)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe { Destructible::destroy(__p) });
    (*m.subscript_move((&mut (Lt { v: 2 })), || 0_i32)) = 20;
    (*m.subscript_move((&mut (Lt { v: 1 })), || 0_i32)) = 10;
    {
        temporary!(__tmp_19: BidirectionalIterator<(Lt, i32)> = ZeroInitialization::zero_init());
        assert!(
            (((*{
                let mut __r: <BidirectionalIterator<(Lt, i32)> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(
                    &raw mut __r,
                    (temporary!(__tmp_19, (&raw mut __tmp_19).write(m.begin())))
                        .bind_lvalue_const(),
                );
                __r.as_ptr()
            })
            .1) == (10))
        )
    };
    assert!(((*m.subscript_move((&mut (Lt { v: 2 })), || 0_i32)) == (20)));
    return 0;
}
impl LessThanComparable<Lt, LvalueRef<Const<Lt>>, LvalueRef<Const<Lt>>> for Lt {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Lt>>, b: LvalueRef<Const<Lt>>) {
        let a = (a.as_ptr() as *const Lt);
        let b = (b.as_ptr() as *const Lt);
        __return.write(Lt::operator_lt(&raw const (*a), b));
    }
    unsafe fn is_less(a: LvalueRef<Const<Lt>>, b: LvalueRef<Const<Lt>>) -> bool {
        let a = (a.as_ptr() as *const Lt);
        let b = (b.as_ptr() as *const Lt);
        {
            temporary!(__tmp_20: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_20 = Lt::operator_lt(&raw const (*a), b,));
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_20),
                    )
                });
                __v
            }
        }
    }
}
impl Cpp17EqualityComparable<Eq, LvalueRef<Eq>, LvalueRef<Const<Eq>>> for Eq {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Eq>, b: LvalueRef<Const<Eq>>) {
        let a = (a.as_ptr() as *mut Eq);
        let b = (b.as_ptr() as *const Eq);
        __return.write(Eq::operator_eq(&raw const (*a), b));
    }
    unsafe fn is_equal(a: LvalueRef<Eq>, b: LvalueRef<Const<Eq>>) -> bool {
        let a = (a.as_ptr() as *mut Eq);
        let b = (b.as_ptr() as *const Eq);
        {
            temporary!(__tmp_21: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_21 = Eq::operator_eq(&raw const (*a), b,));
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
impl LessThanComparable<Cmp, LvalueRef<Const<Cmp>>, LvalueRef<Const<Cmp>>> for Cmp {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Cmp>>, b: LvalueRef<Const<Cmp>>) {
        let a = (a.as_ptr() as *const Cmp);
        let b = (b.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_lt(Cmp::operator_cmp(&raw const (*a), b)));
    }
    unsafe fn is_less(a: LvalueRef<Const<Cmp>>, b: LvalueRef<Const<Cmp>>) -> bool {
        let a = (a.as_ptr() as *const Cmp);
        let b = (b.as_ptr() as *const Cmp);
        {
            temporary!(__tmp_22: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_22 = libcc2rs::is_lt(Cmp::operator_cmp(&raw const (*a), b,)));
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_22),
                    )
                });
                __v
            }
        }
    }
}
impl Cpp17EqualityComparable<Cmp, LvalueRef<Cmp>, LvalueRef<Const<Cmp>>> for Cmp {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Cmp>, b: LvalueRef<Const<Cmp>>) {
        let a = (a.as_ptr() as *mut Cmp);
        let b = (b.as_ptr() as *const Cmp);
        __return.write(Cmp::operator_eq(&raw const (*a), b));
    }
    unsafe fn is_equal(a: LvalueRef<Cmp>, b: LvalueRef<Const<Cmp>>) -> bool {
        let a = (a.as_ptr() as *mut Cmp);
        let b = (b.as_ptr() as *const Cmp);
        {
            temporary!(__tmp_23: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_23 = Cmp::operator_eq(&raw const (*a), b,));
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_23),
                    )
                });
                __v
            }
        }
    }
}
impl LessThanComparable<Free, LvalueRef<Const<Free>>, LvalueRef<Const<Free>>> for Free {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Free>>, b: LvalueRef<Const<Free>>) {
        let a = (a.as_ptr() as *const Free);
        let b = (b.as_ptr() as *const Free);
        __return.write(
            ({
                let _a: *const Free = a;
                operator_lt_0(_a, b)
            }),
        );
    }
    unsafe fn is_less(a: LvalueRef<Const<Free>>, b: LvalueRef<Const<Free>>) -> bool {
        let a = (a.as_ptr() as *const Free);
        let b = (b.as_ptr() as *const Free);
        {
            temporary!(__tmp_24: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_24 = ({
                            let _a: *const Free = a;
                            operator_lt_0(_a, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_24),
                    )
                });
                __v
            }
        }
    }
}
impl Cpp17EqualityComparable<Free, LvalueRef<Free>, LvalueRef<Const<Free>>> for Free {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Free>, b: LvalueRef<Const<Free>>) {
        let a = (a.as_ptr() as *mut Free);
        let b = (b.as_ptr() as *const Free);
        __return.write(
            ({
                let _a: *const Free = a;
                operator_eq_1(_a, b)
            }),
        );
    }
    unsafe fn is_equal(a: LvalueRef<Free>, b: LvalueRef<Const<Free>>) -> bool {
        let a = (a.as_ptr() as *mut Free);
        let b = (b.as_ptr() as *const Free);
        {
            temporary!(__tmp_25: bool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_25 = ({
                            let _a: *const Free = a;
                            operator_eq_1(_a, b)
                        })
                    );
                    <bool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_25),
                    )
                });
                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
