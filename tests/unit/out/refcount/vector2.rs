extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fn_0(v: LvalueRef<CxxVector<i32>>, v3: ParameterObject<CxxVector<i32>>) {
    let v3 = v3.as_pointer();
    let v = v.as_pointer();
    CxxVector::push_back_rvalue(
        ((v).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(20))).as_pointer()).bind_rvalue(),
    );
    let mut x: i32 = 0_i32;
    object!(v2, (CxxVector<i32>), |v2| {
        DefaultConstructible::default_constructor((v2.clone()))
    });
    let mut v4: Ptr<CxxVector<i32>> = (v3).clone();
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(0))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    x = ((CxxVector::element(((v).clone()).bind_lvalue(), (2_usize)).bind_lvalue())
        .as_pointer()
        .read());
    (CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_pointer()
        .write(1);
    (CxxVector::element(
        (if true { (v3).clone() } else { (v).clone() }).bind_lvalue(),
        (0_usize),
    )
    .bind_lvalue())
    .as_pointer()
    .write(7);
    CopyAssignable::copy_assign(
        (v2.as_pointer()).bind_lvalue(),
        ((v).clone()).bind_lvalue_const(),
    );
    (CxxVector::element(((v4).clone()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .write(13);
    assert!((x == 6));
    assert!(
        (((CxxVector::front(((v).clone()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 4)
    );
    assert!(
        (((CxxVector::element(((v).clone()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 5)
    );
    assert!(
        (((CxxVector::element(((v).clone()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 6)
    );
    assert!(
        (((CxxVector::back(((v).clone()).bind_lvalue()).bind_lvalue())
            .as_pointer()
            .read())
            == 20)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 4)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 5)
    );
    assert!(
        (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 6)
    );
    assert!(
        (((CxxVector::element(((v3).clone()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 7)
    );
    assert!(
        (((CxxVector::element(((v3).clone()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 13)
    );
    CxxVector::push_back_rvalue(
        ((v).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(20))).as_pointer()).bind_rvalue(),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    object!(v2, (CxxVector<i32>), |v2| {
        DefaultConstructible::default_constructor((v2.clone()))
    });
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(4))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(5))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(6))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(8))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(9))).as_pointer()).bind_rvalue(),
    );
    {
        temporary!(__tmp_0: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (__tmp_0.as_pointer()),
                    (v2.as_pointer()).bind_lvalue_const()
                )
            );
            fn_0(
                LvalueRef::bind(v.as_pointer()),
                ParameterObject::bind(__tmp_0.as_pointer()),
            )
        })
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
