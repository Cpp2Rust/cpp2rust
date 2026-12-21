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
pub type Overload = u32;
pub const Overload_kMutableOverload: Overload = 1;
pub const Overload_kConstOverload: Overload = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn f_1(self: LvalueRef<Self>) -> Overload {
        let this = (self.as_ptr() as *mut S);
        return Overload_kMutableOverload;
    }
    pub unsafe fn f_2(self: LvalueRef<Const<Self>>) -> Overload {
        let this = (self.as_ptr() as *const S);
        return Overload_kConstOverload;
    }
    pub unsafe fn value_ref_3(self: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (self.as_ptr() as *mut S);
        return LvalueRef::bind(&mut (*this).v);
    }
    pub unsafe fn value_ref_4(self: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (self.as_ptr() as *const S);
        return LvalueRef::bind(&(*this).v);
    }
}
pub unsafe fn g_0(_a0: LvalueRef<S>) -> Overload {
    let _a0 = (_a0.as_ptr() as *mut S);
    return Overload_kMutableOverload;
}
pub unsafe fn g_1(_a0: LvalueRef<Const<S>>) -> Overload {
    let _a0 = (_a0.as_ptr() as *const S);
    return Overload_kConstOverload;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 7 };
    assert!((((&raw mut s).bind_lvalue().f_1() as i32) == (Overload_kMutableOverload as i32)));
    assert!(
        (((&raw const s).bind_lvalue_const().f_2() as i32) == (Overload_kConstOverload as i32))
    );
    assert!(((g_0(LvalueRef::bind(&mut s),) as i32) == (Overload_kMutableOverload as i32)));
    assert!(((g_1(LvalueRef::bind(&s),) as i32) == (Overload_kConstOverload as i32)));
    (*(((&raw mut s).bind_lvalue().value_ref_3()).as_ptr() as *mut i32)) = 9;
    assert!(((s.v) == (9)));
    assert!(
        ((*(((&raw const s).bind_lvalue_const().value_ref_4()).as_ptr() as *const i32)) == (9))
    );
    let cs: *const S = &s;
    assert!(
        (((&raw const (*cs)).bind_lvalue_const().f_2() as i32) == (Overload_kConstOverload as i32))
    );
    assert!((((*cs).v) == (9)));
    let mut p: *mut S = (&mut s as *mut S);
    (*p).v = 11;
    assert!(((s.v) == (11)));
    assert!((((&raw mut (*(p))).bind_lvalue().f_1() as i32) == (Overload_kMutableOverload as i32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
