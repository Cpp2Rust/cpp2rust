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
    object!(vec_, (CxxVector<u8>), |vec_| Constructor::constructor(
        (vec_),
        (
            (&mut (CxxInitializerList::new((&mut ([195_u8, 167_u8,]) as *const u8), 2)))
                .bind_parameter_object(),
        )
    ));
    let mut i: i32 = 27;
    let mut str: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"bar.".as_ptr()),
        (0..)
            .take_while(|&i| *(c"bar.".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_str = std::mem::DropGuard::new(&raw mut str, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    write!(
        (*((libcc2rs::cerr_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
        "{:} a",
        i,
    );
    (*((libcc2rs::cerr_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)).write_all(
        &([
            (&[
                (*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
                    as *mut u8)) as u8,
            ] as &[u8]),
            (&[
                (*((CxxVector::element((&mut vec_).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                    as *mut u8)) as u8,
            ] as &[u8]),
            (&[('o' as libc::c_char) as u8] as &[u8]),
            (&(str)
                .split_last()
                .unwrap()
                .1
                .iter()
                .map(|&c| c as u8)
                .collect::<Vec<u8>>() as &[u8]),
            (b"\n" as &[u8]),
        ]
        .concat()),
    );
    write!(
        (*((libcc2rs::cerr_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
        "0x{:x}",
        27,
    );
    (*((libcc2rs::cerr_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)).write_all(
        &([
            (b" a\xc3\xa7ordas?" as &[u8]),
            (&[('\n' as libc::c_char) as u8] as &[u8]),
            (b"Sim, 0x" as &[u8]),
        ]
        .concat()),
    );
    write!(
        (*((libcc2rs::cerr_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
        "{:x}.\n",
        i,
    );
    write!(
        (*((libcc2rs::cerr_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)),
        "Hello, World!\n",
    );
    (*((libcc2rs::cerr_unsafe().bind_lvalue()).as_ptr() as *mut std::fs::File)).write_all(
        &([
            (&[
                (*((CxxVector::element((&mut vec_).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
                    as *mut u8)) as u8,
            ] as &[u8]),
            (&[('\n' as libc::c_char) as u8] as &[u8]),
            (&[
                (*((CxxVector::element((&mut vec_).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                    as *mut u8)) as u8,
            ] as &[u8]),
            (&[('\n' as libc::c_char) as u8] as &[u8]),
        ]
        .concat()),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
