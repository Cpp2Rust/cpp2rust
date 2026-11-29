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
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom)]
#[cpp_from(i32, new_1, value)]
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
                PointImpl::new_3(&__v.as_pointer());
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
            SImpl::new(&__v.as_pointer(), { 3 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        let _dtor_s = std::mem::DropGuard::new(s.clone(), |__p| __p.as_pointer().destructor());
        assert!(({ ({ (*s.borrow()).v } == 4) }));
        assert!((total_0.with(|rc| *rc.borrow()) == 8));
    }
    assert!((total_0.with(|rc| *rc.borrow()) == 18));
    let mut p: Point = {
        let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
        PointImpl::new_3(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((p.x == 104));
    assert!((p.y == 50));
    let mut q: Point = {
        let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
        PointImpl::new_1(&__v.as_pointer(), { 7 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((q.x == 7));
    assert!((q.y == 80));
    return 0;
}
pub trait PointImpl {
    fn new_2(&self, x: i32, y: i32);
    fn new_1(&self, v: i32);
    fn new_3(&self);
}
impl PointImpl for Ptr<Point> {
    fn new_2(&self, mut x: i32, mut y: i32) {
        {
            let __f = x;
            self.with_mut(|__s| __s.x = __f);
        }
        {
            let __f = y;
            self.with_mut(|__s| __s.y = __f);
        }
    }
    fn new_1(&self, mut v: i32) {
        self.write({
            let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
            PointImpl::new_2(&__v.as_pointer(), { v }, { (v + 1) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        {
            field!((*self), y).with_mut(|__v| *__v = *__v * 10)
        };
    }
    fn new_3(&self) {
        self.write({
            let __v: Value<Point> = Rc::new(RefCell::new(<Point>::zero_init()));
            PointImpl::new_1(&__v.as_pointer(), { 4 });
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
    fn new(&self, init: i32);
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
    fn new(&self, mut init: i32) {
        {
            let __f = init;
            self.with_mut(|__s| __s.v = __f);
        }
        ({ SImpl::mut_method(self) });
        total_0.with(|rc| *rc.borrow_mut() += ({ SImpl::const_method(self) }));
    }
    fn destructor(&self) {
        ({ SImpl::mut_method(self) });
        total_0.with(|rc| *rc.borrow_mut() += ({ SImpl::const_method(self) }));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = total_0.with(|_| ());
}
