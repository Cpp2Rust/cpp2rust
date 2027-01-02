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
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let p: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
    let r: Ptr<i32> = (v).element((1_usize));
    (Indirection::indirection((p.as_pointer()).bind_lvalue_const()))
        .as_pointer()
        .write((r.read()));
    assert!((((v).element((0_usize)).read()) == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
