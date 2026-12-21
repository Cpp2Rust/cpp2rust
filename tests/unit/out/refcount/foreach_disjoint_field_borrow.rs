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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
    #[offset(24)]
    pub a: i32,
}
impl S {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct((field_ptr!(self, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
        field!(self, a).write({ (*_a0.upgrade().deref()).a });
    }
    pub fn constructor_1(self: Ptr<Self>) {
        Constructor::construct((field_ptr!(self, v)), ());
        field!(self, a).write(0_i32);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1());
    CxxVector::push_back_rvalue(
        (field_ptr!(s.as_pointer(), v)).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin(
            (field_ptr!(s.as_pointer(), v)).bind_lvalue()
        )));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end(
            (field_ptr!(s.as_pointer(), v)).bind_lvalue()
        )));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut e: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            (*s.borrow_mut()).a.postfix_inc();
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
