extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn mixed_args_0(mut count: i32, __args: Box<[VaArg]>) -> i32 {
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
                } else {
                    let mut ptr: *mut i32 = ap.arg::<*mut i32>();
                    total += (*ptr);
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
    let mut x: i32 = 100;
    assert!(
        ((unsafe {
            mixed_args_0(
                3,
                Box::new([
                    (0).into(),
                    (10).into(),
                    (1).into(),
                    (&mut x as *mut i32).into(),
                    (0).into(),
                    (20).into(),
                ]),
            )
        }) == (130))
    );
    let mut y: i32 = 50;
    assert!(
        ((unsafe { mixed_args_0(1, Box::new([(1).into(), (&mut y as *mut i32).into(),])) })
            == (50))
    );
    assert!(
        ((unsafe {
            mixed_args_0(
                2,
                Box::new([(0).into(), (5).into(), (0).into(), (3).into()]),
            )
        }) == (8))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
