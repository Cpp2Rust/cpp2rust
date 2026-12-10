extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn set_0(r: Ptr<i32>) {
    r.write(7);
}
pub fn take_1(r: Ptr<i32>) {
    r.write(8);
}
pub fn test_2() {
    let v: Value<i32> = Rc::new(RefCell::new(1));
    let cr: Ptr<i32> = v.as_pointer();
    ({ set_0((cr).clone()) });
    assert!(({ ((*v.borrow()) == 7) }));
    ({ take_1((cr).clone()) });
    assert!(({ ((*v.borrow()) == 8) }));
    object!(vec_, CxxVector<i32>, |vec_| {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        Constructor::constructor(
            (vec_.clone()),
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
    let cvec: Ptr<CxxVector<i32>> = vec_.as_pointer();
    {
        temporary!(__tmp_2: Value<i32 >);
        CxxVector::push_back_rvalue(
            ((cvec).clone()).bind_lvalue(),
            ({
                temporary!(__tmp_2 = Rc::new(RefCell::new(2)));
                __tmp_2.as_pointer()
            })
            .bind_rvalue(),
        )
    };
    assert!((CxxVector::size((vec_.as_pointer()).bind_lvalue_const()) == 2_usize));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
