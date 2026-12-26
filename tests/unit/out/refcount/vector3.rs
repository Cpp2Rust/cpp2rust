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
    object!(v, (CxxVector<CxxVector<i32>>), |v| Constructor::construct(
        (v.clone()),
        ()
    ));
    CxxVector::resize((v.as_pointer()).bind_lvalue(), (2_usize));
    CxxVector::resize(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue(),
        (2_usize),
    );
    CxxVector::resize(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue(),
        (1_usize),
    );
    (CxxVector::element(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue(),
        (0_usize),
    ))
    .as_pointer()
    .write(1);
    (CxxVector::element(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).as_pointer())
            .bind_lvalue(),
        (1_usize),
    ))
    .as_pointer()
    .write(5);
    (CxxVector::element(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize))).as_pointer())
            .bind_lvalue(),
        (0_usize),
    ))
    .as_pointer()
    .write(6);
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<i32>>> = Rc::new(RefCell::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
        ));
        let __end1: Value<RandomAccessIterator<CxxVector<i32>>> =
            Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let v2: Ptr<CxxVector<i32>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let __begin2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(CxxVector::begin(((v2).clone()).bind_lvalue())));
                let __end2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(CxxVector::end(((v2).clone()).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let i: Ptr<i32> =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    i.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                }
            }
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<i32>>> = Rc::new(RefCell::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
        ));
        let __end1: Value<RandomAccessIterator<CxxVector<i32>>> =
            Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let v2: Ptr<CxxVector<i32>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let __begin2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(CxxVector::begin(((v2).clone()).bind_lvalue())));
                let __end2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(CxxVector::end(((v2).clone()).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut i: i32 =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                            .read());
                    printf!(b"%d\n", (i + 3));
                }
            }
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<i32>>> = Rc::new(RefCell::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
        ));
        let __end1: Value<RandomAccessIterator<CxxVector<i32>>> =
            Rc::new(RefCell::new(CxxVector::end((v.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            object!(v2, (CxxVector<i32>), |v2| Constructor::construct(
                (v2.clone()),
                (
                    ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer())
                    .bind_lvalue_const(),
                )
            ));
            {
                let __begin2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                    CxxVector::begin((v2.as_pointer()).bind_lvalue()),
                ));
                let __end2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                    CxxVector::end((v2.as_pointer()).bind_lvalue()),
                ));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut i: i32 =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                            .read());
                    printf!(b"%d\n", i);
                }
            }
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
