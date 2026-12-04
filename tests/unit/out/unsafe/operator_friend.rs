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
pub struct Defaulted {
    pub a: i32,
    pub b: i32,
}
impl ThreeWayComparableUnsafe for DefaultedOrd {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        _a0: *const DefaultedOrd,
        _a1: *const DefaultedOrd,
    ) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*_a0).a), &((*_a1).a)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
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
pub struct DefaultedOrd {
    pub a: i32,
}
impl LessThanComparableUnsafe for DefaultedOrd {
    unsafe fn less(_a0: *const Self, _a1: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(_a0, _a1))
    }
}
impl LessThanComparableUnsafe for Inline {
    unsafe fn less(x: *const Inline, y: *const Inline) -> bool {
        return (((*x).a) < ((*y).a));
    }
}
pub unsafe fn operator_add_0(x: *const Inline, y: *const Inline) -> Inline {
    return Inline {
        a: (((*x).a) + ((*y).a)),
    };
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
pub struct Inline {
    pub a: i32,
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
pub struct OutOfLine {
    pub a: i32,
}
impl LessThanComparableUnsafe for Tmpl_int_ {
    unsafe fn less(x: *const Tmpl_int_, y: *const Tmpl_int_) -> bool {
        return (((*x).v) < ((*y).v));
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
pub struct Tmpl_int_ {
    pub v: i32,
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
pub struct Tmpl_long_ {
    pub v: i64,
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
pub struct TmplDefaulted_int_ {
    pub v: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut d1: Defaulted = Defaulted { a: 1, b: 2 };
    let mut d2: Defaulted = Defaulted { a: 1, b: 2 };
    let mut d3: Defaulted = Defaulted { a: 1, b: 3 };
    assert!(
        (unsafe {
            let _arg0: *const Defaulted = &d1;
            WeaklyEqualityComparableWithUnsafe::equal(_arg0, &d2)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const Defaulted = &d1;
            WeaklyEqualityComparableWithUnsafe::equal(_arg0, &d3)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const Defaulted = &d1;
            WeaklyEqualityComparableWithUnsafe::equal(_arg0, &d3)
        })
    );
    let mut o1: DefaultedOrd = DefaultedOrd { a: 1 };
    let mut o2: DefaultedOrd = DefaultedOrd { a: 2 };
    assert!(libcc2rs::is_lt(
        (unsafe {
            let _arg0: *const DefaultedOrd = &o1;
            ThreeWayComparableUnsafe::three_way(_arg0, &o2)
        })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe {
            let _arg0: *const DefaultedOrd = &o2;
            ThreeWayComparableUnsafe::three_way(_arg0, &o1)
        })
    ));
    assert!(
        (unsafe {
            let _arg0: *const DefaultedOrd = &o1;
            let _arg1: *const DefaultedOrd = &o1;
            WeaklyEqualityComparableWithUnsafe::equal(_arg0, _arg1)
        })
    );
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (unsafe {
                let _arg0: *const DefaultedOrd = &o1;
                ThreeWayComparableUnsafe::three_way(_arg0, &o2)
            }),
        );
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_LESS);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let mut i1: Inline = Inline { a: 1 };
    let mut i2: Inline = Inline { a: 2 };
    let mut i3: Inline = Inline { a: 1 };
    assert!(
        (unsafe {
            let _x: *const Inline = &i1;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &i3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Inline = &i1;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &i2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const Inline = &i1;
            LessThanComparableUnsafe::less(_x, &i2)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Inline = &i2;
            LessThanComparableUnsafe::less(_x, &i1)
        })
    );
    assert!(
        (unsafe {
            let mut _x: Inline = (unsafe {
                let _x: *const Inline = &i1;
                operator_add_0(_x, &i2)
            });
            let mut _y: Inline = Inline { a: 3 };
            WeaklyEqualityComparableWithUnsafe::equal(&mut _x, &mut _y)
        })
    );
    let mut f1: OutOfLine = OutOfLine { a: 4 };
    let mut f2: OutOfLine = OutOfLine { a: 4 };
    let mut f3: OutOfLine = OutOfLine { a: 5 };
    assert!(
        (unsafe {
            let _x: *const OutOfLine = &f1;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &f2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const OutOfLine = &f1;
            WeaklyEqualityComparableWithUnsafe::not_equal(_x, &f3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const OutOfLine = &f1;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &f3)
        })
    );
    let mut t1: Tmpl_int_ = Tmpl_int_ { v: 1 };
    let mut t2: Tmpl_int_ = Tmpl_int_ { v: 2 };
    let mut t3: Tmpl_int_ = Tmpl_int_ { v: 1 };
    assert!(
        (unsafe {
            let _x: *const Tmpl_int_ = &t1;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &t3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Tmpl_int_ = &t1;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &t2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const Tmpl_int_ = &t1;
            LessThanComparableUnsafe::less(_x, &t2)
        })
    );
    let mut u1: Tmpl_long_ = Tmpl_long_ { v: 1_i64 };
    let mut u2: Tmpl_long_ = Tmpl_long_ { v: 2_i64 };
    assert!(
        (unsafe {
            let _x: *const Tmpl_int_ = &t1;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &u1)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Tmpl_int_ = &t1;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &u2)
        })
    );
    let mut v1: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 7 };
    let mut v2: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 7 };
    let mut v3: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 8 };
    assert!(
        (unsafe {
            let _arg0: *const TmplDefaulted_int_ = &v1;
            WeaklyEqualityComparableWithUnsafe::equal(_arg0, &v2)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const TmplDefaulted_int_ = &v1;
            WeaklyEqualityComparableWithUnsafe::equal(_arg0, &v3)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const TmplDefaulted_int_ = &v1;
            WeaklyEqualityComparableWithUnsafe::equal(_arg0, &v3)
        })
    );
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for Defaulted {
    unsafe fn equal(_a0: *const Defaulted, _a1: *const Defaulted) -> bool {
        return (((*_a0).a) == ((*_a1).a)) && (((*_a0).b) == ((*_a1).b));
    }
}
impl WeaklyEqualityComparableWithUnsafe for DefaultedOrd {
    unsafe fn equal(_a0: *const DefaultedOrd, _a1: *const DefaultedOrd) -> bool {
        return (((*_a0).a) == ((*_a1).a));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Inline {
    unsafe fn equal(x: *const Inline, y: *const Inline) -> bool {
        return (((*x).a) == ((*y).a));
    }
}
impl WeaklyEqualityComparableWithUnsafe for OutOfLine {
    unsafe fn equal(x: *const OutOfLine, y: *const OutOfLine) -> bool {
        return (((*x).a) == ((*y).a));
    }
    unsafe fn not_equal(x: *const OutOfLine, y: *const OutOfLine) -> bool {
        return !(unsafe {
            let _x: *const OutOfLine = x;
            WeaklyEqualityComparableWithUnsafe::equal(_x, y)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for TmplDefaulted_int_ {
    unsafe fn equal(_a0: *const TmplDefaulted_int_, _a1: *const TmplDefaulted_int_) -> bool {
        return (((*_a0).v) == ((*_a1).v));
    }
}
impl WeaklyEqualityComparableWithUnsafe for Tmpl_int_ {
    unsafe fn equal(x: *const Tmpl_int_, y: *const Tmpl_int_) -> bool {
        return (((*x).v) == ((*y).v));
    }
}
impl WeaklyEqualityComparableWithUnsafe<Tmpl_int_> for Tmpl_long_ {
    unsafe fn equal(lhs: *const Self, rhs: *const Tmpl_int_) -> bool {
        <Tmpl_int_ as WeaklyEqualityComparableWithUnsafe<Tmpl_long_>>::equal(rhs, lhs)
    }
}
impl WeaklyEqualityComparableWithUnsafe<Tmpl_long_> for Tmpl_int_ {
    unsafe fn equal(x: *const Tmpl_int_, y: *const Tmpl_long_) -> bool {
        return (((*x).v as i64) == ((*y).v));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
