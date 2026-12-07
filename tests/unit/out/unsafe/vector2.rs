#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(
    v: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    mut v3: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
) {
    UnsafeCxxVector::push_back(
        (v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 20).bind(),
    );
    let mut x: i32 = 0_i32;
    let mut v2: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    let mut v4: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
        (&mut v3 as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
    UnsafeCxxVector::push_back(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 0).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 1).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 3).bind(),
    );
    x = *UnsafeCxxVector::element(
        (v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        2_usize,
    );
    *UnsafeCxxVector::element(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        0_usize,
    ) = 1;
    *UnsafeCxxVector::element(
        ((if true {
            (&mut v3 as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>)
        } else {
            (v)
        }) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind(),
        0_usize,
    ) = 7;
    {
        CopyAssignable::copy_assign(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                .bind()
                .as_ptr(),
            (v).bind(),
        );
        &mut *(&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind()
            .as_ptr()
    };
    *UnsafeCxxVector::element(
        ((v4) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        1_usize,
    ) = 13;
    assert!(((x) == (6)));
    assert!(
        ((*UnsafeCxxVector::front(
            (v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind()
        )) == (4))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (5))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            2_usize
        )) == (6))
    );
    assert!(
        ((*UnsafeCxxVector::back(
            (v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind()
        )) == (20))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (4))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (5))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            2_usize
        )) == (6))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (7))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (13))
    );
    UnsafeCxxVector::push_back(
        (v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 20).bind(),
    );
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
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    let mut v2: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 4).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 5).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 6).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 8).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 9).bind(),
    );
    fn_0(&mut v, {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(&raw mut __v, (&mut v2).bind());
        __v
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
