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
    let mut x1: i32 = 1;
    let mut x2: i16 = 2_i16;
    let mut x3: u32 = 4_u32;
    let v: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_1.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    let mut sum: i32 = 0;
    'loop_: for elem in IterRange::new(
        CxxVector::begin(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end((v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()),
    ) {
        let mut elem: i32 = (elem.iter_deref().read());
        sum += elem;
    }
    assert!((sum == 3));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
