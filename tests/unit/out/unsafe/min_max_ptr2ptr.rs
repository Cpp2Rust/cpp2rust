#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: i32 = 10;
    let mut b: i32 = 20;
    let mut pa: *mut i32 = (&mut a as *mut i32);
    let mut pb: *mut i32 = (&mut b as *mut i32);
    let mut ppa: *mut *mut i32 = (&mut pa as *mut *mut i32);
    let mut ppb: *mut *mut i32 = (&mut pb as *mut *mut i32);
    let mut r1: i32 = (*(({
        let __a: *const _ = (*ppa);
        let __b: *const _ = (*ppb);
        if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    })
    .as_ptr() as *const i32));
    let mut r2: i32 = (*(({
        let __a: *const _ = (*ppa);
        let __b: *const _ = (*ppb);
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b.bind_lvalue_const()
        } else {
            __a.bind_lvalue_const()
        }
    })
    .as_ptr() as *const i32));
    assert!((((r1) + (r2)) == (30)));
    let mut values: [i32; 2] = [2, 1];
    let mut low: *mut i32 = (&mut values[(0) as usize] as *mut i32);
    let mut high: *mut i32 = (&mut values[(1) as usize] as *mut i32);
    assert!(
        ((*(({
            let __a: *const _ = (&mut low);
            let __b: *const _ = (&mut high);
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const *mut i32))
            == (low))
    );
    assert!(
        ((*(({
            let __a: *const _ = (&mut high);
            let __b: *const _ = (&mut low);
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const *mut i32))
            == (low))
    );
    assert!(
        ((*(({
            let __a: *const _ = (&mut low);
            let __b: *const _ = (&mut high);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const *mut i32))
            == (high))
    );
    assert!(
        ((*(({
            let __a: *const _ = (&mut high);
            let __b: *const _ = (&mut low);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const *mut i32))
            == (high))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
