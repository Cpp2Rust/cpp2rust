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
    pub n: i32,
}
impl S {
    pub fn twice(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.n) * 2);
    }
    pub fn modify_copy(self: LvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        let f: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<S> = Rc::new(RefCell::new((*this.upgrade().deref())));
            },
            || -> i32 {
                {
                    field!(this_.as_pointer(), n).with_mut(|__v| *__v = *__v + 10)
                };
                return this_.as_pointer().with(|__s| __s.n);
            }
        )));
        let mut r: i32 = ({ (*f.borrow()).call() }).clone();
        return ((r * 100) + this.with(|__s| __s.n));
    }
    pub fn snapshot(self: LvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        let f: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<S> = Rc::new(RefCell::new((*this.upgrade().deref())));
            },
            || -> i32 {
                return ({ this_.as_pointer().bind_lvalue_const().twice() });
            }
        )));
        field!(this, n).write(99);
        return ({ (*f.borrow()).call() }).clone();
    }
    pub fn mixed(self: LvalueRef<Self>, k: i32) -> i32 {
        let this = self.as_pointer();
        let k: Value<i32> = Rc::new(RefCell::new(k));
        let f: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<S> = Rc::new(RefCell::new((*this.upgrade().deref())));
                let k: Value<i32> = Rc::new(RefCell::new((*k.borrow())));
            },
            || -> i32 {
                return (this_.as_pointer().with(|__s| __s.n) + (*k.borrow()));
            }
        )));
        field!(this, n).write(0);
        return ({ (*f.borrow()).call() }).clone();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { n: 1 }));
    assert!((({ s.as_pointer().bind_lvalue().modify_copy() }) == 1101));
    assert!(({ (*s.borrow()).n } == 1));
    assert!((({ s.as_pointer().bind_lvalue().snapshot() }) == 2));
    assert!(({ (*s.borrow()).n } == 99));
    assert!((({ s.as_pointer().bind_lvalue().mixed(1,) }) == 100));
    assert!(({ (*s.borrow()).n } == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
