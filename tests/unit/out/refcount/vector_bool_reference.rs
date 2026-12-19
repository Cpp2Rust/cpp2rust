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
    object!(v1, (CxxVector<bool>), |v1| Constructor::constructor(
        (v1.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([true,])))).decay()),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(r1, (VectorBoolReference), |r1| (r1.clone()).write(
        VectorBoolReference::new(
            CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).as_pointer(),
        )
    ));
    {
        temporary!(__tmp_0: Value<VectorBoolReference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((VectorBoolReference::operator_bool(
                (temporary!(
                    __tmp_0,
                    (__tmp_0.as_pointer()).write(VectorBoolReference::new(
                        CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).as_pointer(),
                    ))
                ))
                .bind_lvalue_const()
            )) && (VectorBoolReference::operator_bool((r1.as_pointer()).bind_lvalue_const())))
        )
    };
    VectorBoolReference::assign((r1.as_pointer()).bind_lvalue(), (false));
    {
        temporary!(__tmp_1: Value<VectorBoolReference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!(VectorBoolReference::operator_bool(
                (temporary!(
                    __tmp_1,
                    (__tmp_1.as_pointer()).write(VectorBoolReference::new(
                        CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).as_pointer(),
                    ))
                ))
                .bind_lvalue_const()
            )))
        )
    };
    object!(it, (VectorBoolIterator<VectorBoolReference>), |it| (it
        .clone())
    .write(VectorBoolIterator::from_vector_iterator(CxxVector::begin(
        (v1.as_pointer()).bind_lvalue(),
    ))));
    object!(r2, (VectorBoolReference), |r2| (r2.clone()).write(
        Indirection::indirection((it.as_pointer()).bind_lvalue_const())
    ));
    VectorBoolReference::assign((r2.as_pointer()).bind_lvalue(), (true));
    {
        temporary!(__tmp_2: Value<VectorBoolReference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (VectorBoolReference::operator_bool(
                (temporary!(
                    __tmp_2,
                    (__tmp_2.as_pointer()).write(VectorBoolReference::new(
                        CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).as_pointer(),
                    ))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_3: Value<VectorBoolReference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        VectorBoolReference::assign(
            (temporary!(
                __tmp_3,
                (__tmp_3.as_pointer()).write(VectorBoolReference::new(
                    CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).as_pointer(),
                ))
            ))
            .bind_lvalue(),
            (false),
        )
    };
    {
        temporary!(__tmp_4: Value<VectorBoolReference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!(VectorBoolReference::operator_bool(
                (temporary!(
                    __tmp_4,
                    (__tmp_4.as_pointer()).write(VectorBoolReference::new(
                        CxxVector::element((v1.as_pointer()).bind_lvalue(), (0_usize)).as_pointer(),
                    ))
                ))
                .bind_lvalue_const()
            )))
        )
    };
    {
        object!(v, (CxxVector<bool>), |v| Constructor::constructor(
            (v.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([false, false, false,])))).decay()),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        ));
        let mut i: i32 = 0;
        let mut b: bool = {
            temporary!(__tmp_5: Value<VectorBoolReference > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            VectorBoolReference::operator_bool(
                ((VectorBoolReference::assign(
                    (temporary!(
                        __tmp_5,
                        (__tmp_5.as_pointer()).write(VectorBoolReference::new(
                            CxxVector::element(
                                (v.as_pointer()).bind_lvalue(),
                                (i.postfix_inc() as usize)
                            )
                            .as_pointer(),
                        ))
                    ))
                    .bind_lvalue(),
                    (true),
                ))
                .as_pointer())
                .bind_lvalue_const(),
            )
        };
        assert!(((b) && (i == 1)));
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
