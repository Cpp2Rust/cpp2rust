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
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct Inner {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn sum_inner_0(mut i: Ptr<Inner>) -> i32 {
    return ({ i.with(|__s| __s.a) } + { i.with(|__s| __s.b) });
}
#[derive(
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    ByteRepr,
    Clone,
    ZeroInitialization,
)]
#[byte_size(16)]
pub struct anon_1 {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
}
impl anon_1 {
    pub fn inner(this: Ptr<Self>) -> Ptr<Inner> {
        this.reinterpret_cast()
    }
    pub fn raw_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
impl Default for anon_1 {
    fn default() -> Self {
        anon_1 {
            __bytes: Box::from([0u8; 16]),
        }
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(16)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(16)]
    pub u: anon_1,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let standalone: Value<Inner> = <Value<Inner>>::default();
    (*standalone.borrow_mut()).a = 3;
    (*standalone.borrow_mut()).b = 4;
    assert!((({ sum_inner_0((standalone.as_pointer()),) }) == 7));
    let outer: Value<Outer> = <Value<Outer>>::default();
    {
        let mut __tmp_0 = { (outer.as_pointer()).to_any() };
        __tmp_0.memset((0) as u8, 16usize);
        (__tmp_0).clone()
    };
    field!(anon_1::inner(field_ptr!(outer.as_pointer(), u)), a).write(3);
    field!(anon_1::inner(field_ptr!(outer.as_pointer(), u)), b).write(4);
    assert!((({ sum_inner_0((anon_1::inner(field_ptr!(outer.as_pointer(), u))).clone(),) }) == 7));
    assert!(
        ((((elem!(anon_1::raw_(field_ptr!(outer.as_pointer(), u)), 0).read()) as u8) as i32) == 3)
    );
    assert!(
        ((((elem!(anon_1::raw_(field_ptr!(outer.as_pointer(), u)), 4).read()) as u8) as i32) == 4)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
