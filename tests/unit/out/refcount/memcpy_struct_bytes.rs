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
pub struct point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let src: Value<point> = Rc::new(RefCell::new(point { x: 3, y: 7 }));
    let buf: Value<Box<[u8]>> = Rc::new(RefCell::new((0..8).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut __tmp_0 = { (buf.decay()).to_any() };
        __tmp_0.memcpy(
            &(src.as_pointer()).to_any(),
            ::std::mem::size_of::<[u8; 8]>(),
        );
        (__tmp_0).clone()
    };
    let dst: Value<point> = <Value<point>>::default();
    {
        let mut __tmp_1 = { (dst.as_pointer()).to_any() };
        __tmp_1.memcpy(&(buf.decay()).to_any(), 8usize);
        (__tmp_1).clone()
    };
    assert!(({ (*dst.borrow()).x } == 3));
    assert!(({ (*dst.borrow()).y } == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
