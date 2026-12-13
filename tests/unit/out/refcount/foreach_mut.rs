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
    object!(v1, (CxxVector<i32>), |v1| {
        DefaultConstructible::default_constructor((v1.clone()))
    });
    CxxVector::push_back_rvalue(
        (v1.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v1.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v1.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    let mut sum: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((v1.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v1.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = (({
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
            sum += (*x.prefix_inc());
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((v1.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v1.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = (({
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
            sum += x;
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((v1.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v1.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> = ({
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
                x.with_mut(|__v| *__v = *__v + 10)
            };
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((v1.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v1.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> = ({
                let __r: Value<<RandomAccessIterator<i32> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer();
            sum += (x.read());
        }
    }
    object!(v2, (CxxVector<Ptr<i32>>), |v2| {
        DefaultConstructible::default_constructor((v2.clone()))
    });
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            (CxxVector::element((v1.as_pointer()).bind_lvalue(), 0_usize)),
        )))
        .as_pointer())
        .bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            (CxxVector::element((v1.as_pointer()).bind_lvalue(), 1_usize)),
        )))
        .as_pointer())
        .bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v2.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            (CxxVector::element((v1.as_pointer()).bind_lvalue(), 2_usize)),
        )))
        .as_pointer())
        .bind_rvalue(),
    );
    {
        object!(__begin1, (RandomAccessIterator<Ptr<i32>>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<Ptr<i32>>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v2.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> = (({
                let __r: Value<<RandomAccessIterator<Ptr<i32>> as Indirection>::IndirectionResult> =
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
                p.with_mut(|__v| *__v = *__v + 5)
            };
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<Ptr<i32>>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<Ptr<i32>>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v2.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> = (({
                let __r: Value<<RandomAccessIterator<Ptr<i32>> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer()
            .read());
            sum += (p.read());
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<Ptr<i32>>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<Ptr<i32>>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v2.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> = (({
                let __r: Value<<RandomAccessIterator<Ptr<i32>> as Indirection>::IndirectionResult> =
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
                p.with_mut(|__v| *__v = *__v + 5)
            };
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<Ptr<i32>>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin((v2.as_pointer()).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<Ptr<i32>>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v2.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> = (({
                let __r: Value<<RandomAccessIterator<Ptr<i32>> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer()
            .read());
            sum += (p.read());
        }
    }
    assert!((sum == 168));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
