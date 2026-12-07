extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Test {
    #[offset(0)]
    pub x: i32,
}
impl Test {
    pub fn inc(this: Ptr<Self>) {
        PrefixIncrement::prefix_increment((field_ptr!(this, x)).bind_lvalue());
    }
    pub fn dec(this: Ptr<Self>) {
        PrefixDecrement::prefix_decrement((field_ptr!(this, x)).bind_lvalue());
    }
    pub fn as_ptr(this: Ptr<Self>) -> Ptr<i32> {
        return (field_ptr!(this, x));
    }
    pub fn update(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, x).write((x + y));
    }
}
pub fn Update_0(mut t: Ptr<Test>) -> Ptr<Test> {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let mut y: i32 = 2;
    PrefixIncrement::prefix_increment((x.as_pointer()).bind_lvalue());
    ({ Test::update((t).clone(), { (*x.borrow()) }, y) });
    (*x.borrow_mut()) = t.with(|__s| (__s).x);
    y = t.with(|__s| __s.x);
    ({ Test::update((t).clone(), { (*x.borrow()) }, y) });
    return t;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t1: Value<Test> = Rc::new(RefCell::new(Test { x: 100 }));
    let mut t2: Ptr<Test> = ({ Update_0((t1.as_pointer())) });
    let mut t3: Ptr<Test> = Ptr::<Test>::null();
    t3 = (t2).clone();
    field!(t3, x).write(15);
    {
        ({ Test::as_ptr((t3).clone()) }).with_mut(|__v| *__v = *__v + 10)
    };
    assert!(
        (({ ({ t3.with(|__s| __s.x) } + { t2.with(|__s| __s.x) }) } + { { (*t1.borrow()).x } })
            == 75)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
