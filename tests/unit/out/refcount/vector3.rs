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
    object!(v, CxxVector<CxxVector<i32>>, |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    CxxVector::resize((v.as_pointer()).bind_lvalue(), 2_usize);
    CxxVector::resize(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        2_usize,
    );
    CxxVector::resize(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
        1_usize,
    );
    CxxVector::element(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        0_usize,
    )
    .write(1);
    CxxVector::element(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue(),
        1_usize,
    )
    .write(5);
    CxxVector::element(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
        0_usize,
    )
    .write(6);
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let __v: Value<RandomAccessIterator<CxxVector<i32>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<RandomAccessIterator<CxxVector<i32>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ) {
            let v2: Ptr<CxxVector<i32>> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::begin(((v2).clone()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::end(((v2).clone()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                ) {
                    let i: Ptr<i32> =
                        Indirection::indirection(((__begin2).clone()).bind_lvalue_const())
                            .as_pointer();
                    i.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                }
            }
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let __v: Value<RandomAccessIterator<CxxVector<i32>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<RandomAccessIterator<CxxVector<i32>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ) {
            let v2: Ptr<CxxVector<i32>> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::begin(((v2).clone()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::end(((v2).clone()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                ) {
                    let mut i: i32 =
                        (Indirection::indirection(((__begin2).clone()).bind_lvalue_const())
                            .as_pointer()
                            .read());
                    printf!(b"%d\n", (i + 3));
                }
            }
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let __v: Value<RandomAccessIterator<CxxVector<i32>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<RandomAccessIterator<CxxVector<i32>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ) {
            object!(
                v2,
                CxxVector<i32>,
                |v2| CopyConstructible::copy_constructor(
                    (v2.clone()),
                    (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                        .as_pointer())
                    .bind_lvalue_const()
                )
            );
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::begin((v2.as_pointer()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        (__v.as_pointer()).write(CxxVector::end((v2.as_pointer()).bind_lvalue()));
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                ) {
                    let mut i: i32 =
                        (Indirection::indirection(((__begin2).clone()).bind_lvalue_const())
                            .as_pointer()
                            .read());
                    printf!(b"%d\n", i);
                }
            }
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
