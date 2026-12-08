extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Element {
    #[offset(0)]
    pub id: i64,
    #[offset(8)]
    pub value: i64,
}
impl Destructible for Element {
    fn destroy(this: Ptr<Self>) {
        printf!(
            b"%ld:%ld ",
            this.with(|__s| __s.id),
            this.with(|__s| __s.value)
        );
    }
}
impl IsNothrowMoveConstructible for Element {
    type Type = TrueType;
}
impl IsCopyConstructible for Element {
    type Type = TrueType;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: Ptr<Element> = Ptr::alloc_array(Box::new([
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
        for __i in (0..__p.len()).rev() {
            Destructible::destroy(__p.offset(__i as isize));
        }
        __p.delete();
    };
    printf!(b"\n");
    return 0;
}
pub fn __cpp2rust_init_globals() {}
