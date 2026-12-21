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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Chain {
    #[offset(0)]
    pub v: i32,
}
impl Chain {
    pub fn constructor_1(self: Ptr<Self>, mut v: i32) {
        field!(self, v).write(v);
    }
    pub fn constructor_2(self: Ptr<Self>, o: LvalueRef<Const<Chain>>) {
        let o = o.as_pointer();
        field!(self, v).write((o.with(|__s| __s.v) + 100));
    }
    pub fn constructor_3(self: Ptr<Self>, o: RvalueRef<Chain>) {
        let o = o.as_pointer();
        field!(self, v).write((o.with(|__s| __s.v) + 1));
        field!(o, v).write(0);
    }
    pub fn add_4(self: LvalueRef<Self>, mut n: i32) -> LvalueRef<Chain> {
        let this = self.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v + n)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn add_5(self: RvalueRef<Self>, mut n: i32) -> RvalueRef<Chain> {
        let this = self.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v + n)
        };
        return RvalueRef::bind((this).clone());
    }
    pub fn take(self: RvalueRef<Self>, __return: Ptr<Chain>) {
        let this = self.as_pointer();
        Chain::constructor_3(__return.clone(), RvalueRef::bind((this).clone()));
        return;
    }
    pub fn copy(self: LvalueRef<Const<Self>>, __return: Ptr<Chain>) {
        let this = self.as_pointer();
        Chain::constructor_2(__return.clone(), LvalueRef::bind((this).clone()));
        return;
    }
    pub fn self_(self: RvalueRef<Self>) -> RvalueRef<Chain> {
        let this = self.as_pointer();
        return RvalueRef::bind((this).clone());
    }
}
pub fn consume_0(c: ParameterObject<Chain>) -> i32 {
    let c = c.as_pointer();
    return c.with(|__s| __s.v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Chain::constructor_1(1));
    ({
        ({ a.as_pointer().bind_lvalue().add_4(1) })
            .as_pointer()
            .bind_lvalue()
            .add_4(1)
    });
    assert!(({ (*a.borrow()).v } == 3));
    object!(b0, Chain::constructor_1(5));
    object!(
        b,
        Chain::constructor_3(RvalueRef::bind(
            ({
                ({ b0.as_pointer().bind_rvalue().add_5(1) })
                    .as_pointer()
                    .bind_rvalue()
                    .add_5(1)
            })
            .as_pointer()
        ))
    );
    assert!((({ (*b.borrow()).v } == 8) && ({ (*b0.borrow()).v } == 0)));
    object!(c, (Chain), |c| {
        temporary!(__tmp_0: Value<Chain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            (temporary!(__tmp_0, Chain::constructor_1(__tmp_0.as_pointer(), 10)))
                .bind_rvalue()
                .take(c.clone())
        })
    });
    assert!(({ (*c.borrow()).v } == 11));
    object!(d, (Chain), |d| ({
        c.as_pointer().bind_lvalue_const().copy(d.clone())
    }));
    assert!((({ (*d.borrow()).v } == 111) && ({ (*c.borrow()).v } == 11)));
    object!(g, Chain::constructor_1(20));
    {
        temporary!(__tmp_1: Value<Chain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_1,
                    Chain::constructor_3(
                        __tmp_1.as_pointer(),
                        RvalueRef::bind(({ g.as_pointer().bind_rvalue().self_() }).as_pointer())
                    )
                );
                consume_0(ParameterObject::bind(__tmp_1.as_pointer()))
            }) == 21)
        )
    };
    object!(e, Chain::constructor_1(30));
    object!(f, (Chain), |f| ({
        e.as_pointer().bind_rvalue().take(f.clone())
    }));
    assert!((({ (*f.borrow()).v } == 31) && ({ (*e.borrow()).v } == 0)));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
