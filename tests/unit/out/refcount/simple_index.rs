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
    object!(v, CxxVector<bool>, |v| {
        temporary!(__tmp_1: Value<Box<[ bool ]> >  = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::constructor(
            (v.clone()),
            ((temporary!(
                __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([true,])))).decay(),
                    1
                )))
            ))
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_2: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (*temporary!(
                __tmp_2 = Rc::new(RefCell::new(CxxVector::element(
                    (v.as_pointer()).bind_lvalue(),
                    0_usize
                )))
            )
            .upgrade()
            .deref())
            .read()
        )
    };
    let mut r: Ptr<bool> = CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize);
    let mut copy: Ptr<bool> = (r).clone();
    assert!(copy.read());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
