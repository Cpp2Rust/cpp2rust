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
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    data_: i32,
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
        SImpl::new(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let b: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        SImpl::new(&__v.as_pointer(), { 2 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let c: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        SImpl::new(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        ({
            let _x: Ptr<S> = a.as_pointer();
            operator_eq_0(_x, c.as_pointer())
        })
    );
    assert!(
        ({
            let _x: Ptr<S> = a.as_pointer();
            operator_lt_1(_x, b.as_pointer())
        })
    );
    assert!(
        !({
            let _x: Ptr<S> = b.as_pointer();
            operator_lt_1(_x, a.as_pointer())
        })
    );
    return 0;
}
pub trait SImpl {
    fn new(&self, data: i32);
    fn move_from(&self, _a0: Ptr<S>);
}
impl SImpl for Ptr<S> {
    fn new(&self, mut data: i32) {
        {
            let __f = data;
            self.with_mut(|__s| __s.data_ = __f);
        }
    }
    fn move_from(&self, _a0: Ptr<S>) {
        {
            let __f = { (*_a0.upgrade().deref()).data_ };
            self.with_mut(|__s| __s.data_ = __f);
        }
    }
}
pub fn __cpp2rust_init_globals() {}
