#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(
    v: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    mut v3: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
) {
    UnsafeCxxVector::push_back_rvalue((v).bind_lvalue(), (&mut 20).bind_rvalue());
    let mut x: i32 = 0_i32;
    let mut v2: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    let mut v4: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
        (&mut v3 as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 0).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 1).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 3).bind_rvalue());
    x = (*UnsafeCxxVector::element((v).bind_lvalue(), 2_usize));
    (*UnsafeCxxVector::element((&mut v2).bind_lvalue(), 0_usize)) = 1;
    (*UnsafeCxxVector::element(
        (if true {
            (&mut v3 as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>)
        } else {
            (v)
        })
        .bind_lvalue(),
        0_usize,
    )) = 7;
    {
        CopyAssignable::copy_assign((&mut v2).bind_lvalue().as_ptr(), (v).bind_lvalue_const());
        &mut *(&mut v2).bind_lvalue().as_ptr()
    };
    (*UnsafeCxxVector::element((v4).bind_lvalue(), 1_usize)) = 13;
    assert!(((x) == (6)));
    assert!(((*UnsafeCxxVector::front((v).bind_lvalue())) == (4)));
    assert!(((*UnsafeCxxVector::element((v).bind_lvalue(), 1_usize)) == (5)));
    assert!(((*UnsafeCxxVector::element((v).bind_lvalue(), 2_usize)) == (6)));
    assert!(((*UnsafeCxxVector::back((v).bind_lvalue())) == (20)));
    assert!(((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), 0_usize)) == (4)));
    assert!(((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (5)));
    assert!(((*UnsafeCxxVector::element((&mut v2).bind_lvalue(), 2_usize)) == (6)));
    assert!(((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), 0_usize)) == (7)));
    assert!(((*UnsafeCxxVector::element((&mut v3).bind_lvalue(), 1_usize)) == (13)));
    UnsafeCxxVector::push_back_rvalue((v).bind_lvalue(), (&mut 20).bind_rvalue());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    let mut v2: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 4).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 5).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 6).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 8).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v2).bind_lvalue(), (&mut 9).bind_rvalue());
    fn_0(&mut v, {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(&raw mut __v, (&mut v2).bind_lvalue_const());
        __v
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
