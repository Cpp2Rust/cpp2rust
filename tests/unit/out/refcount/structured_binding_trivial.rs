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
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __decomp_0: Value<Pair> = Rc::new(RefCell::new(Pair {
        first: 1,
        second: 2,
    }));
    assert!(({ (*__decomp_0.borrow()).first } == 1));
    assert!(({ (*__decomp_0.borrow()).second } == 2));
    let mut p: Pair = Pair {
        first: 10,
        second: 20,
    };
    let __decomp_1: Value<Pair> = Rc::new(RefCell::new(p));
    (*__decomp_1.borrow_mut()).first = 11;
    (*__decomp_1.borrow_mut()).second += 1;
    assert!(({ (*__decomp_1.borrow()).first } == 11));
    assert!(({ (*__decomp_1.borrow()).second } == 21));
    assert!((p.first == 10));
    assert!((p.second == 20));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
