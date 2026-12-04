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
#[byte_size(8)]
pub struct Foo {
    #[offset(0)]
    pub x1: i32,
    #[offset(4)]
    pub x2: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let arr: Value<Box<[Foo]>> = Rc::new(RefCell::new(Box::new([
        Foo { x1: 1, x2: 2 },
        Foo { x1: 3, x2: 4 },
    ])));
    let mut p1: Ptr<i32> = (field_ptr!(arr.decay().offset(1), x1));
    let mut a: i32 = (p1.read());
    let mut p2: Ptr<Foo> = (arr.decay().offset(0));
    assert!((({ a } + { p2.with(|__s| __s.x2) }) == 5));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
