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
    CxxVector::resize(
        (v.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>(),
        2_usize,
    );
    CxxVector::resize(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >,
            >>(),
            0_usize,
        ))
        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        2_usize,
    );
    CxxVector::resize(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >,
            >>(),
            1_usize,
        ))
        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        1_usize,
    );
    CxxVector::element(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >,
            >>(),
            0_usize,
        ))
        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        0_usize,
    )
    .write(1);
    CxxVector::element(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >,
            >>(),
            0_usize,
        ))
        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        1_usize,
    )
    .write(5);
    CxxVector::element(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >,
            >>(),
            1_usize,
        ))
        .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        0_usize,
    )
    .write(6);
    'loop_: for v2 in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>()),
        CxxVector::end((v.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>()),
    ) {
        let v2: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = v2.iter_deref();
        'loop_: for i in IterRange::new(
            CxxVector::begin(
                ((v2).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
            CxxVector::end(
                ((v2).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
        ) {
            let i: Ptr<i32> = i.iter_deref();
            i.with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    'loop_: for v2 in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>()),
        CxxVector::end((v.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>()),
    ) {
        let v2: Ptr<CxxVector<i32, CxxStdAllocator<i32>>> = v2.iter_deref();
        'loop_: for i in IterRange::new(
            CxxVector::begin(
                ((v2).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
            CxxVector::end(
                ((v2).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
        ) {
            let mut i: i32 = (i.iter_deref().read());
            printf!(b"%d\n", (i + 3));
        }
    }
    'loop_: for v2 in IterRange::new(
        CxxVector::begin((v.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>()),
        CxxVector::end((v.as_pointer()).bind::<LvalueRef<
            CxxVector<
                CxxVector<i32, CxxStdAllocator<i32>>,
                CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
            >,
        >>()),
    ) {
        let v2: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| CopyConstructible::copy_constructor( __this, (v2 .iter_deref() ).bind::<LvalueRef<Const<CxxVector<i32 , CxxStdAllocator<i32 > >>>>() ));
            move_constructed(&__v.as_pointer())
        }));
        'loop_: for i in IterRange::new(
            CxxVector::begin(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
            CxxVector::end(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            ),
        ) {
            let mut i: i32 = (i.iter_deref().read());
            printf!(b"%d\n", i);
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
