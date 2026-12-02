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
        {
            InnerImpl::construct_1(this);
        }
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
        {
            SImpl::construct_1(this);
        }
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
    SImpl::construct_1(&s.as_pointer());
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
pub trait InnerImpl {
    fn construct_1(&self);
}
impl InnerImpl for Ptr<Inner> {
    fn construct_1(&self) {
        field!((*self), x).write(3);
        field!((*self), y).write(4);
    }
}
pub trait SImpl {
    fn construct_1(&self);
}
impl SImpl for Ptr<S> {
    fn construct_1(&self) {
        field!((*self), a).write(1);
        field!((*self), b).write(2_i8);
        field!((*self), c).write(<Inner>::default());
        InnerImpl::construct_1(&field_ptr!(self, d));
    }
}
pub fn __cpp2rust_init_globals() {}
