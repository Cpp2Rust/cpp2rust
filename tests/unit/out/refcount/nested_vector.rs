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
    object!(v1, CxxVector<CxxVector<i32>>, |v1| {
        DefaultConstructible::default_constructor((v1.clone()))
    });
    object!(v2, CxxVector<i32>, |v2| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (v2.clone()),
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1,]))));
                            __tmp_1.decay()
                        },
                        1
                    )))
                );
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    CxxVector::push_back(
        (v1.as_pointer()).bind_lvalue(),
        (v2.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        ((CxxVector::at(
            (CxxVector::back((v1.as_pointer()).bind_lvalue())).bind_lvalue(),
            0_usize
        )
        .read())
            == 1)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
