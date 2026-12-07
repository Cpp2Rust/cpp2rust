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
    v.push_moved(&mut 4);
    v.push_moved(&mut 7);
    let mut it: UnsafeRandomAccessIterator<i32> = {
        let mut __tmp_2 = { v.begin() };
        let mut __tmp_3 = { v.end() };
        let mut __it = (__tmp_2).clone();
        while <UnsafeRandomAccessIterator<i32> as NotEqualComparable>::is_not_equal(
            (&__it).bind(),
            (&__tmp_3).bind(),
        ) && !<i32 as Cpp17EqualityComparable<i32>>::is_equal(
            __it.iter_deref().bind(),
            (&7).bind(),
        ) {
            __it.iter_inc();
        }
        __it
    };
    assert!(NotEqualComparable::is_not_equal(
        (&mut it).bind(),
        (&mut { v.end() }).bind()
    ));
    assert!(((*it.iter_deref()) == (7)));
    {
        let mut __tmp_5 = { v.begin() };
        let __n = v.end().iter_distance(&__tmp_5);
        for __i in (1..__n).rev() {
            let __j = libc::rand() as isize % (__i + 1);
            Swappable::swap(&mut *__tmp_5.iter_at(__i), __tmp_5.iter_at(__j));
        }
    };
    {
        let mut __tmp_6 = { v.begin() };
        let __n = v.end().iter_distance(&__tmp_6);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_6.iter_at(__x) as *const i32;
            let __b = __tmp_6.iter_at(__y) as *const i32;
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
            .map(|&__i| std::ptr::read(__tmp_6.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_6.iter_at(__i), __v);
        }
    };
    assert!(((v[(0_usize)]) == (4)) && ((v[(1_usize)]) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
