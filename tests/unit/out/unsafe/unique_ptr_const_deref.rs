extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
pub struct Holder {
    pub val: Option<Box<i32>>,
}
impl Holder {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.val).write(None);
    }
}
impl DefaultConstructibleUnsafe for Holder {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Holder::construct_1(&mut *self);
        }
    }
}
pub unsafe fn read_val_0(mut h: *const Holder) -> i32 {
    return (*(*h)
        .val
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32));
}
pub unsafe fn write_val_1(mut h: *const Holder, mut v: i32) {
    (*(*h)
        .val
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) = v;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut h: Holder = <Holder>::zero_init();
    Holder::construct_1(&mut h);
    {
        h.val = Some(Box::new(10)).take();
    };
    (unsafe { write_val_1((&mut h as *mut Holder).cast_const(), 42) });
    assert!(((unsafe { read_val_0((&mut h as *mut Holder).cast_const(),) }) == (42)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
