#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut negate: FnPtr<Generic> = lambda!(
        Generic,
        {},
        |mut x: i32| -> i32 {
            return -x;
        },
        |mut x: f64| -> f64 {
            return -x;
        }
    );
    let mut fi: Option<unsafe fn(i32) -> i32> = Some(|mut x: i32| -> i32 {
        return -x;
    });
    let mut fd: Option<unsafe fn(f64) -> f64> = Some(|mut x: f64| -> f64 {
        return -x;
    });
    assert!((((fi).unwrap()(3,)) == (-3_i32)));
    assert!((((fd).unwrap()(1.5_f64,)) == (-1.5_f64)));
    let mut square: FnPtr<Generic> = lambda!(
        Generic,
        {},
        |mut x: i32| -> i32 {
            return ((x) * (x));
        },
        |mut x: f64| -> f64 {
            return ((x) * (x));
        }
    );
    let mut si: Option<unsafe fn(i32) -> i32> = Some(|mut x: i32| -> i32 {
        return ((x) * (x));
    });
    let mut sd: Option<unsafe fn(f64) -> f64> = Some(|mut x: f64| -> f64 {
        return ((x) * (x));
    });
    assert!((((si).unwrap()(3,)) == (9)));
    assert!((((sd).unwrap()(1.5_f64,)) == (2.25_f64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
