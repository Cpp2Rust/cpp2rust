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
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 10) {
            'for_body: {
                CxxVector::push_back(
                    (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                    (i.as_pointer()).bind::<LvalueRef<Const<i32>>>(),
                );
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    let mut sum: i32 = 0;
    'loop_: for x in IterRange::new(
        CxxVector::begin(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end((v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()),
    ) {
        let mut x: i32 = (x.iter_deref().read());
        sum += x;
    }
    assert!((sum == 45));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
