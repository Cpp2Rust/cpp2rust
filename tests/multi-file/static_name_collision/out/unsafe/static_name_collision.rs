#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut same_name_different_type_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: i32 = 1;
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut same_name_different_type_0,
                ))
            });
            __static
        }
    });
pub static mut same_name_same_type_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: i32 = 5;
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut same_name_same_type_1,
                ))
            });
            __static
        }
    });
pub unsafe fn a_foo_2() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut same_name_different_type_0));
}
pub unsafe fn a_bar_3() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut same_name_same_type_1));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((a_foo_2()) == (1)));
    assert!(((b_foo_4()) == (1_f32)));
    assert!(((a_bar_3()) == (5)));
    assert!(((b_bar_5()) == (6)));
    return 0;
}
pub static mut same_name_different_type_6: std::cell::LazyCell<f32> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: f32 = 1_f32;
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut same_name_different_type_6,
                ))
            });
            __static
        }
    });
pub static mut same_name_same_type_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: i32 = 6;
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut same_name_same_type_7,
                ))
            });
            __static
        }
    });
pub unsafe fn b_foo_4() -> f32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut same_name_different_type_6));
}
pub unsafe fn b_bar_5() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut same_name_same_type_7));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const same_name_different_type_0);
    std::cell::LazyCell::force(&*&raw const same_name_same_type_1);
    std::cell::LazyCell::force(&*&raw const same_name_different_type_6);
    std::cell::LazyCell::force(&*&raw const same_name_same_type_7);
}
