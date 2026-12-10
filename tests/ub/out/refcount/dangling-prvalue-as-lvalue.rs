extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(a: Ptr<i32>) -> Ptr<i32> {
    return (a).clone();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> >  = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::constructor(
            (v.clone()),
            ((temporary!(
                __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2,])))).decay(),
                    2
                )))
            ))
            .bind_parameter_object(),),
        )
    });
    let b: Ptr<i32> = {
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            foo_0(
                Indirection::indirection(
                    (temporary!(
                        __tmp_2 = Rc::new(RefCell::new(CxxVector::begin(
                            (v.as_pointer()).bind_lvalue()
                        )))
                    ))
                    .bind_lvalue_const(),
                )
                .as_pointer(),
            )
        })
    };
    CxxVector::clear((v.as_pointer()).bind_lvalue());
    return (b.read());
}
pub fn __cpp2rust_init_globals() {}
