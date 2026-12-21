#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
pub struct NonCopy {
    pub data: CxxVector<i32>,
    pub tag: i32,
}
impl NonCopy {
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<NonCopy>) {
        let _a0 = (_a0.as_ptr() as *mut NonCopy);
        Constructor::construct((&raw mut (*self).data), ((&mut (*_a0).data).bind_rvalue(),));
        (&raw mut (*self).tag).write((*_a0).tag);
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        Constructor::construct((&raw mut (*self).data), ());
        (&raw mut (*self).tag).write(0);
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
    let _dtor_arr = std::mem::DropGuard::new(&raw mut arr, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    arr[(0) as usize].tag = 7;
    CxxVector::push_back_rvalue(
        (&mut arr[(1) as usize].data).bind_lvalue(),
        (&mut (42)).bind_rvalue(),
    );
    assert!(((arr[(0) as usize].tag) == (7)));
    assert!(((CxxVector::size((&mut arr[(1) as usize].data).bind_lvalue_const())) == (1_usize)));
    assert!(
        ((*CxxVector::element((&mut arr[(1) as usize].data).bind_lvalue(), (0_usize))) == (42))
    );
    assert!(((arr[(2) as usize].tag) == (0)));
    assert!(((CxxVector::size((&mut arr[(2) as usize].data).bind_lvalue_const())) == (0_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
