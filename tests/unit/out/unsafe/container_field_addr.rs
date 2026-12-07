#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct S {
    pub tag: i32,
    pub v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe {
            S {
                tag: 0_i32,
                v: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
pub unsafe fn add_0(mut v: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>, mut k: i32) {
    UnsafeCxxVector::push_back(
        (v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut k).bind::<LvalueRef<Const<i32>>>(),
    );
}
pub unsafe fn run_1(mut h: *mut S) {
    ({
        let _v: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            (&mut (*h).v as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
        let _k: i32 = (*h).tag;
        add_0(_v, _k)
    });
    let mut pv: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
        (&mut (*h).v as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
    UnsafeCxxVector::push_back_rvalue(
        (pv).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
        (&mut {
            ((UnsafeCxxVector::size(
                ((pv).cast_const())
                    .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>(),
            )) as i32)
        })
            .bind::<RvalueRef<i32>>(),
    );
    assert!(
        (((UnsafeCxxVector::size(
            (&mut (*h).v)
                .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>()
        )) == (2_usize))
            && ((*UnsafeCxxVector::element(
                (&mut (*h).v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                0_usize
            )) == (7)))
            && ((*UnsafeCxxVector::element(
                (&mut (*h).v).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                1_usize
            )) == (1))
    );
    assert!((((*h).tag) == (7)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut local: S = <S>::default();
    local.tag = 7;
    run_1((&mut local as *mut S));
    let mut heap: *mut S = (Box::leak(Box::new(<S>::default())) as *mut S);
    (*heap).tag = 7;
    run_1(heap);
    {
        let __p = heap;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
