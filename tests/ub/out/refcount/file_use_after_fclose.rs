extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut fp: Ptr<CFile> = match CFile::open(
        &Ptr::<i8>::from_string_literal(b"/tmp/cpp2rust_uafc_test.tmp")
            .cast_mut()
            .decay()
            .to_c_u8_bytes(),
        &Ptr::<i8>::from_string_literal(b"wb")
            .cast_mut()
            .decay()
            .to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    assert!(!(fp).is_null());
    {
        let __r = fp.with(|__f| __f.close());
        fp.delete();
        __r
    };
    return if ({
        let __c = ('x' as i32) as u8;
        match fp.with_mut(|__f| __f.write(&[__c])) {
            1 => __c as i32,
            _ => -1,
        }
    } == ('x' as i32))
    {
        1
    } else {
        0
    };
}
pub fn __cpp2rust_init_globals() {}
