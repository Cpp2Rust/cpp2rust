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
    let c: Value<container> = Rc::new(RefCell::new(container {
        p: Ptr::<opaque>::null(),
        x: 42,
    }));
    ({ touch_0((c.as_pointer())) });
    assert!(({ (*c.borrow()).x } == 42));
    assert!((({ (*c.borrow()).p.clone() }).is_null()));
    return 0;
}
pub fn touch_0(mut c: Ptr<container>) {}
#[derive(
    Clone, Copy, Default, ByteRepr, VaArg, FnPtrArg, ZeroInitialization, Destructible, Conversions,
)]
#[byte_size(1)]
pub struct opaque;
pub fn __cpp2rust_init_globals() {}
