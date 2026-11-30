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
pub struct shape_a {
    pub code: u16,
    pub pad: [libc::c_char; 14],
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
pub struct shape_b {
    pub code: u16,
    pub lo: u16,
    pub hi: u32,
    pub fill: [libc::c_char; 8],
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
    pub a: shape_a,
    pub b: shape_b,
    pub raw_: [libc::c_char; 256],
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
pub struct Container {
    pub view: anon_0,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: Container = <Container>::default();
    {
        let mut __tmp_0 = { ((&mut c as *mut Container) as *mut ::libc::c_void) };
        let byte_0 = __tmp_0 as *mut u8;
        for offset in 0..::std::mem::size_of::<Container>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_0
    };
    assert!(((c.view.a.code as i32) == (0)));
    assert!(((c.view.b.lo as i32) == (0)));
    assert!(((c.view.raw_[(0) as usize] as i32) == (0)));
    assert!(((c.view.raw_[(255) as usize] as i32) == (0)));
    let mut src: [u8; 16] = [0_u8; 16];
    src[(0) as usize] = 2_u8;
    src[(2) as usize] = 80_u8;
    src[(3) as usize] = 0_u8;
    src[(4) as usize] = 127_u8;
    src[(5) as usize] = 0_u8;
    src[(6) as usize] = 0_u8;
    src[(7) as usize] = 1_u8;
    let mut len: usize = 16_usize;
    assert!(((len) <= (::std::mem::size_of::<[libc::c_char; 256]>())));
    {
        let mut __tmp_1 =
            { ((&mut c.view.raw_ as *mut [libc::c_char; 256]) as *mut ::libc::c_void) };
        let mut __tmp_2 = { (src.as_mut_ptr() as *const ::libc::c_void) };
        if len != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, len)
        }
        __tmp_1
    };
    assert!(((c.view.b.code as i32) == (2)));
    assert!((((*((&mut c.view.b.lo as *mut u16) as *mut u8).offset((0) as isize)) as i32) == (80)));
    {
        let mut __tmp_3 = { ((&mut c as *mut Container) as *mut ::libc::c_void) };
        let byte_0 = __tmp_3 as *mut u8;
        for offset in 0..::std::mem::size_of::<Container>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_3
    };
    assert!(((c.view.b.code as i32) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
