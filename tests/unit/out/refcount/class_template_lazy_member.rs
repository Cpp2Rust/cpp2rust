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
#[byte_size(4)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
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
#[byte_size(4)]
pub struct Box_int_ {
    #[offset(0)]
    pub val: i32,
}
impl Box_int_ {
    pub fn twice(this: Ptr<Self>) -> i32 {
        return (this.with(|__s| __s.val) + this.with(|__s| __s.val));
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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Box_Point_ {
    #[offset(0)]
    #[byte_size(4)]
    pub val: Point,
}
impl Box_Point_ {
    pub fn get(this: Ptr<Self>) -> Point {
        return this.with(|__s| __s.val);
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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Deduced_int_ {
    #[offset(0)]
    pub val: i32,
}
impl Deduced_int_ {
    pub fn twice(this: Ptr<Self>) -> i32 {
        return (this.with(|__s| __s.val) + this.with(|__s| __s.val));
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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Deduced_Point_ {
    #[offset(0)]
    #[byte_size(4)]
    pub val: Point,
}
impl Deduced_Point_ {
    pub fn get(this: Ptr<Self>) -> Point {
        return this.with(|__s| __s.val);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let i: Value<Box_int_> = Rc::new(RefCell::new(Box_int_ { val: 3 }));
    assert!((({ Box_int_::twice(i.as_pointer(),) }) == 6));
    let p: Value<Box_Point_> = Rc::new(RefCell::new(Box_Point_ {
        val: Point { x: 4 },
    }));
    assert!(({ ({ Box_Point_::get(p.as_pointer(),) }).x } == 4));
    let d: Value<Deduced_int_> = Rc::new(RefCell::new(Deduced_int_ { val: 5 }));
    assert!((({ Deduced_int_::twice(d.as_pointer(),) }) == 10));
    let dp: Value<Deduced_Point_> = Rc::new(RefCell::new(Deduced_Point_ {
        val: Point { x: 6 },
    }));
    assert!(({ ({ Deduced_Point_::get(dp.as_pointer(),) }).x } == 6));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
