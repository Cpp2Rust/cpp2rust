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
    let mut fp: Ptr<CFile> = ((libcc2rs::C_STDOUT
        .with(|__f| __f.as_pointer())
        .bind_lvalue())
    .as_pointer()
    .read());
    let mut p: AnyPtr = (fp).to_any();
    let mut fp2: Ptr<CFile> = p.reinterpret_cast::<CFile>();
    assert!(({ (fp).clone() } == { (fp2).clone() }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
