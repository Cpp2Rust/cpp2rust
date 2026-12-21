#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub trait Animal {
    fn bark(&self) -> bool;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    CppRecord,
    VaArg,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(8)]
pub struct Dog {}
impl Dog {
    pub fn constructor_1(self: Ptr<Self>) {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    CppRecord,
    VaArg,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(8)]
pub struct Cat {}
impl Cat {
    fn meow(self: LvalueRef<Const<Self>>) -> bool {
        let this = self.as_pointer();
        return true;
    }
    pub fn constructor_1(self: Ptr<Self>) {}
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(dog, Dog::constructor_1());
    let mut animal: PtrDyn<dyn Animal> = (dog.as_pointer()).to_dyn::<dyn Animal>(|w| w);
    let mut eat1: bool = ({ (*animal.upgrade().deref()).bark() });
    object!(cat, Cat::constructor_1());
    animal = (cat.as_pointer()).to_dyn::<dyn Animal>(|w| w);
    let mut eat2: bool = ({ (*animal.upgrade().deref()).bark() });
    assert!(((eat1) && (!(eat2))));
    return 0;
}
impl Animal for Cat {
    fn bark(&self) -> bool {
        return false;
    }
}
impl Animal for Dog {
    fn bark(&self) -> bool {
        return true;
    }
}
pub fn __cpp2rust_init_globals() {}
