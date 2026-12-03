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
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl ConstructibleFrom<()> for Inner {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, x).write(3);
        field!(this, y).write(4);
    }
}
impl Default for Inner {
    fn default() -> Self {
        { Inner { x: 3, y: 4 } }
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(24)]
pub struct S {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i8,
    #[offset(8)]
    #[byte_size(8)]
    pub c: Inner,
    #[offset(16)]
    #[byte_size(8)]
    pub d: Inner,
}
impl ConstructibleFrom<()> for S {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, a).write(1);
        field!(this, b).write(2_i8);
        field!(this, c).write(<Inner>::default());
        <Inner as ConstructibleFrom<()>>::constructor(field_ptr!(this, d), ());
    }
}
impl Default for S {
    fn default() -> Self {
        {
            S {
                a: 1,
                b: 2_i8,
                c: <Inner>::default(),
                d: <Inner>::default(),
            }
        }
    }
}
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
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(value(i32), value(i32))]
#[byte_size(8)]
pub struct Boxed_int_ {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub tag: i32,
}
impl ConstructibleFrom<(i32, i32)> for Boxed_int_ {
    fn constructor(this: Ptr<Self>, (mut x, mut t): (i32, i32)) {
        field!(this, v).write(x);
        field!(this, tag).write(t);
    }
}
impl Default for Boxed_int_ {
    fn default() -> Self {
        { <Boxed_int_>::zero_init() }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S);
    assert!(({ (*s.borrow()).a } == 1));
    assert!((({ (*s.borrow()).b } as i32) == 2));
    assert!(({ (*s.borrow()).c.x } == 3));
    assert!(({ (*s.borrow()).c.y } == 4));
    assert!(({ (*s.borrow()).d.x } == 3));
    assert!(({ (*s.borrow()).d.y } == 4));
    object!(boxed, Boxed_int_, (i32, i32,), (5, 9,));
    assert!(({ (*boxed.borrow()).v } == 5));
    assert!(({ (*boxed.borrow()).tag } == 9));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
