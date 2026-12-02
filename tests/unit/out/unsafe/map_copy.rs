extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    {
        let mut __tmp_0: i32;
        (*{
            __tmp_0 = 1;
            &raw mut (*a.subscript_move(&mut __tmp_0, |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 10
    };
    let mut b: UnsafeMap<i32, (i32, i32)> = copy_constructed_unsafe(&mut a);
    {
        let mut __tmp_1: i32;
        (*{
            __tmp_1 = 1;
            &raw mut (*b.subscript_move(&mut __tmp_1, |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 20
    };
    {
        let mut __tmp_2: i32;
        assert!(
            ((*{
                __tmp_2 = 1;
                &raw mut (*a.subscript_move(&mut __tmp_2, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) == (10))
        )
    };
    let mut x: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    {
        let mut __tmp_3: i32;
        (*{
            __tmp_3 = 2;
            &raw mut (*x.subscript_move(&mut __tmp_3, |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 3
    };
    let mut y: UnsafeMap<i32, (i32, i32)> = copy_constructed_unsafe(&mut x);
    {
        let mut __tmp_4: i32;
        (*{
            __tmp_4 = 2;
            &raw mut (*y.subscript_move(&mut __tmp_4, |__k| cpp_move_unsafe!(__k), || 0_i32))
        }) = 4
    };
    {
        let mut __tmp_5: i32;
        assert!(
            ((*{
                __tmp_5 = 2;
                &raw mut (*x.subscript_move(&mut __tmp_5, |__k| cpp_move_unsafe!(__k), || 0_i32))
            }) == (3))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
