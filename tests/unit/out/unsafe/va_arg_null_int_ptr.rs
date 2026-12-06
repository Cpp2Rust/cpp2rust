extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn first_nonnull_0(mut count: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut result: i32 = -1_i32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                let mut p: *mut i32 = ap.arg::<*mut i32>();
                if (!((p).is_null())) {
                    result = (*p);
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
    };
    return result;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 42;
    assert!(
        ((unsafe {
            first_nonnull_0(
                2,
                Box::new([
                    (0 as *mut ::libc::c_void).into(),
                    (&mut x as *mut i32).into(),
                ]),
            )
        }) == (42))
    );
    assert!(
        ((unsafe {
            first_nonnull_0(
                3,
                Box::new([
                    (0 as *mut ::libc::c_void).into(),
                    (0 as *mut ::libc::c_void).into(),
                    (&mut x as *mut i32).into(),
                ]),
            )
        }) == (42))
    );
    assert!(
        ((unsafe { first_nonnull_0(1, Box::new([(0 as *mut ::libc::c_void).into(),])) })
            == (-1_i32))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
