extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn f_0(bytes: CxxInitializerList<i32>) -> usize {
    let bytes: Value<CxxInitializerList<i32>> = Rc::new(RefCell::new(bytes));
    let mut buf: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = Ptr::alloc({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new({ ((*bytes.borrow()) ).clone()  })).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    });
    let mut n: usize = CxxInitializerList::size(
        (bytes.as_pointer()).bind::<LvalueRef<Const<CxxInitializerList<i32>>>>(),
    );
    buf.delete();
    return n;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ f_0(CxxInitializerList::new([1, 2, 3,]),) }) == 3_usize));
    let v: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 4 , 5 , 6 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 3_usize)
    );
    assert!(
        ((((CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            + (CxxVector::element(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                1_usize
            )
            .read()))
            + (CxxVector::element(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                2_usize
            )
            .read()))
            == 15)
    );
    let l: Value<CxxInitializerList<i32>> = Rc::new(RefCell::new(CxxInitializerList::new([7, 8])));
    assert!(
        (CxxInitializerList::size(
            (l.as_pointer()).bind::<LvalueRef<Const<CxxInitializerList<i32>>>>()
        ) == 2_usize)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
