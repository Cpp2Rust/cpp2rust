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
    let mut v: Vec<i32> = Vec::new();
    {
        let mut __tmp_0: i32 = 4;
        v.push_moved(&mut __tmp_0)
    };
    {
        let mut __tmp_1: i32 = 7;
        v.push_moved(&mut __tmp_1)
    };
    let mut it: UnsafeRandomAccessIterator<i32> = {
        let mut __tmp_2 = { v.begin() };
        let mut __tmp_3 = { v.end() };
        let mut __it = (__tmp_2).clone();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <UnsafeRandomAccessIterator<i32> as WeaklyEqualityComparableWithUnsafe>::not_equal(
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&__it),
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&__tmp_3),
            ),
        ) && !ConvertibleToUnsafe::<bool>::convert_value(
            <i32 as WeaklyEqualityComparableWithUnsafe<i32>>::equal(
                LvalueRefUnsafe::<Const<i32>>::bind(__it.iter_deref()),
                LvalueRefUnsafe::<Const<i32>>::bind(&7),
            ),
        ) {
            __it.iter_inc();
        }
        __it
    };
    assert!(ConvertibleToUnsafe::<bool>::convert_value(
        WeaklyEqualityComparableWithUnsafe::not_equal(
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&it),
            LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<i32>>>::bind(&v.end()),
        )
    ));
    assert!(((*it.iter_deref()) == (7)));
    {
        let mut __tmp_4 = { v.begin() };
        let __n = v.end().iter_distance(&__tmp_4);
        for __i in (1..__n).rev() {
            let __j = libc::rand() as isize % (__i + 1);
            SwappableUnsafe::swap(&mut *__tmp_4.iter_at(__i), __tmp_4.iter_at(__j));
        }
    };
    {
        let mut __tmp_5 = { v.begin() };
        let __n = v.end().iter_distance(&__tmp_5);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_5.iter_at(__x) as *const i32;
            let __b = __tmp_5.iter_at(__y) as *const i32;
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
            .map(|&__i| std::ptr::read(__tmp_5.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_5.iter_at(__i), __v);
        }
    };
    assert!(((v[(0_usize)]) == (4)) && ((v[(1_usize)]) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
