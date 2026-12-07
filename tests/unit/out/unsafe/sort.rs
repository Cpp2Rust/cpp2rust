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
    let mut v: Vec<i32> = Vec::new();
    v.push_moved(&mut 10);
    v.push_moved(&mut 1);
    v.push_moved(&mut 9);
    v.push_moved(&mut 2);
    v.push_moved(&mut 8);
    v.push_moved(&mut 3);
    v.push_moved(&mut 7);
    v.push_moved(&mut 4);
    v.push_moved(&mut 5);
    v.push_moved(&mut 6);
    {
        let mut __tmp_10 = { v.begin() };
        let __n = v.end().iter_distance(&__tmp_10);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_10.iter_at(__x) as *const i32;
            let __b = __tmp_10.iter_at(__y) as *const i32;
            if <i32 as LessThanComparable>::is_less(__a.bind(), __b.bind()) {
                std::cmp::Ordering::Less
            } else if <i32 as LessThanComparable>::is_less(__b.bind(), __a.bind()) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_10.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_10.iter_at(__i), __v);
        }
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ((v.len()).wrapping_sub(1_usize))) {
            'for_body: {
                assert!(((v[(i as usize)]) < (v[(((i).wrapping_add(1_u32)) as usize)])));
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
