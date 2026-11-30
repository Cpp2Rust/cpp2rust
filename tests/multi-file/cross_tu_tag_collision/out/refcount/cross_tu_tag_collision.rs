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
#[byte_size(4)]
pub struct widget {
    #[offset(0)]
    pub id: i32,
}
pub fn a_value_0() -> i32 {
    let mut w: widget = <widget>::default();
    w.id = 11;
    return w.id;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ a_value_0() }) == 11));
    assert!((({ b_value_1() }) == 2));
    return 0;
}
pub type widget_enum = u32;
pub const widget_enum_WIDGET_A: widget_enum = 0;
pub const widget_enum_WIDGET_B: widget_enum = 1;
pub const widget_enum_WIDGET_C: widget_enum = 2;
pub fn b_value_1() -> i32 {
    let mut w: widget_enum = widget_enum_WIDGET_C;
    return (w as i32);
}
pub fn __cpp2rust_init_globals() {}
