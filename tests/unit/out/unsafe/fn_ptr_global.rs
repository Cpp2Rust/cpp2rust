#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn double_it_0(mut x: i32) -> i32 {
    return ((x) * (2));
}
pub unsafe fn triple_it_1(mut x: i32) -> i32 {
    return ((x) * (3));
}
pub static mut g_op_2: std::cell::LazyCell<Option<unsafe fn(i32) -> i32>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Option<unsafe fn(i32) -> i32> = None;
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2))
            });
            __static
        }
    });
pub unsafe fn set_op_3(mut fn_: Option<unsafe fn(i32) -> i32>) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)) = fn_;
}
pub unsafe fn call_op_4(mut x: i32) -> i32 {
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)).is_none() {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)).unwrap()(x);
    }
    return x;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((call_op_4(5,)) == (5)));
    set_op_3(Some(double_it_0));
    assert!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)).is_none()));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)) == (Some(double_it_0))));
    assert!(((call_op_4(5,)) == (10)));
    set_op_3(Some(triple_it_1));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)) == (Some(triple_it_1))));
    assert!(((call_op_4(5,)) == (15)));
    set_op_3(None);
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut g_op_2)).is_none());
    assert!(((call_op_4(5,)) == (5)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const g_op_2);
}
