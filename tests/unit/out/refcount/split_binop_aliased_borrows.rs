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
    let v: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| <CxxVector<i32 , CxxStdAllocator<i32 > > as Constructor<( ParameterObject<CxxInitializerList<i32 >>, )>>::constructor(__this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , ] ) )).as_pointer()).bind(),)));
        move_constructed(&__v.as_pointer())
    }));
    let p: Value<RandomAccessIterator<i32>> =
        Rc::new(RefCell::new(CxxVector::begin((v.as_pointer()).bind())));
    let r: Ptr<i32> = CxxVector::element((v.as_pointer()).bind(), 1_usize);
    ({ (*p.borrow()).iter_deref() }).write((r.read()));
    assert!(((CxxVector::element((v.as_pointer()).bind(), 0_usize).read()) == 2));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
