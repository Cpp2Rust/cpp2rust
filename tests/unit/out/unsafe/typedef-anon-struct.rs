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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Outer_RunInfo {
    pub block_idx: i32,
    pub num_extra_zero_runs: i32,
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Outer {
    pub runs: UnsafeCxxVector<Outer_RunInfo, UnsafeCxxStdAllocator<Outer_RunInfo>>,
}
impl Outer {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Outer {
    fn default() -> Self {
        unsafe {
            Outer {
                runs: {
                    let mut __v: UnsafeCxxVector<
                        Outer_RunInfo,
                        UnsafeCxxStdAllocator<Outer_RunInfo>,
                    > = ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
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
    let mut o: Outer = <Outer>::default();
    let mut info: Outer_RunInfo = <Outer_RunInfo>::default();
    info.block_idx = 1;
    info.num_extra_zero_runs = 2;
    UnsafeCxxVector::push_back(
        (&mut o.runs
            as LvalueRef<UnsafeCxxVector<Outer_RunInfo, UnsafeCxxStdAllocator<Outer_RunInfo>>>)
            .bind(),
        (&mut info).bind(),
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut o.runs
                as LvalueRef<
                    Const<UnsafeCxxVector<Outer_RunInfo, UnsafeCxxStdAllocator<Outer_RunInfo>>>,
                >)
                .bind()
        )) == (1_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut o.runs
                as LvalueRef<UnsafeCxxVector<Outer_RunInfo, UnsafeCxxStdAllocator<Outer_RunInfo>>>)
                .bind(),
            0_usize
        )
        .block_idx)
            == (1))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut o.runs
                as LvalueRef<UnsafeCxxVector<Outer_RunInfo, UnsafeCxxStdAllocator<Outer_RunInfo>>>)
                .bind(),
            0_usize
        )
        .num_extra_zero_runs)
            == (2))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
