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
    let mut buf: *mut i32 =
        ((libcc2rs::malloc_unsafe((3_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))))
            as *mut i32);
    (*buf.offset((0) as isize)) = 1;
    (*buf.offset((1) as isize)) = 2;
    (*buf.offset((2) as isize)) = 3;
    Swappable::swap(
        LvalueRef::<i32>::as_ptr(&(buf.offset((0) as isize)).bind()),
        (buf.offset((2) as isize)).bind(),
    );
    assert!(
        (((*buf.offset((0) as isize)) == (3)) && ((*buf.offset((1) as isize)) == (2)))
            && ((*buf.offset((2) as isize)) == (1))
    );
    Swappable::swap(
        LvalueRef::<i32>::as_ptr(&(buf.offset((1) as isize)).bind()),
        (buf.offset((1) as isize)).bind(),
    );
    assert!(((*buf.offset((1) as isize)) == (2)));
    let mut local: i32 = 4;
    Swappable::swap(
        LvalueRef::<i32>::as_ptr(&(buf.offset((1) as isize)).bind()),
        (&mut local).bind(),
    );
    assert!(((*buf.offset((1) as isize)) == (4)) && ((local) == (2)));
    let mut other: *mut i32 = ((libcc2rs::malloc_unsafe(::std::mem::size_of::<i32>())) as *mut i32);
    (*other) = 5;
    Swappable::swap(LvalueRef::<i32>::as_ptr(&(buf).bind()), (other).bind());
    assert!(((*buf.offset((0) as isize)) == (5)) && ((*other) == (3)));
    let mut bytes: *mut u8 = (buf as *mut u8);
    (*bytes.offset((0) as isize)) = 170_u8;
    (*bytes.offset((4) as isize)) = 187_u8;
    Swappable::swap(
        LvalueRef::<u8>::as_ptr(&(bytes.offset((0) as isize)).bind()),
        (bytes.offset((4) as isize)).bind(),
    );
    assert!(
        (((*bytes.offset((0) as isize)) as i32) == (187))
            && (((*bytes.offset((4) as isize)) as i32) == (170))
    );
    let mut words: [u32; 2] = [16909060_u32, 84281096_u32];
    let mut halves: *mut u16 = (words.as_mut_ptr() as *mut u16);
    Swappable::swap(
        LvalueRef::<u16>::as_ptr(&(halves.offset((0) as isize)).bind()),
        (halves.offset((3) as isize)).bind(),
    );
    assert!(((words[(0) as usize]) == (16909574_u32)) && ((words[(1) as usize]) == (50595592_u32)));
    let mut s1: i32 = 1;
    let mut s2: i32 = 2;
    let mut sp: *mut i32 = (&mut s1 as *mut i32);
    let mut sq: *mut i32 = (&mut s2 as *mut i32);
    Swappable::swap(
        LvalueRef::<*mut i32>::as_ptr(&(&mut sp).bind()),
        (&mut sq).bind(),
    );
    assert!(((sp) == (&mut s2 as *mut i32)) && ((sq) == (&mut s1 as *mut i32)));
    assert!(((s1) == (1)) && ((s2) == (2)));
    let mut null_ptr: *mut i32 = std::ptr::null_mut();
    Swappable::swap(
        LvalueRef::<*mut i32>::as_ptr(&(&mut null_ptr).bind()),
        (&mut sp).bind(),
    );
    assert!(((null_ptr) == (&mut s2 as *mut i32)) && ((sp).is_null()));
    libcc2rs::free_unsafe((other as *mut ::libc::c_void));
    libcc2rs::free_unsafe((buf as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
