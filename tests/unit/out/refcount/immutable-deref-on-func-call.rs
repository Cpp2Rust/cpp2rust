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
#[byte_size(4)]
pub struct Item {
    #[offset(0)]
    pub value: i32,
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
    ({ ItemImpl::foo(&arr.offset((0) as isize), (arr.offset((1) as isize))) });
    let mut result: i32 =
        (elem!(arr, 0).with(|__s| __s.value) + elem!(arr, 1).with(|__s| __s.value));
    arr.delete();
    assert!((result == 11));
    return 0;
}
pub trait ItemImpl {
    fn foo(&self, other: Ptr<Item>);
}
impl ItemImpl for Ptr<Item> {
    fn foo(&self, mut other: Ptr<Item>) {
        field!(other, value).write(10);
    }
}
pub fn __cpp2rust_init_globals() {}
