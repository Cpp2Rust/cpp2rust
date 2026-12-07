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
    let mut v1: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 1).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 2).bind::<RvalueRef<i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut 3).bind::<RvalueRef<i32>>(),
    );
    let mut sum: i32 = 0;
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ),
        UnsafeCxxVector::end(
            (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ),
    ) {
        let mut x: i32 = (*x.iter_deref());
        sum += (*x.prefix_inc());
    }
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ),
        UnsafeCxxVector::end(
            (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ),
    ) {
        let x: i32 = (*x.iter_deref());
        sum += x;
    }
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ),
        UnsafeCxxVector::end(
            (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ),
    ) {
        let x: *mut i32 = &mut (*x.iter_deref());
        (*x) += 10;
    }
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ),
        UnsafeCxxVector::end(
            (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ),
    ) {
        let x: *const i32 = &(*x.iter_deref());
        sum += (*x);
    }
    let mut v2: UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>> = {
        let mut __v: UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut v2).bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        (&mut {
            (&mut (*UnsafeCxxVector::element(
                (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                0_usize,
            )) as *mut i32)
        })
            .bind::<RvalueRef<*mut i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v2).bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        (&mut {
            (&mut (*UnsafeCxxVector::element(
                (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                1_usize,
            )) as *mut i32)
        })
            .bind::<RvalueRef<*mut i32>>(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v2).bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        (&mut {
            (&mut (*UnsafeCxxVector::element(
                (&mut v1).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                2_usize,
            )) as *mut i32)
        })
            .bind::<RvalueRef<*mut i32>>(),
    );
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v2)
                .bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        ),
        UnsafeCxxVector::end(
            (&mut v2)
                .bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        ),
    ) {
        let mut p: *mut i32 = (*p.iter_deref());
        (*p) += 5;
    }
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v2)
                .bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        ),
        UnsafeCxxVector::end(
            (&mut v2)
                .bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        ),
    ) {
        let p: *mut i32 = (*p.iter_deref());
        sum += (*p);
    }
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v2)
                .bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        ),
        UnsafeCxxVector::end(
            (&mut v2)
                .bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        ),
    ) {
        let mut p: *mut i32 = (*p.iter_deref());
        (*p) += 5;
    }
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v2)
                .bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        ),
        UnsafeCxxVector::end(
            (&mut v2)
                .bind::<LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>(),
        ),
    ) {
        let mut p: *const i32 = (*p.iter_deref()).cast_const();
        sum += (*p);
    }
    assert!(((sum) == (168)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
