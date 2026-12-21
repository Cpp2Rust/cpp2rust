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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer_RunInfo {
    pub block_idx: i32,
    pub num_extra_zero_runs: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Outer {
    pub runs: CxxVector<Outer_RunInfo>,
}
impl Outer {
    pub unsafe fn constructor_3(self: *mut Self, _a0: RvalueRef<Outer>) {
        let _a0 = (_a0.as_ptr() as *mut Outer);
        Constructor::construct((&raw mut (*self).runs), ((&mut (*_a0).runs).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        Constructor::construct((&raw mut (*self).runs), ());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(o, Outer::constructor_1());
    let mut info: Outer_RunInfo = <Outer_RunInfo>::default();
    info.block_idx = 1;
    info.num_extra_zero_runs = 2;
    CxxVector::push_back((&mut o.runs).bind_lvalue(), (&mut info).bind_lvalue_const());
    assert!(((CxxVector::size((&mut o.runs).bind_lvalue_const())) == (1_usize)));
    assert!((((*CxxVector::element((&mut o.runs).bind_lvalue(), (0_usize))).block_idx) == (1)));
    assert!(
        (((*CxxVector::element((&mut o.runs).bind_lvalue(), (0_usize))).num_extra_zero_runs)
            == (2))
    );
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Outer_RunInfo {
    unsafe fn construct(self: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        self.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Outer_RunInfo {
    unsafe fn construct(self: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        self.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
