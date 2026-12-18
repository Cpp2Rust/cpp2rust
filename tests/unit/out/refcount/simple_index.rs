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
    object!(v, (CxxVector<bool>), |v| Constructor::constructor(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([true,])))).decay()),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_0: Value<VectorBoolReference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (VectorBoolReference::operator_bool(
                (temporary!(
                    __tmp_0,
                    (__tmp_0.as_pointer()).write(VectorBoolReference::new(CxxVector::element(
                        (v.as_pointer()).bind_lvalue(),
                        (0_usize)
                    )))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(r, (VectorBoolReference), |r| (r.clone()).write(
        VectorBoolReference::new(CxxVector::element(
            (v.as_pointer()).bind_lvalue(),
            (0_usize)
        ))
    ));
    object!(copy, (VectorBoolReference), |copy| {
        CopyConstructible::copy_constructor((copy.clone()), (r.as_pointer()).bind_lvalue_const())
    });
    assert!((VectorBoolReference::operator_bool((copy.as_pointer()).bind_lvalue_const())));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
