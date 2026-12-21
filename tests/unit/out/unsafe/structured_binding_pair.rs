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
    let value: *mut i32 = &mut *(__decomp_1).get_mut::<0>();
    let positive: *mut bool = &mut *(__decomp_1).get_mut::<1>();
    assert!(((*value) == (5)));
    assert!(((*positive) as bool));
    let mut p: (i32, i32) = ((1), (2));
    object!(__decomp_2, ((i32, i32)), |__decomp_2| {
        Constructor::construct(
            &raw mut (*(__decomp_2)).0,
            ((&raw const (*(&mut p).bind_lvalue_const().as_const_ptr()).0).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*(__decomp_2)).1,
            ((&raw const (*(&mut p).bind_lvalue_const().as_const_ptr()).1).bind_lvalue_const(),),
        );
    });
    let a: *mut i32 = &mut *(__decomp_2).get_mut::<0>();
    let b: *mut i32 = &mut *(__decomp_2).get_mut::<1>();
    (*a) = 10;
    assert!(((*a) == (10)));
    assert!(((*b) == (2)));
    assert!((((p).0) == (1)));
    let __decomp_3: *mut (i32, i32) = &mut p;
    let x: *mut i32 = &mut *(*__decomp_3).get_mut::<0>();
    let y: *mut i32 = &mut *(*__decomp_3).get_mut::<1>();
    (*x) = 3;
    (*y) += 4;
    assert!((((p).0) == (3)));
    assert!((((p).1) == (6)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
