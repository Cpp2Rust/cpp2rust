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
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    pub step: i32,
}
impl S {
    pub fn add(self: LvalueRef<Self>, mut k: i32) {
        let this = self.as_pointer();
        {
            field!(this, n).with_mut(|__v| *__v = *__v + k)
        };
    }
    pub fn scaled(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.n) * this.with(|__s| __s.step));
    }
    pub fn bump(self: LvalueRef<Self>, mut by: i32) {
        let this = self.as_pointer();
        let inc: Value<FnPtr<fn(i32)>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<Ptr<S>> = Rc::new(RefCell::new((this).clone()));
            },
            |mut k: i32| {
                {
                    field!((*this_.borrow()), n).with_mut(|__v| *__v = *__v + k)
                };
            }
        )));
        ({ (*inc.borrow()).call(by) });
        ({ (*inc.borrow()).call(by) });
    }
    pub fn bump_via_method(self: LvalueRef<Self>, mut by: i32) {
        let this = self.as_pointer();
        let inc: Value<FnPtr<fn(i32)>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<Ptr<S>> = Rc::new(RefCell::new((this).clone()));
            },
            |mut k: i32| {
                ({ ({ (*this_.borrow()).clone() }).bind_lvalue().add(k) });
            }
        )));
        ({ (*inc.borrow()).call(by) });
    }
    pub fn read_scaled(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        let get: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<Ptr<S>> = Rc::new(RefCell::new((this).clone()));
            },
            || -> i32 {
                return ({ ({ (*this_.borrow()).clone() }).bind_lvalue_const().scaled() });
            }
        )));
        return ({ (*get.borrow()).call() }).clone();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { n: 0, step: 2 }));
    ({ s.as_pointer().bind_lvalue().bump(3) });
    assert!(({ (*s.borrow()).n } == 6));
    ({ s.as_pointer().bind_lvalue().bump_via_method(4) });
    assert!(({ (*s.borrow()).n } == 10));
    assert!((({ s.as_pointer().bind_lvalue_const().read_scaled() }) == 20));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
