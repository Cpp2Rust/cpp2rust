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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub a: i32,
}
thread_local!(
    pub static s_0: Value<Ptr<S>> = Rc::new(RefCell::new(Ptr::<S>::null()));
);
thread_local!(
    pub static file_1: Value<Ptr<CFile>> = Rc::new(RefCell::new(Ptr::null()));
);
thread_local!(
    pub static size_2: Value<usize> = Rc::new(RefCell::new(0_usize));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(({ (*s_0.with(Value::clone).borrow()).is_null() }));
    assert!(({ (*file_1.with(Value::clone).borrow()).is_null() }));
    assert!((size_2.with(|rc| *rc.borrow()) == 0_usize));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = s_0.with(|_| ());
    let _ = file_1.with(|_| ());
    let _ = size_2.with(|_| ());
}
