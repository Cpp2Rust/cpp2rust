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
    object!(
        mut v,
        (CxxVector<CxxVector<i32>>),
        |v| CxxVector::construct((v), ())
    );
    CxxVector::resize((&mut v), (2_usize));
    CxxVector::resize(((v).element((0_usize))).bind_lvalue(), (2_usize));
    CxxVector::resize(((v).element((1_usize))).bind_lvalue(), (1_usize));
    ({ (*(v).element((0_usize)).upgrade().deref()).element((0_usize)) }).write(1);
    ({ (*(v).element((0_usize)).upgrade().deref()).element((1_usize)) }).write(5);
    ({ (*(v).element((1_usize)).upgrade().deref()).element((0_usize)) }).write(6);
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<i32>>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<CxxVector<i32>>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let v2: Ptr<CxxVector<i32>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let __begin2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((*v2.upgrade().deref()).begin()));
                let __end2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((*v2.upgrade().deref()).end()));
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
        let __begin1: Value<RandomAccessIterator<CxxVector<i32>>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<CxxVector<i32>>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let v2: Ptr<CxxVector<i32>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                let __begin2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((*v2.upgrade().deref()).begin()));
                let __end2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((*v2.upgrade().deref()).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut i: i32 =
                        ((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                            .as_pointer()
                            .read());
                    printf!(b"%d\n", (i + 3));
                }
            }
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<i32>>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<CxxVector<i32>>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            object!(mut v2, (CxxVector<i32>), |v2| CxxVector::construct(
                (v2),
                (
                    ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer())
                    .bind_lvalue_const(),
                )
            ));
            {
                let __begin2: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new((v2).begin()));
                let __end2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v2).end()));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut i: i32 =
                        ((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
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
