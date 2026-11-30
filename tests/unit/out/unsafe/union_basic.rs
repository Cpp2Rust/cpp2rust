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
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub union basic {
    pub i: i32,
    pub f: f32,
}
impl Default for basic {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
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
pub union empty {
    __empty: u8,
}
impl Default for empty {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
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
pub union underscores {
    pub __: i32,
    pub ___: f64,
}
impl Default for underscores {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut u: basic = <basic>::default();
    let mut e: empty = <empty>::default();
    u.i = 42;
    assert!(((u.i) == (42)));
    u.f = 3.14_f32;
    assert!(((u.f) == (3.14_f32)));
    let mut buf: [u8; 4] = [0_u8; 4];
    {
        let mut __tmp_0 = { (buf.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = __tmp_0 as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 4]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_0
    };
    let mut ru: *mut basic = (buf.as_mut_ptr() as *mut basic);
    let mut pi: *mut i32 = (&mut (*ru).i as *mut i32);
    let mut pf: *mut f32 = (&mut (*ru).f as *mut f32);
    (*ru).i = 7;
    assert!(((*pi) == (7)));
    (*pi) = 1065353216;
    assert!((((*ru).i) == (1065353216)));
    assert!(((*pf) == (1_f32)));
    assert!(((buf[(3) as usize] as i32) == (63)));
    let mut braced: basic = basic { i: 5 };
    assert!(((braced.i) == (5)));
    let mut copied: basic = basic { i: 7 };
    assert!(((copied.i) == (7)));
    {
        let mut anon_0: anon_0 = <anon_0>::default();
        anon_0.ai = 11;
        assert!(((anon_0.ai) == (11)));
        anon_0.ai = 1065353216;
        assert!(((anon_0.af) == (1_f32)));
    }
    let mut us: underscores = <underscores>::default();
    us.__ = 5;
    assert!(((us.__) == (5)));
    us.___ = 2.5_f64;
    assert!(((us.___) == (2.5_f64)));
    let mut __: i32 = 1;
    let mut ___: i32 = 2;
    assert!((((__) + (___)) == (3)));
    return 0;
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
    pub ai: i32,
    pub af: f32,
}
impl Default for anon_0 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
