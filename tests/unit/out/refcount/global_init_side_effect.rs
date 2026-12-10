extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static total_0: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(total_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(1)]
pub struct S {}
impl S {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        total_0.with(|rc| *rc.borrow_mut() += x);
    }
}
thread_local!(
    pub static a_1: Value<S> = {
        let __static: Value<S> = Rc::new(RefCell::new({
            let __v: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(a_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static b_2: Value<S> = {
        let __static: Value<S> = Rc::new(RefCell::new({
            let __v: Value<S> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            S::constructor_1(__v.as_pointer(), 10);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(b_2.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((total_0.with(|rc| *rc.borrow()) == 11));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = total_0.with(|_| ());
    let _ = a_1.with(|_| ());
    let _ = b_2.with(|_| ());
}
