extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Bar {
    #[offset(0)]
    pub w: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(40)]
pub struct Foo {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub y: Ptr<i32>,
    #[offset(16)]
    #[byte_size(8)]
    pub z: Ptr<i32>,
    #[offset(24)]
    #[byte_size(12)]
    #[array_len(3)]
    pub a: Box<[i32]>,
    #[offset(36)]
    #[byte_size(4)]
    pub bar: Bar,
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(16)]
pub struct Refs {
    #[offset(0)]
    #[byte_size(8)]
    pub a: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub b: Ptr<i32>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x1: Value<i32> = Rc::new(RefCell::new(1));
    let mut x2: i32 = (*x1.borrow());
    TrivialPrefixIncrement::prefix_increment(&mut x2);
    assert!(({ ((*x1.borrow()) == 1) }));
    assert!((x2 == 2));
    let mut x3: f64 = 3_f64;
    let mut x4: f64 = x3;
    TrivialPrefixIncrement::prefix_increment(&mut x4);
    assert!((x3 == 3_f64));
    assert!((x4 == 4_f64));
    let reference: Ptr<i32> = x1.as_pointer();
    let mut x5: i32 = (reference.read());
    TrivialPrefixIncrement::prefix_increment(&mut x5);
    assert!(((reference.read()) == 1));
    assert!((x5 == 2));
    let mut pointer: Ptr<i32> = (x1.as_pointer());
    let mut x6: i32 = (pointer.read());
    TrivialPrefixIncrement::prefix_increment(&mut x6);
    assert!(((pointer.read()) == 1));
    assert!((x6 == 2));
    let mut other_pointer: Ptr<i32> = (pointer).clone();
    assert!(({ (other_pointer).clone() } == { (pointer).clone() }));
    {
        other_pointer.with_mut(|__v| TrivialPrefixIncrement::prefix_increment(__v))
    };
    assert!(({ (other_pointer.read()) } == { (pointer.read()) }));
    let mut f1: Foo = Foo {
        x: 1,
        y: x1.as_pointer(),
        z: (x1.as_pointer()),
        a: Box::new([0, 1, 2]),
        bar: Bar { w: 10 },
    };
    assert!((f1.x == 1));
    assert!(((f1.y.read()) == 2));
    assert!(({ (f1.z).clone() } == { (x1.as_pointer()) }));
    assert!(((f1.z.read()) == 2));
    let mut f2: Foo = (f1).clone();
    TrivialPrefixIncrement::prefix_increment(&mut f2.x);
    {
        f2.y.with_mut(|__v| TrivialPrefixIncrement::prefix_increment(__v))
    };
    assert!((f2.x == 2));
    assert!(((f2.y.read()) == 3));
    assert!((f1.x == 1));
    assert!(((f1.y.read()) == 3));
    {
        f2.z.with_mut(|__v| TrivialPrefixIncrement::prefix_increment(__v))
    };
    assert!(((f2.y.read()) == 4));
    assert!(({ (f2.z).clone() } == { (x1.as_pointer()) }));
    assert!(((f2.z.read()) == 4));
    assert!(((f1.y.read()) == 4));
    assert!(({ (f1.z).clone() } == { (x1.as_pointer()) }));
    assert!(((f1.z.read()) == 4));
    TrivialPrefixIncrement::prefix_increment(&mut f2.a[(0) as usize]);
    TrivialPrefixIncrement::prefix_increment(&mut f2.a[(1) as usize]);
    TrivialPrefixIncrement::prefix_increment(&mut f2.a[(2) as usize]);
    assert!((f2.a[(0) as usize] == 1));
    assert!((f2.a[(1) as usize] == 2));
    assert!((f2.a[(2) as usize] == 3));
    assert!((f1.a[(0) as usize] == 0));
    assert!((f1.a[(1) as usize] == 1));
    assert!((f1.a[(2) as usize] == 2));
    f2.bar.w = 20;
    assert!((f2.bar.w == 20));
    assert!((f1.bar.w == 10));
    let mut N: i32 = 5;
    object!(v1, CxxVector<i32>, |v1| {
        DefaultConstructible::default_constructor((v1.clone()))
    });
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                CxxVector::push_back(
                    (v1.as_pointer()).bind_lvalue(),
                    (i.as_pointer()).bind_lvalue_const(),
                );
            }
            {
                TrivialPrefixIncrement::prefix_increment(&mut (*i.borrow_mut()))
            };
        }
    }
    object!(
        v2,
        CxxVector<i32>,
        |v2| CopyConstructible::copy_constructor(
            (v2.clone()),
            (v1.as_pointer()).bind_lvalue_const()
        )
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                assert!(
                    ((CxxVector::element((v2.as_pointer()).bind_lvalue(), (i as usize)).read())
                        == i)
                );
            }
            TrivialPrefixIncrement::prefix_increment(&mut i);
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                {
                    CxxVector::element((v2.as_pointer()).bind_lvalue(), (i as usize))
                        .with_mut(|__v| TrivialPrefixIncrement::prefix_increment(__v))
                };
            }
            TrivialPrefixIncrement::prefix_increment(&mut i);
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                assert!(
                    ((CxxVector::element((v2.as_pointer()).bind_lvalue(), (i as usize)).read())
                        == (i + 1))
                );
                assert!(
                    ((CxxVector::element((v1.as_pointer()).bind_lvalue(), (i as usize)).read())
                        == i)
                );
            }
            TrivialPrefixIncrement::prefix_increment(&mut i);
        }
    }
    object!(m1, CxxVector<CxxVector<i32>>, |m1| {
        DefaultConstructible::default_constructor((m1.clone()))
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                {
                    let __tmp_1: Value<CxxVector<i32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    match ({
                        Constructor::constructor((__tmp_1.as_pointer()), (10_usize,));
                        __tmp_1.as_pointer()
                    },)
                    {
                        (__tmp_0,) => CxxVector::push_back_rvalue(
                            (m1.as_pointer()).bind_lvalue(),
                            ((__tmp_0).clone()).bind_rvalue(),
                        ),
                    }
                };
            }
            TrivialPrefixIncrement::prefix_increment(&mut i);
        }
    }
    object!(m2, CxxVector<CxxVector<i32>>, |m2| {
        CopyConstructible::copy_constructor((m2.clone()), (m1.as_pointer()).bind_lvalue_const())
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                assert!(
                    (CxxVector::size(
                        (CxxVector::element((m1.as_pointer()).bind_lvalue(), (i as usize)))
                            .bind_lvalue_const()
                    ) == 10_usize)
                );
                assert!(
                    (CxxVector::size(
                        (CxxVector::element((m2.as_pointer()).bind_lvalue(), (i as usize)))
                            .bind_lvalue_const()
                    ) == 10_usize)
                );
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < 10) {
                        'for_body: {
                            assert!(
                                ((CxxVector::element(
                                    (CxxVector::element(
                                        (m1.as_pointer()).bind_lvalue(),
                                        (i as usize)
                                    ))
                                    .bind_lvalue(),
                                    (j as usize)
                                )
                                .read())
                                    == 0)
                            );
                            assert!(
                                ((CxxVector::element(
                                    (CxxVector::element(
                                        (m2.as_pointer()).bind_lvalue(),
                                        (i as usize)
                                    ))
                                    .bind_lvalue(),
                                    (j as usize)
                                )
                                .read())
                                    == 0)
                            );
                        }
                        TrivialPrefixIncrement::prefix_increment(&mut j);
                    }
                }
            }
            TrivialPrefixIncrement::prefix_increment(&mut i);
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < 10) {
                        'for_body: {
                            {
                                CxxVector::element(
                                    (CxxVector::element(
                                        (m2.as_pointer()).bind_lvalue(),
                                        (i as usize),
                                    ))
                                    .bind_lvalue(),
                                    (j as usize),
                                )
                                .with_mut(|__v| TrivialPostfixIncrement::postfix_increment(__v))
                            };
                        }
                        TrivialPrefixIncrement::prefix_increment(&mut j);
                    }
                }
            }
            TrivialPrefixIncrement::prefix_increment(&mut i);
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                assert!(
                    (CxxVector::size(
                        (CxxVector::element((m1.as_pointer()).bind_lvalue(), (i as usize)))
                            .bind_lvalue_const()
                    ) == 10_usize)
                );
                assert!(
                    (CxxVector::size(
                        (CxxVector::element((m2.as_pointer()).bind_lvalue(), (i as usize)))
                            .bind_lvalue_const()
                    ) == 10_usize)
                );
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < 10) {
                        'for_body: {
                            assert!(
                                ((CxxVector::element(
                                    (CxxVector::element(
                                        (m1.as_pointer()).bind_lvalue(),
                                        (i as usize)
                                    ))
                                    .bind_lvalue(),
                                    (j as usize)
                                )
                                .read())
                                    == 0)
                            );
                            assert!(
                                ((CxxVector::element(
                                    (CxxVector::element(
                                        (m2.as_pointer()).bind_lvalue(),
                                        (i as usize)
                                    ))
                                    .bind_lvalue(),
                                    (j as usize)
                                )
                                .read())
                                    == 1)
                            );
                        }
                        TrivialPrefixIncrement::prefix_increment(&mut j);
                    }
                }
            }
            TrivialPrefixIncrement::prefix_increment(&mut i);
        }
    }
    let map1: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                let __rhs = (*i.borrow());
                ({ (*map1.borrow_mut()).subscript(i.as_pointer(), || 0_i32) }).write(__rhs);
            }
            {
                TrivialPrefixIncrement::prefix_increment(&mut (*i.borrow_mut()))
            };
        }
    }
    object!(map2, Map<i32, (Value<i32>, Value<i32>)> , |map2| CopyConstructible::copy_constructor((map2.clone()), map1 .as_pointer() .bind_lvalue_const()) );
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                assert!(
                    ({
                        ((({ (*map2.borrow_mut()).subscript(i.as_pointer(), || 0_i32) }).read())
                            == (*i.borrow()))
                    })
                );
                {
                    ({ (*map2.borrow_mut()).subscript(i.as_pointer(), || 0_i32) })
                        .with_mut(|__v| TrivialPrefixIncrement::prefix_increment(__v))
                };
            }
            {
                TrivialPrefixIncrement::prefix_increment(&mut (*i.borrow_mut()))
            };
        }
    }
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                assert!(
                    ({
                        ((({ (*map1.borrow_mut()).subscript(i.as_pointer(), || 0_i32) }).read())
                            == (*i.borrow()))
                    })
                );
                assert!(
                    ({
                        ((({ (*map2.borrow_mut()).subscript(i.as_pointer(), || 0_i32) }).read())
                            == ((*i.borrow()) + 1))
                    })
                );
            }
            {
                TrivialPrefixIncrement::prefix_increment(&mut (*i.borrow_mut()))
            };
        }
    }
    let pair1: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(2)),
    )));
    object!(pair2, (Value<i32>, Value<i32>), |pair2| {
        CopyConstructible::copy_constructor(
            (pair2.clone()).with(|__p| __p.0.as_pointer()),
            (*pair1.borrow()).0.as_pointer().bind_lvalue_const(),
        );
        CopyConstructible::copy_constructor(
            (pair2.clone()).with(|__p| __p.1.as_pointer()),
            (*pair1.borrow()).1.as_pointer().bind_lvalue_const(),
        );
    });
    (*(*pair2.borrow()).0.borrow_mut()) = { ((*(*pair2.borrow()).0.borrow()) * 10) };
    (*(*pair2.borrow()).1.borrow_mut()) = { ((*(*pair2.borrow()).1.borrow()) * 10) };
    assert!(({ ((*(*pair2.borrow()).0.borrow()) == 10) }));
    assert!(({ ((*(*pair2.borrow()).1.borrow()) == 20) }));
    assert!(({ ((*(*pair1.borrow()).0.borrow()) == 1) }));
    assert!(({ ((*(*pair1.borrow()).1.borrow()) == 2) }));
    let pair3: Value<(Value<CxxVector<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<CxxVector<i32>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Constructor::constructor((__v.as_pointer()), (0_usize,));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new(0)),
    )));
    object!(pair4, (Value<CxxVector<i32>>, Value<i32>), |pair4| {
        CopyConstructible::copy_constructor(
            (pair4.clone()).with(|__p| __p.0.as_pointer()),
            (*pair3.borrow()).0.as_pointer().bind_lvalue_const(),
        );
        CopyConstructible::copy_constructor(
            (pair4.clone()).with(|__p| __p.1.as_pointer()),
            (*pair3.borrow()).1.as_pointer().bind_lvalue_const(),
        );
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            ({ (*pair4.borrow()).0.as_pointer() }).bind_lvalue(),
            (__tmp_2.as_pointer()).bind_rvalue(),
        )
    });
    (*(*pair4.borrow()).1.borrow_mut()) = 1;
    assert!(
        (CxxVector::size(({ (*pair4.borrow()).0.as_pointer() }).bind_lvalue_const()) == 1_usize)
    );
    assert!(({ ((*(*pair4.borrow()).1.borrow()) == 1) }));
    assert!(
        (CxxVector::size(({ (*pair3.borrow()).0.as_pointer() }).bind_lvalue_const()) == 0_usize)
    );
    assert!(({ ((*(*pair3.borrow()).1.borrow()) == 0) }));
    let mut s1: Vec<i8> = vec![('a' as i8); (3_usize) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect();
    let mut s2: Vec<i8> = (s1).clone();
    s2[0_usize] = ('b' as i8);
    s2[1_usize] = ('b' as i8);
    s2[2_usize] = ('b' as i8);
    assert!(((s2[0_usize] as i32) == (('b' as i8) as i32)));
    assert!(((s2[1_usize] as i32) == (('b' as i8) as i32)));
    assert!(((s2[2_usize] as i32) == (('b' as i8) as i32)));
    assert!(((s1[0_usize] as i32) == (('a' as i8) as i32)));
    assert!(((s1[1_usize] as i32) == (('a' as i8) as i32)));
    assert!(((s1[2_usize] as i32) == (('a' as i8) as i32)));
    let mut b1: Bar = Bar { w: 1 };
    let mut b2: Bar = Bar { w: 2 };
    b2 = b1;
    TrivialPostfixIncrement::postfix_increment(&mut b2.w);
    assert!((b1.w == 1));
    assert!((b2.w == 2));
    object!(v4, CxxVector<i32>, |v4| {
        DefaultConstructible::default_constructor((v4.clone()))
    });
    CopyAssignable::copy_assign(
        (v4.as_pointer()).bind_lvalue().as_pointer(),
        (v2.as_pointer()).bind_lvalue_const(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                assert!(
                    ((CxxVector::element((v4.as_pointer()).bind_lvalue(), (i as usize)).read())
                        == (i + 1))
                );
                {
                    CxxVector::element((v4.as_pointer()).bind_lvalue(), (i as usize))
                        .with_mut(|__v| TrivialPrefixIncrement::prefix_increment(__v))
                };
            }
            TrivialPrefixIncrement::prefix_increment(&mut i);
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                assert!(
                    ((CxxVector::element((v4.as_pointer()).bind_lvalue(), (i as usize)).read())
                        == (i + 2))
                );
                assert!(
                    ((CxxVector::element((v2.as_pointer()).bind_lvalue(), (i as usize)).read())
                        == (i + 1))
                );
            }
            TrivialPrefixIncrement::prefix_increment(&mut i);
        }
    }
    let ra: Value<i32> = Rc::new(RefCell::new(1));
    let rb: Value<i32> = Rc::new(RefCell::new(2));
    let mut r1: Refs = Refs {
        a: ra.as_pointer(),
        b: rb.as_pointer(),
    };
    let mut r2: Refs = (r1).clone();
    r2.a.write(10);
    {
        r2.b.with_mut(|__v| TrivialPrefixIncrement::prefix_increment(__v))
    };
    assert!(({ ((*ra.borrow()) == 10) }));
    assert!(({ ((*rb.borrow()) == 3) }));
    assert!(((r1.a.read()) == 10));
    assert!(((r1.b.read()) == 3));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
