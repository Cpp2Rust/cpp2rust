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
    let mut i1: i32 = 3;
    let mut i2: i32 = { i1 };
    assert!((({ i1 }) == (3)));
    assert!((({ i2 }) == (3)));
    temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
    let i3: *mut i32 = temporary!(__tmp_0 = 40);
    (*i3) += 2;
    assert!((({ (*i3) }) == (42)));
    temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
    let i4: *mut i32 = temporary!(__tmp_1 = ((2) + (3)));
    assert!((({ (*i4) }) == (5)));
    temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
    let i5: *const i32 = temporary!(__tmp_2 = 40);
    let i6: *mut i32 = { i3 };
    let i7: *mut i32 = { i4 };
    assert!((({ (*i6) }) == ({ (*i3) })));
    assert!((({ (*i7) }) == ({ (*i4) })));
    let mut i8: i32 = 3;
    let i9: *mut i32 = &mut i8;
    assert!((({ (*i9) }) == (3)));
    let mut p1: *mut i32 = (&mut i1 as *mut i32);
    let mut p2: *mut i32 = ({ i3 });
    let mut p3: *mut i32 = ({ i6 });
    assert!((({ (*{ p1 }) }) == ({ i1 })));
    assert!((({ (*{ p2 }) }) == ({ (*i3) })));
    assert!((({ (*{ p3 }) }) == ({ (*i6) })));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
