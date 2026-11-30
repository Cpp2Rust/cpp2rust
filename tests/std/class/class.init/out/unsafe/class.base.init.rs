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
    CppFromUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct p13_3_member_reads_earlier_member_Pair {
    pub first: i32,
    pub second: i32,
}
impl p13_3_member_reads_earlier_member_Pair {
    pub unsafe fn construct(&mut self, mut first: i32) {
        (&raw mut self.first).write(first);
        (&raw mut self.second).write(((self.first) + (1)));
    }
}
pub unsafe fn test_0() {
    let mut pair: p13_3_member_reads_earlier_member_Pair = {
        let mut __v: p13_3_member_reads_earlier_member_Pair =
            <p13_3_member_reads_earlier_member_Pair>::zero_init();
        p13_3_member_reads_earlier_member_Pair::construct(&mut __v, { 5 });
        __v
    };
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
