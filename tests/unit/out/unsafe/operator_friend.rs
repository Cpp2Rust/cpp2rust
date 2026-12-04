extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn operator_eq_0(_a0: *const Defaulted, _a1: *const Defaulted) -> bool {
    return (((*_a0).a) == ((*_a1).a)) && (((*_a0).b) == ((*_a1).b));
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
pub struct Defaulted {
    pub a: i32,
    pub b: i32,
}
impl Cpp17EqualityComparableUnsafe for Defaulted {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        Defaulted,
        |__lhs, __rhs| {
            (unsafe {
                let _arg0: *const Defaulted = __lhs;
                operator_eq_0(_arg0, __rhs)
            })
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for Defaulted {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        Defaulted,
        |__lhs, __rhs| {
            !(unsafe {
                let _arg0: *const Defaulted = __lhs;
                operator_eq_0(_arg0, __rhs)
            })
        }
    );
}
pub unsafe fn operator_cmp_1(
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
pub unsafe fn operator_eq_2(_a0: *const DefaultedOrd, _a1: *const DefaultedOrd) -> bool {
    return (((*_a0).a) == ((*_a1).a));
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
pub struct DefaultedOrd {
    pub a: i32,
}
impl Cpp17EqualityComparableUnsafe for DefaultedOrd {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        DefaultedOrd,
        |__lhs, __rhs| {
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_eq_2(_arg0, __rhs)
            })
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for DefaultedOrd {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        DefaultedOrd,
        |__lhs, __rhs| {
            !(unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_eq_2(_arg0, __rhs)
            })
        }
    );
}
impl LessThanComparableUnsafe for DefaultedOrd {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        DefaultedOrd,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    let _arg0: *const DefaultedOrd = __lhs;
                    operator_cmp_1(_arg0, __rhs)
                }),
            )
        }
    );
}
impl PartiallyOrderedWithUnsafe for DefaultedOrd {
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less,
        is_less,
        LessResult = bool,
        DefaultedOrd,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    let _arg0: *const DefaultedOrd = __lhs;
                    operator_cmp_1(_arg0, __rhs)
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        DefaultedOrd,
        |__lhs, __rhs| {
            libcc2rs::is_gt(
                (unsafe {
                    let _arg0: *const DefaultedOrd = __lhs;
                    operator_cmp_1(_arg0, __rhs)
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        DefaultedOrd,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                (unsafe {
                    let _arg0: *const DefaultedOrd = __lhs;
                    operator_cmp_1(_arg0, __rhs)
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        DefaultedOrd,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                (unsafe {
                    let _arg0: *const DefaultedOrd = __lhs;
                    operator_cmp_1(_arg0, __rhs)
                }),
            )
        }
    );
}
impl ThreeWayComparableUnsafe for DefaultedOrd {
    comparison_unsafe!(
        ThreeWayComparableUnsafe,
        three_way,
        Category = libcc2rs::StrongOrdering,
        |__lhs, __rhs| {
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            })
        }
    );
}
pub unsafe fn operator_eq_3(x: *const Inline, y: *const Inline) -> bool {
    return (((*x).a) == ((*y).a));
}
pub unsafe fn operator_lt_4(x: *const Inline, y: *const Inline) -> bool {
    return (((*x).a) < ((*y).a));
}
pub unsafe fn operator_add_5(x: *const Inline, y: *const Inline) -> Inline {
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
impl Cpp17EqualityComparableUnsafe for Inline {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        Inline,
        |__lhs, __rhs| {
            (unsafe {
                let _x: *const Inline = __lhs;
                operator_eq_3(_x, __rhs)
            })
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for Inline {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        Inline,
        |__lhs, __rhs| {
            !(unsafe {
                let _x: *const Inline = __lhs;
                operator_eq_3(_x, __rhs)
            })
        }
    );
}
impl LessThanComparableUnsafe for Inline {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        Inline,
        |__lhs, __rhs| {
            (unsafe {
                let _x: *const Inline = __lhs;
                operator_lt_4(_x, __rhs)
            })
        }
    );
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
impl Cpp17EqualityComparableUnsafe for OutOfLine {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        OutOfLine,
        |__lhs, __rhs| {
            (unsafe {
                let _x: *const OutOfLine = __lhs;
                operator_eq_6(_x, __rhs)
            })
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for OutOfLine {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        OutOfLine,
        |__lhs, __rhs| {
            (unsafe {
                let _x: *const OutOfLine = __lhs;
                operator_ne_7(_x, __rhs)
            })
        }
    );
}
pub unsafe fn operator_eq_6(x: *const OutOfLine, y: *const OutOfLine) -> bool {
    return (((*x).a) == ((*y).a));
}
pub unsafe fn operator_ne_7(x: *const OutOfLine, y: *const OutOfLine) -> bool {
    return !(unsafe {
        let _x: *const OutOfLine = x;
        operator_eq_6(_x, y)
    });
}
pub unsafe fn operator_eq_8(x: *const Tmpl_int_, y: *const Tmpl_int_) -> bool {
    return (((*x).v) == ((*y).v));
}
pub unsafe fn operator_lt_9(x: *const Tmpl_int_, y: *const Tmpl_int_) -> bool {
    return (((*x).v) < ((*y).v));
}
pub unsafe fn operator_eq_10(x: *const Tmpl_int_, y: *const Tmpl_long_) -> bool {
    return (((*x).v as i64) == ((*y).v));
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
impl Cpp17EqualityComparableUnsafe for Tmpl_int_ {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        Tmpl_int_,
        |__lhs, __rhs| {
            (unsafe {
                let _x: *const Tmpl_int_ = __lhs;
                operator_eq_8(_x, __rhs)
            })
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for Tmpl_int_ {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        Tmpl_int_,
        |__lhs, __rhs| {
            !(unsafe {
                let _x: *const Tmpl_int_ = __lhs;
                operator_eq_8(_x, __rhs)
            })
        }
    );
}
impl LessThanComparableUnsafe for Tmpl_int_ {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        Tmpl_int_,
        |__lhs, __rhs| {
            (unsafe {
                let _x: *const Tmpl_int_ = __lhs;
                operator_lt_9(_x, __rhs)
            })
        }
    );
}
pub unsafe fn operator_eq_11(x: *const Tmpl_long_, y: *const Tmpl_long_) -> bool {
    return (((*x).v) == ((*y).v));
}
pub unsafe fn operator_lt_12(x: *const Tmpl_long_, y: *const Tmpl_long_) -> bool {
    return (((*x).v) < ((*y).v));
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
impl Cpp17EqualityComparableUnsafe for Tmpl_long_ {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        Tmpl_long_,
        |__lhs, __rhs| {
            (unsafe {
                let _x: *const Tmpl_long_ = __lhs;
                operator_eq_11(_x, __rhs)
            })
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for Tmpl_long_ {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        Tmpl_long_,
        |__lhs, __rhs| {
            !(unsafe {
                let _x: *const Tmpl_long_ = __lhs;
                operator_eq_11(_x, __rhs)
            })
        }
    );
}
impl LessThanComparableUnsafe for Tmpl_long_ {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        Tmpl_long_,
        |__lhs, __rhs| {
            (unsafe {
                let _x: *const Tmpl_long_ = __lhs;
                operator_lt_12(_x, __rhs)
            })
        }
    );
}
pub unsafe fn operator_eq_13(
    _a0: *const TmplDefaulted_int_,
    _a1: *const TmplDefaulted_int_,
) -> bool {
    return (((*_a0).v) == ((*_a1).v));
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
impl Cpp17EqualityComparableUnsafe for TmplDefaulted_int_ {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        TmplDefaulted_int_,
        |__lhs, __rhs| {
            (unsafe {
                let _arg0: *const TmplDefaulted_int_ = __lhs;
                operator_eq_13(_arg0, __rhs)
            })
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for TmplDefaulted_int_ {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        TmplDefaulted_int_,
        |__lhs, __rhs| {
            !(unsafe {
                let _arg0: *const TmplDefaulted_int_ = __lhs;
                operator_eq_13(_arg0, __rhs)
            })
        }
    );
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
            operator_eq_0(_arg0, &d2)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const Defaulted = &d1;
            operator_eq_0(_arg0, &d3)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const Defaulted = &d1;
            operator_eq_0(_arg0, &d3)
        })
    );
    let mut o1: DefaultedOrd = DefaultedOrd { a: 1 };
    let mut o2: DefaultedOrd = DefaultedOrd { a: 2 };
    assert!(libcc2rs::is_lt(
        (unsafe {
            let _arg0: *const DefaultedOrd = &o1;
            operator_cmp_1(_arg0, &o2)
        })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe {
            let _arg0: *const DefaultedOrd = &o2;
            operator_cmp_1(_arg0, &o1)
        })
    ));
    assert!(
        (unsafe {
            let _arg0: *const DefaultedOrd = &o1;
            let _arg1: *const DefaultedOrd = &o1;
            operator_eq_2(_arg0, _arg1)
        })
    );
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (unsafe {
                let _arg0: *const DefaultedOrd = &o1;
                operator_cmp_1(_arg0, &o2)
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
            operator_eq_3(_x, &i3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Inline = &i1;
            operator_eq_3(_x, &i2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const Inline = &i1;
            operator_lt_4(_x, &i2)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Inline = &i2;
            operator_lt_4(_x, &i1)
        })
    );
    assert!(
        (unsafe {
            let mut _x: Inline = (unsafe {
                let _x: *const Inline = &i1;
                operator_add_5(_x, &i2)
            });
            let mut _y: Inline = Inline { a: 3 };
            operator_eq_3(&mut _x, &mut _y)
        })
    );
    let mut f1: OutOfLine = OutOfLine { a: 4 };
    let mut f2: OutOfLine = OutOfLine { a: 4 };
    let mut f3: OutOfLine = OutOfLine { a: 5 };
    assert!(
        (unsafe {
            let _x: *const OutOfLine = &f1;
            operator_eq_6(_x, &f2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const OutOfLine = &f1;
            operator_ne_7(_x, &f3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const OutOfLine = &f1;
            operator_eq_6(_x, &f3)
        })
    );
    let mut t1: Tmpl_int_ = Tmpl_int_ { v: 1 };
    let mut t2: Tmpl_int_ = Tmpl_int_ { v: 2 };
    let mut t3: Tmpl_int_ = Tmpl_int_ { v: 1 };
    assert!(
        (unsafe {
            let _x: *const Tmpl_int_ = &t1;
            operator_eq_8(_x, &t3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Tmpl_int_ = &t1;
            operator_eq_8(_x, &t2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const Tmpl_int_ = &t1;
            operator_lt_9(_x, &t2)
        })
    );
    let mut u1: Tmpl_long_ = Tmpl_long_ { v: 1_i64 };
    let mut u2: Tmpl_long_ = Tmpl_long_ { v: 2_i64 };
    assert!(
        (unsafe {
            let _x: *const Tmpl_int_ = &t1;
            operator_eq_10(_x, &u1)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Tmpl_int_ = &t1;
            operator_eq_10(_x, &u2)
        })
    );
    let mut v1: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 7 };
    let mut v2: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 7 };
    let mut v3: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 8 };
    assert!(
        (unsafe {
            let _arg0: *const TmplDefaulted_int_ = &v1;
            operator_eq_13(_arg0, &v2)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const TmplDefaulted_int_ = &v1;
            operator_eq_13(_arg0, &v3)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const TmplDefaulted_int_ = &v1;
            operator_eq_13(_arg0, &v3)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
