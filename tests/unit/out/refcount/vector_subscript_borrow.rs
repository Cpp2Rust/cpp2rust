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
        (CxxVector::element(((v).clone()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with_mut(|__v| *__v = *__v + x)
    };
    return (*next_0.with(Value::clone).borrow_mut()).postfix_inc();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v.clone()),
        (
            (4_usize),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const()
        )
    ));
    object!(items, (CxxVector<u32>), |items| Constructor::constructor(
        (items.clone()),
        ((3_usize),)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < CxxVector::size((items.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                (CxxVector::element((items.as_pointer()).bind_lvalue(), (i as usize))
                    .bind_lvalue())
                .as_pointer()
                .write((i).wrapping_mul(2_u32));
            }
            i.prefix_inc();
        }
    }
    {
        match ({ 5_u32 }, {
            (CxxVector::element((items.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
        }) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
            }),
        }
    };
    (CxxVector::element((items.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    assert!(
        (((((CxxVector::element((items.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 0_u32)
            && (((CxxVector::element((items.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 7_u32))
            && (((CxxVector::element((items.as_pointer()).bind_lvalue(), (2_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 5_u32))
    );
    (CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read()) as usize),
    )
    .bind_lvalue())
    .as_pointer()
    .write(3);
    let __rhs = (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_pointer()
        .read())
        + 4);
    (CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read()) as usize),
    )
    .bind_lvalue())
    .as_pointer()
    .write(__rhs);
    assert!(
        ((((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 3)
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 7))
    );
    let mut p: Ptr<i32> = ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))
        .bind_lvalue())
    .as_pointer());
    (CxxVector::element((v.as_pointer()).bind_lvalue(), ((p.read()) as usize)).bind_lvalue())
        .as_pointer()
        .write(9);
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 9)
    );
    (CxxVector::element(
        (v.as_pointer()).bind_lvalue(),
        (({ bump_1((v.as_pointer()), 10) }) as usize),
    )
    .bind_lvalue())
    .as_pointer()
    .write(2);
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 2)
    );
    assert!(
        ((({
            bump_1(
                (v.as_pointer()),
                ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                    .as_pointer()
                    .read()),
            )
        }) == 1)
            && (((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 3))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = next_0.with(|_| ());
}
