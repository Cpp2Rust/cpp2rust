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
        {
            temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Constructor::constructor(
                (__p.clone()),
                ((temporary!(
                    __tmp_0,
                    CopyConstructible::copy_constructor(
                        (__tmp_0.as_pointer()),
                        ((bytes).clone()).bind_lvalue_const()
                    )
                ))
                .bind_parameter_object(),),
            )
        };
        __p
    };
    object!(n, (usize), |n| (n.clone()).write(CxxInitializerList::size(
        ((bytes).clone()).bind_lvalue_const()
    )));
    {
        let __p = buf;
        if !__p.is_null() {
            Destructible::destroy(BindTo::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    return (*n.borrow());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_2: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_1: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_2 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,]))))
                            .decay(),
                        3
                    )))
                );
                f_0(ParameterObject::bind(__tmp_1.as_pointer()))
            }) == 3_usize)
        )
    };
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read())
            + (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()))
            + (CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).read()))
            == 15)
    );
    temporary!(__tmp_3: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
    let l: Value<CxxInitializerList<i32>> = Rc::new(RefCell::new(CxxInitializerList::new(
        temporary!(__tmp_3 = Rc::new(RefCell::new(Box::<[_]>::from([7, 8,])))).decay(),
        2,
    )));
    assert!(
        ({
            let __v: Value<usize> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxInitializerList::size(
                (l.as_pointer()).bind_lvalue_const(),
            ));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        } == 2_usize)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
