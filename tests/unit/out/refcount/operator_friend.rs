extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_eq_0(_a0: LvalueRef<Const<Defaulted>>, _a1: LvalueRef<Const<Defaulted>>) -> bool {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.as_pointer();
    return ({ _a0.with(|__s| __s.a) } == { _a1.with(|__s| __s.a) })
        && ({ _a0.with(|__s| __s.b) } == { _a1.with(|__s| __s.b) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Defaulted {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
operators!(
    Defaulted,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_0(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            operator_eq_0(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn operator_cmp_1(
    _a0: LvalueRef<Const<DefaultedOrd>>,
    _a1: LvalueRef<Const<DefaultedOrd>>,
) -> libcc2rs::StrongOrdering {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.as_pointer();
    {
        let cmp: Value<libcc2rs::StrongOrdering> =
            Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&(_a0.with(|__s| __s.a)), &(_a1.with(|__s| __s.a))),
            )));
        if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
            return (*cmp.borrow_mut());
        }
    }
    return (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
        .as_pointer()
        .upgrade()
        .deref());
}
pub fn operator_eq_2(
    _a0: LvalueRef<Const<DefaultedOrd>>,
    _a1: LvalueRef<Const<DefaultedOrd>>,
) -> bool {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.as_pointer();
    return ({ _a0.with(|__s| __s.a) } == { _a1.with(|__s| __s.a) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct DefaultedOrd {
    #[offset(0)]
    pub a: i32,
}
operators!(
    DefaultedOrd,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_2(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            operator_eq_2(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                operator_cmp_1(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                operator_cmp_1(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                operator_cmp_1(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                operator_cmp_1(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            operator_cmp_1(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn operator_eq_3(x: LvalueRef<Const<Inline>>, y: LvalueRef<Const<Inline>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) });
}
pub fn operator_lt_4(x: LvalueRef<Const<Inline>>, y: LvalueRef<Const<Inline>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.a) } < { y.with(|__s| __s.a) });
}
pub fn operator_add_5(x: LvalueRef<Const<Inline>>, y: LvalueRef<Const<Inline>>) -> Inline {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return Inline {
        a: ({ x.with(|__s| __s.a) } + { y.with(|__s| __s.a) }),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Inline {
    #[offset(0)]
    pub a: i32,
}
operators!(
    Inline,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_3(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            operator_eq_3(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            operator_lt_4(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    addition = |__return, __lhs, __rhs| -> Inline {
        __return.write(
            ({
                operator_add_5(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct OutOfLine {
    #[offset(0)]
    pub a: i32,
}
operators!(
    OutOfLine,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_6(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            operator_ne_7(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn operator_eq_6(x: LvalueRef<Const<OutOfLine>>, y: LvalueRef<Const<OutOfLine>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) });
}
pub fn operator_ne_7(x: LvalueRef<Const<OutOfLine>>, y: LvalueRef<Const<OutOfLine>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return !({ operator_eq_6(LvalueRef::bind((x).clone()), LvalueRef::bind((y).clone())) });
}
pub fn operator_eq_8(x: LvalueRef<Const<Tmpl_int_>>, y: LvalueRef<Const<Tmpl_int_>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.v) } == { y.with(|__s| __s.v) });
}
pub fn operator_lt_9(x: LvalueRef<Const<Tmpl_int_>>, y: LvalueRef<Const<Tmpl_int_>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.v) } < { y.with(|__s| __s.v) });
}
pub fn operator_eq_10(x: LvalueRef<Const<Tmpl_int_>>, y: LvalueRef<Const<Tmpl_long_>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ (x.with(|__s| __s.v) as i64) } == { y.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Tmpl_int_ {
    #[offset(0)]
    pub v: i32,
}
operators!(
    Tmpl_int_,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_8(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            operator_eq_8(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            operator_lt_9(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn operator_eq_11(x: LvalueRef<Const<Tmpl_long_>>, y: LvalueRef<Const<Tmpl_long_>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.v) } == { y.with(|__s| __s.v) });
}
pub fn operator_lt_12(x: LvalueRef<Const<Tmpl_long_>>, y: LvalueRef<Const<Tmpl_long_>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.v) } < { y.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Tmpl_long_ {
    #[offset(0)]
    pub v: i64,
}
operators!(
    Tmpl_long_,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_11(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            operator_eq_11(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            operator_lt_12(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn operator_eq_13(
    _a0: LvalueRef<Const<TmplDefaulted_int_>>,
    _a1: LvalueRef<Const<TmplDefaulted_int_>>,
) -> bool {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.as_pointer();
    return ({ _a0.with(|__s| __s.v) } == { _a1.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct TmplDefaulted_int_ {
    #[offset(0)]
    pub v: i32,
}
operators!(
    TmplDefaulted_int_,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_13(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            operator_eq_13(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let d1: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 2 }));
    let d2: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 2 }));
    let d3: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 3 }));
    assert!(
        ({
            operator_eq_0(
                LvalueRef::bind(d1.as_pointer()),
                LvalueRef::bind(d2.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_eq_0(
                LvalueRef::bind(d1.as_pointer()),
                LvalueRef::bind(d3.as_pointer()),
            )
        }))
    );
    assert!(
        (!({
            operator_eq_0(
                LvalueRef::bind(d1.as_pointer()),
                LvalueRef::bind(d3.as_pointer()),
            )
        }))
    );
    let o1: Value<DefaultedOrd> = Rc::new(RefCell::new(DefaultedOrd { a: 1 }));
    let o2: Value<DefaultedOrd> = Rc::new(RefCell::new(DefaultedOrd { a: 2 }));
    assert!(
        (libcc2rs::is_lt(
            ({
                operator_cmp_1(
                    LvalueRef::bind(o1.as_pointer()),
                    LvalueRef::bind(o2.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                operator_cmp_1(
                    LvalueRef::bind(o2.as_pointer()),
                    LvalueRef::bind(o1.as_pointer()),
                )
            })
        ))
    );
    assert!(
        ({
            operator_eq_2(
                LvalueRef::bind(o1.as_pointer()),
                LvalueRef::bind(o1.as_pointer()),
            )
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    operator_cmp_1(
                        LvalueRef::bind(o1.as_pointer()),
                        LvalueRef::bind(o2.as_pointer()),
                    )
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::strong_ordering_less().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    let i1: Value<Inline> = Rc::new(RefCell::new(Inline { a: 1 }));
    let i2: Value<Inline> = Rc::new(RefCell::new(Inline { a: 2 }));
    let i3: Value<Inline> = Rc::new(RefCell::new(Inline { a: 1 }));
    assert!(
        ({
            operator_eq_3(
                LvalueRef::bind(i1.as_pointer()),
                LvalueRef::bind(i3.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_eq_3(
                LvalueRef::bind(i1.as_pointer()),
                LvalueRef::bind(i2.as_pointer()),
            )
        }))
    );
    assert!(
        ({
            operator_lt_4(
                LvalueRef::bind(i1.as_pointer()),
                LvalueRef::bind(i2.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_lt_4(
                LvalueRef::bind(i2.as_pointer()),
                LvalueRef::bind(i1.as_pointer()),
            )
        }))
    );
    {
        temporary!(__tmp_0: Value<Inline > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Inline > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(
                        ({
                            operator_add_5(
                                LvalueRef::bind(i1.as_pointer()),
                                LvalueRef::bind(i2.as_pointer()),
                            )
                        })
                    ))
                );
                temporary!(__tmp_1 = Rc::new(RefCell::new(Inline { a: 3 })));
                operator_eq_3(
                    LvalueRef::bind(__tmp_0.as_pointer()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        )
    };
    let f1: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 4 }));
    let f2: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 4 }));
    let f3: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 5 }));
    assert!(
        ({
            operator_eq_6(
                LvalueRef::bind(f1.as_pointer()),
                LvalueRef::bind(f2.as_pointer()),
            )
        })
    );
    assert!(
        ({
            operator_ne_7(
                LvalueRef::bind(f1.as_pointer()),
                LvalueRef::bind(f3.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_eq_6(
                LvalueRef::bind(f1.as_pointer()),
                LvalueRef::bind(f3.as_pointer()),
            )
        }))
    );
    let t1: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 1 }));
    let t2: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 2 }));
    let t3: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 1 }));
    assert!(
        ({
            operator_eq_8(
                LvalueRef::bind(t1.as_pointer()),
                LvalueRef::bind(t3.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_eq_8(
                LvalueRef::bind(t1.as_pointer()),
                LvalueRef::bind(t2.as_pointer()),
            )
        }))
    );
    assert!(
        ({
            operator_lt_9(
                LvalueRef::bind(t1.as_pointer()),
                LvalueRef::bind(t2.as_pointer()),
            )
        })
    );
    let u1: Value<Tmpl_long_> = Rc::new(RefCell::new(Tmpl_long_ { v: 1_i64 }));
    let u2: Value<Tmpl_long_> = Rc::new(RefCell::new(Tmpl_long_ { v: 2_i64 }));
    assert!(
        ({
            operator_eq_10(
                LvalueRef::bind(t1.as_pointer()),
                LvalueRef::bind(u1.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_eq_10(
                LvalueRef::bind(t1.as_pointer()),
                LvalueRef::bind(u2.as_pointer()),
            )
        }))
    );
    let v1: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 7 }));
    let v2: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 7 }));
    let v3: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 8 }));
    assert!(
        ({
            operator_eq_13(
                LvalueRef::bind(v1.as_pointer()),
                LvalueRef::bind(v2.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_eq_13(
                LvalueRef::bind(v1.as_pointer()),
                LvalueRef::bind(v3.as_pointer()),
            )
        }))
    );
    assert!(
        (!({
            operator_eq_13(
                LvalueRef::bind(v1.as_pointer()),
                LvalueRef::bind(v3.as_pointer()),
            )
        }))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
