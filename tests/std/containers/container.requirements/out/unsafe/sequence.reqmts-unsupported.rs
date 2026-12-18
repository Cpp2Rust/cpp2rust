#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut source: (Option<Box<i32>>, i32) =
        (Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32))), 2);
    let _dtor_source = std::mem::DropGuard::new(&raw mut source, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    object!(pairs, (CxxVector<(Option<Box<i32>>, i32)>), |pairs| {
        DefaultConstructible::default_constructor((pairs))
    });
    {
        temporary!(__tmp_1: RandomAccessIterator<(Option<Box<i32>>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<(Option<Box<i32>>, i32)> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<(Option<Box<i32>>, i32)> =
                ZeroInitialization::zero_init();
            (&raw mut __v).write(CxxVector::insert_rvalue(
                (&mut pairs).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    CopyConstructible::copy_constructor(
                        (&raw mut __tmp_0),
                        (temporary!(
                            __tmp_1,
                            (&raw mut __tmp_1).write(CxxVector::end((&mut pairs).bind_lvalue()))
                        ))
                        .bind_lvalue_const()
                    )
                ))
                .bind_parameter_object(),
                (&mut source).bind_rvalue(),
            ));
        }
    };
    assert!(
        ((*(((*(((&raw const (*(((CxxVector::element((&mut pairs).bind_lvalue(), 0_usize)
            .bind_lvalue())
        .as_ptr() as *mut (Option<Box<i32>>, i32))
            as *const (Option<Box<i32>>, i32)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut Option<Box<i32>>))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue())
        .as_ptr() as *mut i32))
            == (1))
    );
    assert!(
        (*(((&raw const (*(&mut source as *const (Option<Box<i32>>, i32))).0).bind_lvalue_const())
            .as_ptr() as *mut Option<Box<i32>>))
            .is_none()
    );
    assert!(
        ((*(((&raw const (*(&mut source as *const (Option<Box<i32>>, i32))).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (2))
    );
}
pub unsafe fn test_1() {
    let mut source: (Option<Box<i32>>, i32) =
        (Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32))), 2);
    let _dtor_source = std::mem::DropGuard::new(&raw mut source, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    object!(pairs, (CxxVector<(Option<Box<i32>>, i32)>), |pairs| {
        DefaultConstructible::default_constructor((pairs))
    });
    CxxVector::push_back_rvalue((&mut pairs).bind_lvalue(), (&mut source).bind_rvalue());
    assert!(
        ((*(((*(((&raw const (*(((CxxVector::element((&mut pairs).bind_lvalue(), 0_usize)
            .bind_lvalue())
        .as_ptr() as *mut (Option<Box<i32>>, i32))
            as *const (Option<Box<i32>>, i32)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut Option<Box<i32>>))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)
            .bind_lvalue())
        .as_ptr() as *mut i32))
            == (1))
    );
    assert!(
        (*(((&raw const (*(&mut source as *const (Option<Box<i32>>, i32))).0).bind_lvalue_const())
            .as_ptr() as *mut Option<Box<i32>>))
            .is_none()
    );
    assert!(
        ((*(((&raw const (*(&mut source as *const (Option<Box<i32>>, i32))).1).bind_lvalue_const())
            .as_ptr() as *mut i32))
            == (2))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
