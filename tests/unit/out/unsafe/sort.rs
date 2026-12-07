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
        (&mut 10).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 1).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 9).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 2).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 8).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 3).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 7).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 4).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 5).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 6).bind::<RvalueRef<i32>>(),
    );
    {
        let mut __tmp_10 = {
            UnsafeCxxVector::begin(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            )
        };
        let __n = UnsafeCxxVector::end(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        )
        .iter_distance(&__tmp_10);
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
        'loop_: while ((i as usize)
            < ((UnsafeCxxVector::size(
                (&mut v)
                    .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>(),
            ))
            .wrapping_sub(1_usize)))
        {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element(
                        (&mut v)
                            .bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                        (i as usize)
                    )) < (*UnsafeCxxVector::element(
                        (&mut v)
                            .bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                        (((i).wrapping_add(1_u32)) as usize)
                    )))
                );
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
