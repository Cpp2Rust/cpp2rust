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
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s1: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        SImpl::construct(&__v.as_pointer(), { 1 }, { 2 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let s2: Ptr<S> = s1.as_pointer();
    assert!((s2.with(|__s| __s.a) == 1));
    assert!((s2.with(|__s| __s.b) == 2));
    return 0;
}
pub trait SImpl {
    fn construct(&self, a: i32, b: i32);
}
impl SImpl for Ptr<S> {
    fn construct(&self, mut a: i32, mut b: i32) {
        field!((*self), a).write(a);
        field!((*self), b).write(b);
    }
}
pub fn __cpp2rust_init_globals() {}
