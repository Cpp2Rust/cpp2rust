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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct NonCopy {
    pub data: CxxVector<i32>,
    pub tag: i32,
}
impl NonCopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).data));
        (&raw mut (*this).tag).write(0);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut arr: [NonCopy; 3] = ZeroInitialization::zero_init();
    for __tmp_0 in 0..3 {
        NonCopy::constructor_1(&raw mut (*&raw mut arr)[__tmp_0]);
    }
    let _dtor_arr =
        std::mem::DropGuard::new(&raw mut arr, |__p| unsafe { Destructible::destroy(__p) });
    arr[(0) as usize].tag = 7;
    {
        temporary!(__tmp_1: i32  = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut (*&mut arr[(1) as usize]).data).bind_lvalue(),
            (temporary!(__tmp_1 = 42)).bind_rvalue(),
        )
    };
    assert!(((arr[(0) as usize].tag) == (7)));
    assert!(
        ((CxxVector::size((&mut (*&mut arr[(1) as usize]).data).bind_lvalue_const())) == (1_usize))
    );
    assert!(
        ((*CxxVector::element((&mut (*&mut arr[(1) as usize]).data).bind_lvalue(), 0_usize))
            == (42))
    );
    assert!(((arr[(2) as usize].tag) == (0)));
    assert!(
        ((CxxVector::size((&mut (*&mut arr[(2) as usize]).data).bind_lvalue_const())) == (0_usize))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
