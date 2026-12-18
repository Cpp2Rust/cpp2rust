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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn f_1(this: LvalueRef<Self>) -> Overload {
        let this = (this.as_ptr() as *mut S);
        return Overload_kMutableOverload;
    }
    pub unsafe fn f_2(this: LvalueRef<Const<Self>>) -> Overload {
        let this = (this.as_ptr() as *const S);
        return Overload_kConstOverload;
    }
    pub unsafe fn value_ref_3(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut S);
        return &mut (*this).v;
    }
    pub unsafe fn value_ref_4(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr() as *const S);
        return &(*this).v;
    }
}
pub unsafe fn g_0(_a0: *mut S) -> Overload {
    return Overload_kMutableOverload;
}
pub unsafe fn g_1(_a0: *const S) -> Overload {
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
    assert!(((S::f_1(LvalueRef::bind(&raw mut s),) as i32) == (Overload_kMutableOverload as i32)));
    assert!(((S::f_2(LvalueRef::bind(&raw const s),) as i32) == (Overload_kConstOverload as i32)));
    assert!(((g_0(&mut s,) as i32) == (Overload_kMutableOverload as i32)));
    assert!(((g_1(&s,) as i32) == (Overload_kConstOverload as i32)));
    (*S::value_ref_3(LvalueRef::bind(&raw mut s))) = 9;
    assert!(((s.v) == (9)));
    assert!(((*S::value_ref_4(LvalueRef::bind(&raw const s),)) == (9)));
    let cs: *const S = &s;
    assert!(
        ((S::f_2(LvalueRef::bind(&raw const (*cs)),) as i32) == (Overload_kConstOverload as i32))
    );
    assert!((((*cs).v) == (9)));
    let mut p: *mut S = (&mut s as *mut S);
    (*p).v = 11;
    assert!(((s.v) == (11)));
    assert!(
        ((S::f_1(LvalueRef::bind(&raw mut (*(p))),) as i32) == (Overload_kMutableOverload as i32))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
