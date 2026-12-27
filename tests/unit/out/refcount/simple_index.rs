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
    object!(mut v, (CxxVector<bool>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([true,])))).decay()),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!((((v).element((0_usize))).read()));
    let mut r: Ptr<bool> = (v).element((0_usize));
    let mut copy: Ptr<bool> = (r).clone();
    assert!(((copy).read()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
