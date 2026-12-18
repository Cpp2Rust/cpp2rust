extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Ptr<i32> = {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (
            temporary!(__tmp_1 = Rc::new(RefCell::new(1))),
            temporary!(__tmp_3 = Rc::new(RefCell::new(2))),
        ) {
            (__tmp_0, __tmp_2) => {
                if LessThanComparable::is_less(
                    ((__tmp_2).clone()).clone().bind_lvalue_const(),
                    ((__tmp_0).clone()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_2).clone()).bind_lvalue_const()
                } else {
                    ((__tmp_0).clone()).bind_lvalue_const()
                }
            }
        })
        .as_pointer()
    };
    let b: Ptr<i32> = {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (
            temporary!(__tmp_5 = Rc::new(RefCell::new(1))),
            temporary!(__tmp_7 = Rc::new(RefCell::new(2))),
        ) {
            (__tmp_4, __tmp_6) => {
                if LessThanComparable::is_less(
                    ((__tmp_4).clone()).clone().bind_lvalue_const(),
                    ((__tmp_6).clone()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_6).clone()).bind_lvalue_const()
                } else {
                    ((__tmp_4).clone()).bind_lvalue_const()
                }
            }
        })
        .as_pointer()
    };
    return (({ (a.read()) } == { (b.read()) }) as i32);
}
pub fn __cpp2rust_init_globals() {}
