#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v1, (CxxVector<bool>), |v1| Constructor::constructor(
        (v1),
        (
            (&mut (CxxInitializerList::new((&mut ([true,]) as *const bool), 1)))
                .bind_parameter_object(),
        )
    ));
    object!(r1, (VectorBoolReference), |r1| (r1).write(
        VectorBoolReference::new(CxxVector::element((&mut v1).bind_lvalue(), (0_usize)))
    ));
    {
        temporary!(__tmp_0: VectorBoolReference = ZeroInitialization::zero_init());
        assert!(
            ((VectorBoolReference::operator_bool(
                (temporary!(
                    __tmp_0,
                    (&raw mut __tmp_0).write(VectorBoolReference::new(CxxVector::element(
                        (&mut v1).bind_lvalue(),
                        (0_usize)
                    )))
                ))
                .bind_lvalue_const()
            )) && (VectorBoolReference::operator_bool((&mut r1).bind_lvalue_const())))
        )
    };
    VectorBoolReference::assign((&mut r1).bind_lvalue(), (false));
    {
        temporary!(__tmp_1: VectorBoolReference = ZeroInitialization::zero_init());
        assert!(
            (!(VectorBoolReference::operator_bool(
                (temporary!(
                    __tmp_1,
                    (&raw mut __tmp_1).write(VectorBoolReference::new(CxxVector::element(
                        (&mut v1).bind_lvalue(),
                        (0_usize)
                    )))
                ))
                .bind_lvalue_const()
            )))
        )
    };
    object!(it, (VectorBoolIterator<VectorBoolReference>), |it| (it)
        .write(VectorBoolIterator::from_vector_iterator(
            CxxVector::begin((&mut v1).bind_lvalue(),)
        )));
    object!(r2, (VectorBoolReference), |r2| (r2)
        .write(Indirection::indirection((&mut it).bind_lvalue_const())));
    VectorBoolReference::assign((&mut r2).bind_lvalue(), (true));
    {
        temporary!(__tmp_2: VectorBoolReference = ZeroInitialization::zero_init());
        assert!(
            (VectorBoolReference::operator_bool(
                (temporary!(
                    __tmp_2,
                    (&raw mut __tmp_2).write(VectorBoolReference::new(CxxVector::element(
                        (&mut v1).bind_lvalue(),
                        (0_usize)
                    )))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_3: VectorBoolReference = ZeroInitialization::zero_init());
        VectorBoolReference::assign(
            (temporary!(
                __tmp_3,
                (&raw mut __tmp_3).write(VectorBoolReference::new(CxxVector::element(
                    (&mut v1).bind_lvalue(),
                    (0_usize)
                )))
            ))
            .bind_lvalue(),
            (false),
        )
    };
    {
        temporary!(__tmp_4: VectorBoolReference = ZeroInitialization::zero_init());
        assert!(
            (!(VectorBoolReference::operator_bool(
                (temporary!(
                    __tmp_4,
                    (&raw mut __tmp_4).write(VectorBoolReference::new(CxxVector::element(
                        (&mut v1).bind_lvalue(),
                        (0_usize)
                    )))
                ))
                .bind_lvalue_const()
            )))
        )
    };
    {
        object!(v, (CxxVector<bool>), |v| Constructor::constructor(
            (v),
            (
                (&mut (CxxInitializerList::new((&mut ([false, false, false,]) as *const bool), 3)))
                    .bind_parameter_object(),
            )
        ));
        let mut i: i32 = 0;
        let mut b: bool = {
            temporary!(__tmp_5: VectorBoolReference = ZeroInitialization::zero_init());
            VectorBoolReference::operator_bool(
                ((VectorBoolReference::assign(
                    (temporary!(
                        __tmp_5,
                        (&raw mut __tmp_5).write(VectorBoolReference::new(CxxVector::element(
                            (&mut v).bind_lvalue(),
                            (i.postfix_inc() as usize)
                        )))
                    ))
                    .bind_lvalue(),
                    (true),
                ))
                .as_ptr() as *mut VectorBoolReference)
                    .bind_lvalue_const(),
            )
        };
        assert!(((b) && ((i) == (1))));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
