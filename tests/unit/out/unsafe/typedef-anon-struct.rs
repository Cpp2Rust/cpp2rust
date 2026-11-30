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
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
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
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    Default,
)]
pub struct Outer {
    pub runs: Vec<Outer_RunInfo>,
}
impl MoveConstructibleUnsafe for Outer {
    unsafe fn move_constructor(&mut self, _a0: *mut Outer) {
        (&raw mut self.runs).write(std::mem::take(&mut (*_a0).runs));
    }
}
impl MoveAssignableUnsafe for Outer {
    unsafe fn move_assign(&mut self, _a0: *mut Outer) -> *mut Outer {
        {
            self.runs = std::mem::take(&mut (*_a0).runs);
        };
        return &mut (*(self as *mut Outer));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut o: Outer = <Outer>::default();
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
