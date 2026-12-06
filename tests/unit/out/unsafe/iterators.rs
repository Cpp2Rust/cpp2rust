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
    let mut x: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"hello".as_ptr(),
        (0..)
            .take_while(|&i| *c"hello".as_ptr().add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    'loop_: for c in IterRange::new(
        UnsafeRandomAccessIterator::Vec(x.as_mut_ptr()),
        UnsafeRandomAccessIterator::Vec(x.as_mut_ptr().add(x.len() - 1)),
    ) {
        let c: *mut libc::c_char = &mut (*c.iter_deref());
        (*c).prefix_inc();
    }
    'loop_: for c in IterRange::new(
        UnsafeRandomAccessIterator::Vec(x.as_mut_ptr()),
        UnsafeRandomAccessIterator::Vec(x.as_mut_ptr().add(x.len() - 1)),
    ) {
        let c: *mut libc::c_char = &mut (*c.iter_deref());
        (unsafe { libc::printf(c"%c\n".as_ptr() as *const libc::c_char, ((*c) as i32)) });
    }
    'loop_: for c in IterRange::new(
        UnsafeRandomAccessIterator::Vec(x.as_mut_ptr()),
        UnsafeRandomAccessIterator::Vec(x.as_mut_ptr().add(x.len() - 1)),
    ) {
        let mut c: libc::c_char = (*c.iter_deref());
        (unsafe { libc::printf(c"%c\n".as_ptr() as *const libc::c_char, (c as i32)) });
    }
    let mut v: Vec<*mut i32> = Vec::new();
    match ((&mut (Box::leak(Box::new(2)) as *mut i32) as *mut *mut i32),) {
        (__tmp_0,) => v.push_moved(__tmp_0),
    };
    match ((&mut (Box::leak(Box::new(3)) as *mut i32) as *mut *mut i32),) {
        (__tmp_1,) => v.push_moved(__tmp_1),
    };
    'loop_: for p in IterRange::new(v.begin(), v.end()) {
        let mut p: *mut i32 = (*p.iter_deref());
        (unsafe { libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*p)) });
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
