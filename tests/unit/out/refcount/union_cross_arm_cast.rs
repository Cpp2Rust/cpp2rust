extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
)]
#[byte_size(16)]
pub struct shape_a {
    #[offset(0)]
    pub code: u16,
    #[offset(2)]
    #[byte_size(14)]
    #[array_len(14)]
    pub pad: Box<[i8]>,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
)]
#[byte_size(28)]
pub struct shape_b {
    #[offset(0)]
    pub code: u16,
    #[offset(2)]
    pub lo: u16,
    #[offset(4)]
    pub mid: u32,
    #[offset(8)]
    #[byte_size(16)]
    #[array_len(16)]
    pub fill: Box<[u8]>,
    #[offset(24)]
    pub tail: u32,
}
#[derive(
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    ByteRepr,
    Clone,
    ZeroInitialization,
)]
#[byte_size(64)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(64)]
    #[array_len(64)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn a(this: Ptr<Self>) -> Ptr<shape_a> {
        this.reinterpret_cast()
    }
    pub fn b(this: Ptr<Self>) -> Ptr<shape_b> {
        this.reinterpret_cast()
    }
    pub fn raw_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
)]
#[byte_size(68)]
pub struct Container {
    #[offset(0)]
    pub len: u32,
    #[offset(4)]
    #[byte_size(64)]
    pub u: anon_0,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<Container> = { <Value<Container>>::zero_init() };
    {
        let mut __tmp_0 = { (c.as_pointer()).to_any() };
        __tmp_0.memset((0) as u8, 68usize);
        (__tmp_0).clone()
    };
    field!(anon_0::a(field_ptr!(c.as_pointer(), u)), code).write(10_u16);
    (*c.borrow_mut()).len = (28usize as u32);
    field!(
        ((anon_0::a(field_ptr!(c.as_pointer(), u)))
            .to_any()
            .reinterpret_cast::<shape_b>()),
        tail
    )
    .write(3735928559_u32);
    assert!((anon_0::b(field_ptr!(c.as_pointer(), u)).with(|__s| __s.tail) == 3735928559_u32));
    assert!(((anon_0::b(field_ptr!(c.as_pointer(), u)).with(|__s| __s.code) as i32) == 10));
    field!(anon_0::b(field_ptr!(c.as_pointer(), u)), lo).write(8080_u16);
    assert!(
        (((elem!(
            ((anon_0::raw_(field_ptr!(c.as_pointer(), u))).reinterpret_cast::<u8>()),
            2
        )
        .read()) as i32)
            == 144)
    );
    assert!(
        (((elem!(
            ((anon_0::raw_(field_ptr!(c.as_pointer(), u))).reinterpret_cast::<u8>()),
            3
        )
        .read()) as i32)
            == 31)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
