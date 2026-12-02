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
    let v1: Value<Vec<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));
    let v2: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::from([1])));
    CopyConstructible::push_copied(&v1.as_pointer(), v2.as_pointer());
    assert!(
        ({
            ((match ({
                let __n = (*v1.borrow()).len() - 1;
                v1.decay().offset((__n) as isize)
            },)
            {
                (__tmp_0,) => {
                    if 0_usize >= (*__tmp_0.upgrade().deref()).len() {
                        panic!("out of bounds access")
                    }
                    __tmp_0.decay().offset((0_usize) as isize)
                }
            }
            .read())
                == 1)
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
