extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static g_0: Value<CxxVector<u8, CxxStdAllocator<u8>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >, |__this| Constructor::constructor(__this, (3_usize ,)));
        move_constructed(&__v.as_pointer())
    }));
);
pub fn get_1() -> Ptr<CxxVector<u8, CxxStdAllocator<u8>>> {
    return g_0.with(|v| v.as_pointer());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    CxxVector::element(
        ({ get_1() }).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
        1_usize,
    )
    .write(4_u8);
    let mut v : Option<Value<CxxVector<u8 , CxxStdAllocator<u8 > > >> = Ptr::alloc( {object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >, |__this| Constructor::constructor(__this, (3_usize ,))); move_constructed(&__v.as_pointer())} ) .to_owned_opt() ;
    CxxVector::element(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
        2_usize,
    )
    .write(5_u8);
    assert!(
        (((CxxVector::element(
            ({ get_1() }).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
            1_usize
        )
        .read()) as i32)
            == 4)
    );
    assert!(
        (((CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
            2_usize
        )
        .read()) as i32)
            == 5)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = g_0.with(|_| ());
}
