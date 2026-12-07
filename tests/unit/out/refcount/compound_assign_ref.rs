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
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(10));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    {
        CxxVector::front((v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>())
            .with_mut(|__v| *__v = *__v + 5)
    };
    assert!(
        ((CxxVector::front(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
        )
        .read())
            == 15)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
