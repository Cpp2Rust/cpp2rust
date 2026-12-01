extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_eq_0(x: Ptr<S>, y: Ptr<S>) -> bool {
    return ({ x.with(|__s| __s.data_) } == { y.with(|__s| __s.data_) });
}
pub fn operator_lt_1(x: Ptr<S>, y: Ptr<S>) -> bool {
    return ({ x.with(|__s| __s.data_) } < { y.with(|__s| __s.data_) });
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, CppFrom, Destructible, Default)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    data_: i32,
}
impl MoveConstructible for S {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<S>) {
        field!((*this), data_).write({ (*_a0.upgrade().deref()).data_ });
    }
}
impl CppLess for S {
    fn less(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_lt_1(__lhs.clone(), __rhs.clone())
    }
}
impl CppEq for S {
    fn equal(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        operator_eq_0(__lhs.clone(), __rhs.clone())
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        SImpl::construct(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let b: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        SImpl::construct(&__v.as_pointer(), { 2 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let c: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        SImpl::construct(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(({ operator_eq_0(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ operator_lt_1(a.as_pointer(), b.as_pointer(),) }));
    assert!(!({ operator_lt_1(b.as_pointer(), a.as_pointer(),) }));
    return 0;
}
pub trait SImpl {
    fn construct(&self, data: i32);
}
impl SImpl for Ptr<S> {
    fn construct(&self, mut data: i32) {
        field!((*self), data_).write(data);
    }
}
pub fn __cpp2rust_init_globals() {}
