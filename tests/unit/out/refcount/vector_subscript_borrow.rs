extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static next_0: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn bump_1(mut v: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>, mut x: i32) -> i32 {
    {
        CxxVector::element(
            ((v).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize,
        )
        .with_mut(|__v| *__v = *__v + x)
    };
    return (*next_0.with(Value::clone).borrow_mut()).postfix_inc();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, (4_usize , (Rc::new(RefCell::new(1 )).as_pointer()).bind::<LvalueRef<Const<i32 >>>()) ));
        move_constructed(&__v.as_pointer())
    }));
    let items: Value<CxxVector<u32, CxxStdAllocator<u32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u32 , CxxStdAllocator<u32 > >, |__this| Constructor::constructor(__this, (3_usize ,)));
        move_constructed(&__v.as_pointer())
    }));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < CxxVector::size(
                (items.as_pointer())
                    .bind::<LvalueRef<Const<CxxVector<u32, CxxStdAllocator<u32>>>>>(),
            ))
        {
            'for_body: {
                CxxVector::element(
                    (items.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                    (i as usize),
                )
                .write((i).wrapping_mul(2_u32));
            }
            i.prefix_inc();
        }
    }
    {
        match ({ 5_u32 }, {
            CxxVector::element(
                (items.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                1_usize,
            )
        }) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
            }),
        }
    };
    CxxVector::element(
        (items.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
        2_usize,
    )
    .with_mut(|__v| __v.postfix_inc());
    assert!(
        (((CxxVector::element(
            (items.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
            0_usize
        )
        .read())
            == 0_u32)
            && ((CxxVector::element(
                (items.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                1_usize
            )
            .read())
                == 7_u32))
            && ((CxxVector::element(
                (items.as_pointer()).bind::<LvalueRef<CxxVector<u32, CxxStdAllocator<u32>>>>(),
                2_usize
            )
            .read())
                == 5_u32)
    );
    CxxVector::element(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ((CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize,
        )
        .read()) as usize),
    )
    .write(3);
    let __rhs = ((CxxVector::element(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        1_usize,
    )
    .read())
        + 4);
    CxxVector::element(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ((CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize,
        )
        .read()) as usize),
    )
    .write(__rhs);
    assert!(
        ((CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 3)
            && ((CxxVector::element(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                3_usize
            )
            .read())
                == 7)
    );
    let mut p: Ptr<i32> = (CxxVector::element(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        0_usize,
    ));
    CxxVector::element(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        ((p.read()) as usize),
    )
    .write(9);
    assert!(
        ((CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 9)
    );
    CxxVector::element(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        (({ bump_1((v.as_pointer()), 10) }) as usize),
    )
    .write(2);
    assert!(
        ((CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            0_usize
        )
        .read())
            == 2)
    );
    assert!(
        (({
            bump_1(
                (v.as_pointer()),
                (CxxVector::element(
                    (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                    2_usize,
                )
                .read()),
            )
        }) == 1)
            && ((CxxVector::element(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                0_usize
            )
            .read())
                == 3)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = next_0.with(|_| ());
}
