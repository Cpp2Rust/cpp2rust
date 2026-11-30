extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct Outer_RunInfo {
    #[offset(0)]
    pub block_idx: i32,
    #[offset(4)]
    pub num_extra_zero_runs: i32,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    CopyAssignable,
    Default,
)]
#[byte_size(24)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub runs: Vec<Outer_RunInfo>,
}
impl MoveConstructible for Outer {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<Outer>) {
        field!((*this), runs).write(field!(_a0, runs).with_mut(std::mem::take));
    }
}
impl MoveAssignable for Outer {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<Outer>) -> Ptr<Outer> {
        field!((*this), runs).with_mut(|__b0| {
            (*__b0) = field!(_a0, runs).with_mut(std::mem::take);
        });
        return (*this).clone();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut o: Outer = <Outer>::default();
    let mut info: Outer_RunInfo = <Outer_RunInfo>::default();
    info.block_idx = 1;
    info.num_extra_zero_runs = 2;
    {
        let a0_clone = info.clone();
        o.runs.push(a0_clone)
    };
    assert!((o.runs.len() == 1_usize));
    assert!((o.runs[0_usize].block_idx == 1));
    assert!((o.runs[0_usize].num_extra_zero_runs == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
