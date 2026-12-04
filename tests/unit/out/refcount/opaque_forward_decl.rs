extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(16)]
pub struct container {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<opaque>,
    #[offset(8)]
    pub x: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut c: container = container {
        p: Ptr::<opaque>::null(),
        x: 42,
    };
    return (c.x - 42);
}
#[derive(
    Clone, Copy, Default, ByteRepr, VaArg, FnPtrArg, ZeroInitialization, Destructible, Conversions,
)]
#[byte_size(1)]
pub struct opaque;
pub fn __cpp2rust_init_globals() {}
