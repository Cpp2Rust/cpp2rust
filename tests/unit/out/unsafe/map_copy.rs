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
    let _dtor_a = std::mem::DropGuard::new(&raw mut a, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(((a).subscript_move((&mut (1)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 10;
    object!(b, (Map<i32, (i32, i32)>), |b| {
        CopyConstructible::copy_constructor((b), (&raw const *(&mut a)).bind_lvalue_const())
    });
    (*(((b).subscript_move((&mut (1)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 20;
    assert!(
        ((*(((a).subscript_move((&mut (1)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
            == (10))
    );
    let mut x: Map<i32, (i32, i32)> = Map::new();
    let _dtor_x = std::mem::DropGuard::new(&raw mut x, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(((x).subscript_move((&mut (2)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 3;
    object!(y, (Map<i32, (i32, i32)>), |y| {
        CopyConstructible::copy_constructor((y), (&raw const *(&mut x)).bind_lvalue_const())
    });
    (*(((y).subscript_move((&mut (2)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 4;
    assert!(
        ((*(((x).subscript_move((&mut (2)), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) == (3))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
