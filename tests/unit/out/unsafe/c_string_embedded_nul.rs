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
    let mut buf: [libc::c_char; 6] = [
        ('a' as libc::c_char),
        ('b' as libc::c_char),
        ('\0' as libc::c_char),
        ('c' as libc::c_char),
        ('d' as libc::c_char),
        ('\0' as libc::c_char),
    ];
    libc::fputs(
        ((buf.as_mut_ptr()).cast_const()),
        (*((c_stdout_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE)),
    );
    libc::fputc(
        (('|' as libc::c_char) as i32),
        (*((c_stdout_var().bind_lvalue()).as_ptr() as *mut *mut ::libc::FILE)),
    );
    libc::puts(((buf.as_mut_ptr()).cast_const()));
    let mut s: Vec<libc::c_char> = {
        let mut __tmp_0 = { (buf.as_mut_ptr()).cast_const() };
        std::slice::from_raw_parts(
            (__tmp_0),
            (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
        )
        .to_vec()
    };
    let _dtor_s = std::mem::DropGuard::new(&raw mut s, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, ((s).len() - 1));
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        (libc::strlen(((buf.as_mut_ptr()).cast_const()))),
        ({
            let mut __tmp_1 = { (buf.as_mut_ptr()).cast_const() };
            match (s).iter().rposition(|&c| {
                ::std::ffi::CStr::from_ptr((__tmp_1))
                    .to_bytes()
                    .contains(&(c as u8))
            }) {
                Some(idx) => idx,
                None => usize::MAX,
            }
        }),
    );
    let mut lit: *const libc::c_char = (&[
        (120 as libc::c_char),
        (121 as libc::c_char),
        (0 as libc::c_char),
        (122 as libc::c_char),
        (119 as libc::c_char),
        (0 as libc::c_char),
    ])
        .as_ptr();
    let mut t: Vec<libc::c_char> =
        std::slice::from_raw_parts((lit), (0..).take_while(|&i| *(lit).add(i) != 0).count() + 1)
            .to_vec();
    let _dtor_t = std::mem::DropGuard::new(&raw mut t, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, ((t).len() - 1));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
