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
    let mut vec_: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> = {
        let mut __v: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([195_u8, 167_u8]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    let mut i: i32 = 27;
    let mut str: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"bar.".as_ptr(),
        (0..).take_while(|&i| *c"bar.".as_ptr().add(i) != 0).count() + 1,
    )
    .to_vec();
    write!((*libcc2rs::cerr_unsafe()), "{:} a", i,);
    (*libcc2rs::cerr_unsafe()).write_all(
        &([
            (&[*UnsafeCxxVector::element(
                (&mut vec_ as LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>).bind(),
                0_usize,
            ) as u8] as &[u8]),
            (&[*UnsafeCxxVector::element(
                (&mut vec_ as LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>).bind(),
                1_usize,
            ) as u8] as &[u8]),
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
    write!((*libcc2rs::cerr_unsafe()), "0x{:x}", 27,);
    (*libcc2rs::cerr_unsafe()).write_all(
        &([
            (b" a\xc3\xa7ordas?" as &[u8]),
            (&[('\n' as libc::c_char) as u8] as &[u8]),
            (b"Sim, 0x" as &[u8]),
        ]
        .concat()),
    );
    write!((*libcc2rs::cerr_unsafe()), "{:x}.\n", i,);
    write!((*libcc2rs::cerr_unsafe()), "Hello, World!\n",);
    (*libcc2rs::cerr_unsafe()).write_all(
        &([
            (&[*UnsafeCxxVector::element(
                (&mut vec_ as LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>).bind(),
                0_usize,
            ) as u8] as &[u8]),
            (&[('\n' as libc::c_char) as u8] as &[u8]),
            (&[*UnsafeCxxVector::element(
                (&mut vec_ as LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>).bind(),
                1_usize,
            ) as u8] as &[u8]),
            (&[('\n' as libc::c_char) as u8] as &[u8]),
        ]
        .concat()),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
