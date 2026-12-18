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
    let mut r1: *mut bool = CxxVector::element((&mut v1).bind_lvalue(), 0_usize);
    assert!((*CxxVector::element((&mut v1).bind_lvalue(), 0_usize)) && (*r1));
    {
        let __this = (r1).bind_lvalue().as_ptr();
        **__this = false;
        __this.bind_lvalue()
    };
    assert!(!(*CxxVector::element((&mut v1).bind_lvalue(), 0_usize)));
    object!(it, (RandomAccessIterator<bool>), |it| (it)
        .write(CxxVector::begin((&mut v1).bind_lvalue())));
    object!(r2, (*mut bool), |r2| (r2).write(
        Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()
    ));
    {
        let __this = (r2).bind_lvalue().as_ptr();
        **__this = true;
        __this.bind_lvalue()
    };
    assert!(*CxxVector::element((&mut v1).bind_lvalue(), 0_usize));
    {
        let __this = (CxxVector::element((&mut v1).bind_lvalue(), 0_usize))
            .bind_lvalue()
            .as_ptr();
        **__this = false;
        __this.bind_lvalue()
    };
    assert!(!(*CxxVector::element((&mut v1).bind_lvalue(), 0_usize)));
    {
        object!(v, (CxxVector<bool>), |v| Constructor::constructor(
            (v),
            (
                (&mut (CxxInitializerList::new((&mut ([false, false, false,]) as *const bool), 3)))
                    .bind_parameter_object(),
            )
        ));
        let mut i: i32 = 0;
        let mut b: bool = *(*(({
            let __this = (CxxVector::element((&mut v).bind_lvalue(), (i.postfix_inc() as usize)))
                .bind_lvalue()
                .as_ptr();
            **__this = true;
            __this.bind_lvalue()
        })
        .as_ptr() as *mut *mut bool));
        assert!((b) && ((i) == (1)));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
