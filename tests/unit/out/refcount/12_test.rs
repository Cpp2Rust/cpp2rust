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
    let v: Value<
        CxxVector<
            CxxVector<i32, CxxStdAllocator<i32>>,
            CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
        >,
    > = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >
        );
        move_constructed(&__v.as_pointer())
    }));
    match (Rc::new(RefCell::new({object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor(__this, (10_usize ,))); move_constructed(&__v.as_pointer())} )).as_pointer(),) { (__tmp_0,) => { CxxVector::push_back_rvalue((v .as_pointer() ).bind::<LvalueRef<CxxVector<CxxVector<i32 , CxxStdAllocator<i32 > > , CxxStdAllocator<CxxVector<i32 , CxxStdAllocator<i32 > > > >>>(), ((__tmp_0 ).clone()).bind::<RvalueRef<CxxVector<i32 , CxxStdAllocator<i32 > > >>()) } } ;
    return 0;
}
pub fn __cpp2rust_init_globals() {}
