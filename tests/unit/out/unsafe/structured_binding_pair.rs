#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn make_std_pair_0(__return: *mut (i32, bool), mut x: i32) {
    __return.write(((x), ((x) > (0))));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(__decomp_1, ((i32, bool)), |__decomp_1| make_std_pair_0(
        __decomp_1, 5,
    ));
    let value: *mut i32 = (((__decomp_1).get_mut::<0>().bind_rvalue()).as_ptr() as *mut i32);
    let positive: *mut bool = (((__decomp_1).get_mut::<1>().bind_rvalue()).as_ptr() as *mut bool);
    assert!(((*value) == (5)));
    assert!(((*positive) as bool));
    let mut p: (i32, i32) = ((1), (2));
    object!(__decomp_2, ((i32, i32)), |__decomp_2| {
        CopyConstructible::copy_constructor(
            &raw mut (*(__decomp_2)).0,
            (&raw const (*(&mut p).bind_lvalue_const().as_const_ptr()).0).bind_lvalue_const(),
        );
        CopyConstructible::copy_constructor(
            &raw mut (*(__decomp_2)).1,
            (&raw const (*(&mut p).bind_lvalue_const().as_const_ptr()).1).bind_lvalue_const(),
        );
    });
    let a: *mut i32 = (((__decomp_2).get_mut::<0>().bind_rvalue()).as_ptr() as *mut i32);
    let b: *mut i32 = (((__decomp_2).get_mut::<1>().bind_rvalue()).as_ptr() as *mut i32);
    (*a) = 10;
    assert!(((*a) == (10)));
    assert!(((*b) == (2)));
    assert!(
        ((*(((&raw const (*(&mut p as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (1))
    );
    let __decomp_3: *mut (i32, i32) = &mut p;
    let x: *mut i32 = (((*__decomp_3).get_mut::<0>().bind_lvalue()).as_ptr() as *mut i32);
    let y: *mut i32 = (((*__decomp_3).get_mut::<1>().bind_lvalue()).as_ptr() as *mut i32);
    (*x) = 3;
    (*y) += 4;
    assert!(
        ((*(((&raw const (*(&mut p as *const (i32, i32))).0).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (3))
    );
    assert!(
        ((*(((&raw const (*(&mut p as *const (i32, i32))).1).bind_lvalue_const()).as_ptr()
            as *mut i32))
            == (6))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
