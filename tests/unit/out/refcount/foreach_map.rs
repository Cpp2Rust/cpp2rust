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
    let m: Value<Map<i32, (Value<i32>, Value<f64>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = std::mem::DropGuard::new(m.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        let mut k: i32 = 100;
        'loop_: while ((*i.borrow()) < 100) {
            'for_body: {
                ({
                    (*m.borrow_mut())
                        .subscript(i.as_pointer(), || 0_f64)
                        .bind_lvalue()
                })
                .as_pointer()
                .write(((k as f64) / 2_f64));
            }
            {
                (*i.borrow_mut()).prefix_inc();
                k.prefix_dec()
            };
        }
    }
    let mut sum: f64 = 0_f64;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<i32>, Value<f64>)>),
            |__begin1| (__begin1.clone()).write(
                m.as_pointer()
                    .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<i32>, Value<f64>)>),
            |__end1| (__end1.clone()).write(
                m.as_pointer()
                    .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let i: Ptr<(Value<i32>, Value<f64>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            sum += (({ (*i.upgrade().deref()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read());
        }
    }
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<i32>, Value<f64>)>),
            |__begin1| (__begin1.clone()).write(
                m.as_pointer()
                    .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<i32>, Value<f64>)>),
            |__end1| (__end1.clone()).write(
                m.as_pointer()
                    .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            object!(
                i,
                ((Value<i32>, Value<f64>)),
                |i| match (
                    (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer(),
                ) {
                    (__tmp_0,) => {
                        {
                            CopyConstructible::copy_constructor(
                                (i.clone()).with(|__p| __p.0.as_pointer()),
                                (*__tmp_0.upgrade().deref())
                                    .0
                                    .as_pointer()
                                    .bind_lvalue_const(),
                            );
                            CopyConstructible::copy_constructor(
                                (i.clone()).with(|__p| __p.1.as_pointer()),
                                (*__tmp_0.upgrade().deref())
                                    .1
                                    .as_pointer()
                                    .bind_lvalue_const(),
                            );
                        }
                    }
                }
            );
            sum += ((({ (*i.borrow()).0.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read()) as f64);
        }
    }
    assert!((sum == 7475_f64));
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<i32>, Value<f64>)>),
            |__begin1| (__begin1.clone()).write(
                m.as_pointer()
                    .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<i32>, Value<f64>)>),
            |__end1| (__end1.clone()).write(
                m.as_pointer()
                    .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            object!(
                i,
                ((Value<i32>, Value<f64>)),
                |i| match (
                    (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer(),
                ) {
                    (__tmp_1,) => {
                        {
                            CopyConstructible::copy_constructor(
                                (i.clone()).with(|__p| __p.0.as_pointer()),
                                (*__tmp_1.upgrade().deref())
                                    .0
                                    .as_pointer()
                                    .bind_lvalue_const(),
                            );
                            CopyConstructible::copy_constructor(
                                (i.clone()).with(|__p| __p.1.as_pointer()),
                                (*__tmp_1.upgrade().deref())
                                    .1
                                    .as_pointer()
                                    .bind_lvalue_const(),
                            );
                        }
                    }
                }
            );
            ({ (*i.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .write((-1_i32 as f64));
            assert!(
                ((({ (*i.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read())
                    == (-1_i32 as f64))
            );
        }
    }
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<i32>, Value<f64>)>),
            |__begin1| (__begin1.clone()).write(
                m.as_pointer()
                    .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<i32>, Value<f64>)>),
            |__end1| (__end1.clone()).write(
                m.as_pointer()
                    .with(|__m: &Map<i32, (Value<i32>, Value<f64>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let i: Ptr<(Value<i32>, Value<f64>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            assert!(
                ((({ (*i.upgrade().deref()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read())
                    != (-1_i32 as f64))
            );
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
