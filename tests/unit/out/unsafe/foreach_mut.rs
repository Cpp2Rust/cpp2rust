extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
    let mut v1: Vec<i32> = Vec::new();
    {
        let __a1 = move_constructed_unsafe(&raw mut 1);
        v1.push(__a1)
    };
    {
        let __a1 = move_constructed_unsafe(&raw mut 2);
        v1.push(__a1)
    };
    {
        let __a1 = move_constructed_unsafe(&raw mut 3);
        v1.push(__a1)
    };
    let mut sum: i32 = 0;
    'loop_: for x in IterRange::new(v1.begin(), v1.end()) {
        let mut x: i32 = (*x.iter_deref());
        sum += (*x.prefix_inc());
    }
    'loop_: for x in IterRange::new(v1.begin(), v1.end()) {
        let x: i32 = (*x.iter_deref());
        sum += x;
    }
    'loop_: for x in IterRange::new(v1.begin(), v1.end()) {
        let x: *mut i32 = &mut (*x.iter_deref());
        (*x) += 10;
    }
    'loop_: for x in IterRange::new(v1.begin(), v1.end()) {
        let x: *const i32 = &(*x.iter_deref());
        sum += (*x);
    }
    let mut v2: Vec<*mut i32> = Vec::new();
    {
        let __a1 = move_constructed_unsafe(&raw mut (&mut v1[(0_usize)] as *mut i32));
        v2.push(__a1)
    };
    {
        let __a1 = move_constructed_unsafe(&raw mut (&mut v1[(1_usize)] as *mut i32));
        v2.push(__a1)
    };
    {
        let __a1 = move_constructed_unsafe(&raw mut (&mut v1[(2_usize)] as *mut i32));
        v2.push(__a1)
    };
    'loop_: for p in IterRange::new(v2.begin(), v2.end()) {
        let mut p: *mut i32 = (*p.iter_deref());
        (*p) += 5;
    }
    'loop_: for p in IterRange::new(v2.begin(), v2.end()) {
        let p: *mut i32 = (*p.iter_deref());
        sum += (*p);
    }
    'loop_: for p in IterRange::new(v2.begin(), v2.end()) {
        let mut p: *mut i32 = (*p.iter_deref());
        (*p) += 5;
    }
    'loop_: for p in IterRange::new(v2.begin(), v2.end()) {
        let mut p: *const i32 = (*p.iter_deref()).cast_const();
        sum += (*p);
    }
    assert!(((sum) == (168)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
