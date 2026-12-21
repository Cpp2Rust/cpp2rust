#![feature(arbitrary_self_types)]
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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn operator_add_1(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } + { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_sub_2(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } - { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_mul(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } * { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_div(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } / { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_rem(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = self.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } % { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_pos_6(self: LvalueRef<Const<Self>>) -> S {
        let this = self.as_pointer();
        return S {
            v: this.with(|__s| __s.v),
        };
    }
    pub fn operator_neg_7(self: LvalueRef<Const<Self>>) -> S {
        let this = self.as_pointer();
        return S {
            v: -this.with(|__s| __s.v),
        };
    }
    pub fn operator_inc_8(self: LvalueRef<Self>) -> LvalueRef<S> {
        let this = self.as_pointer();
        field!(this, v).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(self: LvalueRef<Self>, mut _a0: i32) -> S {
        let this = self.as_pointer();
        let mut old: S = (*this.upgrade().deref());
        field!(this, v).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
    pub fn operator_dec_10(self: LvalueRef<Self>) -> LvalueRef<S> {
        let this = self.as_pointer();
        field!(this, v).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_dec_11(self: LvalueRef<Self>, mut _a0: i32) -> S {
        let this = self.as_pointer();
        let mut old: S = (*this.upgrade().deref());
        field!(this, v).with_mut(|__v| {
            __v.prefix_dec();
        });
        return old;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 7 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    assert!(
        ({
            ({
                a.as_pointer()
                    .bind_lvalue_const()
                    .operator_add_1(LvalueRef::bind(b.as_pointer()))
            })
            .v
        } == 9)
    );
    assert!(
        ({
            ({
                a.as_pointer()
                    .bind_lvalue_const()
                    .operator_sub_2(LvalueRef::bind(b.as_pointer()))
            })
            .v
        } == 5)
    );
    assert!(
        ({
            ({
                a.as_pointer()
                    .bind_lvalue_const()
                    .operator_mul(LvalueRef::bind(b.as_pointer()))
            })
            .v
        } == 14)
    );
    assert!(
        ({
            ({
                a.as_pointer()
                    .bind_lvalue_const()
                    .operator_div(LvalueRef::bind(b.as_pointer()))
            })
            .v
        } == 3)
    );
    assert!(
        ({
            ({
                a.as_pointer()
                    .bind_lvalue_const()
                    .operator_rem(LvalueRef::bind(b.as_pointer()))
            })
            .v
        } == 1)
    );
    assert!(({ ({ a.as_pointer().bind_lvalue_const().operator_pos_6() }).v } == 7));
    assert!(({ ({ a.as_pointer().bind_lvalue_const().operator_neg_7() }).v } == -7_i32));
    assert!(
        (({ a.as_pointer().bind_lvalue().operator_inc_8() })
            .as_pointer()
            .with(|__s| (__s).v)
            == 8)
    );
    assert!(({ ({ a.as_pointer().bind_lvalue().operator_post_inc_9(0,) }).v } == 8));
    assert!(({ (*a.borrow()).v } == 9));
    assert!(
        (({ a.as_pointer().bind_lvalue().operator_dec_10() })
            .as_pointer()
            .with(|__s| (__s).v)
            == 8)
    );
    assert!(({ ({ a.as_pointer().bind_lvalue().operator_post_dec_11(0,) }).v } == 8));
    assert!(({ (*a.borrow()).v } == 7));
    assert!(
        (({
            (({ a.as_pointer().bind_lvalue().operator_inc_8() }).as_pointer())
                .bind_lvalue()
                .operator_inc_8()
        })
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
                    (temporary!(__tmp_1 = Rc::new(RefCell::new(S { v: 3 }))))
                        .bind_lvalue_const()
                        .operator_add_1(LvalueRef::bind(__tmp_0.as_pointer()))
                })
                .v
            } == 7)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
