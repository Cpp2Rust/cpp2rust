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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct A {}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct D {}
impl D {
    pub fn operator_call(this: Ptr<Self>, mut ptr: Ptr<A>) {
        ptr.delete();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut d: Ptr<i32> = Ptr::alloc(0);
    d.write(5);
    d.delete();
    let mut c: Ptr<i32> = Ptr::alloc(3);
    c.delete();
    D::operator_call(
        Rc::new(RefCell::new(<D>::default())).as_pointer(),
        Ptr::alloc(<A>::default()),
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
