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
    let mut x1: i32 = 1;
    let mut x2: i16 = 2_i16;
    let mut x3: u32 = 4_u32;
    let mut v: Vec<i32> = Vec::new();
    {
        let mut __tmp_0: i32 = 1;
        v.push_moved(&mut __tmp_0)
    };
    {
        let mut __tmp_1: i32 = 2;
        v.push_moved(&mut __tmp_1)
    };
    let mut sum: i32 = 0;
    'loop_: for elem in IterRange::new(v.begin(), v.end()) {
        let mut elem: i32 = (*elem.iter_deref());
        sum += elem;
    }
    assert!(((sum) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
