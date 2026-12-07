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
    let x2: Value<i32> = Rc::new(RefCell::new((*x1.borrow())));
    PrefixIncrement::prefix_increment((x2.as_pointer()).bind_lvalue());
    assert!(({ ((*x1.borrow()) == 1) }));
    assert!(({ ((*x2.borrow()) == 2) }));
    let mut x3: f64 = 3_f64;
    let x4: Value<f64> = Rc::new(RefCell::new(x3));
    PrefixIncrement::prefix_increment((x4.as_pointer()).bind_lvalue());
    assert!((x3 == 3_f64));
    assert!(({ ((*x4.borrow()) == 4_f64) }));
    let reference: Ptr<i32> = x1.as_pointer();
    let x5: Value<i32> = Rc::new(RefCell::new((reference.read())));
    PrefixIncrement::prefix_increment((x5.as_pointer()).bind_lvalue());
    assert!(((reference.read()) == 1));
    assert!(({ ((*x5.borrow()) == 2) }));
    let mut pointer: Ptr<i32> = (x1.as_pointer());
    let x6: Value<i32> = Rc::new(RefCell::new((pointer.read())));
    PrefixIncrement::prefix_increment((x6.as_pointer()).bind_lvalue());
    assert!(((pointer.read()) == 1));
    assert!(({ ((*x6.borrow()) == 2) }));
    let mut other_pointer: Ptr<i32> = (pointer).clone();
    assert!(({ (other_pointer).clone() } == { (pointer).clone() }));
    PrefixIncrement::prefix_increment(((other_pointer).clone()).bind_lvalue());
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
    let f2: Value<Foo> = Rc::new(RefCell::new((f1).clone()));
    PrefixIncrement::prefix_increment((field_ptr!(f2.as_pointer(), x)).bind_lvalue());
    PrefixIncrement::prefix_increment((({ (*f2.borrow()).y.clone() }).clone()).bind_lvalue());
    assert!(({ (*f2.borrow()).x } == 2));
    assert!((({ (*f2.borrow()).y.clone() }.read()) == 3));
    assert!((f1.x == 1));
    assert!(((f1.y.read()) == 3));
    PrefixIncrement::prefix_increment(({ (*f2.borrow()).z.clone() }).bind_lvalue());
    assert!((({ (*f2.borrow()).y.clone() }.read()) == 4));
    assert!(({ { (*f2.borrow()).z.clone() } } == { (x1.as_pointer()) }));
    assert!((({ (*f2.borrow()).z.clone() }.read()) == 4));
    assert!(((f1.y.read()) == 4));
    assert!(({ (f1.z).clone() } == { (x1.as_pointer()) }));
    assert!(((f1.z.read()) == 4));
    PrefixIncrement::prefix_increment(
        (array_field_ptr!(f2.as_pointer(), a).offset((0) as isize)).bind_lvalue(),
    );
    PrefixIncrement::prefix_increment(
        (array_field_ptr!(f2.as_pointer(), a).offset((1) as isize)).bind_lvalue(),
    );
    PrefixIncrement::prefix_increment(
        (array_field_ptr!(f2.as_pointer(), a).offset((2) as isize)).bind_lvalue(),
    );
    assert!(((array_elem!(f2.as_pointer(), a, 0).read()) == 1));
    assert!(((array_elem!(f2.as_pointer(), a, 1).read()) == 2));
    assert!(((array_elem!(f2.as_pointer(), a, 2).read()) == 3));
    assert!((f1.a[(0) as usize] == 0));
    assert!((f1.a[(1) as usize] == 1));
    assert!((f1.a[(2) as usize] == 2));
    (*f2.borrow_mut()).bar.w = 20;
    assert!(({ (*f2.borrow()).bar.w } == 20));
    assert!((f1.bar.w == 10));
    let mut N: i32 = 5;
    let v1: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>);
        move_constructed(&__v.as_pointer())
    }));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                CxxVector::push_back(
                    (v1.as_pointer()).bind_lvalue(),
                    (i.as_pointer()).bind_lvalue_const(),
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let v2: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
            CopyConstructible::copy_constructor(__this, (v1.as_pointer()).bind_lvalue_const())
        });
        move_constructed(&__v.as_pointer())
    }));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                assert!(
                    ({
                        ((CxxVector::element(
                            (v2.as_pointer()).bind_lvalue(),
                            ({ ((*i.borrow()) as usize) }),
                        )
                        .read())
                            == (*i.borrow()))
                    })
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                PrefixIncrement::prefix_increment(
                    (CxxVector::element(
                        (v2.as_pointer()).bind_lvalue(),
                        ({ ((*i.borrow()) as usize) }),
                    ))
                    .bind_lvalue(),
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                assert!(
                    ({
                        ((CxxVector::element(
                            (v2.as_pointer()).bind_lvalue(),
                            ({ ((*i.borrow()) as usize) }),
                        )
                        .read())
                            == ((*i.borrow()) + 1))
                    })
                );
                assert!(
                    ({
                        ((CxxVector::element(
                            (v1.as_pointer()).bind_lvalue(),
                            ({ ((*i.borrow()) as usize) }),
                        )
                        .read())
                            == (*i.borrow()))
                    })
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let m1: Value<CxxVector<CxxVector<i32>>> = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector::<CxxVector<i32>, CxxStdAllocator<CxxVector<i32>>>
        );
        move_constructed(&__v.as_pointer())
    }));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                match (Rc::new(RefCell::new({
                    object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
                        Constructor::constructor(__this, (10_usize,))
                    });
                    move_constructed(&__v.as_pointer())
                }))
                .as_pointer(),)
                {
                    (__tmp_0,) => CxxVector::push_back_rvalue(
                        (m1.as_pointer()).bind_lvalue(),
                        ((__tmp_0).clone()).bind_rvalue(),
                    ),
                };
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let m2: Value<CxxVector<CxxVector<i32>>> = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector::<CxxVector<i32>, CxxStdAllocator<CxxVector<i32>>>,
            |__this| {
                CopyConstructible::copy_constructor(__this, (m1.as_pointer()).bind_lvalue_const())
            }
        );
        move_constructed(&__v.as_pointer())
    }));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                assert!(
                    (CxxVector::size(
                        (CxxVector::element(
                            (m1.as_pointer()).bind_lvalue(),
                            ({ ((*i.borrow()) as usize) })
                        ))
                        .bind_lvalue_const()
                    ) == 10_usize)
                );
                assert!(
                    (CxxVector::size(
                        (CxxVector::element(
                            (m2.as_pointer()).bind_lvalue(),
                            ({ ((*i.borrow()) as usize) })
                        ))
                        .bind_lvalue_const()
                    ) == 10_usize)
                );
                {
                    let j: Value<i32> = Rc::new(RefCell::new(0));
                    'loop_: while ((*j.borrow()) < 10) {
                        'for_body: {
                            assert!(
                                ((CxxVector::element(
                                    (CxxVector::element(
                                        (m1.as_pointer()).bind_lvalue(),
                                        ({ ((*i.borrow()) as usize) })
                                    ))
                                    .bind_lvalue(),
                                    ({ ((*j.borrow()) as usize) })
                                )
                                .read())
                                    == 0)
                            );
                            assert!(
                                ((CxxVector::element(
                                    (CxxVector::element(
                                        (m2.as_pointer()).bind_lvalue(),
                                        ({ ((*i.borrow()) as usize) })
                                    ))
                                    .bind_lvalue(),
                                    ({ ((*j.borrow()) as usize) })
                                )
                                .read())
                                    == 0)
                            );
                        }
                        PrefixIncrement::prefix_increment((j.as_pointer()).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                {
                    let j: Value<i32> = Rc::new(RefCell::new(0));
                    'loop_: while ((*j.borrow()) < 10) {
                        'for_body: {
                            PrefixIncrement::prefix_increment(
                                (CxxVector::element(
                                    (CxxVector::element(
                                        (m2.as_pointer()).bind_lvalue(),
                                        ({ ((*i.borrow()) as usize) }),
                                    ))
                                    .bind_lvalue(),
                                    ({ ((*j.borrow()) as usize) }),
                                ))
                                .bind_lvalue(),
                            );
                        }
                        PrefixIncrement::prefix_increment((j.as_pointer()).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                assert!(
                    (CxxVector::size(
                        (CxxVector::element(
                            (m1.as_pointer()).bind_lvalue(),
                            ({ ((*i.borrow()) as usize) })
                        ))
                        .bind_lvalue_const()
                    ) == 10_usize)
                );
                assert!(
                    (CxxVector::size(
                        (CxxVector::element(
                            (m2.as_pointer()).bind_lvalue(),
                            ({ ((*i.borrow()) as usize) })
                        ))
                        .bind_lvalue_const()
                    ) == 10_usize)
                );
                {
                    let j: Value<i32> = Rc::new(RefCell::new(0));
                    'loop_: while ((*j.borrow()) < 10) {
                        'for_body: {
                            assert!(
                                ((CxxVector::element(
                                    (CxxVector::element(
                                        (m1.as_pointer()).bind_lvalue(),
                                        ({ ((*i.borrow()) as usize) })
                                    ))
                                    .bind_lvalue(),
                                    ({ ((*j.borrow()) as usize) })
                                )
                                .read())
                                    == 0)
                            );
                            assert!(
                                ((CxxVector::element(
                                    (CxxVector::element(
                                        (m2.as_pointer()).bind_lvalue(),
                                        ({ ((*i.borrow()) as usize) })
                                    ))
                                    .bind_lvalue(),
                                    ({ ((*j.borrow()) as usize) })
                                )
                                .read())
                                    == 1)
                            );
                        }
                        PrefixIncrement::prefix_increment((j.as_pointer()).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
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
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let map2: Value<Map<i32, (Value<i32>, Value<i32>)>> =
        Rc::new(RefCell::new(copy_constructed(map1.as_pointer())));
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
                PrefixIncrement::prefix_increment(
                    ({ (*map2.borrow_mut()).subscript(i.as_pointer(), || 0_i32) }).bind_lvalue(),
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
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
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let pair1: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new(2)),
    )));
    let pair2: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(copy_constructed(
            (*pair1.borrow()).0.as_pointer(),
        ))),
        Rc::new(RefCell::new(copy_constructed(
            (*pair1.borrow()).1.as_pointer(),
        ))),
    )));
    (*(*pair2.borrow()).0.borrow_mut()) = { ((*(*pair2.borrow()).0.borrow()) * 10) };
    (*(*pair2.borrow()).1.borrow_mut()) = { ((*(*pair2.borrow()).1.borrow()) * 10) };
    assert!(({ ((*(*pair2.borrow()).0.borrow()) == 10) }));
    assert!(({ ((*(*pair2.borrow()).1.borrow()) == 20) }));
    assert!(({ ((*(*pair1.borrow()).0.borrow()) == 1) }));
    assert!(({ ((*(*pair1.borrow()).1.borrow()) == 2) }));
    let pair3: Value<(Value<CxxVector<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>, |__this| {
                Constructor::constructor(__this, (0_usize,))
            });
            move_constructed(&__v.as_pointer())
        })),
        Rc::new(RefCell::new(0)),
    )));
    let pair4: Value<(Value<CxxVector<i32>>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(copy_constructed(
            (*pair3.borrow()).0.as_pointer(),
        ))),
        Rc::new(RefCell::new(copy_constructed(
            (*pair3.borrow()).1.as_pointer(),
        ))),
    )));
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            ({ (*pair4.borrow()).0.as_pointer() }).bind_lvalue(),
            (__tmp_1.as_pointer()).bind_rvalue(),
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
    let b2: Value<Bar> = Rc::new(RefCell::new(Bar { w: 2 }));
    (*b2.borrow_mut()) = b1;
    PrefixIncrement::prefix_increment((field_ptr!(b2.as_pointer(), w)).bind_lvalue());
    assert!((b1.w == 1));
    assert!(({ (*b2.borrow()).w } == 2));
    let v4: Value<CxxVector<i32>> = Rc::new(RefCell::new({
        object!(__v, CxxVector::<i32, CxxStdAllocator<i32>>);
        move_constructed(&__v.as_pointer())
    }));
    CopyAssignable::copy_assign(
        (v4.as_pointer()).bind_lvalue().as_pointer(),
        (v2.as_pointer()).bind_lvalue_const(),
    );
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                assert!(
                    ({
                        ((CxxVector::element(
                            (v4.as_pointer()).bind_lvalue(),
                            ({ ((*i.borrow()) as usize) }),
                        )
                        .read())
                            == ((*i.borrow()) + 1))
                    })
                );
                PrefixIncrement::prefix_increment(
                    (CxxVector::element(
                        (v4.as_pointer()).bind_lvalue(),
                        ({ ((*i.borrow()) as usize) }),
                    ))
                    .bind_lvalue(),
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                assert!(
                    ({
                        ((CxxVector::element(
                            (v4.as_pointer()).bind_lvalue(),
                            ({ ((*i.borrow()) as usize) }),
                        )
                        .read())
                            == ((*i.borrow()) + 2))
                    })
                );
                assert!(
                    ({
                        ((CxxVector::element(
                            (v2.as_pointer()).bind_lvalue(),
                            ({ ((*i.borrow()) as usize) }),
                        )
                        .read())
                            == ((*i.borrow()) + 1))
                    })
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let ra: Value<i32> = Rc::new(RefCell::new(1));
    let rb: Value<i32> = Rc::new(RefCell::new(2));
    let mut r1: Refs = Refs {
        a: ra.as_pointer(),
        b: rb.as_pointer(),
    };
    let r2: Value<Refs> = Rc::new(RefCell::new((r1).clone()));
    { (*r2.borrow()).a.clone() }.write(10);
    PrefixIncrement::prefix_increment((({ (*r2.borrow()).b.clone() }).clone()).bind_lvalue());
    assert!(({ ((*ra.borrow()) == 10) }));
    assert!(({ ((*rb.borrow()) == 3) }));
    assert!(((r1.a.read()) == 10));
    assert!(((r1.b.read()) == 3));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
