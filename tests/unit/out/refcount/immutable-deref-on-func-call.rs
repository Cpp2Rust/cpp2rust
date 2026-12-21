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
pub struct Item {
    #[offset(0)]
    pub value: i32,
}
impl Item {
    pub fn foo(self: LvalueRef<Self>, mut other: Ptr<Item>) {
        let this = self.as_pointer();
        field!(other, value).write(10);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut arr: Ptr<Item> = Ptr::alloc_array(
        (0..2_usize)
            .map(|_| <Item>::default())
            .collect::<Box<[Item]>>(),
    );
    field!(elem!(arr, 0), value).write(1);
    field!(elem!(arr, 1), value).write(2);
    ({
        arr.offset((0) as isize)
            .bind_lvalue()
            .foo((arr.offset((1) as isize)))
    });
    let mut result: i32 =
        (elem!(arr, 0).with(|__s| __s.value) + elem!(arr, 1).with(|__s| __s.value));
    arr.delete();
    assert!((result == 11));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
