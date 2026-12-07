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
    let v: Value<CxxVector<bool, CxxStdAllocator<bool>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<bool , CxxStdAllocator<bool > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ true , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<bool >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<bool, CxxStdAllocator<bool>>>>(),
            0_usize
        )
        .read()
    );
    let mut r: Ptr<bool> = CxxVector::element(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<bool, CxxStdAllocator<bool>>>>(),
        0_usize,
    );
    let mut copy: Ptr<bool> = (r).clone();
    assert!(copy.read());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
