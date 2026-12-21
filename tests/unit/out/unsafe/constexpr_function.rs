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
pub unsafe fn runtime_only_0(mut x: i32) -> i32 {
    return ((x) * (2));
}
pub unsafe fn first_1(mut p: *const i32) -> i32 {
    return (*p);
}
pub unsafe fn scaled_2(mut x: i32) -> i32 {
    if ((x) < (0)) {
        return runtime_only_0(-x);
    }
    return x;
}
pub unsafe fn half_3(mut x: f64) -> f64 {
    return ((x) / (2_f64));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Flag {
    pub v: i32,
}
impl Flag {
    pub unsafe fn to_bool(self: LvalueRef<Const<Self>>) -> bool {
        let this = (self.as_ptr() as *const Flag);
        return (((*this).v) != (0));
    }
}
pub unsafe fn use_4(mut f: Flag) -> i32 {
    assert!(((&raw const f).bind_lvalue_const().to_bool()));
    return f.v;
}
pub unsafe fn checked_5(mut x: i32) -> i32 {
    assert!(((x) > (0)));
    return ((x) + (1));
}
pub unsafe fn in_constant_context_6() -> bool {
    {}
    return ((runtime_only_0(1)) == (0));
}
const _: () = assert!(true, "in_constant_context()");
pub unsafe fn imm_7(mut b: bool) -> bool {
    return b;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub v: i32,
}
impl P {
    pub unsafe fn get(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const P);
        return (*this).v;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut runtime_context: bool = in_constant_context_6();
    assert!((!(runtime_context)));
    let mut arr: [i32; 2] = [7, 8];
    assert!(((first_1((arr.as_mut_ptr()).cast_const(),)) == (7)));
    assert!(((first_1((arr.as_mut_ptr().offset((1) as isize)).cast_const(),)) == (8)));
    assert!(((scaled_2(3,)) == (3)));
    assert!(((scaled_2(-3_i32,)) == (6)));
    assert!(((half_3(5_f64,)) == (2.5_f64)));
    assert!(((checked_5(1,)) == (2)));
    let c: i32 = checked_5(4);
    assert!(((c) == (5)));
    assert!(((use_4(Flag { v: 2 },)) == (2)));
    let u: i32 = use_4(Flag { v: 3 });
    assert!(((u) == (3)));
    let mut ptr: *mut i32 = arr.as_mut_ptr();
    assert!((!(ptr).is_null()));
    let mut p: P = P { v: 9 };
    assert!((((&raw const p).bind_lvalue_const().get()) == (9)));
    let k: i32 = scaled_2(4);
    assert!(((k) == (4)));
    let ce: bool = true;
    assert!((ce));
    let n: i32 = if true { 13 } else { 17 };
    assert!(((n) == (13)));
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut s_8)));
    let mut rt: bool = false;
    assert!((!(rt)));
    let mut b: bool = imm_7(true);
    assert!((b));
    return 0;
}
static mut s_8: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
pub unsafe fn __cpp2rust_init_globals() {}
