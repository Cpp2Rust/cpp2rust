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
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (v.clone()),
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2, 3,]))));
                            __tmp_1.decay()
                        },
                        3
                    )))
                );
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    let mut idx: usize = CxxVector::size((v.as_pointer()).bind_lvalue_const());
    let mut p: Ptr<i32> = (CxxVector::at((v.as_pointer()).bind_lvalue(), idx));
    return (((p).is_null()) as i32);
}
pub fn __cpp2rust_init_globals() {}
