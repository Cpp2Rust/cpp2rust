extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct Line {
    pub start: Point,
    pub end: Point,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct Node {
    pub value: i32,
    pub next: *mut Node,
}
pub type Color = u32;
pub const Color_RED: Color = 0;
pub const Color_GREEN: Color = 1;
pub const Color_BLUE: Color = 2;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct Inner {
    pub a: i32,
    pub b: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct Container {
    pub inner: Inner,
    pub color: Color,
    pub count: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: Point = Point { x: 10, y: 20 };
    assert!(((p.x) == (10)));
    assert!(((p.y) == (20)));
    let mut q: Point = p;
    q.x = 99;
    assert!(((p.x) == (10)));
    assert!(((q.x) == (99)));
    assert!(((q.y) == (20)));
    let mut l: Line = Line {
        start: Point { x: 1, y: 2 },
        end: Point { x: 3, y: 4 },
    };
    assert!(((l.start.x) == (1)));
    assert!(((l.end.y) == (4)));
    let mut a: Node = Node {
        value: 1,
        next: std::ptr::null_mut(),
    };
    let mut b: Node = Node {
        value: 2,
        next: (&mut a as *mut Node),
    };
    assert!((((*b.next).value) == (1)));
    let mut c: Container = Container {
        inner: Inner { a: 5, b: 6 },
        color: Color_GREEN,
        count: 42,
    };
    assert!(((c.inner.a) == (5)));
    assert!(((c.inner.b) == (6)));
    assert!(((c.color as u32) == ((Color_GREEN as i32) as u32)));
    assert!(((c.count) == (42)));
    let mut c2: Container = <Container>::default();
    c2.color = Color_BLUE;
    assert!(((c2.color as u32) == (2_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
