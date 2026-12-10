#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_promotions_0(mut count: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut a: i32 = ap.arg::<i32>();
    let mut b: i32 = ap.arg::<i32>();
    let mut c: f64 = ap.arg::<f64>();
    assert!((({ a }) == (65)));
    assert!((({ b }) == (10)));
    assert!((({ c }) == (3_f64)));
    return ((({ a }) + ({ b })) + ({ c } as i32));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: libc::c_char = (('A' as i32) as libc::c_char);
    let mut y: i16 = 10_i16;
    let mut z: f32 = 3_f32;
    assert!(
        ((test_promotions_0(
            3,
            Box::new([
                ({ x } as i32).into(),
                ({ y } as i32).into(),
                ({ z } as f64).into(),
            ])
        )) == (78))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
