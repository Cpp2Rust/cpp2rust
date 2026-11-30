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
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
)]
#[cpp_from(i32, construct_1, value)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Default for Point {
    fn default() -> Self {
        {
            {
                let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
                PointImpl::construct_3(&__v.as_pointer());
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
            SImpl::construct(&__v.as_pointer(), { 3 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        let _dtor_s =
            std::mem::DropGuard::new(s.clone(), |__p| Destructible::destroy(__p.as_pointer()));
        assert!(({ (*s.borrow()).v } == 4));
        assert!((total_0.with(|rc| *rc.borrow()) == 8));
    }
    assert!((total_0.with(|rc| *rc.borrow()) == 18));
    let mut p: Point = {
        let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
        PointImpl::construct_3(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((p.x == 104));
    assert!((p.y == 50));
    let mut q: Point = {
        let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
        PointImpl::construct_1(&__v.as_pointer(), { 7 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((q.x == 7));
    assert!((q.y == 80));
    return 0;
}
pub trait PointImpl {
    fn construct_2(&self, x: i32, y: i32);
    fn construct_1(&self, v: i32);
    fn construct_3(&self);
}
impl PointImpl for Ptr<Point> {
    fn construct_2(&self, mut x: i32, mut y: i32) {
        field!((*self), x).write(x);
        field!((*self), y).write(y);
    }
    fn construct_1(&self, mut v: i32) {
        self.write({
            let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
            PointImpl::construct_2(&__v.as_pointer(), { v }, { (v + 1) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        {
            field!((*self), y).with_mut(|__v| *__v = *__v * 10)
        };
    }
    fn construct_3(&self) {
        self.write({
            let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
            PointImpl::construct_1(&__v.as_pointer(), { 4 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        {
            field!((*self), x).with_mut(|__v| *__v = *__v + 100)
        };
    }
}
pub trait SImpl {
    fn const_method(&self) -> i32;
    fn mut_method(&self);
    fn construct(&self, init: i32);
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
    fn construct(&self, mut init: i32) {
        field!((*self), v).write(init);
        ({ SImpl::mut_method(self) });
        let __rhs = ({ SImpl::const_method(self) });
        total_0.with(|rc| *rc.borrow_mut() += __rhs);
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
