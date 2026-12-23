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
#[byte_size(8)]
pub struct HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct HasTwoShorts {
    #[offset(0)]
    pub first: i16,
    #[offset(2)]
    pub second: i16,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut pm: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(HasTwoInts, second) as isize);
    let obj: Value<HasTwoShorts> = Rc::new(RefCell::new(HasTwoShorts {
        first: 3_i16,
        second: 4_i16,
    }));
    return ((obj.as_pointer().reinterpret_cast::<HasTwoInts>())
        .member::<i32>(pm)
        .read());
}
pub fn __cpp2rust_init_globals() {}
