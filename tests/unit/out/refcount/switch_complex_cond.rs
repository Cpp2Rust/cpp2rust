#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn switch_complex_cond_0(mut p: Ptr<i32>, mut bias: i32) -> i32 {
    'switch: {
        match { ({ (p.read()) } + { bias }) } {
            __v if __v == 0 => {
                return 1;
            }
            __v if __v == 5 => {
                return 2;
            }
            __v if __v == 10 => {
                return 3;
            }
            _ => {
                return 0;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p_val: Value<i32> = Rc::new(RefCell::new(5));
    assert!((({ switch_complex_cond_0((p_val.as_pointer()), 0,) }) == 2));
    assert!((({ switch_complex_cond_0((p_val.as_pointer()), 5,) }) == 3));
    assert!((({ switch_complex_cond_0((p_val.as_pointer()), -5_i32,) }) == 1));
    assert!((({ switch_complex_cond_0((p_val.as_pointer()), 99,) }) == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
