extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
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
    Default,
)]
#[cpp_from(i32, construct, ptr)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    #[byte_size(8)]
    pub r: Ptr<i32>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut s: S = {
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(5));
        {
            let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
            SImpl::construct(&__v.as_pointer(), { __tmp_0.as_pointer() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
    assert!(((s.r.read()) == 5));
    return 0;
}
pub trait SImpl {
    fn construct(&self, x: Ptr<i32>);
}
impl SImpl for Ptr<S> {
    fn construct(&self, x: Ptr<i32>) {
        field!((*self), r).write((x).clone());
    }
}
pub fn __cpp2rust_init_globals() {}
