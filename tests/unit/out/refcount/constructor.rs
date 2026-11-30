extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static total_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Clone, Record, ByteRepr, VaArg, FnPtrArg, CppFrom, Destructible, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn new(mut init: i32) -> Self {
        let __this: Value<S> = Rc::new(RefCell::new(Self { v: init }));
        let this: Ptr<S> = __this.as_pointer();
        ({ SImpl::mut_method(&this) });
        let __rhs = ({ SImpl::const_method(&this) });
        total_0.with(|rc| *rc.borrow_mut() += __rhs);
        Rc::try_unwrap(__this).ok().unwrap().into_inner()
    }
}
#[derive(Copy, Clone, Record, ByteRepr, VaArg, FnPtrArg, CppFrom)]
#[cpp_from(i32, new_1, value)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn new_2(mut x: i32, mut y: i32) -> Self {
        Self { x: x, y: y }
    }
    pub fn new_1(mut v: i32) -> Self {
        let __this: Value<Point> = Rc::new(RefCell::new(Point::new_2({ v }, { (v + 1) })));
        let this: Ptr<Point> = __this.as_pointer();
        {
            field!(this, y).with_mut(|__v| *__v = *__v * 10)
        };
        Rc::try_unwrap(__this).ok().unwrap().into_inner()
    }
    pub fn new_3() -> Self {
        let __this: Value<Point> = Rc::new(RefCell::new(Point::new_1({ 4 })));
        let this: Ptr<Point> = __this.as_pointer();
        {
            field!(this, x).with_mut(|__v| *__v = *__v + 100)
        };
        Rc::try_unwrap(__this).ok().unwrap().into_inner()
    }
}
impl Default for Point {
    fn default() -> Self {
        { Point::new_3() }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let s: Value<S> = Rc::new(RefCell::new(S::new({ 3 })));
        let _dtor_s =
            std::mem::DropGuard::new(s.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        assert!(({ (*s.borrow()).v } == 4));
        assert!((total_0.with(|rc| *rc.borrow()) == 8));
    }
    assert!((total_0.with(|rc| *rc.borrow()) == 18));
    let mut p: Point = Point::new_3();
    assert!((p.x == 104));
    assert!((p.y == 50));
    let mut q: Point = Point::new_1({ 7 });
    assert!((q.x == 7));
    assert!((q.y == 80));
    return 0;
}
pub trait SImpl {
    fn const_method(&self) -> i32;
    fn mut_method(&self);
    fn destructor(&self);
}
impl SImpl for Ptr<S> {
    fn const_method(&self) -> i32 {
        return ((*self).with(|__s| __s.v) * 2);
    }
    fn mut_method(&self) {
        {
            field!((*self), v).with_mut(|__v| *__v = *__v + 1)
        };
    }
    fn destructor(&self) {
        ({ SImpl::mut_method(self) });
        let __rhs = ({ SImpl::const_method(self) });
        total_0.with(|rc| *rc.borrow_mut() += __rhs);
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = total_0.with(|_| ());
}
