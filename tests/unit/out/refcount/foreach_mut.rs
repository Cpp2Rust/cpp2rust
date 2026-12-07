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
    let v1: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_0.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_1.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_2.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    let mut sum: i32 = 0;
    'loop_: for x in IterRange::new(
        CxxVector::begin(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end((v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()),
    ) {
        let mut x: i32 = (x.iter_deref().read());
        sum += (*x.prefix_inc());
    }
    'loop_: for x in IterRange::new(
        CxxVector::begin(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end((v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()),
    ) {
        let mut x: i32 = (x.iter_deref().read());
        sum += x;
    }
    'loop_: for x in IterRange::new(
        CxxVector::begin(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end((v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()),
    ) {
        let x: Ptr<i32> = x.iter_deref();
        {
            x.with_mut(|__v| *__v = *__v + 10)
        };
    }
    'loop_: for x in IterRange::new(
        CxxVector::begin(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end((v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()),
    ) {
        let x: Ptr<i32> = x.iter_deref();
        sum += (x.read());
    }
    let v2: Value<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>);
        move_constructed(&__v.as_pointer())
    }));
    match (Rc::new(RefCell::new(
        (CxxVector::element(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize,
        )),
    ))
    .as_pointer(),)
    {
        (__tmp_3,) => CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
            ((__tmp_3).clone()).bind::<RvalueRef<Ptr<i32>>>(),
        ),
    };
    match (Rc::new(RefCell::new(
        (CxxVector::element(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize,
        )),
    ))
    .as_pointer(),)
    {
        (__tmp_4,) => CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
            ((__tmp_4).clone()).bind::<RvalueRef<Ptr<i32>>>(),
        ),
    };
    match (Rc::new(RefCell::new(
        (CxxVector::element(
            (v1.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            2_usize,
        )),
    ))
    .as_pointer(),)
    {
        (__tmp_5,) => CxxVector::push_back_rvalue(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
            ((__tmp_5).clone()).bind::<RvalueRef<Ptr<i32>>>(),
        ),
    };
    'loop_: for p in IterRange::new(
        CxxVector::begin(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
        ),
        CxxVector::end(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
        ),
    ) {
        let mut p: Ptr<i32> = (p.iter_deref().read());
        {
            p.with_mut(|__v| *__v = *__v + 5)
        };
    }
    'loop_: for p in IterRange::new(
        CxxVector::begin(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
        ),
        CxxVector::end(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
        ),
    ) {
        let mut p: Ptr<i32> = (p.iter_deref().read());
        sum += (p.read());
    }
    'loop_: for p in IterRange::new(
        CxxVector::begin(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
        ),
        CxxVector::end(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
        ),
    ) {
        let mut p: Ptr<i32> = (p.iter_deref().read());
        {
            p.with_mut(|__v| *__v = *__v + 5)
        };
    }
    'loop_: for p in IterRange::new(
        CxxVector::begin(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
        ),
        CxxVector::end(
            (v2.as_pointer()).bind::<LvalueRef<CxxVector<Ptr<i32>, CxxStdAllocator<Ptr<i32>>>>>(),
        ),
    ) {
        let mut p: Ptr<i32> = (p.iter_deref().read());
        sum += (p.read());
    }
    assert!((sum == 168));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
