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
impl S {
    pub fn operator_add_1(this: Ptr<Self>, o: LvalueRef<Const<S>>) -> S {
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } + { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_sub_2(this: Ptr<Self>, o: LvalueRef<Const<S>>) -> S {
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } - { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_mul(this: Ptr<Self>, o: LvalueRef<Const<S>>) -> S {
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } * { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_div(this: Ptr<Self>, o: LvalueRef<Const<S>>) -> S {
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } / { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_rem(this: Ptr<Self>, o: LvalueRef<Const<S>>) -> S {
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } % { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_pos_6(this: Ptr<Self>) -> S {
        return S {
            v: this.with(|__s| __s.v),
        };
    }
    pub fn operator_neg_7(this: Ptr<Self>) -> S {
        return S {
            v: -this.with(|__s| __s.v),
        };
    }
    pub fn operator_inc_8(this: Ptr<Self>) -> LvalueRef<S> {
        field!(this, v).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(this: Ptr<Self>, mut _a0: i32) -> S {
        let mut old: S = (*this.upgrade().deref());
        field!(this, v).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
    pub fn operator_dec_10(this: Ptr<Self>) -> LvalueRef<S> {
        field!(this, v).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_dec_11(this: Ptr<Self>, mut _a0: i32) -> S {
        let mut old: S = (*this.upgrade().deref());
        field!(this, v).with_mut(|__v| {
            __v.prefix_dec();
        });
        return old;
    }
}
operators!(
    S,
    unary_plus = |__return, __lhs| -> S {
        __return.write(({ S::operator_pos_6((__lhs).clone()) }));
    },
    unary_minus = |__return, __lhs| -> S {
        __return.write(({ S::operator_neg_7((__lhs).clone()) }));
    },
    prefix_increment = |__lhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ S::operator_inc_8((__lhs).clone()) }).as_pointer()))
    },
    postfix_increment = |__return, __lhs| -> S {
        __return.write(({ S::operator_post_inc_9((__lhs).clone(), 0) }));
    },
    prefix_decrement = |__lhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ S::operator_dec_10((__lhs).clone()) }).as_pointer()))
    },
    postfix_decrement = |__return, __lhs| -> S {
        __return.write(({ S::operator_post_dec_11((__lhs).clone(), 0) }));
    },
    multiplication = |__return, __lhs, __rhs| -> S {
        __return.write(({ S::operator_mul((__lhs).clone(), LvalueRef::bind((__rhs).clone())) }));
    },
    division = |__return, __lhs, __rhs| -> S {
        __return.write(({ S::operator_div((__lhs).clone(), LvalueRef::bind((__rhs).clone())) }));
    },
    remainder = |__return, __lhs, __rhs| -> S {
        __return.write(({ S::operator_rem((__lhs).clone(), LvalueRef::bind((__rhs).clone())) }));
    },
    addition = |__return, __lhs, __rhs| -> S {
        __return.write(({ S::operator_add_1((__lhs).clone(), LvalueRef::bind((__rhs).clone())) }));
    },
    subtraction = |__return, __lhs, __rhs| -> S {
        __return.write(({ S::operator_sub_2((__lhs).clone(), LvalueRef::bind((__rhs).clone())) }));
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 7 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    assert!(({ ({ S::operator_add_1(a.as_pointer(), LvalueRef::bind(b.as_pointer()),) }).v } == 9));
    assert!(({ ({ S::operator_sub_2(a.as_pointer(), LvalueRef::bind(b.as_pointer()),) }).v } == 5));
    assert!(({ ({ S::operator_mul(a.as_pointer(), LvalueRef::bind(b.as_pointer()),) }).v } == 14));
    assert!(({ ({ S::operator_div(a.as_pointer(), LvalueRef::bind(b.as_pointer()),) }).v } == 3));
    assert!(({ ({ S::operator_rem(a.as_pointer(), LvalueRef::bind(b.as_pointer()),) }).v } == 1));
    assert!(({ ({ S::operator_pos_6(a.as_pointer(),) }).v } == 7));
    assert!(({ ({ S::operator_neg_7(a.as_pointer(),) }).v } == -7_i32));
    assert!(
        (({ S::operator_inc_8(a.as_pointer(),) })
            .as_pointer()
            .with(|__s| (__s).v)
            == 8)
    );
    assert!(({ ({ S::operator_post_inc_9(a.as_pointer(), 0,) }).v } == 8));
    assert!(({ (*a.borrow()).v } == 9));
    assert!(
        (({ S::operator_dec_10(a.as_pointer(),) })
            .as_pointer()
            .with(|__s| (__s).v)
            == 8)
    );
    assert!(({ ({ S::operator_post_dec_11(a.as_pointer(), 0,) }).v } == 8));
    assert!(({ (*a.borrow()).v } == 7));
    assert!(
        (({ S::operator_inc_8((({ S::operator_inc_8(a.as_pointer(),) }).as_pointer()),) })
            .as_pointer()
            .with(|__s| (__s).v)
            == 9)
    );
    {
        temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                ({
                    temporary!(__tmp_0 = Rc::new(RefCell::new(S { v: 4 })));
                    S::operator_add_1(
                        temporary!(__tmp_1 = Rc::new(RefCell::new(S { v: 3 }))),
                        LvalueRef::bind(__tmp_0.as_pointer()),
                    )
                })
                .v
            } == 7)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
