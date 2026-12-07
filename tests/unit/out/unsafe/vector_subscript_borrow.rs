#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut next_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn bump_1(
    mut v: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    mut x: i32,
) -> i32 {
    (*UnsafeCxxVector::element(
        (v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        0_usize,
    )) += x;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_0)).postfix_inc();
}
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
        Constructor::constructor(
            &raw mut __v,
            (4_usize, (&mut 1).bind::<LvalueRef<Const<i32>>>()),
        );
        __v
    };
    let mut items: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> = {
        let mut __v: UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (3_usize,));
        __v
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < (UnsafeCxxVector::size(
                (&mut items)
                    .bind::<LvalueRef<Const<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>>(),
            )))
        {
            'for_body: {
                (*UnsafeCxxVector::element(
                    (&mut items)
                        .bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
                    (i as usize),
                )) = (i).wrapping_mul(2_u32);
            }
            i.prefix_inc();
        }
    }
    match (
        { 5_u32 },
        &mut (*UnsafeCxxVector::element(
            (&mut items).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
            1_usize,
        )),
    ) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
        }
    };
    (*UnsafeCxxVector::element(
        (&mut items).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
        2_usize,
    ))
    .postfix_inc();
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut items).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
            0_usize
        )) == (0_u32))
            && ((*UnsafeCxxVector::element(
                (&mut items).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
                1_usize
            )) == (7_u32)))
            && ((*UnsafeCxxVector::element(
                (&mut items).bind::<LvalueRef<UnsafeCxxVector<u32, UnsafeCxxStdAllocator<u32>>>>(),
                2_usize
            )) == (5_u32))
    );
    (*UnsafeCxxVector::element(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            0_usize,
        )) as usize),
    )) = 3;
    (*UnsafeCxxVector::element(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            1_usize,
        )) as usize),
    )) = ((*UnsafeCxxVector::element(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        1_usize,
    )) + (4));
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            1_usize
        )) == (3))
            && ((*UnsafeCxxVector::element(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                3_usize
            )) == (7))
    );
    let mut p: *mut i32 = (&mut (*UnsafeCxxVector::element(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        0_usize,
    )) as *mut i32);
    (*UnsafeCxxVector::element(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        ((*p) as usize),
    )) = 9;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            1_usize
        )) == (9))
    );
    (*UnsafeCxxVector::element(
        (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (bump_1(
            (&mut v as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>),
            10,
        ) as usize),
    )) = 2;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            0_usize
        )) == (2))
    );
    assert!(
        (({
            let _v: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                (&mut v as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
            let _x: i32 = (*UnsafeCxxVector::element(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                2_usize,
            ));
            bump_1(_v, _x)
        }) == (1))
            && ((*UnsafeCxxVector::element(
                (&mut v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                0_usize
            )) == (3))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const next_0);
}
