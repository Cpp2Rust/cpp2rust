#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_eq_0(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.data_) } == { y.with(|__s| __s.data_) });
}
pub fn operator_lt_1(x: LvalueRef<Const<S>>, y: LvalueRef<Const<S>>) -> bool {
    let x = x.as_pointer();
    let y = y.as_pointer();
    return ({ x.with(|__s| __s.data_) } < { y.with(|__s| __s.data_) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    data_: i32,
}
impl S {
    pub fn constructor_1(self: Ptr<Self>, mut data: i32) {
        field!(self, data_).write(data);
    }
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        field!(self, data_).write({ (*_a0.upgrade().deref()).data_ });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, S::constructor_1(1));
    object!(b, S::constructor_1(2));
    object!(c, S::constructor_1(1));
    assert!(
        ({
            operator_eq_0(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        })
    );
    assert!(
        ({
            operator_lt_1(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_lt_1(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
