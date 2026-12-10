#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut width_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 3;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut width_0))
        });
        __static
    }
});
pub unsafe fn area_1(mut height: i32) -> i32 {
    return ((5) * (height));
}
pub unsafe fn area_2(mut height: i32) -> i32 {
    return ((7) * (height));
}
pub unsafe fn plain_area_3(mut height: i32) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut width_0)) * (height));
}
pub unsafe fn test_4() {
    assert!(((area_1(2,)) == (10)));
    assert!(((area_2(2,)) == (14)));
    assert!(((plain_area_3(2,)) == (6)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_4();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const width_0);
}
