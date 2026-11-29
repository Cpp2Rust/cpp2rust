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
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, Destructor, Default,
)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn new(this: Ptr<Self>, mut init: i32) {
        this.write(Self { v: init });
        ({ SImpl::mut_method(&this) });
        total_0.with(|rc| *rc.borrow_mut() += ({ SImpl::const_method(&this) }));
    }
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom)]
#[cpp_from(i32, new_1, value)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn new_2(this: Ptr<Self>, mut x: i32, mut y: i32) {
        this.write(Self { x: x, y: y });
    }
    pub fn new_1(this: Ptr<Self>, mut v: i32) {
        Point::new_2(this, { v }, { (v + 1) });
        {
            field!(this, y).with_mut(|__v| *__v = *__v * 10)
        };
    }
    pub fn new_3(this: Ptr<Self>) {
        Point::new_1(this, { 4 });
        {
            field!(this, x).with_mut(|__v| *__v = *__v + 100)
        };
    }
}
impl Default for Point {
    fn default() -> Self {
        {
            {
                let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
                Point::new_3(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let s: Value<S> = Rc::new(RefCell::new({
            let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
            S::new(__v.as_pointer(), { 3 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        let _dtor_s = std::mem::DropGuard::new(s.clone(), |__p| __p.as_pointer().destructor());
        assert!(({ ({ (*s.borrow()).v } == 4) }));
        assert!((total_0.with(|rc| *rc.borrow()) == 8));
    }
    assert!((total_0.with(|rc| *rc.borrow()) == 18));
    let mut p: Point = {
        let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
        Point::new_3(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((p.x == 104));
    assert!((p.y == 50));
    let mut q: Point = {
        let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
        Point::new_1(__v.as_pointer(), { 7 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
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
        total_0.with(|rc| *rc.borrow_mut() += ({ SImpl::const_method(self) }));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = total_0.with(|_| ());
}
