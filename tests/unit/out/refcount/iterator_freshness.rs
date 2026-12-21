#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(a0: ParameterObject<RandomAccessIterator<i32>>) {
    let a0 = a0.as_pointer();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(vec_, (CxxVector<i32>), |vec_| Constructor::construct(
        (vec_.clone()),
        ((4_usize),)
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it.clone())
        .write(CxxVector::begin((vec_.as_pointer()).bind_lvalue())));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0,
                Constructor::construct(
                    (__tmp_0.as_pointer()),
                    ((it.as_pointer()).bind_lvalue_const(),)
                )
            );
            foo_0(ParameterObject::bind(__tmp_0.as_pointer()))
        })
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
