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
pub struct p16_rebind_member_Alloc_std_pair_const_int__int___rebind_std_pair_const_int__int__ {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct p16_rebind_member_Alloc_std_pair_const_int__int__ {
    pub id: i32,
}
impl p16_rebind_member_Alloc_std_pair_const_int__int__ {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.id).write(0);
    }
}
impl DefaultConstructibleUnsafe for p16_rebind_member_Alloc_std_pair_const_int__int__ {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            p16_rebind_member_Alloc_std_pair_const_int__int__::construct(&mut *self);
        }
    }
}
impl Default for p16_rebind_member_Alloc_std_pair_const_int__int__ {
    fn default() -> Self {
        unsafe { p16_rebind_member_Alloc_std_pair_const_int__int__ { id: 0 } }
    }
}
pub unsafe fn test_0() {
    let mut m: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    let mut n: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    {
        let mut __tmp_0: i32;
        (*{
            __tmp_0 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_0, |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 2
    };
    {
        n = std::mem::take(&mut m);
    };
    {
        let mut __tmp_1: i32;
        assert!(
            ((*{
                __tmp_1 = 1;
                &raw mut (*n.subscript_move(&mut __tmp_1, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) == (2))
        )
    };
    assert!(((n.len()) == (1_usize)));
}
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
pub struct p18_rebind_to_container_node_Alloc_std_pair_const_int__int__ {}
pub unsafe fn test_1() {
    let mut m: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    {
        let mut __tmp_2: i32;
        (*{
            __tmp_2 = 1;
            &raw mut (*m.subscript_move(&mut __tmp_2, |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 2
    };
    {
        let mut __tmp_3: i32;
        assert!(
            ((*{
                __tmp_3 = 1;
                &raw mut (*m.subscript_move(&mut __tmp_3, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) == (2))
        )
    };
    assert!(((m.len()) == (1_usize)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_1() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
