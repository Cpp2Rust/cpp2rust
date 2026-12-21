#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
    let mut arr: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"foo".as_ptr()),
        (0..)
            .take_while(|&i| *(c"foo".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_arr = std::mem::DropGuard::new(&raw mut arr, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    arr[(1_usize)] = ('b' as libc::c_char);
    let mut p: *const libc::c_char = (arr).as_ptr().offset((1) as isize);
    assert!((((*p) as i32) == (('b' as libc::c_char) as i32)));
    assert!(
        ((arr) == {
            std::slice::from_raw_parts(
                (c"fbo".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"fbo".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    let mut names: [*mut libc::c_char; 1] = [(arr).as_mut_ptr()];
    let mut copy: Vec<libc::c_char> = {
        let mut __tmp_0 = { (names[(0) as usize]).cast_const() };
        std::slice::from_raw_parts(
            (__tmp_0),
            (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
        )
        .to_vec()
    };
    let _dtor_copy = std::mem::DropGuard::new(&raw mut copy, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        ((copy) == {
            std::slice::from_raw_parts(
                (c"fbo".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"fbo".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
