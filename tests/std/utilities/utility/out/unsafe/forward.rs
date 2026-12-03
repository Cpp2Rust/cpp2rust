extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut source: i32 = 1;
    let mut target: i32 = source;
    assert!(((target) == (1)));
    assert!(((source) == (1)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct p9_move_trivially_copyable_Point {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn test_1() {
    let mut source: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 1, y: 2 };
    let mut target: p9_move_trivially_copyable_Point = source;
    assert!(((target.x) == (1)) && ((target.y) == (2)));
    assert!(((source.x) == (1)) && ((source.y) == (2)));
    let mut assigned: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 0, y: 0 };
    let mut other: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 3, y: 4 };
    assigned = other;
    assert!(((assigned.x) == (3)) && ((assigned.y) == (4)));
    assert!(((other.x) == (3)) && ((other.y) == (4)));
    let mut points: Vec<p9_move_trivially_copyable_Point> = Vec::new();
    let mut element: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 5, y: 6 };
    points.push_moved(&mut element);
    assert!(((points[(0_usize)].x) == (5)) && ((points[(0_usize)].y) == (6)));
    assert!(((element.x) == (5)) && ((element.y) == (6)));
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct p10_move_constructor_A {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p10_move_constructor_A {
    unsafe fn constructor(this: *mut Self, (mut value,): (i32,)) {
        (&raw mut (*this).value).write(value);
    }
}
impl ConvertibleToUnsafe<p10_move_constructor_A> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for p10_move_constructor_A {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p10_move_constructor_A as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p10_move_constructor_A> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p10_move_constructor_A {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p10_move_constructor_A as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p10_move_constructor_A> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p10_move_constructor_A {
    unsafe fn constructor(this: *mut Self, (other,): (RvalueRefUnsafe<p10_move_constructor_A>,)) {
        let other = (other.as_ptr() as *mut p10_move_constructor_A);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p10_move_constructor_A {}
impl ConvertibleToUnsafe<p10_move_constructor_A> for RvalueRefUnsafe<p10_move_constructor_A> {}
pub unsafe fn test_2() {
    object_unsafe!(source, p10_move_constructor_A, (i32,), (1,));
    object_unsafe!(
        target,
        p10_move_constructor_A = <RvalueRefUnsafe<p10_move_constructor_A>>::bind(&mut source)
    );
    assert!(((target.value) == (1)));
    assert!(((source.value) == (0)));
    let mut values: Vec<p10_move_constructor_A> = Vec::new();
    object_unsafe!(element, p10_move_constructor_A, (i32,), (2,));
    values.push_moved(&mut element);
    assert!(((values[(0_usize)].value) == (2)));
    assert!(((element.value) == (0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_1() });
    (unsafe { test_2() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
