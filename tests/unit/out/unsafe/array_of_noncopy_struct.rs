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
pub struct NonCopy {
    pub data: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    pub tag: i32,
}
impl NonCopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for NonCopy {
    fn default() -> Self {
        unsafe {
            NonCopy {
                data: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
                tag: 0,
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut arr: [NonCopy; 3] = std::array::from_fn::<_, 3, _>(|_| <NonCopy>::default());
    arr[(0) as usize].tag = 7;
    UnsafeCxxVector::push_back(
        (&mut arr[(1) as usize].data
            as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind(),
        (&mut 42).bind(),
    );
    assert!(((arr[(0) as usize].tag) == (7)));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut arr[(1) as usize].data
                as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind()
        )) == (1_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut arr[(1) as usize].data
                as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                .bind(),
            0_usize
        )) == (42))
    );
    assert!(((arr[(2) as usize].tag) == (0)));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut arr[(2) as usize].data
                as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind()
        )) == (0_usize))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
