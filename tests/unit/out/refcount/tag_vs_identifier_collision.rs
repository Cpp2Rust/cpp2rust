extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type widget_enum = u32;
pub const widget_enum_MODE_IDLE: widget_enum = 0;
pub const widget_enum_MODE_ACTIVE: widget_enum = 1;
pub const widget_enum_MODE_DONE: widget_enum = 2;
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
pub struct widget {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub mode: widget_enum,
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
#[byte_size(8)]
pub struct point_struct {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    ByteRepr,
    Clone,
    ZeroInitialization,
)]
#[byte_size(4)]
pub struct point {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl point {
    pub fn whole(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn half(this: Ptr<Self>) -> Ptr<i16> {
        this.reinterpret_cast()
    }
}
impl Default for point {
    fn default() -> Self {
        point {
            __bytes: Box::from([0u8; 4]),
        }
    }
}
#[derive(
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    ByteRepr,
    Clone,
    ZeroInitialization,
)]
#[byte_size(4)]
pub struct slot_union {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl slot_union {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn u(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
}
impl Default for slot_union {
    fn default() -> Self {
        slot_union {
            __bytes: Box::from([0u8; 4]),
        }
    }
}
pub type slot = u32;
pub const slot_SLOT_A: slot = 0;
pub const slot_SLOT_B: slot = 1;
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
#[byte_size(4)]
pub struct Inner {
    #[offset(0)]
    pub tag_field: i32,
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
#[byte_size(4)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(4)]
    pub field: Inner,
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
#[byte_size(4)]
pub struct Inner_struct {
    #[offset(0)]
    pub typedef_field: i32,
}
pub fn is_active_0(mut w: Ptr<widget>) -> i32 {
    return (((w.with(|__s| __s.mode) as u32) == ((widget_enum_MODE_ACTIVE as i32) as u32)) as i32);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let w: Value<widget> = <Value<widget>>::default();
    (*w.borrow_mut()).id = 7;
    (*w.borrow_mut()).mode = widget_enum_MODE_ACTIVE;
    assert!((({ is_active_0((w.as_pointer()),) }) != 0));
    (*w.borrow_mut()).mode = widget_enum_MODE_DONE;
    assert!((({ (*w.borrow()).mode } as u32) == ((widget_enum_MODE_DONE as i32) as u32)));
    let mut p: point_struct = <point_struct>::default();
    p.x = 3;
    p.y = 4;
    assert!(((p.x + p.y) == 7));
    let up: Value<point> = <Value<point>>::default();
    point::whole(up.as_pointer()).write(5);
    assert!(((point::whole(up.as_pointer()).read()) == 5));
    let b: Value<slot_union> = <Value<slot_union>>::default();
    slot_union::i(b.as_pointer()).write(9);
    assert!(((slot_union::i(b.as_pointer()).read()) == 9));
    let mut e: slot = slot_SLOT_B;
    assert!(((e as u32) == ((slot_SLOT_B as i32) as u32)));
    let mut inner_tag: Inner = <Inner>::default();
    inner_tag.tag_field = 11;
    assert!((inner_tag.tag_field == 11));
    let mut inner_typedef: Inner_struct = <Inner_struct>::default();
    inner_typedef.typedef_field = 22;
    assert!((inner_typedef.typedef_field == 22));
    let mut o: Outer = <Outer>::default();
    o.field.tag_field = 33;
    assert!((o.field.tag_field == 33));
    assert!(({ (*w.borrow()).id } == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
