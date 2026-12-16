extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct X {
    #[offset(0)]
    pub v: i32,
}
operators!(
    X,
    equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                operator_eq_0({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        (({
            operator_eq_0({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0)
    },
    not_equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                operator_ne_1({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    },
    is_not_equal = |__lhs, __rhs| {
        (({
            operator_ne_1({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0)
    },
    less = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                operator_lt_2({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    },
    is_less = |__lhs, __rhs| {
        (({
            operator_lt_2({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0)
    },
    greater = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                operator_gt_3({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    },
    is_greater = |__lhs, __rhs| {
        (({
            operator_gt_3({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0)
    },
    less_equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                operator_le_4({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    },
    is_less_equal = |__lhs, __rhs| {
        (({
            operator_le_4({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0)
    },
    greater_equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                operator_ge_5({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    },
    is_greater_equal = |__lhs, __rhs| {
        (({
            operator_ge_5({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0)
    },
);
pub fn operator_eq_0(mut a: X, mut b: X) -> i32 {
    return if (a.v == b.v) { 2 } else { 0 };
}
pub fn operator_ne_1(mut a: X, mut b: X) -> i32 {
    return if (a.v != b.v) { 3 } else { 0 };
}
pub fn operator_lt_2(mut a: X, mut b: X) -> i32 {
    return if (a.v < b.v) { 4 } else { 0 };
}
pub fn operator_gt_3(mut a: X, mut b: X) -> i32 {
    return if (a.v > b.v) { 5 } else { 0 };
}
pub fn operator_le_4(mut a: X, mut b: X) -> i32 {
    return if (a.v <= b.v) { 6 } else { 0 };
}
pub fn operator_ge_5(mut a: X, mut b: X) -> i32 {
    return if (a.v >= b.v) { 7 } else { 0 };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Result {
    #[offset(0)]
    pub r: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Custom {
    #[offset(0)]
    pub v: i32,
}
impl Custom {
    pub fn operator_cmp(this: LvalueRef<Const<Custom>>, o: LvalueRef<Const<Custom>>) -> Result {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return Result {
            r: ({ this.with(|__s| __s.v) } - { o.with(|__s| __s.v) }),
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Mixed {
    #[offset(0)]
    pub v: i32,
}
impl Mixed {
    pub fn operator_cmp(this: LvalueRef<Const<Mixed>>, o: LvalueRef<Const<Mixed>>) -> Result {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return Result {
            r: ({ this.with(|__s| __s.v) } - { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_lt(this: LvalueRef<Const<Mixed>>, o: LvalueRef<Const<Mixed>>) -> i32 {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return if ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) }) {
            8
        } else {
            0
        };
    }
    pub fn operator_eq(this: LvalueRef<Const<Mixed>>, o: LvalueRef<Const<Mixed>>) -> i32 {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return if ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) }) {
            9
        } else {
            0
        };
    }
}
operators!(
    Mixed,
    equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                Mixed::operator_eq(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        (({
            Mixed::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        }) != 0)
    },
    less = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                Mixed::operator_lt(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    is_less = |__lhs, __rhs| {
        (({
            Mixed::operator_lt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        }) != 0)
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, bool)]
#[byte_size(1)]
pub struct MyBool {
    #[offset(0)]
    pub value: bool,
}
impl MyBool {
    pub fn constructor_1(this: Ptr<Self>, mut v: bool) {
        field!(this, value).write(v);
    }
    pub fn to_bool(this: LvalueRef<Const<MyBool>>) -> bool {
        let this = this.as_pointer();
        return this.with(|__s| __s.value);
    }
}
operators!(
    MyBool,
    is_equal = |__lhs, __rhs| {
        ({ (({ MyBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } == {
            (({ MyBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ (({ MyBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } != {
            (({ MyBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    is_less = |__lhs, __rhs| {
        ({ (({ MyBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } < {
            (({ MyBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ (({ MyBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } > {
            (({ MyBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ (({ MyBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } <= {
            (({ MyBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ (({ MyBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } >= {
            (({ MyBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ MyBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32),
            &(({ MyBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32),
        ))
    },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Boolish {
    #[offset(0)]
    pub v: i32,
}
operators!(
    Boolish,
    equal = |__return, __lhs, __rhs| -> MyBool {
        __return.write(
            ({
                operator_eq_6({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        {
            temporary!(__tmp_0: Value<MyBool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                MyBool::to_bool(LvalueRef::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(
                        ({
                            operator_eq_6({ (*__lhs.upgrade().deref()) }, {
                                (*__rhs.upgrade().deref())
                            })
                        })
                    ))
                )))
            })
        }
    },
    less = |__return, __lhs, __rhs| -> MyBool {
        __return.write(
            ({
                operator_lt_7({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    },
    is_less = |__lhs, __rhs| {
        {
            temporary!(__tmp_1: Value<MyBool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                MyBool::to_bool(LvalueRef::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new(
                        ({
                            operator_lt_7({ (*__lhs.upgrade().deref()) }, {
                                (*__rhs.upgrade().deref())
                            })
                        })
                    ))
                )))
            })
        }
    },
);
pub fn operator_eq_6(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let __v: Value<MyBool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        MyBool::constructor_1(__v.as_pointer(), (a.v == b.v));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_lt_7(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let __v: Value<MyBool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        MyBool::constructor_1(__v.as_pointer(), (a.v < b.v));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, bool)]
#[byte_size(1)]
pub struct RefBool {
    #[offset(0)]
    pub value: bool,
}
impl RefBool {
    pub fn constructor_1(this: Ptr<Self>, mut v: bool) {
        field!(this, value).write(v);
    }
    pub fn to_bool(this: LvalueRef<Const<RefBool>>) -> bool {
        let this = this.as_pointer();
        return this.with(|__s| __s.value);
    }
}
operators!(
    RefBool,
    is_equal = |__lhs, __rhs| {
        ({ (({ RefBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } == {
            (({ RefBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ (({ RefBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } != {
            (({ RefBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    is_less = |__lhs, __rhs| {
        ({ (({ RefBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } < {
            (({ RefBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ (({ RefBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } > {
            (({ RefBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ (({ RefBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } <= {
            (({ RefBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ (({ RefBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32) } >= {
            (({ RefBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32)
        })
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ RefBool::to_bool(LvalueRef::bind((__lhs).clone())) }) as i32),
            &(({ RefBool::to_bool(LvalueRef::bind((__rhs).clone())) }) as i32),
        ))
    },
);
thread_local!(
    pub static ref_true_8: Value<RefBool> = Rc::new(RefCell::new({
        let __v: Value<RefBool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        RefBool::constructor_1(__v.as_pointer(), true);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct RefInt {
    #[offset(0)]
    pub v: i32,
}
impl RefInt {
    pub fn operator_eq(
        this: LvalueRef<Const<RefInt>>,
        _a0: LvalueRef<Const<RefInt>>,
    ) -> LvalueRef<RefBool> {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return LvalueRef::bind(ref_true_8.with(|v| v.as_pointer()));
    }
}
operators!(
    RefInt,
    equal = |__return, __lhs, __rhs| -> LvalueRef<RefBool> {
        __return.write(LvalueRef::bind(
            ({
                RefInt::operator_eq(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            })
            .as_pointer(),
        ));
    },
    is_equal = |__lhs, __rhs| {
        ({
            RefBool::to_bool(LvalueRef::bind(
                ({
                    RefInt::operator_eq(
                        LvalueRef::bind((__lhs).clone()),
                        LvalueRef::bind((__rhs).clone()),
                    )
                })
                .as_pointer(),
            ))
        })
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: X = X { v: 1 };
    let mut b: X = X { v: 2 };
    let mut c: X = X { v: 1 };
    assert!((({ operator_eq_0(a, c,) }) == 2));
    assert!((({ operator_eq_0(a, b,) }) == 0));
    assert!((({ operator_ne_1(a, b,) }) == 3));
    assert!((({ operator_lt_2(a, b,) }) == 4));
    assert!((({ operator_gt_3(b, a,) }) == 5));
    assert!((({ operator_le_4(a, c,) }) == 6));
    assert!((({ operator_ge_5(a, c,) }) == 7));
    let xs: Value<Box<[X]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        X { v: 3 },
        X { v: 1 },
        X { v: 2 },
    ])));
    {
        temporary!(__tmp_2: Value<Ptr< X > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Ptr< X > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_2 = Rc::new(RefCell::new(xs.decay())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_3 = Rc::new(RefCell::new(xs.decay().offset((3) as isize)))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<X> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (({ (*xs.borrow())[(0) as usize].v } == 1) && ({ (*xs.borrow())[(1) as usize].v } == 2))
            && ({ (*xs.borrow())[(2) as usize].v } == 3)
    );
    let p: Value<Custom> = Rc::new(RefCell::new(Custom { v: 5 }));
    let q: Value<Custom> = Rc::new(RefCell::new(Custom { v: 2 }));
    let mut r: Result = ({
        Custom::operator_cmp(
            LvalueRef::bind(p.as_pointer()),
            LvalueRef::bind(q.as_pointer()),
        )
    });
    assert!((r.r == 3));
    let m: Value<Mixed> = Rc::new(RefCell::new(Mixed { v: 4 }));
    let n: Value<Mixed> = Rc::new(RefCell::new(Mixed { v: 4 }));
    assert!(
        (({
            Mixed::operator_eq(
                LvalueRef::bind(m.as_pointer()),
                LvalueRef::bind(n.as_pointer()),
            )
        }) == 9)
    );
    assert!(
        ({
            ({
                Mixed::operator_cmp(
                    LvalueRef::bind(m.as_pointer()),
                    LvalueRef::bind(n.as_pointer()),
                )
            })
            .r
        } == 0)
    );
    let ms: Value<Box<[Mixed]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Mixed { v: 6 },
        Mixed { v: 4 },
        Mixed { v: 5 },
    ])));
    {
        temporary!(__tmp_4: Value<Ptr< Mixed > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Ptr< Mixed > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_4 = Rc::new(RefCell::new(ms.decay())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_5 = Rc::new(RefCell::new(ms.decay().offset((3) as isize)))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Mixed> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (({ (*ms.borrow())[(0) as usize].v } == 4) && ({ (*ms.borrow())[(1) as usize].v } == 5))
            && ({ (*ms.borrow())[(2) as usize].v } == 6)
    );
    assert!(
        (({
            Mixed::operator_lt(
                LvalueRef::bind(ms.decay().offset(0)),
                LvalueRef::bind(ms.decay().offset(1)),
            )
        }) == 8)
    );
    let mut b1: Boolish = Boolish { v: 1 };
    let mut b2: Boolish = Boolish { v: 2 };
    {
        temporary!(__tmp_6: Value<MyBool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                MyBool::to_bool(LvalueRef::bind(temporary!(
                    __tmp_6 = Rc::new(RefCell::new(({ operator_eq_6(b1, Boolish { v: 1 },) })))
                )))
            })
        )
    };
    {
        temporary!(__tmp_7: Value<MyBool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            !({
                MyBool::to_bool(LvalueRef::bind(temporary!(
                    __tmp_7 = Rc::new(RefCell::new(({ operator_lt_7(b2, b1,) })))
                )))
            })
        )
    };
    let mut lt: MyBool = ({ operator_lt_7(b1, b2) });
    assert!(lt.value);
    let bs: Value<Box<[Boolish]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Boolish { v: 3 },
        Boolish { v: 1 },
        Boolish { v: 2 },
    ])));
    {
        temporary!(__tmp_8: Value<Ptr< Boolish > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Ptr< Boolish > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_8 = Rc::new(RefCell::new(bs.decay())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_9 = Rc::new(RefCell::new(bs.decay().offset((3) as isize)))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Boolish> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
            reorder(__order, __at);
        }
    };
    assert!(
        (({ (*bs.borrow())[(0) as usize].v } == 1) && ({ (*bs.borrow())[(1) as usize].v } == 2))
            && ({ (*bs.borrow())[(2) as usize].v } == 3)
    );
    let ri1: Value<RefInt> = Rc::new(RefCell::new(RefInt { v: 1 }));
    let ri2: Value<RefInt> = Rc::new(RefCell::new(RefInt { v: 2 }));
    assert!(
        ({
            RefBool::to_bool(LvalueRef::bind(
                ({
                    RefInt::operator_eq(
                        LvalueRef::bind(ri1.as_pointer()),
                        LvalueRef::bind(ri2.as_pointer()),
                    )
                })
                .as_pointer(),
            ))
        })
    );
    let ris: Value<Box<[RefInt]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        RefInt { v: 1 },
        RefInt { v: 2 },
    ])));
    {
        temporary!(__tmp_10: Value<Ptr< RefInt > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<Ptr< RefInt > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                let __v: Value<Ptr<RefInt>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    let __it = (temporary!(__tmp_10 = Rc::new(RefCell::new(ris.decay()))))
                        .bind_parameter_object();
                    let __last = (temporary!(
                        __tmp_11 = Rc::new(RefCell::new(ris.decay().offset((2) as isize)))
                    ))
                    .bind_parameter_object();
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                            .as_pointer()
                            .bind_lvalue_const(),
                        ri2.as_pointer().clone().bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    MoveConstructible::move_constructor(
                        (__v.as_pointer()),
                        __it.as_pointer().bind_rvalue(),
                    );
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            } == ris.decay())
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = ref_true_8.with(|_| ());
}
