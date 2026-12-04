extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    pub step: i32,
}
impl S {
    pub fn add(this: Ptr<Self>, mut k: i32) {
        {
            field!(this, n).with_mut(|__v| *__v = *__v + k)
        };
    }
    pub fn scaled(this: Ptr<Self>) -> i32 {
        return (this.with(|__s| __s.n) * this.with(|__s| __s.step));
    }
    pub fn bump(this: Ptr<Self>, mut by: i32) {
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
    pub fn bump_via_method(this: Ptr<Self>, mut by: i32) {
        let inc: Value<FnPtr<fn(i32)>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<Ptr<S>> = Rc::new(RefCell::new((this).clone()));
            },
            |mut k: i32| {
                ({ S::add({ (*this_.borrow()).clone() }, k) });
            }
        )));
        ({ (*inc.borrow()).call(by) });
    }
    pub fn read_scaled(this: Ptr<Self>) -> i32 {
        let get: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
            {
                let this_: Value<Ptr<S>> = Rc::new(RefCell::new((this).clone()));
            },
            || -> i32 {
                return ({ S::scaled({ (*this_.borrow()).clone() }) });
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
    ({ S::bump(s.as_pointer(), 3) });
    assert!(({ (*s.borrow()).n } == 6));
    ({ S::bump_via_method(s.as_pointer(), 4) });
    assert!(({ (*s.borrow()).n } == 10));
    assert!((({ S::read_scaled(s.as_pointer(),) }) == 20));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
