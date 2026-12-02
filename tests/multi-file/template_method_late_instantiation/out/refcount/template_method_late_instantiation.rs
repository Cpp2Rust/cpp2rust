extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct S_int_ {
    #[offset(0)]
    pub x: i32,
}
impl DefaultConstructible for S_int_ {
    fn default_constructor(this: &Ptr<Self>) {
        {
            S_int_Impl::construct_1(this);
        }
    }
}
impl Default for S_int_ {
    fn default() -> Self {
        { S_int_ { x: 0 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<S_int_> = Rc::new(RefCell::new(<S_int_>::zero_init()));
    S_int_Impl::construct_1(&p.as_pointer());
    ({ S_int_Impl::set(&p.as_pointer(), 3) });
    assert!((({ f_0((p.as_pointer()),) }) == 3));
    return 0;
}
pub fn f_0(mut p: Ptr<S_int_>) -> i32 {
    return ({ S_int_Impl::get(&p) });
}
pub trait S_int_Impl {
    fn set(&self, v: i32);
    fn get(&self) -> i32 {
        unimplemented!()
    }
    fn construct_1(&self);
}
impl S_int_Impl for Ptr<S_int_> {
    fn set(&self, mut v: i32) {
        field!((*self), x).write(v);
    }
    fn construct_1(&self) {
        field!((*self), x).write(0);
    }
    fn get(&self) -> i32 {
        return (*self).with(|__s| __s.x);
    }
}
pub fn __cpp2rust_init_globals() {}
