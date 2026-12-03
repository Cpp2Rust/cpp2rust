extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct p13_3_member_reads_earlier_member_Pair {
    pub first: i32,
    pub second: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p13_3_member_reads_earlier_member_Pair {
    unsafe fn constructor(this: *mut Self, (mut first,): (i32,)) {
        (&raw mut (*this).first).write(first);
        (&raw mut (*this).second).write((((*this).first) + (1)));
    }
}
impl ConvertibleToUnsafe<p13_3_member_reads_earlier_member_Pair> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>
    for p13_3_member_reads_earlier_member_Pair
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p13_3_member_reads_earlier_member_Pair as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p13_3_member_reads_earlier_member_Pair> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p13_3_member_reads_earlier_member_Pair {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p13_3_member_reads_earlier_member_Pair as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p13_3_member_reads_earlier_member_Pair> for RvalueRefUnsafe<i32> {}
pub unsafe fn test_0() {
    object_unsafe!(pair, p13_3_member_reads_earlier_member_Pair, (i32,), (5,));
    assert!(((pair.first) == (5)));
    assert!(((pair.second) == (6)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
