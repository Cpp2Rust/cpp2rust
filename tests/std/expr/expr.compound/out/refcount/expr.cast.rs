extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn set_0(r: LvalueRef<i32>) {
    let r = r.as_pointer();
    r.write(7);
}
pub fn take_1(r: RvalueRef<i32>) {
    let r = r.as_pointer();
    r.write(8);
}
pub fn test_2() {
    let v: Value<i32> = Rc::new(RefCell::new(1));
    let cr: Ptr<i32> = v.as_pointer();
    ({ set_0(LvalueRef::bind((cr).clone())) });
    assert!(({ ((*v.borrow()) == 7) }));
    ({ take_1(RvalueRef::bind((cr).clone())) });
    assert!(({ ((*v.borrow()) == 8) }));
    object!(vec_, (CxxVector<i32>), |vec_| Constructor::constructor(
        (vec_.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1,]))))
                .as_pointer()
                .decay(),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let cvec: Ptr<CxxVector<i32>> = vec_.as_pointer();
    CxxVector::push_back_rvalue(
        ((cvec).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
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
