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
        temporary!(__tmp_1: Value<Box<[ bool ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<bool> >);
        Constructor::constructor(
            (v.clone()),
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([true,]))));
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
    {
        temporary!(__tmp_2: Ptr<bool> );
        assert!(
            (*{
                temporary!(__tmp_2 = CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize));
                &mut __tmp_2
            })
            .read()
        )
    };
    let mut r: Ptr<bool> = CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize);
    let mut copy: Ptr<bool> = (r).clone();
    assert!(copy.read());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
