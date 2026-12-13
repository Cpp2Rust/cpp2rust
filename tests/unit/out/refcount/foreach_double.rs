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
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    let mut square: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut e1: i32 = (({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer()
            .read());
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2
                    .clone())
                .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2
                    .clone())
                .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut e2: i32 = (({
                        let __r: Value<
                            <RandomAccessIterator<i32> as Indirection>::IndirectionResult,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Indirection::indirection(
                            __r.as_pointer(),
                            (__begin2.as_pointer()).bind_lvalue_const(),
                        );
                        Rc::try_unwrap(__r).ok().unwrap().into_inner()
                    })
                    .as_pointer()
                    .read());
                    square += (e1 * e2);
                }
            }
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e1: Ptr<i32> = ({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer();
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2
                    .clone())
                .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2
                    .clone())
                .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let e2: Ptr<i32> = ({
                        let __r: Value<
                            <RandomAccessIterator<i32> as Indirection>::IndirectionResult,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Indirection::indirection(
                            __r.as_pointer(),
                            (__begin2.as_pointer()).bind_lvalue_const(),
                        );
                        Rc::try_unwrap(__r).ok().unwrap().into_inner()
                    })
                    .as_pointer();
                    square += ({ (e1.read()) } * { (e2.read()) });
                }
            }
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e1: Ptr<i32> = ({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer();
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2
                    .clone())
                .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2
                    .clone())
                .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let e2: Ptr<i32> = ({
                        let __r: Value<
                            <RandomAccessIterator<i32> as Indirection>::IndirectionResult,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Indirection::indirection(
                            __r.as_pointer(),
                            (__begin2.as_pointer()).bind_lvalue_const(),
                        );
                        Rc::try_unwrap(__r).ok().unwrap().into_inner()
                    })
                    .as_pointer();
                    square += ({ (e1.read()) } * { (e2.read()) });
                }
            }
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e1: Ptr<i32> = ({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer();
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2
                    .clone())
                .write(CxxVector::begin((v.as_pointer()).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2
                    .clone())
                .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let e2: Ptr<i32> = ({
                        let __r: Value<
                            <RandomAccessIterator<i32> as Indirection>::IndirectionResult,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Indirection::indirection(
                            __r.as_pointer(),
                            (__begin2.as_pointer()).bind_lvalue_const(),
                        );
                        Rc::try_unwrap(__r).ok().unwrap().into_inner()
                    })
                    .as_pointer();
                    square += ({ (e1.read()) } * { (e2.read()) });
                }
            }
        }
    }
    object!(m, (CxxVector<CxxVector<i32>>), |m| {
        DefaultConstructible::default_constructor((m.clone()))
    });
    object!(v1, (CxxVector<i32>), |v1| {
        DefaultConstructible::default_constructor((v1.clone()))
    });
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v1.as_pointer()).bind_rvalue(),
    );
    object!(v2, (CxxVector<i32>), |v2| {
        DefaultConstructible::default_constructor((v2.clone()))
    });
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v2.as_pointer()).bind_rvalue(),
    );
    object!(v3, (CxxVector<i32>), |v3| {
        DefaultConstructible::default_constructor((v3.clone()))
    });
    CxxVector::push_back_rvalue(
        (m.as_pointer()).bind_lvalue(),
        (v3.as_pointer()).bind_rvalue(),
    );
    {
        object!(
            __begin1,
            (RandomAccessIterator<CxxVector<i32>>),
            |__begin1| (__begin1.clone()).write(CxxVector::begin((m.as_pointer()).bind_lvalue()))
        );
        object!(__end1, (RandomAccessIterator<CxxVector<i32>>), |__end1| {
            (__end1.clone()).write(CxxVector::end((m.as_pointer()).bind_lvalue()))
        });
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let row: Ptr<CxxVector<i32>> = ({
                let __r: Value<
                    <RandomAccessIterator<CxxVector<i32>> as Indirection>::IndirectionResult,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer();
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2
                    .clone())
                .write(CxxVector::begin(((row).clone()).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2
                    .clone())
                .write(CxxVector::end(((row).clone()).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let col: Ptr<i32> = ({
                        let __r: Value<
                            <RandomAccessIterator<i32> as Indirection>::IndirectionResult,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Indirection::indirection(
                            __r.as_pointer(),
                            (__begin2.as_pointer()).bind_lvalue_const(),
                        );
                        Rc::try_unwrap(__r).ok().unwrap().into_inner()
                    })
                    .as_pointer();
                    square += (col.read());
                }
            }
        }
    }
    assert!((square == 144));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
