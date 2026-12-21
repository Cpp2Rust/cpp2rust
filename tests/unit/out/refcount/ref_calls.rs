#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn bar_0() -> i32 {
    return 1;
}
pub fn foo_1(x: LvalueRef<i32>) -> LvalueRef<i32> {
    let x = x.as_pointer();
    return LvalueRef::bind((x).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(5));
    let y: Value<i32> = Rc::new(RefCell::new(
        (({ foo_1(LvalueRef::bind(x.as_pointer())) })
            .as_pointer()
            .read()),
    ));
    let z: Ptr<i32> = ({ foo_1(LvalueRef::bind(x.as_pointer())) }).as_pointer();
    assert!(
        (({
            ({
                ((({ foo_1(LvalueRef::bind(x.as_pointer())) })
                    .as_pointer()
                    .read())
                    + (({ foo_1(LvalueRef::bind(y.as_pointer())) })
                        .as_pointer()
                        .read()))
            } + {
                (({ foo_1(LvalueRef::bind((z).clone())) })
                    .as_pointer()
                    .read())
            })
        } + { ({ bar_0() }) })
            == 16)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
