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
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Element {
    #[offset(0)]
    pub id: i64,
    #[offset(8)]
    pub value: i64,
}
impl Destructible for Element {
    fn destroy(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        printf!(
            b"%ld:%ld ",
            this.with(|__s| __s.id),
            this.with(|__s| __s.value)
        );
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: Ptr<Element> = Ptr::alloc_array(Box::<[_]>::from([
        Element {
            id: 1_i64,
            value: 10_i64,
        },
        Element {
            id: 2_i64,
            value: 20_i64,
        },
        Element {
            id: 3_i64,
            value: 30_i64,
        },
    ]));
    {
        let __p = a;
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    printf!(b"\n");
    return 0;
}
pub fn __cpp2rust_init_globals() {}
