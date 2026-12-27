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
    object!(mut v1, (CxxVector<i32>), |v1| CxxVector::construct(
        (v1),
        ()
    ));
    CxxVector::push_back((&mut v1), (1));
    CxxVector::push_back((&mut v1), (2));
    CxxVector::push_back((&mut v1), (3));
    let mut sum: i32 = 0;
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            sum += (*x.prefix_inc());
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            sum += x;
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                x.with_mut(|__v| *__v = *__v + 10)
            };
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v1).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            sum += (x.read());
        }
    }
    object!(mut v2, (CxxVector<Ptr<i32>>), |v2| CxxVector::construct(
        (v2),
        ()
    ));
    CxxVector::push_back((&mut v2), ((v1).element((0_usize))));
    CxxVector::push_back((&mut v2), ((v1).element((1_usize))));
    CxxVector::push_back((&mut v2), ((v1).element((2_usize))));
    {
        let __begin1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            {
                p.with_mut(|__v| *__v = *__v + 5)
            };
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            sum += (p.read());
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            {
                p.with_mut(|__v| *__v = *__v + 5)
            };
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<i32>>> = Rc::new(RefCell::new((v2).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            sum += (p.read());
        }
    }
    assert!((sum == 168));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
