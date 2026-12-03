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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(value(i32), value(i32))]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl ConstructibleFrom<(i32, i32)> for S {
    fn constructor(this: Ptr<Self>, (mut a, mut b): (i32, i32)) {
        field!(this, a).write(a);
        field!(this, b).write(b);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s1, S, (i32, i32,), (1, 2,));
    let s2: Ptr<S> = s1.as_pointer();
    assert!((s2.with(|__s| __s.a) == 1));
    assert!((s2.with(|__s| __s.b) == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
