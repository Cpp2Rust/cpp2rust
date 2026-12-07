#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut global_calls_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut inner_calls_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn helper_2() -> i32 {
    PrefixIncrement::prefix_increment(
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_calls_0))).bind_lvalue(),
    );
    return 100;
}
pub unsafe fn run_3() -> i32 {
    return helper_4();
}
pub unsafe fn helper_4() -> i32 {
    PrefixIncrement::prefix_increment(
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut inner_calls_1))).bind_lvalue(),
    );
    return 9;
}
pub unsafe fn test_5() {
    assert!(((run_3()) == (9)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_calls_1)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_calls_0)) == (0)));
}
pub static mut global_calls_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut inner_calls_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn base_8() -> i32 {
    PrefixIncrement::prefix_increment(
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_calls_6))).bind_lvalue(),
    );
    return 100;
}
pub unsafe fn base_9() -> i32 {
    PrefixIncrement::prefix_increment(
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut inner_calls_7))).bind_lvalue(),
    );
    return 7;
}
pub unsafe fn twice_11() -> i32 {
    return ((base_9()) * (2));
}
pub static mut stored_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((base_9()) + (1)) });
pub unsafe fn test_12() {
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut stored_10)) == (8)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_calls_7)) == (1)));
    assert!(((twice_11()) == (14)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_calls_7)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_calls_6)) == (0)));
}
pub static mut count_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
pub static mut count_14: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 100 });
pub unsafe fn next_15() -> i32 {
    return (*(PrefixIncrement::prefix_increment(
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut count_13))).bind_lvalue(),
    )
    .as_ptr() as *mut i32));
}
pub unsafe fn test_16() {
    assert!(((next_15()) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut count_13)) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut count_14)) == (100)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut count_14)) == (100)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_5();
    test_12();
    test_16();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_calls_0);
    std::cell::LazyCell::force(&*&raw const inner_calls_1);
    std::cell::LazyCell::force(&*&raw const global_calls_6);
    std::cell::LazyCell::force(&*&raw const inner_calls_7);
    std::cell::LazyCell::force(&*&raw const stored_10);
    std::cell::LazyCell::force(&*&raw const count_13);
    std::cell::LazyCell::force(&*&raw const count_14);
}
