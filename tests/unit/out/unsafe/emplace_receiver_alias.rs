#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn select_rows_0(
    mut rows: *mut UnsafeCxxVector<
        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
    >,
    mut calls: *mut i32,
) -> *mut UnsafeCxxVector<
    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
> {
    (*calls).prefix_inc();
    return rows;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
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
                UnsafeCxxInitializerList::new([{
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    Constructor::constructor(
                        &raw mut __v,
                        ((&mut { UnsafeCxxInitializerList::new([1, 2, 3]) })
                            .bind::<ParameterObject<UnsafeCxxInitializerList<i32>>>(),),
                    );
                    __v
                }])
            })
                .bind::<ParameterObject<
                    UnsafeCxxInitializerList<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >>(),),
        );
        __v
    };
    UnsafeCxxVector::reserve(
        (&mut rows).bind::<LvalueRef<
            UnsafeCxxVector<
                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
            >,
        >>(),
        2_usize,
    );
    let mut calls: i32 = 0;
    let mut alias: *mut UnsafeCxxVector<
        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
    > = (&mut rows
        as *mut UnsafeCxxVector<
            UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
        >);
    {
        let mut __tmp_0 = { select_rows_0(alias, (&mut calls as *mut i32)) };
        let mut __init: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(&raw mut __v, ());
            UnsafeCxxVector::<i32, UnsafeCxxStdAllocator<i32>>::insert_iterators(
                LvalueRef::bind(&raw mut __v),
                UnsafeCxxVector::<i32, UnsafeCxxStdAllocator<i32>>::end(LvalueRef::bind(
                    &raw mut __v,
                )),
                UnsafeCxxVector::data(
                    (&mut *UnsafeCxxVector::element(
                        (alias).bind::<LvalueRef<
                            UnsafeCxxVector<
                                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                UnsafeCxxStdAllocator<
                                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                >,
                            >,
                        >>(),
                        0_usize,
                    ))
                        .bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                ),
                UnsafeCxxVector::data(
                    (&mut *UnsafeCxxVector::element(
                        (alias).bind::<LvalueRef<
                            UnsafeCxxVector<
                                UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                UnsafeCxxStdAllocator<
                                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                                >,
                            >,
                        >>(),
                        0_usize,
                    ))
                        .bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                )
                .offset((3) as isize),
            );
            __v
        };
        UnsafeCxxVector::push_back_rvalue(
            (__tmp_0).bind::<LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >,
            >>(),
            RvalueRef::<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>::bind(&raw mut __init),
        );
        Destructible::destroy(&raw mut __init);
    };
    libc::printf(
        c"calls=%d size=%zu last=%d\n".as_ptr() as *const libc::c_char,
        (calls),
        (UnsafeCxxVector::size((&mut rows).bind::<LvalueRef<
            Const<
                UnsafeCxxVector<
                    UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
                >,
            >,
        >>())),
        (*UnsafeCxxVector::element(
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
            2_usize,
        )),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
