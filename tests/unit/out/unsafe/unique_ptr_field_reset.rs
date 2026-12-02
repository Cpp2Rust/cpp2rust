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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Data {
    pub v: i32,
}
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
    pub data: Option<Box<Data>>,
    pub n: i32,
}
impl Holder {
    pub unsafe fn set(&mut self, mut p: *mut Data) {
        {
            let _a0: *mut Data = p;
            self.data = if _a0.is_null() {
                None
            } else {
                Some(Box::from_raw(_a0))
            }
        };
    }
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.data).write(None);
        (&raw mut self.n).write(0_i32);
    }
}
impl DefaultConstructibleUnsafe for Holder {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Holder::construct_1(&mut *self);
        }
    }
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
    h.n = 1;
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    {
        let _a0: *mut Data = (Box::leak(Box::new(Data { v: 3 })) as *mut Data);
        (*hp).data = if _a0.is_null() {
            None
        } else {
            Some(Box::from_raw(_a0))
        }
    };
    assert!(
        (((*h
            .data
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Data as *mut Data))
        .v) == (3))
    );
    (unsafe { Holder::set(&mut h, (Box::leak(Box::new(Data { v: 4 })) as *mut Data)) });
    assert!(
        (((*(*hp)
            .data
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Data as *mut Data))
        .v) == (4))
    );
    (*(*hp)
        .data
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Data as *mut Data))
    .v += (*hp).n;
    assert!(
        (((*h
            .data
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Data as *mut Data))
        .v) == (5))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
