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
    let mut v: UnsafeCxxVector<
        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
    > = {
        let mut __v: UnsafeCxxVector<
            UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
        > = ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::resize(
        (&mut v
            as LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >,
            >)
            .bind(),
        2_usize,
    );
    UnsafeCxxVector::resize(
        (&mut *UnsafeCxxVector::element(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
            0_usize,
        ) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind(),
        2_usize,
    );
    UnsafeCxxVector::resize(
        (&mut *UnsafeCxxVector::element(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
            1_usize,
        ) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind(),
        1_usize,
    );
    *UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
            0_usize,
        ) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind(),
        0_usize,
    ) = 1;
    *UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
            0_usize,
        ) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind(),
        1_usize,
    ) = 5;
    *UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
            1_usize,
        ) as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind(),
        0_usize,
    ) = 6;
    'loop_: for v2 in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
        ),
        UnsafeCxxVector::end(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
        ),
    ) {
        let v2: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = &mut (*v2.iter_deref());
        'loop_: for i in IterRange::new(
            UnsafeCxxVector::begin(
                (v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
            UnsafeCxxVector::end(
                (v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
        ) {
            let i: *mut i32 = &mut (*i.iter_deref());
            (*i).prefix_inc();
        }
    }
    'loop_: for v2 in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
        ),
        UnsafeCxxVector::end(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
        ),
    ) {
        let v2: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = &mut (*v2.iter_deref());
        'loop_: for i in IterRange::new(
            UnsafeCxxVector::begin(
                (v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
            UnsafeCxxVector::end(
                (v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
        ) {
            let mut i: i32 = (*i.iter_deref());
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, ((i) + (3)));
        }
    }
    'loop_: for v2 in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
        ),
        UnsafeCxxVector::end(
            (&mut v
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
        ),
    ) {
        let mut v2: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            CopyConstructible::copy_constructor(&raw mut __v, (v2.iter_deref()).bind());
            __v
        };
        'loop_: for i in IterRange::new(
            UnsafeCxxVector::begin(
                (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
            UnsafeCxxVector::end(
                (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
        ) {
            let mut i: i32 = (*i.iter_deref());
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (i));
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
