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
    UnsafeCxxVector::push_back(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 1).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 2).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 3).bind(),
    );
    let mut square: i32 = 0;
    'loop_: for e1 in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        ),
        UnsafeCxxVector::end(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        ),
    ) {
        let mut e1: i32 = (*e1.iter_deref());
        'loop_: for e2 in IterRange::new(
            UnsafeCxxVector::begin(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
            UnsafeCxxVector::end(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
        ) {
            let mut e2: i32 = (*e2.iter_deref());
            square += ((e1) * (e2));
        }
    }
    'loop_: for e1 in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        ),
        UnsafeCxxVector::end(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        ),
    ) {
        let e1: *mut i32 = &mut (*e1.iter_deref());
        'loop_: for e2 in IterRange::new(
            UnsafeCxxVector::begin(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
            UnsafeCxxVector::end(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
        ) {
            let e2: *const i32 = &(*e2.iter_deref());
            square += ((*e1) * (*e2));
        }
    }
    'loop_: for e1 in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        ),
        UnsafeCxxVector::end(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        ),
    ) {
        let e1: *const i32 = &(*e1.iter_deref());
        'loop_: for e2 in IterRange::new(
            UnsafeCxxVector::begin(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
            UnsafeCxxVector::end(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
        ) {
            let e2: *mut i32 = &mut (*e2.iter_deref());
            square += ((*e1) * (*e2));
        }
    }
    'loop_: for e1 in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        ),
        UnsafeCxxVector::end(
            (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        ),
    ) {
        let e1: *mut i32 = &mut (*e1.iter_deref());
        'loop_: for e2 in IterRange::new(
            UnsafeCxxVector::begin(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
            UnsafeCxxVector::end(
                (&mut v as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
        ) {
            let e2: *mut i32 = &mut (*e2.iter_deref());
            square += ((*e1) * (*e2));
        }
    }
    let mut m: UnsafeCxxVector<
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
    let mut v1: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut m
            as LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >,
            >)
            .bind(),
        ((&mut v1 as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>)
            .cast::<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>())
        .bind(),
    );
    let mut v2: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut m
            as LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >,
            >)
            .bind(),
        ((&mut v2 as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>)
            .cast::<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>())
        .bind(),
    );
    let mut v3: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut m
            as LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >,
            >)
            .bind(),
        ((&mut v3 as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>)
            .cast::<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>())
        .bind(),
    );
    'loop_: for row in IterRange::new(
        UnsafeCxxVector::begin(
            (&mut m
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
        ),
        UnsafeCxxVector::end(
            (&mut m
                as LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                    >,
                >)
                .bind(),
        ),
    ) {
        let row: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = &mut (*row.iter_deref());
        'loop_: for col in IterRange::new(
            UnsafeCxxVector::begin(
                (row as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
            UnsafeCxxVector::end(
                (row as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ),
        ) {
            let col: *mut i32 = &mut (*col.iter_deref());
            square += (*col);
        }
    }
    assert!(((square) == (144)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
