extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fopen_0(mut path: Ptr<i8>, mut mode: Ptr<i8>) -> Ptr<CFile> {
    return Ptr::null();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut fp: Ptr<CFile> = ({
        fopen_0(
            Ptr::<i8>::from_string_literal(b"irrelevant-file")
                .cast_mut()
                .decay(),
            Ptr::<i8>::from_string_literal(b"r").cast_mut().decay(),
        )
    });
    assert!(((fp).is_null()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
