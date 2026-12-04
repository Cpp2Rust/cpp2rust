extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
    let mut a0: f64 = 3.14_f64;
    let mut a1: f64 = 2.71_f64;
    {
        let __a: *const _ = &mut a0;
        let __b: *const _ = &mut a1;
        if ConvertibleToUnsafe::<bool>::convert_value(<f64 as LessThanComparableUnsafe>::less(
            LvalueRefUnsafe::<Const<f64>>::bind(__b),
            LvalueRefUnsafe::<Const<f64>>::bind(__a),
        )) {
            __b
        } else {
            __a
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
