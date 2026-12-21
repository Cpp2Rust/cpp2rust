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
pub unsafe fn test_0() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    let alias: *mut i32 = &mut x;
    (*alias) = y;
    assert!(((x) == (2)));
    assert!(((alias) == (&mut x as *mut i32)));
    y = 9;
    assert!(((*alias) == (2)));
}
pub unsafe fn test_1() {
    let mut x: i32 = 1;
    let mut y: i32 = 2;
    let mut pointer: *mut i32 = (&mut x as *mut i32);
    let alias: *mut *mut i32 = &mut pointer;
    (*alias) = (&mut y as *mut i32);
    assert!(((pointer) == (&mut y as *mut i32)));
    (*(*alias)) = 7;
    assert!(((y) == (7)));
    assert!(((x) == (1)));
}
pub unsafe fn assign_through_2(target: LvalueRef<i32>, mut value: i32) {
    let target = (target.as_ptr() as *mut i32);
    (*target) = value;
}
pub unsafe fn as_lvalue_reference_3(target: LvalueRef<i32>) -> LvalueRef<i32> {
    let target = (target.as_ptr() as *mut i32);
    return LvalueRef::bind(target);
}
pub unsafe fn test_4() {
    let mut x: i32 = 1;
    assign_through_2(LvalueRef::bind(&mut x), 5);
    assert!(((x) == (5)));
    let lvalue_of_lvalue: *mut i32 = &mut x;
    let rvalue_of_lvalue: *mut i32 = &mut x;
    let lvalue_of_rvalue: *mut i32 = &mut x;
    (*lvalue_of_lvalue) = 6;
    assert!(((x) == (6)));
    (*rvalue_of_lvalue) = 7;
    assert!(((x) == (7)));
    (*lvalue_of_rvalue) = 8;
    assert!(((x) == (8)));
    assert!(((lvalue_of_lvalue) == (&mut x as *mut i32)));
    assert!(((rvalue_of_lvalue) == (&mut x as *mut i32)));
    assert!(((lvalue_of_rvalue) == (&mut x as *mut i32)));
    (*((as_lvalue_reference_3(LvalueRef::bind(&mut x))).as_ptr() as *mut i32)) = 9;
    assert!(((x) == (9)));
}
pub unsafe fn take_5(value: RvalueRef<i32>) -> i32 {
    let value = (value.as_ptr() as *mut i32);
    return (*value);
}
pub unsafe fn test_6() {
    let mut x: i32 = 4;
    assert!(((take_5(RvalueRef::bind(&mut x),)) == (4)));
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_0 = 11);
                take_5(RvalueRef::bind(&mut __tmp_0))
            }) == (11))
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_4();
    test_6();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
