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
    let v: Value<CxxVector<u32, CxxStdAllocator<u32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u32 , CxxStdAllocator<u32 > >);
        move_constructed(&__v.as_pointer())
    }));
    let mut bytes: Ptr<u16> =
        CxxVector::data((v.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>())
            .reinterpret_cast::<u16>();
    return 0;
}
pub fn __cpp2rust_init_globals() {}
