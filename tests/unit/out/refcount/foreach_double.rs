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
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct((v), ()));
    CxxVector::push_back((&mut v), (1));
    CxxVector::push_back((&mut v), (2));
    CxxVector::push_back((&mut v), (3));
    let mut square: i32 = 0;
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut e1: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            {
                let __begin2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
                let __end2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut e2: i32 =
                        ((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                            .as_pointer()
                            .read());
                    square += (e1 * e2);
                }
            }
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e1: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let __begin2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
                let __end2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let e2: Ptr<i32> =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    square += ({ (e1.read()) } * { (e2.read()) });
                }
            }
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e1: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let __begin2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
                let __end2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let e2: Ptr<i32> =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    square += ({ (e1.read()) } * { (e2.read()) });
                }
            }
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e1: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let __begin2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
                let __end2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let e2: Ptr<i32> =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                            .as_pointer();
                    square += ({ (e1.read()) } * { (e2.read()) });
                }
            }
        }
    }
    object!(
        mut m,
        (CxxVector<CxxVector<i32>>),
        |m| CxxVector::construct((m), ())
    );
    object!(v1, (CxxVector<i32>), |v1| CxxVector::construct(
        (v1.clone()),
        ()
    ));
    CxxVector::push_back((&mut m), (v1.as_pointer()).bind_rvalue());
    object!(v2, (CxxVector<i32>), |v2| CxxVector::construct(
        (v2.clone()),
        ()
    ));
    CxxVector::push_back((&mut m), (v2.as_pointer()).bind_rvalue());
    object!(v3, (CxxVector<i32>), |v3| CxxVector::construct(
        (v3.clone()),
        ()
    ));
    CxxVector::push_back((&mut m), (v3.as_pointer()).bind_rvalue());
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<i32>>> =
            Rc::new(RefCell::new((m).begin()));
        let __end1: Value<RandomAccessIterator<CxxVector<i32>>> = Rc::new(RefCell::new((m).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let row: Ptr<CxxVector<i32>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let __begin2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((*row.upgrade().deref()).begin()));
                let __end2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((*row.upgrade().deref()).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let col: Ptr<i32> =
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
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
