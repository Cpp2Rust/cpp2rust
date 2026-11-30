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
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct record {
    pub code: u16,
    pub pad: [libc::c_char; 14],
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub union anon_0 {
    pub h: record,
    pub raw_: [libc::c_char; 128],
}
impl Default for anon_0 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct inner {
    pub view: anon_0,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub union anon_1 {
    pub h: record,
    pub nested: inner,
}
impl Default for anon_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct Outer {
    pub kind: i32,
    pub level: i32,
    pub variant: i32,
    pub len: u32,
    pub body: anon_1,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ex: Outer = <Outer>::default();
    {
        let mut __tmp_0 = { ((&mut ex as *mut Outer) as *mut ::libc::c_void) };
        let byte_0 = __tmp_0 as *mut u8;
        for offset in 0..::std::mem::size_of::<Outer>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_0
    };
    ex.kind = 2;
    ex.level = 1;
    ex.variant = 6;
    ex.len = (::std::mem::size_of::<record>() as u32);
    ex.body.h.code = 2_u16;
    ex.body.h.pad[(0) as usize] = (('X' as i32) as libc::c_char);
    assert!(((ex.body.h.code as i32) == (2)));
    assert!(((ex.body.h.pad[(0) as usize] as i32) == ('X' as i32)));
    assert!(((ex.body.nested.view.h.code as i32) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
