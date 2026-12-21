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
pub struct Lt {
    pub v: i32,
}
impl Lt {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Lt>>) -> bool {
        let this = (this.as_ptr() as *const Lt);
        let o = (o.as_ptr() as *const Lt);
        return (((*this).v) < ((*o).v));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Eq {
    pub v: i32,
}
impl Eq {
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Eq>>) -> bool {
        let this = (this.as_ptr() as *const Eq);
        let o = (o.as_ptr() as *const Eq);
        return (((*this).v) == ((*o).v));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Cmp {
    pub v: i32,
}
impl Cmp {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Cmp>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const Cmp);
        let o = (o.as_ptr() as *const Cmp);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).v), &((*o).v)));
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Cmp>>) -> bool {
        let this = (this.as_ptr() as *const Cmp);
        let o = (o.as_ptr() as *const Cmp);
        return (((*this).v) == ((*o).v));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Free {
    pub v: i32,
}
pub unsafe fn operator_lt_0(a: LvalueRef<Const<Free>>, b: LvalueRef<Const<Free>>) -> bool {
    let a = (a.as_ptr() as *const Free);
    let b = (b.as_ptr() as *const Free);
    return (((*a).v) < ((*b).v));
}
pub unsafe fn operator_eq_1(a: LvalueRef<Const<Free>>, b: LvalueRef<Const<Free>>) -> bool {
    let a = (a.as_ptr() as *const Free);
    let b = (b.as_ptr() as *const Free);
    return (((*a).v) == ((*b).v));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    object!(lts, (CxxVector<Lt>), |lts| Constructor::construct(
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
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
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
        (((((*((CxxVector::element((&mut lts).bind_lvalue(), (0_usize))).as_ptr() as *mut Lt))
            .v)
            == (1))
            && (((*((CxxVector::element((&mut lts).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Lt))
                .v)
                == (2)))
            && (((*((CxxVector::element((&mut lts).bind_lvalue(), (2_usize))).as_ptr()
                as *mut Lt))
                .v)
                == (3)))
    );
    object!(eqs, (CxxVector<Eq>), |eqs| Constructor::construct(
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
        assert!(
            (((*Indirection::indirection(
                (temporary!(__tmp_2, {
                    let __it = (temporary!(
                        __tmp_3,
                        (&raw mut __tmp_3).write(CxxVector::begin((&mut eqs).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    let __last = (temporary!(
                        __tmp_4,
                        (&raw mut __tmp_4).write(CxxVector::end((&mut eqs).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(two)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __tmp_2), (__it.bind_rvalue(),));
                }))
                .bind_lvalue_const()
            )
            .as_ptr())
            .v) == (2))
        )
    };
    {
        temporary!(__tmp_6: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<Eq> = ZeroInitialization::zero_init());
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_5, {
                    let __it = (temporary!(
                        __tmp_6,
                        (&raw mut __tmp_6).write(CxxVector::begin((&mut eqs).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    let __last = (temporary!(
                        __tmp_7,
                        (&raw mut __tmp_7).write(CxxVector::end((&mut eqs).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(nine)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __tmp_5), (__it.bind_rvalue(),));
                }))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_8,
                    (&raw mut __tmp_8).write(CxxVector::end((&mut eqs).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(cmps, (CxxVector<Cmp>), |cmps| Constructor::construct(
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
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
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
        ((((*((CxxVector::element((&mut cmps).bind_lvalue(), (0_usize))).as_ptr() as *mut Cmp))
            .v)
            == (1))
            && (((*((CxxVector::element((&mut cmps).bind_lvalue(), (2_usize))).as_ptr()
                as *mut Cmp))
                .v)
                == (3)))
    );
    let mut three: Cmp = Cmp { v: 3 };
    {
        temporary!(__tmp_12: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<Cmp> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(__tmp_11, {
                    let __it = (temporary!(
                        __tmp_12,
                        (&raw mut __tmp_12).write(CxxVector::begin((&mut cmps).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    let __last = (temporary!(
                        __tmp_13,
                        (&raw mut __tmp_13).write(CxxVector::end((&mut cmps).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(three)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __tmp_11), (__it.bind_rvalue(),));
                }))
                .bind_lvalue_const()
            )
            .as_ptr())
            .v) == (3))
        )
    };
    object!(frees, (CxxVector<Free>), |frees| Constructor::construct(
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
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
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
    assert!(
        (((*((CxxVector::element((&mut frees).bind_lvalue(), (0_usize))).as_ptr() as *mut Free))
            .v)
            == (1))
    );
    let mut ftwo: Free = Free { v: 2 };
    {
        temporary!(__tmp_17: RandomAccessIterator<Free> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<Free> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<Free> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(__tmp_16, {
                    let __it = (temporary!(
                        __tmp_17,
                        (&raw mut __tmp_17).write(CxxVector::begin((&mut frees).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    let __last = (temporary!(
                        __tmp_18,
                        (&raw mut __tmp_18).write(CxxVector::end((&mut frees).bind_lvalue()))
                    ))
                    .bind_parameter_object()
                    .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(ftwo)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    Constructor::construct((&raw mut __tmp_16), (__it.bind_rvalue(),));
                }))
                .bind_lvalue_const()
            )
            .as_ptr())
            .v) == (2))
        )
    };
    let mut m: Map<Lt, (Lt, i32)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(((m).subscript_move((&mut (Lt { v: 2 })), || 0_i32)).as_ptr() as *mut i32)) = 20;
    (*(((m).subscript_move((&mut (Lt { v: 1 })), || 0_i32)).as_ptr() as *mut i32)) = 10;
    {
        temporary!(__tmp_19: BidirectionalIterator<(Lt, i32)> = ZeroInitialization::zero_init());
        assert!(
            ((*(((&raw const (*(Indirection::indirection(
                (temporary!(__tmp_19, (&raw mut __tmp_19).write((m).begin()))).bind_lvalue_const()
            )
            .as_ptr() as *const (Lt, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (10))
        )
    };
    assert!((((m).subscript_move((&mut (Lt { v: 2 })), || 0_i32).read()) == (20)));
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Lt {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for Eq {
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
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Cmp {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            (Self::operator_cmp(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for Cmp {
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
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Free {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_lt_0(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for Free {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *mut Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Lt {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Eq {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Cmp {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Free {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Lt {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Eq {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Cmp {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Free {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
