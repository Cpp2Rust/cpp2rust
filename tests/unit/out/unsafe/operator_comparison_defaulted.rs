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
pub struct Eq {
    pub a: i32,
    pub b: i32,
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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(ThreeWayComparableUnsafe::three_way)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Cmp {
    pub a: i32,
    pub b: i32,
}
impl ThreeWayComparableUnsafe for Cmp {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(this: *const Self, _a0: *const Cmp) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).a), &((*_a0).a)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).b), &((*_a0).b)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl LessThanComparableUnsafe for Cmp {
    unsafe fn less(this: *const Self, _a0: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(this, _a0))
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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(ThreeWayComparableUnsafe::three_way)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Both {
    pub a: i32,
}
impl ThreeWayComparableUnsafe for Both {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(this: *const Self, _a0: *const Both) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).a), &((*_a0).a)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl LessThanComparableUnsafe for Both {
    unsafe fn less(this: *const Self, _a0: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(this, _a0))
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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(OrdOnly::operator_cmp)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct OrdOnly {
    pub a: i32,
}
impl OrdOnly {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const OrdOnly) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).a), &((*_a0).a)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl LessThanComparableUnsafe for OrdOnly {
    unsafe fn less(this: *const Self, _a0: *const Self) -> bool {
        libcc2rs::is_lt(OrdOnly::operator_cmp(this, _a0))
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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(ThreeWayComparableUnsafe::three_way)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Inner {
    pub x: i32,
}
impl ThreeWayComparableUnsafe for Inner {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(this: *const Self, _a0: *const Inner) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).x), &((*_a0).x)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl LessThanComparableUnsafe for Inner {
    unsafe fn less(this: *const Self, _a0: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(this, _a0))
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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(ThreeWayComparableUnsafe::three_way)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Outer {
    pub i: Inner,
    pub y: i32,
}
impl ThreeWayComparableUnsafe for Outer {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(this: *const Self, _a0: *const Outer) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering = (unsafe {
                let _arg0: *const Inner = &(*_a0).i;
                ThreeWayComparableUnsafe::three_way(&raw const (*this).i, _arg0)
            });
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).y), &((*_a0).y)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl LessThanComparableUnsafe for Outer {
    unsafe fn less(this: *const Self, _a0: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(this, _a0))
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
pub struct Secondary {
    pub a: i32,
}
impl ThreeWayComparableUnsafe for Secondary {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(this: *const Self, _a0: *const Secondary) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).a), &((*_a0).a)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl LessThanComparableUnsafe for Secondary {
    unsafe fn less(this: *const Self, _a0: *const Secondary) -> bool {
        return libcc2rs::is_lt(
            (unsafe { ThreeWayComparableUnsafe::three_way(&raw const (*this), _a0) }),
        );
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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(ThreeWayComparableUnsafe::three_way)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct PtrMember {
    pub p: *mut i32,
}
impl ThreeWayComparableUnsafe for PtrMember {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(this: *const Self, _a0: *const PtrMember) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).p), &((*_a0).p)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl LessThanComparableUnsafe for PtrMember {
    unsafe fn less(this: *const Self, _a0: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(this, _a0))
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut e1: Eq = Eq { a: 1, b: 2 };
    let mut e2: Eq = Eq { a: 1, b: 2 };
    let mut e3: Eq = Eq { a: 1, b: 3 };
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const e1, &e2,) }));
    assert!(!(unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const e1, &e3,) }));
    let mut c1: Cmp = Cmp { a: 1, b: 2 };
    let mut c2: Cmp = Cmp { a: 1, b: 3 };
    let mut c3: Cmp = Cmp { a: 2, b: 0 };
    let mut c4: Cmp = Cmp { a: 1, b: 9 };
    assert!(libcc2rs::is_lt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const c1, &c2,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const c3, &c4,) })
    ));
    assert!(
        (unsafe {
            let _arg0: *const Cmp = &c1;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const c1, _arg0)
        })
    );
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (unsafe { ThreeWayComparableUnsafe::three_way(&raw const c1, &c2) }),
        );
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_LESS);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let mut b1: Both = Both { a: 1 };
    let mut b2: Both = Both { a: 2 };
    assert!(libcc2rs::is_lt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const b1, &b2,) })
    ));
    assert!(
        (unsafe {
            let _arg0: *const Both = &b2;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const b2, _arg0)
        })
    );
    let mut o1: OrdOnly = OrdOnly { a: 1 };
    let mut o2: OrdOnly = OrdOnly { a: 2 };
    assert!(libcc2rs::is_lt(
        (unsafe { OrdOnly::operator_cmp(&raw const o1, &o2,) })
    ));
    assert!({
        let __a =
            libcc2rs::PartialOrdering::from((unsafe { OrdOnly::operator_cmp(&raw const o2, &o1) }));
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_GREATER);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let mut x1: Outer = Outer {
        i: Inner { x: 1 },
        y: 9,
    };
    let mut x2: Outer = Outer {
        i: Inner { x: 2 },
        y: 0,
    };
    let mut x3: Outer = Outer {
        i: Inner { x: 1 },
        y: 9,
    };
    assert!(libcc2rs::is_lt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const x1, &x2,) })
    ));
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const x1, &x3,) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (unsafe { ThreeWayComparableUnsafe::three_way(&raw const x2, &x1) }),
        );
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_GREATER);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let mut s1: Secondary = Secondary { a: 1 };
    let mut s2: Secondary = Secondary { a: 2 };
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::not_equal(&raw const s1, &s2,) }));
    assert!((unsafe { LessThanComparableUnsafe::less(&raw const s1, &s2,) }));
    assert!((unsafe { PartiallyOrderedWithUnsafe::greater_equal(&raw const s2, &s1,) }));
    assert!(!(unsafe { LessThanComparableUnsafe::less(&raw const s2, &s1,) }));
    let mut arr: [i32; 2] = [0, 0];
    let mut p1: PtrMember = PtrMember {
        p: arr.as_mut_ptr(),
    };
    let mut p2: PtrMember = PtrMember {
        p: arr.as_mut_ptr().offset((1) as isize),
    };
    let mut p3: PtrMember = PtrMember {
        p: arr.as_mut_ptr(),
    };
    assert!(libcc2rs::is_lt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const p1, &p2,) })
    ));
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const p1, &p3,) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (unsafe { ThreeWayComparableUnsafe::three_way(&raw const p2, &p1) }),
        );
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_GREATER);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    return 0;
}
impl PartiallyOrderedWithUnsafe for Secondary {
    unsafe fn greater_equal(this: *const Self, _a0: *const Secondary) -> bool {
        return libcc2rs::is_gteq(
            (unsafe { ThreeWayComparableUnsafe::three_way(&raw const (*this), _a0) }),
        );
    }
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
    unsafe fn greater(lhs: *const Self, rhs: *const Self) -> bool {
        libcc2rs::is_gt(ThreeWayComparableUnsafe::three_way(lhs, rhs))
    }
    unsafe fn less_equal(lhs: *const Self, rhs: *const Self) -> bool {
        libcc2rs::is_lteq(ThreeWayComparableUnsafe::three_way(lhs, rhs))
    }
}
impl WeaklyEqualityComparableWithUnsafe for Both {
    unsafe fn equal(this: *const Self, _a0: *const Both) -> bool {
        return (((*this).a) == ((*_a0).a));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Cmp {
    unsafe fn equal(this: *const Self, _a0: *const Cmp) -> bool {
        return (((*this).a) == ((*_a0).a)) && (((*this).b) == ((*_a0).b));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Eq {
    unsafe fn equal(this: *const Self, _a0: *const Eq) -> bool {
        return (((*this).a) == ((*_a0).a)) && (((*this).b) == ((*_a0).b));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Inner {
    unsafe fn equal(this: *const Self, _a0: *const Inner) -> bool {
        return (((*this).x) == ((*_a0).x));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Outer {
    unsafe fn equal(this: *const Self, _a0: *const Outer) -> bool {
        return (unsafe {
            let _arg0: *const Inner = &(*_a0).i;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const (*this).i, _arg0)
        }) && (((*this).y) == ((*_a0).y));
    }
}
impl WeaklyEqualityComparableWithUnsafe for PtrMember {
    unsafe fn equal(this: *const Self, _a0: *const PtrMember) -> bool {
        return (((*this).p) == ((*_a0).p));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Secondary {
    unsafe fn equal(this: *const Self, _a0: *const Secondary) -> bool {
        return (((*this).a) == ((*_a0).a));
    }
    unsafe fn not_equal(this: *const Self, _a0: *const Secondary) -> bool {
        return !(unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const (*this), _a0) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
