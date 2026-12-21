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
#[byte_size(4)]
pub struct S_int_ {
    #[offset(0)]
    pub x: i32,
}
impl S_int_ {
    pub fn set(self: LvalueRef<Self>, mut v: i32) {
        let this = self.as_pointer();
        field!(this, x).write(v);
    }
    pub fn constructor_1(self: Ptr<Self>) {
        self.write(<Self as Default>::default());
    }
}
impl Default for S_int_ {
    fn default() -> Self {
        { S_int_ { x: 0 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<S_int_> = Rc::new(RefCell::new(<S_int_>::default()));
    ({ p.as_pointer().bind_lvalue().set(3) });
    assert!((({ f_0((p.as_pointer()),) }) == 3));
    return 0;
}
impl S_int_ {
    pub fn get(self: LvalueRef<Self>) -> i32 {
        let this = self.as_pointer();
        return this.with(|__s| __s.x);
    }
}
pub fn f_0(mut p: Ptr<S_int_>) -> i32 {
    return ({ p.bind_lvalue().get() });
}
pub fn __cpp2rust_init_globals() {}
