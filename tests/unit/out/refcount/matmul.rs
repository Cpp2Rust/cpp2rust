extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn matalloc_0(
    __return: Ptr<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>>,
    mut n: i32,
    mut p: i32,
    mut e: i32,
) {
    let mut m: Option<Value<Box<[Option<Value<Box<[i32]>>>]>>> = Some(Rc::new(RefCell::new(
        (0..(n as usize)).map(|_| None).collect::<Box<[_]>>(),
    )));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < n) {
            'for_body: {
                match (
                    m.decay().offset(({ ((*i.borrow()) as usize) })),
                    Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
                        (0..(p as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
                    )))))
                    .as_pointer(),
                ) {
                    (__tmp_0, __tmp_1) => __tmp_0.with_mut(|__b0| {
                        (*__b0) =
                            __tmp_1.with_mut(|__v: &mut Option<Value<Box<[i32]>>>| __v.take());
                    }),
                };
                {
                    let j: Value<i32> = Rc::new(RefCell::new(0));
                    'loop_: while ((*j.borrow()) < p) {
                        'for_body: {
                            ({
                                (*m.decay()
                                    .offset(({ ((*i.borrow()) as usize) }))
                                    .upgrade()
                                    .deref())
                                .decay()
                                .offset(({ ((*j.borrow()) as usize) }))
                            })
                            .write(e);
                        }
                        PrefixIncrement::prefix_increment((j.as_pointer()).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    __return.write(m.take());
    return;
}
pub fn matmul_1(
    __return: Ptr<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>>,
    m1: ParameterObject<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>>,
    mut n1: i32,
    mut p1: i32,
    m2: ParameterObject<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>>,
    mut n2: i32,
    mut p2: i32,
) {
    let m1 = m1.as_pointer();
    let m2 = m2.as_pointer();
    object!(m3, Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>, |m3| ({
        matalloc_0(m3.clone(), n1, p2, 0)
    }));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < n1) {
            'for_body: {
                {
                    let j: Value<i32> = Rc::new(RefCell::new(0));
                    let mut sum: i32 = 0;
                    'loop_: while ((*j.borrow()) < p2) {
                        'for_body: {
                            {
                                let k: Value<i32> = Rc::new(RefCell::new(0));
                                'loop_: while ((*k.borrow()) < p1) {
                                    'for_body: {
                                        sum += ((({
                                            (*({
                                                (*m1.upgrade().deref())
                                                    .decay()
                                                    .offset(({ ((*i.borrow()) as usize) }))
                                            })
                                            .upgrade()
                                            .deref())
                                            .decay()
                                            .offset(({ ((*k.borrow()) as usize) }))
                                        })
                                        .read())
                                            * (({
                                                (*({
                                                    (*m2.upgrade().deref())
                                                        .decay()
                                                        .offset(({ ((*k.borrow()) as usize) }))
                                                })
                                                .upgrade()
                                                .deref())
                                                .decay()
                                                .offset(({ ((*j.borrow()) as usize) }))
                                            })
                                            .read()));
                                    }
                                    PrefixIncrement::prefix_increment(
                                        (k.as_pointer()).bind_lvalue(),
                                    );
                                }
                            }
                            ({
                                (*({
                                    (*m3.borrow())
                                        .decay()
                                        .offset(({ ((*i.borrow()) as usize) }))
                                })
                                .upgrade()
                                .deref())
                                .decay()
                                .offset(({ ((*j.borrow()) as usize) }))
                            })
                            .write(sum);
                        }
                        PrefixIncrement::prefix_increment((j.as_pointer()).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    __return.write((*m3.borrow_mut()).take());
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: i32 = 1;
    let mut p: i32 = 10;
    object!(m1, Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>, |m1| ({
        matalloc_0(m1.clone(), n, p, 1)
    }));
    object!(m2, Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>, |m2| ({
        matalloc_0(m2.clone(), p, n, 2)
    }));
    object!(m3, Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>, |m3| ({
        let _m1: Value<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>> =
            Rc::new(RefCell::new((*m1.borrow_mut()).take()));
        let _m2: Value<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>> =
            Rc::new(RefCell::new((*m2.borrow_mut()).take()));
        matmul_1(
            m3.clone(),
            ParameterObject::bind(_m1.as_pointer()),
            n,
            p,
            ParameterObject::bind(_m2.as_pointer()),
            p,
            n,
        )
    }));
    assert!(
        ((({
            (*({ (*m3.borrow()).decay().offset(0_usize) })
                .upgrade()
                .deref())
            .decay()
            .offset(0_usize)
        })
        .read())
            == 20)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
