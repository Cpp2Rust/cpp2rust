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
pub fn bump_1(mut v: Ptr<CxxVector<i32>>, mut x: i32) -> i32 {
    {
        CxxVector::element(((v).clone()).bind_lvalue(), 0_usize).with_mut(|__v| *__v = *__v + x)
    };
    return {
        let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PostfixIncrement::postfix_increment(
            Ptr::clone(&__v.as_pointer()),
            (next_0.with(|v| v.as_pointer())).bind_lvalue(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            Constructor::constructor(
                __this,
                (
                    4_usize,
                    (Rc::new(RefCell::new(1)).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        move_constructed(&__v.as_pointer())
    }));
    let items: Value<CxxVector<u32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<u32, CxxStdAllocator<u32>>, |__this| {
            Constructor::constructor(__this, (3_usize,))
        });
        move_constructed(&__v.as_pointer())
    }));
    {
        let i: Value<u32> = Rc::new(RefCell::new(0_u32));
        'loop_: while (((*i.borrow()) as usize)
            < CxxVector::size((items.as_pointer()).bind_lvalue_const()))
        {
            'for_body: {
                let __rhs = (*i.borrow()).wrapping_mul(2_u32);
                CxxVector::element(
                    (items.as_pointer()).bind_lvalue(),
                    ({ ((*i.borrow()) as usize) }),
                )
                .write(__rhs);
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    {
        match ({ 5_u32 }, {
            CxxVector::element((items.as_pointer()).bind_lvalue(), 1_usize)
        }) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
            }),
        }
    };
    PrefixIncrement::prefix_increment(
        (CxxVector::element((items.as_pointer()).bind_lvalue(), 2_usize)).bind_lvalue(),
    );
    assert!(
        (((CxxVector::element((items.as_pointer()).bind_lvalue(), 0_usize).read()) == 0_u32)
            && ((CxxVector::element((items.as_pointer()).bind_lvalue(), 1_usize).read()) == 7_u32))
            && ((CxxVector::element((items.as_pointer()).bind_lvalue(), 2_usize).read()) == 5_u32)
    );
    CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) as usize),
    )
    .write(3);
    let __rhs = ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) + 4);
    CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) as usize),
    )
    .write(__rhs);
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 3)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 3_usize).read()) == 7)
    );
    let mut p: Ptr<i32> = (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize));
    CxxVector::element((v.as_pointer()).bind_lvalue(), ((p.read()) as usize)).write(9);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 9));
    CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        (({ bump_1((v.as_pointer()), 10) }) as usize),
    )
    .write(2);
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 2));
    assert!(
        (({
            bump_1(
                (v.as_pointer()),
                (CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).read()),
            )
        }) == 1)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 3)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = next_0.with(|_| ());
}
