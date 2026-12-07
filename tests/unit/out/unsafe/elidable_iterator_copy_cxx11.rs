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
    let mut v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 4).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 7).bind::<RvalueRef<i32>>(),
    );
    let mut it: UnsafeRandomAccessIterator<i32> = {
        let mut __tmp_2 = {
            UnsafeCxxVector::begin(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            )
        };
        let mut __tmp_3 = {
            UnsafeCxxVector::end(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            )
        };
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
        (&mut it).bind::<LvalueRef<Const<UnsafeRandomAccessIterator<i32>>>>(),
        (&mut {
            UnsafeCxxVector::end(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            )
        })
            .bind::<LvalueRef<Const<UnsafeRandomAccessIterator<i32>>>>()
    ));
    assert!(((*it.iter_deref()) == (7)));
    {
        let mut __tmp_5 = {
            UnsafeCxxVector::begin(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            )
        };
        let __n = UnsafeCxxVector::end(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        )
        .iter_distance(&__tmp_5);
        for __i in (1..__n).rev() {
            let __j = libc::rand() as isize % (__i + 1);
            <i32 as Swappable>::swap(
                LvalueRef::bind(__tmp_5.iter_at(__i)),
                LvalueRef::bind(__tmp_5.iter_at(__j)),
            );
        }
    };
    {
        let mut __tmp_6 = {
            UnsafeCxxVector::begin(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            )
        };
        let __n = UnsafeCxxVector::end(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        )
        .iter_distance(&__tmp_6);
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
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            0_usize
        )) == (4))
            && ((*UnsafeCxxVector::element(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                1_usize
            )) == (7))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
