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
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Holder {
    pub v: CxxVector<i32>,
}
impl Holder {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = (_a0.as_ptr() as *mut Holder);
        Constructor::construct((&raw mut (*this).v), ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).v), ());
    }
}
pub unsafe fn write_through_0(mut p: *mut i32) {
    (*p) = 42;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));
    CxxVector::push_back((&mut v).bind_lvalue(), (10));
    CxxVector::push_back((&mut v).bind_lvalue(), (20));
    let mut p: *mut CxxVector<i32> = (&mut v as *mut CxxVector<i32>);
    let mut a: i32 = (*(*p).element((0_usize)));
    (*(*p).element((1_usize))) = 30;
    object!(h, Holder::constructor_1());
    CxxVector::push_back((&mut h.v).bind_lvalue(), (40));
    CxxVector::push_back((&mut h.v).bind_lvalue(), (50));
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    let mut b: i32 = (*((*hp).v).element((0_usize)));
    (*((*hp).v).element((1_usize))) = 60;
    assert!(((a) == (10)));
    assert!(((*(*p).element((1_usize))) == (30)));
    assert!(((b) == (40)));
    assert!(((*((*hp).v).element((1_usize))) == (60)));
    write_through_0((&mut *(*p).at((0_usize))));
    assert!(((*(*p).element((0_usize))) == (42)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
