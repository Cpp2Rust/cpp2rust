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
#[byte_size(8)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(8)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(8)]
    pub inner: Option<Value<Inner>>,
}
impl Outer {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, inner).write(None);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let o: Value<Option<Value<Outer>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(Outer {
            inner: Some(Rc::new(RefCell::new(Inner { x: 10, y: 20 }))),
        })))));
    let _dtor_o =
        std::mem::DropGuard::new(o.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        field!(
            ({ (*o.borrow()).as_pointer() })
                .with(|__s| __s.inner.clone())
                .as_pointer(),
            x
        )
        .with_mut(|__v| *__v = *__v + 5)
    };
    let mut sum: i32 = (({ (*o.borrow()).as_pointer() })
        .with(|__s| __s.inner.clone())
        .as_pointer()
        .with(|__s| __s.x)
        + ({ (*o.borrow()).as_pointer() })
            .with(|__s| __s.inner.clone())
            .as_pointer()
            .with(|__s| __s.y));
    let a: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_0 = Rc::new(RefCell::new(100))).read()),
        )))
    }));
    let _dtor_a =
        std::mem::DropGuard::new(a.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    let b: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_1 = Rc::new(RefCell::new(0))).read()),
        )))
    }));
    let _dtor_b =
        std::mem::DropGuard::new(b.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    ({ (*b.borrow()).as_pointer() }).write((({ (*a.borrow()).as_pointer() }).read()));
    assert!(((sum + (({ (*b.borrow()).as_pointer() }).read())) == 135));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
