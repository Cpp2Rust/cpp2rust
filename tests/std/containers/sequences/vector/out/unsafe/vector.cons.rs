#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Foo {
    pub v: i32,
    pub w: i32,
}
impl Foo {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Foo {
    fn default() -> Self {
        unsafe { Foo { v: 0_i32, w: 7 } }
    }
}
pub unsafe fn test_0() {
    object!(v, (CxxVector<Foo>), |v| Constructor::constructor(
        (v),
        (2_usize,)
    ));
    assert!(
        (((*((CxxVector::element((&mut v).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
            as *mut Foo))
            .v)
            == (0))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), 0_usize).bind_lvalue()).as_ptr()
                as *mut Foo))
                .w)
                == (7))
    );
    assert!(
        (((*((CxxVector::element((&mut v).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
            as *mut Foo))
            .v)
            == (0))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), 1_usize).bind_lvalue()).as_ptr()
                as *mut Foo))
                .w)
                == (7))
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
