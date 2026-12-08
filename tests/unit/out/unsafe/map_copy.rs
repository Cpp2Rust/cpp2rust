#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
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
            &raw mut (*a.subscript_move(&mut __tmp_0, || 0_i32))
        }) = 10
    };
    object!(b, UnsafeMap<i32, (i32, i32)> , |b| CopyConstructible::copy_constructor((b), (&raw const *& mut a ).bind_lvalue_const()) );
    {
        let mut __tmp_1: i32;
        (*{
            __tmp_1 = 1;
            &raw mut (*b.subscript_move(&mut __tmp_1, || 0_i32))
        }) = 20
    };
    {
        let mut __tmp_2: i32;
        assert!(
            ((*{
                __tmp_2 = 1;
                &raw mut (*a.subscript_move(&mut __tmp_2, || 0_i32))
            }) == (10))
        )
    };
    let mut x: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    {
        let mut __tmp_3: i32;
        (*{
            __tmp_3 = 2;
            &raw mut (*x.subscript_move(&mut __tmp_3, || 0_i32))
        }) = 3
    };
    object!(y, UnsafeMap<i32, (i32, i32)> , |y| CopyConstructible::copy_constructor((y), (&raw const *& mut x ).bind_lvalue_const()) );
    {
        let mut __tmp_4: i32;
        (*{
            __tmp_4 = 2;
            &raw mut (*y.subscript_move(&mut __tmp_4, || 0_i32))
        }) = 4
    };
    {
        let mut __tmp_5: i32;
        assert!(
            ((*{
                __tmp_5 = 2;
                &raw mut (*x.subscript_move(&mut __tmp_5, || 0_i32))
            }) == (3))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
