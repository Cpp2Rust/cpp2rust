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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn to_i8(self: LvalueRef<Const<Self>>) -> i8 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) as i8);
    }
    pub fn to_u8(self: LvalueRef<Const<Self>>) -> u8 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.v) + 1) as u8);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn to_i64_1(self: LvalueRef<Const<Self>>) -> i64 {
        let this = self.as_pointer();
        return (this.with(|__s| __s.v) as i64);
    }
    pub fn to_i64_2(self: LvalueRef<Const<Self>>) -> i64 {
        let this = self.as_pointer();
        return ((this.with(|__s| __s.v) + 1) as i64);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 65 }));
    let mut a: i8 = ({ s.as_pointer().bind_lvalue_const().to_i8() });
    let mut b: u8 = ({ s.as_pointer().bind_lvalue_const().to_u8() });
    assert!(((a as i32) == (('A' as i8) as i32)));
    assert!(((b as i32) == ((66 as u8) as i32)));
    assert!(
        (((({ s.as_pointer().bind_lvalue_const().to_i8() }) as i32)
            + (({ s.as_pointer().bind_lvalue_const().to_u8() }) as i32))
            == 131)
    );
    let t: Value<T> = Rc::new(RefCell::new(T { v: 3 }));
    let mut c: i64 = ({ t.as_pointer().bind_lvalue_const().to_i64_1() });
    let mut d: i64 = ({ t.as_pointer().bind_lvalue_const().to_i64_2() });
    assert!((c == 3_i64));
    assert!((d == 4_i64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
