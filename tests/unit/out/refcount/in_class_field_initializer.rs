extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl DefaultConstructible for Inner {
    fn default_constructor(this: &Ptr<Self>) {
        field!((*this), x).write(3);
        field!((*this), y).write(4);
    }
}
impl Default for Inner {
    fn default() -> Self {
        { Inner { x: 3, y: 4 } }
    }
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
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
impl DefaultConstructible for S {
    fn default_constructor(this: &Ptr<Self>) {
        field!((*this), a).write(1);
        field!((*this), b).write(2_i8);
        field!((*this), c).write(<Inner>::default());
        DefaultConstructible::default_constructor(&field_ptr!(this, d));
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
)]
#[byte_size(8)]
pub struct Boxed_int_ {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub tag: i32,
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
    let s: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
    DefaultConstructible::default_constructor(&s.as_pointer());
    assert!(({ (*s.borrow()).a } == 1));
    assert!((({ (*s.borrow()).b } as i32) == 2));
    assert!(({ (*s.borrow()).c.x } == 3));
    assert!(({ (*s.borrow()).c.y } == 4));
    assert!(({ (*s.borrow()).d.x } == 3));
    assert!(({ (*s.borrow()).d.y } == 4));
    let boxed: Value<Boxed_int_> = Rc::new(RefCell::new(<Boxed_int_>::zero_init()));
    Boxed_int_Impl::construct(&boxed.as_pointer(), { 5 }, { 9 });
    assert!(({ (*boxed.borrow()).v } == 5));
    assert!(({ (*boxed.borrow()).tag } == 9));
    return 0;
}
pub trait Boxed_int_Impl {
    fn construct(&self, x: i32, t: i32);
}
impl Boxed_int_Impl for Ptr<Boxed_int_> {
    fn construct(&self, mut x: i32, mut t: i32) {
        field!((*self), v).write(x);
        field!((*self), tag).write(t);
    }
}
pub fn __cpp2rust_init_globals() {}
