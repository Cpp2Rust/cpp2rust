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
pub struct S {
    #[offset(0)]
    pub v: i32,
}
operators!(
    S,
    unary_plus = |__return, __lhs| -> S {
        __return.write(({ operator_pos_0((__lhs).clone()) }));
    },
    unary_minus = |__return, __lhs| -> S {
        __return.write(({ operator_neg_1((__lhs).clone()) }));
    },
    prefix_increment =
        |__lhs| -> LvalueRef<S> { (LvalueRef::bind(({ operator_inc_2((__lhs).clone(),) }))) },
    postfix_increment = |__return, __lhs| -> S {
        __return.write(({ operator_post_inc_3((__lhs).clone(), 0) }));
    },
    prefix_decrement =
        |__lhs| -> LvalueRef<S> { (LvalueRef::bind(({ operator_dec_4((__lhs).clone(),) }))) },
    postfix_decrement = |__return, __lhs| -> S {
        __return.write(({ operator_post_dec_5((__lhs).clone(), 0) }));
    },
    multiplication = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_mul_6((__lhs).clone(), (__rhs).clone()) }));
    },
    division = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_div_7((__lhs).clone(), (__rhs).clone()) }));
    },
    remainder = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_rem_8((__lhs).clone(), (__rhs).clone()) }));
    },
    addition = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_add_9((__lhs).clone(), (__rhs).clone()) }));
    },
    subtraction = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_sub_10((__lhs).clone(), (__rhs).clone()) }));
    },
);
operators!(
    S,
    i32,
    addition = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_add_11((__lhs).clone(), (__rhs.read())) }));
    },
);
operators!(
    i32,
    S,
    addition = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_add_12((__lhs.read()), (__rhs).clone()) }));
    },
);
pub fn operator_add_9(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } + { b.with(|__s| __s.v) }),
    };
}
pub fn operator_sub_10(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } - { b.with(|__s| __s.v) }),
    };
}
pub fn operator_mul_6(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } * { b.with(|__s| __s.v) }),
    };
}
pub fn operator_div_7(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } / { b.with(|__s| __s.v) }),
    };
}
pub fn operator_rem_8(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } % { b.with(|__s| __s.v) }),
    };
}
pub fn operator_pos_0(a: Ptr<S>) -> S {
    return S {
        v: a.with(|__s| __s.v),
    };
}
pub fn operator_neg_1(a: Ptr<S>) -> S {
    return S {
        v: -a.with(|__s| __s.v),
    };
}
pub fn operator_inc_2(a: Ptr<S>) -> Ptr<S> {
    field!(a, v).with_mut(|__v| {
        __v.prefix_inc();
    });
    return (a).clone();
}
pub fn operator_post_inc_3(a: Ptr<S>, mut _a1: i32) -> S {
    let mut old: S = (*a.upgrade().deref());
    field!(a, v).with_mut(|__v| {
        __v.prefix_inc();
    });
    return old;
}
pub fn operator_dec_4(a: Ptr<S>) -> Ptr<S> {
    field!(a, v).with_mut(|__v| {
        __v.prefix_dec();
    });
    return (a).clone();
}
pub fn operator_post_dec_5(a: Ptr<S>, mut _a1: i32) -> S {
    let mut old: S = (*a.upgrade().deref());
    field!(a, v).with_mut(|__v| {
        __v.prefix_dec();
    });
    return old;
}
pub fn operator_add_11(a: Ptr<S>, mut b: i32) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } + { b }),
    };
}
pub fn operator_add_12(mut a: i32, b: Ptr<S>) -> S {
    return S {
        v: ({ a } + { b.with(|__s| __s.v) }),
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 7 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    {
        temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_0 = Rc::new(RefCell::new(
                    ({ operator_add_9(a.as_pointer(), b.as_pointer(),) })
                ))
            )
            .with(|__s| __s.v)
                == 9)
        )
    };
    {
        temporary!(__tmp_1: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_1 = Rc::new(RefCell::new(
                    ({ operator_sub_10(a.as_pointer(), b.as_pointer(),) })
                ))
            )
            .with(|__s| __s.v)
                == 5)
        )
    };
    {
        temporary!(__tmp_2: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    ({ operator_mul_6(a.as_pointer(), b.as_pointer(),) })
                ))
            )
            .with(|__s| __s.v)
                == 14)
        )
    };
    {
        temporary!(__tmp_3: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_3 = Rc::new(RefCell::new(
                    ({ operator_div_7(a.as_pointer(), b.as_pointer(),) })
                ))
            )
            .with(|__s| __s.v)
                == 3)
        )
    };
    {
        temporary!(__tmp_4: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_4 = Rc::new(RefCell::new(
                    ({ operator_rem_8(a.as_pointer(), b.as_pointer(),) })
                ))
            )
            .with(|__s| __s.v)
                == 1)
        )
    };
    {
        temporary!(__tmp_5: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(__tmp_5 = Rc::new(RefCell::new(({ operator_pos_0(a.as_pointer(),) }))))
                .with(|__s| __s.v)
                == 7)
        )
    };
    {
        temporary!(__tmp_6: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(__tmp_6 = Rc::new(RefCell::new(({ operator_neg_1(a.as_pointer(),) }))))
                .with(|__s| __s.v)
                == -7_i32)
        )
    };
    assert!((({ operator_inc_2(a.as_pointer(),) }).with(|__s| (__s).v) == 8));
    {
        temporary!(__tmp_7: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_7 = Rc::new(RefCell::new(({ operator_post_inc_3(a.as_pointer(), 0,) })))
            )
            .with(|__s| __s.v)
                == 8)
        )
    };
    assert!(({ (*a.borrow()).v } == 9));
    assert!((({ operator_dec_4(a.as_pointer(),) }).with(|__s| (__s).v) == 8));
    {
        temporary!(__tmp_8: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_8 = Rc::new(RefCell::new(({ operator_post_dec_5(a.as_pointer(), 0,) })))
            )
            .with(|__s| __s.v)
                == 8)
        )
    };
    assert!(({ (*a.borrow()).v } == 7));
    {
        temporary!(__tmp_9: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_9 = Rc::new(RefCell::new(({ operator_add_11(a.as_pointer(), 1,) })))
            )
            .with(|__s| __s.v)
                == 8)
        )
    };
    {
        temporary!(__tmp_10: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_10 = Rc::new(RefCell::new(({ operator_add_12(1, a.as_pointer(),) })))
            )
            .with(|__s| __s.v)
                == 8)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
