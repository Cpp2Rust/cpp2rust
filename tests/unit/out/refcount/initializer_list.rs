extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn f_0(bytes: ParameterObject<CxxInitializerList<i32>>) -> usize {
    let bytes = bytes.as_pointer();
    let mut buf: Ptr<CxxVector<i32>> = {
        let __p = Ptr::alloc(<CxxVector<i32>>::zero_init());
        Constructor::constructor((__p.clone()), (((bytes).clone()).bind_parameter_object(),));
        __p
    };
    let mut n: usize = CxxInitializerList::size(((bytes).clone()).bind_lvalue_const());
    {
        let __p = buf;
        Destructible::destroy(__p.clone());
        __p.delete();
    };
    return n;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_1: Value<Box<[ i32 ]> >  = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_1 = Rc::new(RefCell::new(Box::new([1, 2, 3,])))).decay(),
                        3
                    )))
                );
                f_0(ParameterObject::bind(__tmp_0.as_pointer()))
            }) == 3_usize)
        )
    };
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_3: Value<Box<[ i32 ]> >  = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_2: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::constructor(
            (v.clone()),
            ((temporary!(
                __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_3 = Rc::new(RefCell::new(Box::new([4, 5, 6,])))).decay(),
                    3
                )))
            ))
            .bind_parameter_object(),),
        )
    });
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read())
            + (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()))
            + (CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).read()))
            == 15)
    );
    temporary!(__tmp_4: Value<Box<[ i32 ]> >  = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
    let l: Value<CxxInitializerList<i32>> = Rc::new(RefCell::new(CxxInitializerList::new(
        temporary!(__tmp_4 = Rc::new(RefCell::new(Box::new([7, 8,])))).decay(),
        2,
    )));
    assert!((CxxInitializerList::size((l.as_pointer()).bind_lvalue_const()) == 2_usize));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
