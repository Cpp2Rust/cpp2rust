extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f1_0(
    mut first: UnsafeRandomAccessIterator<i32>,
    mut last: UnsafeRandomAccessIterator<i32>,
) {
    {
        let mut __tmp_0 = { (first).clone() };
        let __n = (last).clone().iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_0.iter_at(__x) as *const i32;
            let __b = __tmp_0.iter_at(__y) as *const i32;
            if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<i32>>::bind(__a),
                LvalueRefUnsafe::<Const<i32>>::bind(__b),
            )) {
                std::cmp::Ordering::Less
            } else if ConvertibleToUnsafe::<bool>::convert_value(
                <i32 as LessThanComparableUnsafe>::less(
                    LvalueRefUnsafe::<Const<i32>>::bind(__b),
                    LvalueRefUnsafe::<Const<i32>>::bind(__a),
                ),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_0.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_0.iter_at(__i), __v);
        }
    };
    return;
}
pub unsafe fn f1_1(mut first: *mut i32, mut last: *mut i32) {
    {
        let __n = last.iter_distance(&first);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = first.iter_at(__x) as *const i32;
            let __b = first.iter_at(__y) as *const i32;
            if ConvertibleToUnsafe::<bool>::convert_value(<i32 as LessThanComparableUnsafe>::less(
                LvalueRefUnsafe::<Const<i32>>::bind(__a),
                LvalueRefUnsafe::<Const<i32>>::bind(__b),
            )) {
                std::cmp::Ordering::Less
            } else if ConvertibleToUnsafe::<bool>::convert_value(
                <i32 as LessThanComparableUnsafe>::less(
                    LvalueRefUnsafe::<Const<i32>>::bind(__b),
                    LvalueRefUnsafe::<Const<i32>>::bind(__a),
                ),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(first.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(first.iter_at(__i), __v);
        }
    };
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Vec<i32> = Vec::from([1, 3, 0, 2, 8, 7]);
    (unsafe {
        let _first: UnsafeRandomAccessIterator<i32> = v.begin();
        let _last: UnsafeRandomAccessIterator<i32> = v.end();
        f1_0(_first, _last)
    });
    let mut a: [i32; 3] = [1, 2, 3];
    (unsafe {
        let _first: *mut i32 = a.as_mut_ptr();
        let _last: *mut i32 = a.as_mut_ptr().offset((2) as isize);
        f1_1(_first, _last)
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
