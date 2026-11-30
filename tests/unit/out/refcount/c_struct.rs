extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(16)]
pub struct Line {
    #[offset(0)]
    #[byte_size(8)]
    pub start: Point,
    #[offset(8)]
    #[byte_size(8)]
    pub end: Point,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(16)]
pub struct Node {
    #[offset(0)]
    pub value: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node>,
}
pub type Color = u32;
pub const Color_RED: Color = 0;
pub const Color_GREEN: Color = 1;
pub const Color_BLUE: Color = 2;
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct Inner {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(16)]
pub struct Container {
    #[offset(0)]
    #[byte_size(8)]
    pub inner: Inner,
    #[offset(8)]
    pub color: Color,
    #[offset(12)]
    pub count: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut p: Point = Point { x: 10, y: 20 };
    assert!((p.x == 10));
    assert!((p.y == 20));
    let mut q: Point = p;
    q.x = 99;
    assert!((p.x == 10));
    assert!((q.x == 99));
    assert!((q.y == 20));
    let mut l: Line = Line {
        start: Point { x: 1, y: 2 },
        end: Point { x: 3, y: 4 },
    };
    assert!((l.start.x == 1));
    assert!((l.end.y == 4));
    let a: Value<Node> = Rc::new(RefCell::new(Node {
        value: 1,
        next: Ptr::<Node>::null(),
    }));
    let mut b: Node = Node {
        value: 2,
        next: (a.as_pointer()),
    };
    assert!((b.next.with(|__s| __s.value) == 1));
    let mut c: Container = Container {
        inner: Inner { a: 5, b: 6 },
        color: Color_GREEN,
        count: 42,
    };
    assert!((c.inner.a == 5));
    assert!((c.inner.b == 6));
    assert!(((c.color as u32) == ((Color_GREEN as i32) as u32)));
    assert!((c.count == 42));
    let mut c2: Container = <Container>::default();
    c2.color = Color_BLUE;
    assert!(((c2.color as u32) == 2_u32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
