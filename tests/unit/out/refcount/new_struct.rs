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
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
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
#[byte_size(16)]
pub struct Triple {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub p: Pair,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut p: Ptr<Pair> = Ptr::alloc(Pair { x: 1, y: 2 });
    let mut out: i32 = ({ p.with(|__s| __s.x) } + { p.with(|__s| __s.y) });
    p.delete();
    assert!((out == 3));
    let mut t: Triple = Triple {
        a: 1,
        b: 0_i32,
        p: <Pair>::default(),
    };
    assert!((t.a == 1));
    assert!((t.b == 0));
    assert!((t.p.x == 0) && (t.p.y == 0));
    let mut q: Ptr<Triple> = Ptr::alloc(Triple {
        a: 2,
        b: 3,
        p: <Pair>::default(),
    });
    assert!((q.with(|__s| __s.a) == 2));
    assert!((q.with(|__s| __s.b) == 3));
    assert!((q.with(|__s| __s.p.x) == 0) && (q.with(|__s| __s.p.y) == 0));
    q.delete();
    return 0;
}
pub fn __cpp2rust_init_globals() {}
