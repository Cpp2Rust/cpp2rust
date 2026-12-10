#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type Mode = u32;
pub const Mode_MODE_NONE: Mode = 0;
pub const Mode_MODE_ONE: Mode = 1;
pub const Mode_MODE_TWO: Mode = 2;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Config {
    pub count: i32,
    pub mode: Mode,
}
pub static mut config_0: std::cell::LazyCell<Config> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Config = <Config>::default();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut config_0))
        });
        __static
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut config_0)).count) == (0)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut config_0)).mode as u32)
            == ((Mode_MODE_NONE as i32) as u32))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const config_0);
}
