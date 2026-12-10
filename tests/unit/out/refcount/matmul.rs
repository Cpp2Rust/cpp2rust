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
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                {
                    let mut __tmp_2: Value<Option<Value<Box<[i32]>>>>;
                    match (m.decay().offset((i as usize)), {
                        __tmp_2 = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
                            (0..(p as usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
                        )))));
                        __tmp_2.as_pointer()
                    }) {
                        (__tmp_0, __tmp_1) => __tmp_0.with_mut(|__b0| {
                            (*__b0) =
                                __tmp_1.with_mut(|__v: &mut Option<Value<Box<[i32]>>>| __v.take());
                        }),
                    }
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < p) {
                        'for_body: {
                            ({
                                (*m.decay().offset((i as usize)).upgrade().deref())
                                    .decay()
                                    .offset((j as usize))
                            })
                            .write(e);
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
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
    object!(m3, Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>, |m3| {
        let __tmp_3: Value<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            ({ matalloc_0(__tmp_3.as_pointer(), n1, p2, 0) });
        }
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < n1) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    let mut sum: i32 = 0;
                    'loop_: while (j < p2) {
                        'for_body: {
                            {
                                let mut k: i32 = 0;
                                'loop_: while (k < p1) {
                                    'for_body: {
                                        sum += ((({
                                            (*({
                                                (*m1.upgrade().deref()).decay().offset((i as usize))
                                            })
                                            .upgrade()
                                            .deref())
                                            .decay()
                                            .offset((k as usize))
                                        })
                                        .read())
                                            * (({
                                                (*({
                                                    (*m2.upgrade().deref())
                                                        .decay()
                                                        .offset((k as usize))
                                                })
                                                .upgrade()
                                                .deref())
                                                .decay()
                                                .offset((j as usize))
                                            })
                                            .read()));
                                    }
                                    k.prefix_inc();
                                }
                            }
                            ({
                                (*({ (*m3.borrow()).decay().offset((i as usize)) })
                                    .upgrade()
                                    .deref())
                                .decay()
                                .offset((j as usize))
                            })
                            .write(sum);
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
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
    object!(m1, Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>, |m1| {
        let __tmp_4: Value<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            ({ matalloc_0(__tmp_4.as_pointer(), n, p, 1) });
        }
    });
    object!(m2, Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>, |m2| {
        let __tmp_5: Value<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            ({ matalloc_0(__tmp_5.as_pointer(), p, n, 2) });
        }
    });
    object!(m3, Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>, |m3| {
        let __tmp_6: Value<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        let mut __tmp_7: Value<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>>;
        let mut __tmp_8: Value<Option<Value<Box<[Option<Value<Box<[i32]>>>]>>>>;
        {
            ({
                __tmp_7 = Rc::new(RefCell::new((*m1.borrow_mut()).take()));
                __tmp_8 = Rc::new(RefCell::new((*m2.borrow_mut()).take()));
                matmul_1(
                    __tmp_6.as_pointer(),
                    ParameterObject::bind(__tmp_7.as_pointer()),
                    n,
                    p,
                    ParameterObject::bind(__tmp_8.as_pointer()),
                    p,
                    n,
                )
            });
        }
    });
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
