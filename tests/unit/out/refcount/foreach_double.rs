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
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_2.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    let mut square: i32 = 0;
    'loop_: for e1 in IterRange::new(
        CxxVector::begin(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end((v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()),
    ) {
        let mut e1: i32 = (e1.iter_deref().read());
        'loop_: for e2 in IterRange::new(
            CxxVector::begin(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
            CxxVector::end(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
        ) {
            let mut e2: i32 = (e2.iter_deref().read());
            square += (e1 * e2);
        }
    }
    'loop_: for e1 in IterRange::new(
        CxxVector::begin(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end((v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()),
    ) {
        let e1: Ptr<i32> = e1.iter_deref();
        'loop_: for e2 in IterRange::new(
            CxxVector::begin(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
            CxxVector::end(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
        ) {
            let e2: Ptr<i32> = e2.iter_deref();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    'loop_: for e1 in IterRange::new(
        CxxVector::begin(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end((v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()),
    ) {
        let e1: Ptr<i32> = e1.iter_deref();
        'loop_: for e2 in IterRange::new(
            CxxVector::begin(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
            CxxVector::end(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
        ) {
            let e2: Ptr<i32> = e2.iter_deref();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    'loop_: for e1 in IterRange::new(
        CxxVector::begin(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ),
        CxxVector::end((v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()),
    ) {
        let e1: Ptr<i32> = e1.iter_deref();
        'loop_: for e2 in IterRange::new(
            CxxVector::begin(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
            CxxVector::end(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
        ) {
            let e2: Ptr<i32> = e2.iter_deref();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    let m: Value<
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
    let v1: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>(),
        ((v1.as_pointer()).reinterpret_cast::<CxxVector<i32, CxxStdAllocator<i32>>>())
            .bind::<RvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
    let v2: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>(),
        ((v2.as_pointer()).reinterpret_cast::<CxxVector<i32, CxxStdAllocator<i32>>>())
            .bind::<RvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
    let v3: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>(),
        ((v3.as_pointer()).reinterpret_cast::<CxxVector<i32, CxxStdAllocator<i32>>>())
            .bind::<RvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
    );
    'loop_: for row in IterRange::new(
        CxxVector::begin((m.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>()),
        CxxVector::end((m.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>()),
    ) {
        let row: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = row.iter_deref();
        'loop_: for col in IterRange::new(
            CxxVector::begin(
                ((row).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
            CxxVector::end(
                ((row).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
        ) {
            let col: Ptr<i32> = col.iter_deref();
            square += (col.read());
        }
    }
    assert!((square == 144));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
