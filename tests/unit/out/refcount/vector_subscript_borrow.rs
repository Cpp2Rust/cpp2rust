extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static next_0: Value<i32> = {
        let __static = Rc::new(RefCell::new(0));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(next_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn bump_1(mut v: Ptr<CxxVector<i32>>, mut x: i32) -> i32 {
    {
        CxxVector::element(((v).clone()).bind_lvalue(), 0_usize).with_mut(|__v| *__v = *__v + x)
    };
    return (*next_0.with(Value::clone).borrow_mut()).postfix_inc();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_0: Value<i32 >);
        Constructor::constructor(
            (v.clone()),
            (
                4_usize,
                ({
                    temporary!(__tmp_0 = Rc::new(RefCell::new(1)));
                    __tmp_0.as_pointer()
                })
                .bind_lvalue_const(),
            ),
        )
    });
    object!(items, CxxVector<u32>, |items| Constructor::constructor(
        (items.clone()),
        (3_usize,)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < CxxVector::size((items.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                CxxVector::element((items.as_pointer()).bind_lvalue(), (i as usize))
                    .write((i).wrapping_mul(2_u32));
            }
            i.prefix_inc();
        }
    }
    {
        match ({ 5_u32 }, {
            CxxVector::element((items.as_pointer()).bind_lvalue(), 1_usize)
        }) {
            (__tmp_1, __tmp_2) => __tmp_2.with_mut(|__tmp_2| {
                (*__tmp_2) = (*__tmp_2).wrapping_add(__tmp_1);
            }),
        }
    };
    CxxVector::element((items.as_pointer()).bind_lvalue(), 2_usize)
        .with_mut(|__v| __v.postfix_inc());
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
