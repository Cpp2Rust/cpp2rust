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
pub struct Outer_RunInfo {
    pub block_idx: i32,
    pub num_extra_zero_runs: i32,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
pub struct Outer {
    pub runs: Vec<Outer_RunInfo>,
}
impl Outer {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.runs).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for Outer {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Outer::construct_1(&mut *self);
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
    let mut o: Outer = <Outer>::zero_init();
    Outer::construct_1(&mut o);
    let mut info: Outer_RunInfo = <Outer_RunInfo>::default();
    info.block_idx = 1;
    info.num_extra_zero_runs = 2;
    {
        let a0_clone = info.clone();
        o.runs.push(a0_clone)
    };
    assert!(((o.runs.len()) == (1_usize)));
    assert!(((o.runs[(0_usize)].block_idx) == (1)));
    assert!(((o.runs[(0_usize)].num_extra_zero_runs) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
