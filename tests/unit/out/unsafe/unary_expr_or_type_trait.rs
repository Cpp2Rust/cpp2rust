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
#[repr(C, align(16))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub c: libc::c_char,
    pub x: i64,
}
pub unsafe fn pack_size_0() -> u64 {
    return ((0 as usize).wrapping_add((0 as usize)) as u64);
}
pub unsafe fn pack_size_1(mut args_0: i32, mut args_1: f64) -> u64 {
    return ((2 as usize).wrapping_add((2 as usize)) as u64);
}
pub unsafe fn may_throw_2() {}
pub unsafe fn no_throw_3() {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut arr: [i64; 4] = [0_i64; 4];
    let mut s: S = <S>::default();
    assert!(((::std::mem::size_of::<i32>()) == (4_usize)));
    assert!(((::std::mem::size_of::<[i64; 4]>()) == (32_usize)));
    assert!(((::std::mem::size_of::<S>()) == (16_usize)));
    assert!(((::std::mem::align_of::<i32>()) == (4_usize)));
    assert!(((::std::mem::align_of::<S>()) == (16_usize)));
    assert!(((::std::mem::align_of::<[i64; 4]>()) == (8_usize)));
    assert!(((::std::mem::align_of::<S>()) == (16_usize)));
    assert!(((pack_size_0()) == (0_u64)));
    assert!(((pack_size_1(1, 2_f64,)) == (4_u64)));
    assert!((true));
    assert!((!(false)));
    let mut may: bool = false;
    assert!((!(may)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
