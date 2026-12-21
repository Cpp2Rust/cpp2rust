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
pub struct S {
    pub x: i32,
    pub y: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut base: i32 = 10;
    let mut add_base: FnPtr<fn(i32) -> i32> = lambda!(
        {
            let base: *mut i32 = &mut base;
        },
        |mut x: i32| -> i32 {
            return ((x) + (*base));
        }
    );
    assert!(((add_base.call(5,)) == (15)));
    base = 100;
    assert!(((add_base.call(5,)) == (105)));
    let mut s: S = S { x: 1, y: 2 };
    let mut sum: FnPtr<fn() -> i32> = lambda!(
        {
            let s: *mut S = &mut s;
        },
        || -> i32 {
            return (((*s).x) + ((*s).y));
        }
    );
    assert!(((sum.call()) == (3)));
    s.x = 50;
    assert!(((sum.call()) == (52)));
    let mut counter: i32 = 0;
    let mut bump: FnPtr<fn()> = lambda!(
        {
            let counter: *mut i32 = &mut counter;
        },
        || {
            (*counter).postfix_inc();
        }
    );
    bump.call();
    bump.call();
    assert!(((counter) == (2)));
    let mut arr: [u16; 4] = [3_u16, 1_u16, 2_u16, 0_u16];
    let mut swap: FnPtr<fn(usize, usize)> = lambda!(
        {
            let arr: *mut [u16; 4] = &mut arr;
        },
        |mut i: usize, mut j: usize| {
            let mut t: u16 = (*arr)[(j)];
            (*arr)[(j)] = (*arr)[(i)];
            (*arr)[(i)] = t;
        }
    );
    swap.call(0_usize, 3_usize);
    assert!(((arr[(0) as usize] as i32) == (0)));
    assert!(((arr[(3) as usize] as i32) == (3)));
    let mut total: i32 = 0;
    let mut add: FnPtr<fn(i32)> = lambda!(
        {
            let t: *mut i32 = &mut total;
        },
        |mut x: i32| {
            (*t) += x;
        }
    );
    add.call(2);
    add.call(3);
    assert!(((total) == (5)));
    let mut set_y: FnPtr<fn(i32)> = lambda!(
        {
            let y: *mut i32 = &mut s.y;
        },
        |mut v: i32| {
            (*y) = v;
        }
    );
    set_y.call(9);
    assert!(((s.y) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
