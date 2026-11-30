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
pub struct pair {
    pub a: i32,
    pub b: i32,
}
pub unsafe fn sum_mixed_0(mut count: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                let mut tag: i32 = ap.arg::<i32>();
                if ((tag) == (0)) {
                    total += ap.arg::<i32>();
                } else if ((tag) == (1)) {
                    total += (ap.arg::<f64>() as i32);
                } else if ((tag) == (3)) {
                    let mut p: pair = ap.arg::<pair>();
                    total += ((p.a) * (p.b));
                } else {
                    let mut val: i64 = ap.arg::<i64>();
                    total += (val as i32);
                }
            }
            i.postfix_inc();
        }
    };
    return total;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        ((unsafe {
            sum_mixed_0(
                3,
                Box::new([
                    (0).into(),
                    (10).into(),
                    (1).into(),
                    (20.5_f64).into(),
                    (2).into(),
                    (30_i64).into(),
                ]),
            )
        }) == (60))
    );
    assert!(((unsafe { sum_mixed_0(1, Box::new([(0).into(), (42).into(),])) }) == (42)));
    assert!(
        ((unsafe {
            sum_mixed_0(
                2,
                Box::new([(1).into(), (3.7_f64).into(), (2).into(), (100_i64).into()]),
            )
        }) == (103))
    );
    let mut p: pair = pair { a: 7, b: 8 };
    assert!(
        ((unsafe {
            sum_mixed_0(
                2,
                Box::new([(3).into(), (p).into(), (0).into(), (5).into()]),
            )
        }) == (61))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
