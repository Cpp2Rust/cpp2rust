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
        temporary!(__tmp_1: Value<i32 >);
        temporary!(__tmp_3: Value<i32 >);
        match (
            {
                temporary!(__tmp_1 = Rc::new(RefCell::new(1)));
                __tmp_1.as_pointer()
            },
            {
                temporary!(__tmp_3 = Rc::new(RefCell::new(2)));
                __tmp_3.as_pointer()
            },
        ) {
            (__tmp_0, __tmp_2) => {
                if LessThanComparable::is_less(
                    (__tmp_2).clone().clone().bind_lvalue_const(),
                    (__tmp_0).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_2).clone()
                } else {
                    (__tmp_0).clone()
                }
            }
        }
    };
    let b: Ptr<i32> = {
        temporary!(__tmp_5: Value<i32 >);
        temporary!(__tmp_7: Value<i32 >);
        match (
            {
                temporary!(__tmp_5 = Rc::new(RefCell::new(1)));
                __tmp_5.as_pointer()
            },
            {
                temporary!(__tmp_7 = Rc::new(RefCell::new(2)));
                __tmp_7.as_pointer()
            },
        ) {
            (__tmp_4, __tmp_6) => {
                if LessThanComparable::is_less(
                    (__tmp_4).clone().clone().bind_lvalue_const(),
                    (__tmp_6).clone().clone().bind_lvalue_const(),
                ) {
                    (__tmp_6).clone()
                } else {
                    (__tmp_4).clone()
                }
            }
        }
    };
    return (({ (a.read()) } == { (b.read()) }) as i32);
}
pub fn __cpp2rust_init_globals() {}
