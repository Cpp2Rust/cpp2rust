extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Lt {
    pub v: i32,
}
impl Lt {
    pub unsafe fn operator_lt(this: *const Self, o: *const Lt) -> bool {
        return (((*this).v) < ((*o).v));
    }
}
impl LessThanComparableUnsafe for Lt {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Lt>>,
        __rhs: LvalueRefUnsafe<Const<Lt>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Lt);
        let __rhs = (__rhs.as_ptr() as *const Lt);
        __return.write((unsafe { Lt::operator_lt(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Lt>>,
        __rhs: LvalueRefUnsafe<Const<Lt>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Lt);
        let __rhs = (__rhs.as_ptr() as *const Lt);
        return (unsafe { Lt::operator_lt(&raw const (*__lhs), __rhs) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Eq {
    pub v: i32,
}
impl Eq {
    pub unsafe fn operator_eq(this: *const Self, o: *const Eq) -> bool {
        return (((*this).v) == ((*o).v));
    }
}
impl Cpp17EqualityComparableUnsafe for Eq {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Eq>>,
        __rhs: LvalueRefUnsafe<Const<Eq>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Eq);
        let __rhs = (__rhs.as_ptr() as *const Eq);
        __return.write((unsafe { Eq::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Eq>>,
        __rhs: LvalueRefUnsafe<Const<Eq>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Eq);
        let __rhs = (__rhs.as_ptr() as *const Eq);
        return (unsafe { Eq::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Eq {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Eq>>,
        __rhs: LvalueRefUnsafe<Const<Eq>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Eq);
        let __rhs = (__rhs.as_ptr() as *const Eq);
        __return.write(!(unsafe { Eq::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Eq>>,
        __rhs: LvalueRefUnsafe<Const<Eq>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Eq);
        let __rhs = (__rhs.as_ptr() as *const Eq);
        return !(unsafe { Eq::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
impl Cpp17EqualityComparableUnsafe for Cmp {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write((unsafe { Cmp::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return (unsafe { Cmp::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Cmp {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(!(unsafe { Cmp::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return !(unsafe { Cmp::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl LessThanComparableUnsafe for Cmp {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_lt(
            (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return libcc2rs::is_lt((unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl PartiallyOrderedWithUnsafe for Cmp {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_lt(
            (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return libcc2rs::is_lt((unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_gt(
            (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return libcc2rs::is_gt((unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_lteq(
            (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return libcc2rs::is_lteq((unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_gteq(
            (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return libcc2rs::is_gteq((unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl ThreeWayComparableUnsafe for Cmp {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Free {
    pub v: i32,
}
impl Cpp17EqualityComparableUnsafe for Free {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Free>>,
        __rhs: LvalueRefUnsafe<Const<Free>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Free);
        let __rhs = (__rhs.as_ptr() as *const Free);
        __return.write(
            (unsafe {
                let _a: *const Free = __lhs;
                operator_eq_0(_a, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Free>>,
        __rhs: LvalueRefUnsafe<Const<Free>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Free);
        let __rhs = (__rhs.as_ptr() as *const Free);
        return (unsafe {
            let _a: *const Free = __lhs;
            operator_eq_0(_a, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Free {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Free>>,
        __rhs: LvalueRefUnsafe<Const<Free>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Free);
        let __rhs = (__rhs.as_ptr() as *const Free);
        __return.write(
            !(unsafe {
                let _a: *const Free = __lhs;
                operator_eq_0(_a, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Free>>,
        __rhs: LvalueRefUnsafe<Const<Free>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Free);
        let __rhs = (__rhs.as_ptr() as *const Free);
        return !(unsafe {
            let _a: *const Free = __lhs;
            operator_eq_0(_a, __rhs)
        });
    }
}
impl LessThanComparableUnsafe for Free {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Free>>,
        __rhs: LvalueRefUnsafe<Const<Free>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Free);
        let __rhs = (__rhs.as_ptr() as *const Free);
        __return.write(
            (unsafe {
                let _a: *const Free = __lhs;
                operator_lt_1(_a, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Free>>,
        __rhs: LvalueRefUnsafe<Const<Free>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Free);
        let __rhs = (__rhs.as_ptr() as *const Free);
        return (unsafe {
            let _a: *const Free = __lhs;
            operator_lt_1(_a, __rhs)
        });
    }
}
pub unsafe fn operator_lt_1(a: *const Free, b: *const Free) -> bool {
    return (((*a).v) < ((*b).v));
}
pub unsafe fn operator_eq_0(a: *const Free, b: *const Free) -> bool {
    return (((*a).v) == ((*b).v));
}
pub unsafe fn operator_eq_2(a: *const Wrapped_int_, b: *const Wrapped_int_) -> bool {
    return (((*a).v) == ((*b).v));
}
pub unsafe fn operator_lt_3(a: *const Wrapped_int_, b: *const Wrapped_int_) -> bool {
    return (((*a).v) < ((*b).v));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Wrapped_int_ {
    pub v: i32,
}
impl Cpp17EqualityComparableUnsafe for Wrapped_int_ {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
        __rhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Wrapped_int_);
        let __rhs = (__rhs.as_ptr() as *const Wrapped_int_);
        __return.write(
            (unsafe {
                let _a: *const Wrapped_int_ = __lhs;
                operator_eq_2(_a, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
        __rhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Wrapped_int_);
        let __rhs = (__rhs.as_ptr() as *const Wrapped_int_);
        return (unsafe {
            let _a: *const Wrapped_int_ = __lhs;
            operator_eq_2(_a, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Wrapped_int_ {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
        __rhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Wrapped_int_);
        let __rhs = (__rhs.as_ptr() as *const Wrapped_int_);
        __return.write(
            !(unsafe {
                let _a: *const Wrapped_int_ = __lhs;
                operator_eq_2(_a, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
        __rhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Wrapped_int_);
        let __rhs = (__rhs.as_ptr() as *const Wrapped_int_);
        return !(unsafe {
            let _a: *const Wrapped_int_ = __lhs;
            operator_eq_2(_a, __rhs)
        });
    }
}
impl LessThanComparableUnsafe for Wrapped_int_ {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
        __rhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Wrapped_int_);
        let __rhs = (__rhs.as_ptr() as *const Wrapped_int_);
        __return.write(
            (unsafe {
                let _a: *const Wrapped_int_ = __lhs;
                operator_lt_3(_a, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
        __rhs: LvalueRefUnsafe<Const<Wrapped_int_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Wrapped_int_);
        let __rhs = (__rhs.as_ptr() as *const Wrapped_int_);
        return (unsafe {
            let _a: *const Wrapped_int_ = __lhs;
            operator_lt_3(_a, __rhs)
        });
    }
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
    let mut lts: Vec<Lt> = Vec::from([Lt { v: 3 }, Lt { v: 1 }, Lt { v: 2 }]);
    {
        let mut __tmp_0 = { lts.begin() };
        let __n = lts.end().iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_0.iter_at(__x) as *const Lt;
            let __b = __tmp_0.iter_at(__y) as *const Lt;
            if <Lt as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Lt>>::bind(__a),
                LvalueRefUnsafe::<Const<Lt>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <Lt as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Lt>>::bind(__b),
                LvalueRefUnsafe::<Const<Lt>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_0.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_0.iter_at(__i), __v);
        }
    };
    assert!(
        (((lts[(0_usize)].v) == (1)) && ((lts[(1_usize)].v) == (2))) && ((lts[(2_usize)].v) == (3))
    );
    let mut eqs: Vec<Eq> = Vec::from([Eq { v: 1 }, Eq { v: 2 }, Eq { v: 3 }]);
    let mut two: Eq = Eq { v: 2 };
    let mut nine: Eq = Eq { v: 9 };
    assert!(( ( ( * { let mut __tmp_1 = { eqs .begin()  };let mut __tmp_2 = { eqs .end()  }; let mut __it = (__tmp_1 ).clone(); while <UnsafeRandomAccessIterator<Eq >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Eq > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Eq > >>::bind(&__tmp_2 ), ) && !<Eq  as Cpp17EqualityComparableUnsafe<Eq >>::is_equal( LvalueRefUnsafe::<Const<Eq >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<Eq >>::bind(&two ), ) { __it.iter_inc(); } __it } .iter_deref() ) . v ) == ( 2 ) ) );
    assert!(Cpp17EqualityComparableUnsafe::is_equal(
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Eq>>>::bind(&{
            let mut __tmp_3 = { eqs.begin() };
            let mut __tmp_4 = { eqs.end() };
            let mut __it = (__tmp_3).clone();
            while
                <UnsafeRandomAccessIterator<Eq> as WeaklyEqualityComparableWithUnsafe>::is_not_equal(
                    LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Eq>>>::bind(&__it),
                    LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Eq>>>::bind(&__tmp_4),
                ) && !<Eq as Cpp17EqualityComparableUnsafe<Eq>>::is_equal(
                    LvalueRefUnsafe::<Const<Eq>>::bind(__it.iter_deref()),
                    LvalueRefUnsafe::<Const<Eq>>::bind(&nine),
                )
            {
                __it.iter_inc();
            }
            __it
        }),
        LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Eq>>>::bind(&eqs.end()),
    ));
    let mut cmps: Vec<Cmp> = Vec::from([Cmp { v: 3 }, Cmp { v: 1 }, Cmp { v: 2 }]);
    {
        let mut __tmp_5 = { cmps.begin() };
        let __n = cmps.end().iter_distance(&__tmp_5);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_5.iter_at(__x) as *const Cmp;
            let __b = __tmp_5.iter_at(__y) as *const Cmp;
            if <Cmp as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Cmp>>::bind(__a),
                LvalueRefUnsafe::<Const<Cmp>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <Cmp as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Cmp>>::bind(__b),
                LvalueRefUnsafe::<Const<Cmp>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_5.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_5.iter_at(__i), __v);
        }
    };
    assert!(((cmps[(0_usize)].v) == (1)) && ((cmps[(2_usize)].v) == (3)));
    let mut three: Cmp = Cmp { v: 3 };
    assert!(( ( ( * { let mut __tmp_6 = { cmps .begin()  };let mut __tmp_7 = { cmps .end()  }; let mut __it = (__tmp_6 ).clone(); while <UnsafeRandomAccessIterator<Cmp >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Cmp > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Cmp > >>::bind(&__tmp_7 ), ) && !<Cmp  as Cpp17EqualityComparableUnsafe<Cmp >>::is_equal( LvalueRefUnsafe::<Const<Cmp >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<Cmp >>::bind(&three ), ) { __it.iter_inc(); } __it } .iter_deref() ) . v ) == ( 3 ) ) );
    let mut frees: Vec<Free> = Vec::from([Free { v: 2 }, Free { v: 1 }]);
    {
        let mut __tmp_8 = { frees.begin() };
        let __n = frees.end().iter_distance(&__tmp_8);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_8.iter_at(__x) as *const Free;
            let __b = __tmp_8.iter_at(__y) as *const Free;
            if <Free as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Free>>::bind(__a),
                LvalueRefUnsafe::<Const<Free>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <Free as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Free>>::bind(__b),
                LvalueRefUnsafe::<Const<Free>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_8.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_8.iter_at(__i), __v);
        }
    };
    assert!(((frees[(0_usize)].v) == (1)));
    let mut ftwo: Free = Free { v: 2 };
    assert!(( ( ( * { let mut __tmp_9 = { frees .begin()  };let mut __tmp_10 = { frees .end()  }; let mut __it = (__tmp_9 ).clone(); while <UnsafeRandomAccessIterator<Free >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Free > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Free > >>::bind(&__tmp_10 ), ) && !<Free  as Cpp17EqualityComparableUnsafe<Free >>::is_equal( LvalueRefUnsafe::<Const<Free >>::bind(__it.iter_deref()), LvalueRefUnsafe::<Const<Free >>::bind(&ftwo ), ) { __it.iter_inc(); } __it } .iter_deref() ) . v ) == ( 2 ) ) );
    let mut m: UnsafeMap<Lt, (Lt, i32)> = UnsafeMap::new();
    {
        let mut __tmp_11: Lt;
        (*{
            __tmp_11 = Lt { v: 2 };
            &raw mut (*m.subscript_move((&mut __tmp_11), |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 20
    };
    {
        let mut __tmp_12: Lt;
        (*{
            __tmp_12 = Lt { v: 1 };
            &raw mut (*m.subscript_move((&mut __tmp_12), |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 10
    };
    assert!((((*m.begin().iter_deref()).1) == (10)));
    {
        let mut __tmp_13: Lt;
        assert!(
            ((*{
                __tmp_13 = Lt { v: 2 };
                &raw mut (*m.subscript_move((&mut __tmp_13), |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) == (20))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
