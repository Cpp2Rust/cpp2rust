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
        CxxVector::construct(
            (__p.clone()),
            (
                ((Rc::new(RefCell::new((*bytes.upgrade().deref()).clone()))).as_pointer())
                    .bind_parameter_object(),
            ),
        );
        __p
    };
    let mut n: usize = CxxInitializerList::size(((bytes).clone()).bind_lvalue_const());
    {
        let __p = buf;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    return n;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_1 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,]))))
                            .decay()),
                        3
                    )))
                );
                f_0(ParameterObject::bind(__tmp_0.as_pointer()))
            }) == 3_usize)
        )
    };
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(((v).size() == 3_usize));
    assert!(
        (((((v).element((0_usize)).read()) + ((v).element((1_usize)).read()))
            + ((v).element((2_usize)).read()))
            == 15)
    );
    temporary!(__tmp_2: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
    let l: Value<CxxInitializerList<i32>> = Rc::new(RefCell::new(CxxInitializerList::new(
        (temporary!(__tmp_2 = Rc::new(RefCell::new(Box::<[_]>::from([7, 8,])))).decay()),
        2,
    )));
    assert!((CxxInitializerList::size((l.as_pointer()).bind_lvalue_const()) == 2_usize));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
