#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut handler_runs_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut handler_runs_0,
            ))
        });
        __static
    }
});
pub unsafe fn test_1() {
    let mut code: i32 = 1;
    {
        2;
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_0)) == (1)));
    assert!(((code) == (1)));
}
pub static mut handler_runs_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut handler_runs_2,
            ))
        });
        __static
    }
});
pub unsafe fn test_3() {
    let mut stage: i32 = 10;
    {
        let mut stage: i32 = 20;
        stage;
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_2)) == (1)));
    assert!(((stage) == (10)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const handler_runs_0);
    std::cell::LazyCell::force(&*&raw const handler_runs_2);
}
