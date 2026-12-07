#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn second_row_0() -> *mut i32 {
    let mut rows: UnsafeCxxVector<
        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
    > = {
        let mut __v: UnsafeCxxVector<
            UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
        > = ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut {
                UnsafeCxxInitializerList::new([
                    {
                        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                            ZeroInitialization::zero_init();
                        Constructor::constructor(
                            &raw mut __v,
                            ((&mut { UnsafeCxxInitializerList::new([1, 2, 3]) })
                                .bind::<ParameterObject<UnsafeCxxInitializerList<i32>>>(),),
                        );
                        __v
                    },
                    {
                        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                            ZeroInitialization::zero_init();
                        Constructor::constructor(
                            &raw mut __v,
                            ((&mut { UnsafeCxxInitializerList::new([4, 5, 6]) })
                                .bind::<ParameterObject<UnsafeCxxInitializerList<i32>>>(),),
                        );
                        __v
                    },
                ])
            })
                .bind::<ParameterObject<
                    UnsafeCxxInitializerList<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >>(),),
        );
        __v
    };
    return UnsafeCxxVector::data(
        (&mut *UnsafeCxxVector::element(
            (&mut rows).bind::<LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >,
            >>(),
            1_usize,
        ))
            .bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: *mut i32 = second_row_0();
    return (*p.offset((0) as isize));
}
pub unsafe fn __cpp2rust_init_globals() {}
