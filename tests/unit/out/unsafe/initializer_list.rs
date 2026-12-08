#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(bytes: ParameterObject<UnsafeCxxInitializerList<i32>>) -> usize {
    let bytes = (bytes.as_ptr() as *mut UnsafeCxxInitializerList<i32>);
    let mut buf: *mut UnsafeCxxVector<i32> = {
        let __p: *mut UnsafeCxxVector<i32> =
            Box::leak(Box::new(<UnsafeCxxVector<i32>>::zero_init()));
        Constructor::constructor(
            (__p),
            ((&mut { (*bytes).clone() }).bind_parameter_object(),),
        );
        __p
    };
    let mut n: usize = UnsafeCxxInitializerList::size((bytes).bind_lvalue_const());
    {
        let __p = buf;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return n;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        (({
            let mut _bytes: UnsafeCxxInitializerList<i32> =
                UnsafeCxxInitializerList::new([1, 2, 3]);
            f_0(ParameterObject::bind(&mut _bytes))
        }) == (3_usize))
    );
    object!(v, UnsafeCxxVector<i32>, |v| Constructor::constructor(
        (v),
        ((&mut { UnsafeCxxInitializerList::new([4, 5, 6,]) }).bind_parameter_object(),)
    ));
    assert!(((UnsafeCxxVector::size((&mut v).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize))
            + (*UnsafeCxxVector::element((&mut v).bind_lvalue(), 1_usize)))
            + (*UnsafeCxxVector::element((&mut v).bind_lvalue(), 2_usize)))
            == (15))
    );
    let mut l: UnsafeCxxInitializerList<i32> = UnsafeCxxInitializerList::new([7, 8]);
    assert!(((UnsafeCxxInitializerList::size((&mut l).bind_lvalue_const())) == (2_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
