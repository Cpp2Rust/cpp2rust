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
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let p: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (v.as_pointer()).bind_lvalue(),
    )));
    let r: Ptr<i32> = CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize);
    ({
        let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Indirection::indirection(__r.as_pointer(), (p.as_pointer()).bind_lvalue_const());
        RefCell::replace(&__r, ZeroInitialization::zero_init())
    })
    .as_pointer()
    .write((r.read()));
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
