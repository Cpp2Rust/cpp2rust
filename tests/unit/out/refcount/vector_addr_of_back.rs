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
    let outer: Value<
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
    let inner: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::push_back(
        (outer.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>(),
        ((inner.as_pointer()).reinterpret_cast::<CxxVector<i32, CxxStdAllocator<i32>>>())
            .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
    );
    let mut sink: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> =
        (CxxVector::back((outer.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>()));
    assert!(
        (CxxVector::size(
            ((sink).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 0_usize)
    );
    let mut p: Ptr<
        CxxVector<
            CxxVector<i32, CxxStdAllocator<i32>>,
            CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
        >,
    > = (outer.as_pointer());
    sink = (CxxVector::back(((p).clone()).bind::<LvalueRef<
        CxxVector<
            CxxVector<i32, CxxStdAllocator<i32>>,
            CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
        >,
    >>()));
    assert!(
        (CxxVector::size(
            ((sink).clone()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 0_usize)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
