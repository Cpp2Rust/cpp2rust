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
#[conversion_function(to_i8, LvalueRef<Const<S >>, i8 )]
#[conversion_function(to_u8, LvalueRef<Const<S >>, u8 )]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn to_i8(this: Ptr<Self>) -> i8 {
        return (this.with(|__s| __s.v) as i8);
    }
    pub fn to_u8(this: Ptr<Self>) -> u8 {
        return ((this.with(|__s| __s.v) + 1) as u8);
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
#[conversion_function(to_i64_1, LvalueRef<Const<T >>, i64 )]
#[conversion_function(to_i64_2, LvalueRef<Const<T >>, i64 )]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn to_i64_1(this: Ptr<Self>) -> i64 {
        return (this.with(|__s| __s.v) as i64);
    }
    pub fn to_i64_2(this: Ptr<Self>) -> i64 {
        return ((this.with(|__s| __s.v) + 1) as i64);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 65 }));
    let mut a: i8 = ({ S::to_i8(s.as_pointer()) });
    let mut b: u8 = ({ S::to_u8(s.as_pointer()) });
    assert!(((a as i32) == (('A' as i8) as i32)));
    assert!(((b as i32) == ((66 as u8) as i32)));
    assert!(
        (((({ S::to_i8(s.as_pointer(),) }) as i32) + (({ S::to_u8(s.as_pointer(),) }) as i32))
            == 131)
    );
    let t: Value<T> = Rc::new(RefCell::new(T { v: 3 }));
    let mut c: i64 = ({ T::to_i64_1(t.as_pointer()) });
    let mut d: i64 = ({ T::to_i64_2(t.as_pointer()) });
    assert!((c == 3_i64));
    assert!((d == 4_i64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
