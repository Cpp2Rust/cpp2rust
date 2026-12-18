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
    object!(v, (CxxVector<bool>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([true,]) as *const bool), 1)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_0: VectorBoolReference = ZeroInitialization::zero_init());
        assert!(
            (VectorBoolReference::operator_bool(
                (temporary!(
                    __tmp_0,
                    (&raw mut __tmp_0).write(VectorBoolReference::new(CxxVector::element(
                        (&mut v).bind_lvalue(),
                        (0_usize)
                    )))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    object!(r, (VectorBoolReference), |r| (r).write(
        VectorBoolReference::new(CxxVector::element((&mut v).bind_lvalue(), (0_usize)))
    ));
    object!(copy, (VectorBoolReference), |copy| {
        CopyConstructible::copy_constructor((copy), (&mut r).bind_lvalue_const())
    });
    assert!((VectorBoolReference::operator_bool((&mut copy).bind_lvalue_const())));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
