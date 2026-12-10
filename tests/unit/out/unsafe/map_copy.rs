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
    let mut a: Map<i32, (i32, i32)> = Map::new();
    {
        temporary!(__tmp_0: i32 );
        (*a.subscript_move(
            {
                temporary!(__tmp_0 = 1);
                &mut __tmp_0
            },
            || 0_i32,
        )) = 10
    };
    object!(b, Map<i32, (i32, i32)> , |b| CopyConstructible::copy_constructor((b), (&raw const *& mut a ).bind_lvalue_const()) );
    {
        temporary!(__tmp_1: i32 );
        (*b.subscript_move(
            {
                temporary!(__tmp_1 = 1);
                &mut __tmp_1
            },
            || 0_i32,
        )) = 20
    };
    {
        temporary!(__tmp_2: i32 );
        assert!(
            ((*a.subscript_move(
                {
                    temporary!(__tmp_2 = 1);
                    &mut __tmp_2
                },
                || 0_i32
            )) == (10))
        )
    };
    let mut x: Map<i32, (i32, i32)> = Map::new();
    {
        temporary!(__tmp_3: i32 );
        (*x.subscript_move(
            {
                temporary!(__tmp_3 = 2);
                &mut __tmp_3
            },
            || 0_i32,
        )) = 3
    };
    object!(y, Map<i32, (i32, i32)> , |y| CopyConstructible::copy_constructor((y), (&raw const *& mut x ).bind_lvalue_const()) );
    {
        temporary!(__tmp_4: i32 );
        (*y.subscript_move(
            {
                temporary!(__tmp_4 = 2);
                &mut __tmp_4
            },
            || 0_i32,
        )) = 4
    };
    {
        temporary!(__tmp_5: i32 );
        assert!(
            ((*x.subscript_move(
                {
                    temporary!(__tmp_5 = 2);
                    &mut __tmp_5
                },
                || 0_i32
            )) == (3))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
