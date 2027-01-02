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
    object!(outer, (CxxVector<CxxVector<i32>>), |outer| {
        CxxVector::construct((outer.clone()), ())
    });
    object!(inner, (CxxVector<i32>), |inner| CxxVector::construct(
        (inner.clone()),
        ()
    ));
    CxxVector::push_back(
        (outer.as_pointer()).bind_lvalue(),
        (inner.as_pointer()).bind_lvalue_const(),
    );
    let mut sink: Ptr<CxxVector<i32>> = ({ (*outer.borrow()).back() });
    assert!(({ ((*sink.upgrade().deref()).size() == 0_usize) }));
    let mut p: Ptr<CxxVector<CxxVector<i32>>> = (outer.as_pointer());
    sink = ({ (*p.upgrade().deref()).back() });
    assert!(({ ((*sink.upgrade().deref()).size() == 0_usize) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
