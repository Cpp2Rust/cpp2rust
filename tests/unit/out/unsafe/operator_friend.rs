#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn operator_eq_0(_a0: *const Defaulted, _a1: *const Defaulted) -> bool {
    return (((*_a0).a) == ((*_a1).a)) && (((*_a0).b) == ((*_a1).b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Defaulted {
    pub a: i32,
    pub b: i32,
}
operators!(
    Defaulted,
    is_equal = |__lhs, __rhs| {
        ({
            let _arg0: *const Defaulted = __lhs;
            operator_eq_0(_arg0, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _arg0: *const Defaulted = __lhs;
            operator_eq_0(_arg0, __rhs)
        })
    },
);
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
    return (libcc2rs::STRONG_ORDERING_EQUAL);
}
pub unsafe fn operator_eq_2(_a0: *const DefaultedOrd, _a1: *const DefaultedOrd) -> bool {
    return (((*_a0).a) == ((*_a1).a));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct DefaultedOrd {
    pub a: i32,
}
operators!(
    DefaultedOrd,
    is_equal = |__lhs, __rhs| {
        ({
            let _arg0: *const DefaultedOrd = __lhs;
            operator_eq_2(_arg0, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _arg0: *const DefaultedOrd = __lhs;
            operator_eq_2(_arg0, __rhs)
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            let _arg0: *const DefaultedOrd = __lhs;
            operator_cmp_1(_arg0, __rhs)
        })
    },
);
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Inline {
    pub a: i32,
}
operators!(
    Inline,
    is_equal = |__lhs, __rhs| {
        ({
            let _x: *const Inline = __lhs;
            operator_eq_3(_x, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _x: *const Inline = __lhs;
            operator_eq_3(_x, __rhs)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _x: *const Inline = __lhs;
            operator_lt_4(_x, __rhs)
        })
    },
    addition = |__return, __lhs, __rhs| -> Inline {
        __return.write(
            ({
                let _x: *const Inline = __lhs;
                operator_add_5(_x, __rhs)
            }),
        );
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct OutOfLine {
    pub a: i32,
}
operators!(
    OutOfLine,
    is_equal = |__lhs, __rhs| {
        ({
            let _x: *const OutOfLine = __lhs;
            operator_eq_6(_x, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            let _x: *const OutOfLine = __lhs;
            operator_ne_7(_x, __rhs)
        })
    },
);
pub unsafe fn operator_eq_6(x: *const OutOfLine, y: *const OutOfLine) -> bool {
    return (((*x).a) == ((*y).a));
}
pub unsafe fn operator_ne_7(x: *const OutOfLine, y: *const OutOfLine) -> bool {
    return !({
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Tmpl_int_ {
    pub v: i32,
}
operators!(
    Tmpl_int_,
    is_equal = |__lhs, __rhs| {
        ({
            let _x: *const Tmpl_int_ = __lhs;
            operator_eq_8(_x, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _x: *const Tmpl_int_ = __lhs;
            operator_eq_8(_x, __rhs)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _x: *const Tmpl_int_ = __lhs;
            operator_lt_9(_x, __rhs)
        })
    },
);
pub unsafe fn operator_eq_11(x: *const Tmpl_long_, y: *const Tmpl_long_) -> bool {
    return (((*x).v) == ((*y).v));
}
pub unsafe fn operator_lt_12(x: *const Tmpl_long_, y: *const Tmpl_long_) -> bool {
    return (((*x).v) < ((*y).v));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Tmpl_long_ {
    pub v: i64,
}
operators!(
    Tmpl_long_,
    is_equal = |__lhs, __rhs| {
        ({
            let _x: *const Tmpl_long_ = __lhs;
            operator_eq_11(_x, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _x: *const Tmpl_long_ = __lhs;
            operator_eq_11(_x, __rhs)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _x: *const Tmpl_long_ = __lhs;
            operator_lt_12(_x, __rhs)
        })
    },
);
pub unsafe fn operator_eq_13(
    _a0: *const TmplDefaulted_int_,
    _a1: *const TmplDefaulted_int_,
) -> bool {
    return (((*_a0).v) == ((*_a1).v));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct TmplDefaulted_int_ {
    pub v: i32,
}
operators!(
    TmplDefaulted_int_,
    is_equal = |__lhs, __rhs| {
        ({
            let _arg0: *const TmplDefaulted_int_ = __lhs;
            operator_eq_13(_arg0, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _arg0: *const TmplDefaulted_int_ = __lhs;
            operator_eq_13(_arg0, __rhs)
        })
    },
);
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
        ({
            let _arg0: *const Defaulted = &raw const d1;
            operator_eq_0(_arg0, &raw const d2)
        })
    );
    assert!(
        !({
            let _arg0: *const Defaulted = &raw const d1;
            operator_eq_0(_arg0, &raw const d3)
        })
    );
    assert!(
        !({
            let _arg0: *const Defaulted = &raw const d1;
            operator_eq_0(_arg0, &raw const d3)
        })
    );
    let mut o1: DefaultedOrd = DefaultedOrd { a: 1 };
    let mut o2: DefaultedOrd = DefaultedOrd { a: 2 };
    assert!(libcc2rs::is_lt(
        ({
            let _arg0: *const DefaultedOrd = &raw const o1;
            operator_cmp_1(_arg0, &raw const o2)
        })
    ));
    assert!(libcc2rs::is_gt(
        ({
            let _arg0: *const DefaultedOrd = &raw const o2;
            operator_cmp_1(_arg0, &raw const o1)
        })
    ));
    assert!(
        ({
            let _arg0: *const DefaultedOrd = &raw const o1;
            let _arg1: *const DefaultedOrd = &raw const o1;
            operator_eq_2(_arg0, _arg1)
        })
    );
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            ({
                let _arg0: *const DefaultedOrd = &raw const o1;
                operator_cmp_1(_arg0, &raw const o2)
            }),
        );
        let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let mut i1: Inline = Inline { a: 1 };
    let mut i2: Inline = Inline { a: 2 };
    let mut i3: Inline = Inline { a: 1 };
    assert!(
        ({
            let _x: *const Inline = &raw const i1;
            operator_eq_3(_x, &raw const i3)
        })
    );
    assert!(
        !({
            let _x: *const Inline = &raw const i1;
            operator_eq_3(_x, &raw const i2)
        })
    );
    assert!(
        ({
            let _x: *const Inline = &raw const i1;
            operator_lt_4(_x, &raw const i2)
        })
    );
    assert!(
        !({
            let _x: *const Inline = &raw const i2;
            operator_lt_4(_x, &raw const i1)
        })
    );
    {
        temporary!(__tmp_0: Inline = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Inline = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_0 = ({
                        let _x: *const Inline = &raw const i1;
                        operator_add_5(_x, &raw const i2)
                    })
                );
                temporary!(__tmp_1 = Inline { a: 3 });
                operator_eq_3(&raw mut __tmp_0, &raw mut __tmp_1)
            })
        )
    };
    let mut f1: OutOfLine = OutOfLine { a: 4 };
    let mut f2: OutOfLine = OutOfLine { a: 4 };
    let mut f3: OutOfLine = OutOfLine { a: 5 };
    assert!(
        ({
            let _x: *const OutOfLine = &raw const f1;
            operator_eq_6(_x, &raw const f2)
        })
    );
    assert!(
        ({
            let _x: *const OutOfLine = &raw const f1;
            operator_ne_7(_x, &raw const f3)
        })
    );
    assert!(
        !({
            let _x: *const OutOfLine = &raw const f1;
            operator_eq_6(_x, &raw const f3)
        })
    );
    let mut t1: Tmpl_int_ = Tmpl_int_ { v: 1 };
    let mut t2: Tmpl_int_ = Tmpl_int_ { v: 2 };
    let mut t3: Tmpl_int_ = Tmpl_int_ { v: 1 };
    assert!(
        ({
            let _x: *const Tmpl_int_ = &raw const t1;
            operator_eq_8(_x, &raw const t3)
        })
    );
    assert!(
        !({
            let _x: *const Tmpl_int_ = &raw const t1;
            operator_eq_8(_x, &raw const t2)
        })
    );
    assert!(
        ({
            let _x: *const Tmpl_int_ = &raw const t1;
            operator_lt_9(_x, &raw const t2)
        })
    );
    let mut u1: Tmpl_long_ = Tmpl_long_ { v: 1_i64 };
    let mut u2: Tmpl_long_ = Tmpl_long_ { v: 2_i64 };
    assert!(
        ({
            let _x: *const Tmpl_int_ = &raw const t1;
            operator_eq_10(_x, &raw const u1)
        })
    );
    assert!(
        !({
            let _x: *const Tmpl_int_ = &raw const t1;
            operator_eq_10(_x, &raw const u2)
        })
    );
    let mut v1: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 7 };
    let mut v2: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 7 };
    let mut v3: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 8 };
    assert!(
        ({
            let _arg0: *const TmplDefaulted_int_ = &raw const v1;
            operator_eq_13(_arg0, &raw const v2)
        })
    );
    assert!(
        !({
            let _arg0: *const TmplDefaulted_int_ = &raw const v1;
            operator_eq_13(_arg0, &raw const v3)
        })
    );
    assert!(
        !({
            let _arg0: *const TmplDefaulted_int_ = &raw const v1;
            operator_eq_13(_arg0, &raw const v3)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
