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
#[byte_size(1)]
pub struct A {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct D {}
impl D {
    pub fn operator_call(self: LvalueRef<Const<Self>>, mut ptr: Ptr<A>) {
        let this = self.as_pointer();
        ptr.delete();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut d: Ptr<i32> = Ptr::alloc(0);
    d.write(5);
    d.delete();
    let mut c: Ptr<i32> = Ptr::alloc(3);
    c.delete();
    {
        temporary!(__tmp_0: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(__tmp_0 = Rc::new(RefCell::new(<D>::default()))))
            .bind_lvalue_const()
            .operator_call(Ptr::alloc(<A>::default()))
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
