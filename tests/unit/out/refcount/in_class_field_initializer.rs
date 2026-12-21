#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Inner {
    pub fn constructor_1(self: Ptr<Self>) {
        self.write(<Self as Default>::default());
    }
}
impl Default for Inner {
    fn default() -> Self {
        { Inner { x: 3, y: 4 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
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
impl S {
    pub fn constructor_1(self: Ptr<Self>) {
        field!(self, a).write(1);
        field!(self, b).write(2_i8);
        field!(self, c).write(Inner { x: 3, y: 4 });
        field!(self, d).write(<Inner>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Boxed_int_ {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub tag: i32,
}
impl Boxed_int_ {
    pub fn constructor_1(self: Ptr<Self>, mut x: i32, mut t: i32) {
        field!(self, v).write(x);
        field!(self, tag).write(t);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1());
    assert!(({ (*s.borrow()).a } == 1));
    assert!((({ (*s.borrow()).b } as i32) == 2));
    assert!(({ (*s.borrow()).c.x } == 3));
    assert!(({ (*s.borrow()).c.y } == 4));
    assert!(({ (*s.borrow()).d.x } == 3));
    assert!(({ (*s.borrow()).d.y } == 4));
    object!(boxed, Boxed_int_::constructor_1(5, 9));
    assert!(({ (*boxed.borrow()).v } == 5));
    assert!(({ (*boxed.borrow()).tag } == 9));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
