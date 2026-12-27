extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub x: i32,
}
pub fn copy_0(copy_vector: ParameterObject<CxxVector<i32>>) {
    let copy_vector = copy_vector.as_pointer();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Foo {
    #[offset(0)]
    #[byte_size(24)]
    pub a: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub b: CxxVector<i32>,
}
impl Foo {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Foo>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct((field_ptr!(this, a)), ((field_ptr!(_a0, a)).bind_rvalue(),));
        CxxVector::construct((field_ptr!(this, b)), ((field_ptr!(_a0, b)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, a)), ());
        CxxVector::construct((field_ptr!(this, b)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Wrapped {
    #[offset(0)]
    pub v: i32,
}
impl Wrapped {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
}
pub fn exchange_1(x: LvalueRef<CxxVector<i32>>, y: LvalueRef<CxxVector<i32>>) {
    let x = x.as_pointer();
    let y = y.as_pointer();
    Swappable::swap(((x).clone()).bind_lvalue(), ((y).clone()).bind_lvalue());
}
pub fn assign_lists_2() {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            CxxVector::assign_list(
                (v.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_1 = Rc::new(RefCell::new(Box::<[_]>::from([
                                (({ (*v.borrow()).element((1_usize)) }).read()),
                                (({ (*v.borrow()).element((0_usize)) }).read()),
                                7,
                            ])))
                        )
                        .decay()),
                        3
                    )))
                ))
                .bind_parameter_object(),
            );
        }
    };
    assert!(
        ({
            ((((*v.borrow()).size() == 3_usize)
                && ((({ (*v.borrow()).element((0_usize)) }).read()) == 2))
                && ((({ (*v.borrow()).element((1_usize)) }).read()) == 1))
                && ((({ (*v.borrow()).element((2_usize)) }).read()) == 7)
        })
    );
    let assigned: Ptr<CxxVector<i32>> = {
        temporary!(__tmp_3: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_2: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            CxxVector::assign_list(
                (v.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_3 = Rc::new(RefCell::new(Box::<[_]>::from([5, 6,]))))
                            .decay()),
                        2
                    )))
                ))
                .bind_parameter_object(),
            );
            v.as_pointer()
        })
    };
    CxxVector::push_back(((assigned).clone()).bind_lvalue(), (8));
    assert!(
        ({
            ((*v.borrow()).size() == 3_usize)
                && ((({ (*v.borrow()).element((2_usize)) }).read()) == 8)
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ assign_lists_2() });
    object!(mut v1, (CxxVector<i32>), |v1| CxxVector::construct(
        (v1),
        ()
    ));
    assert!(((v1).size() == 0_usize));
    assert!(((v1).empty()));
    CxxVector::push_back((&mut v1), (1));
    assert!((!((v1).empty())));
    CxxVector::pop_back((&mut v1));
    assert!(((v1).empty()));
    let mut s1: usize = (v1).size();
    CxxVector::resize((&mut v1), (100_usize));
    assert!(((v1).size() == 100_usize));
    assert!((((v1).element((99_usize)).read()) == 0));
    (v1).element((0_usize)).write(40);
    (v1).element((99_usize)).write(50);
    assert!((((v1).element((0_usize)).read()) == 40));
    assert!((((v1).element((99_usize)).read()) == 50));
    object!(v2, (CxxVector<i32>), |v2| CxxVector::construct(
        (v2.clone()),
        ()
    ));
    assert!(({ ((*v2.borrow()).size() == 0_usize) }));
    CxxVector::push_back((v2.as_pointer()).bind_lvalue(), (1));
    CxxVector::push_back((v2.as_pointer()).bind_lvalue(), (2));
    CxxVector::push_back((v2.as_pointer()).bind_lvalue(), (3));
    assert!(({ ((*v2.borrow()).size() == 3_usize) }));
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (v2.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_4,
                Constructor::construct(
                    (__tmp_4.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v2.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    assert!(({ ((*v2.borrow()).size() == 2_usize) }));
    assert!(((({ (*v2.borrow()).element((0_usize)) }).read()) == 2));
    assert!(((({ (*v2.borrow()).element((1_usize)) }).read()) == 3));
    {
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v2.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_5,
                Constructor::construct(
                    (__tmp_5.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v2.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (100),
        )
    };
    {
        temporary!(__tmp_6: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_6,
                CxxVector::construct(
                    (__tmp_6.as_pointer()),
                    ((v2.as_pointer()).bind_lvalue_const(),)
                )
            );
            copy_0(ParameterObject::bind(__tmp_6.as_pointer()))
        })
    };
    assert!(({ ((*v2.borrow()).size() == 3_usize) }));
    assert!(((({ (*v2.borrow()).element((0_usize)) }).read()) == 100));
    assert!(((({ (*v2.borrow()).element((1_usize)) }).read()) == 2));
    assert!(((({ (*v2.borrow()).element((2_usize)) }).read()) == 3));
    let mut x: i32 = 7;
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v2.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_7,
                Constructor::construct(
                    (__tmp_7.as_pointer()),
                    ((temporary!(__tmp_8, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_8.as_pointer()),
                            (temporary!(__tmp_9 = Rc::new(RefCell::new((*v2.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (x),
        )
    };
    assert!(({ ((*v2.borrow()).size() == 4_usize) }));
    assert!(((({ (*v2.borrow()).element((0_usize)) }).read()) == 100));
    assert!(((({ (*v2.borrow()).element((1_usize)) }).read()) == 7));
    assert!(((({ (*v2.borrow()).element((2_usize)) }).read()) == 2));
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_fill(
            (v2.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_10,
                Constructor::construct(
                    (__tmp_10.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v2.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (2_usize),
            (9),
        )
    };
    assert!(({ ((*v2.borrow()).size() == 6_usize) }));
    assert!(((({ (*v2.borrow()).element((4_usize)) }).read()) == 9));
    assert!(((({ (*v2.borrow()).element((5_usize)) }).read()) == 9));
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_list(
            (v2.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_11,
                Constructor::construct(
                    (__tmp_11.as_pointer()),
                    ((temporary!(__tmp_12, {
                        let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                        Addition::addition(
                            (__tmp_12.as_pointer()),
                            (temporary!(__tmp_13 = Rc::new(RefCell::new((*v2.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([11, 12, 13])))).decay()),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
    assert!(({ ((*v2.borrow()).size() == 9_usize) }));
    assert!(((({ (*v2.borrow()).element((1_usize)) }).read()) == 7));
    assert!(((({ (*v2.borrow()).element((2_usize)) }).read()) == 11));
    assert!(((({ (*v2.borrow()).element((3_usize)) }).read()) == 12));
    assert!(((({ (*v2.borrow()).element((4_usize)) }).read()) == 13));
    assert!(((({ (*v2.borrow()).element((5_usize)) }).read()) == 2));
    assert!(((({ (*v2.borrow()).element((8_usize)) }).read()) == 9));
    object!(mut src, (CxxVector<i32>), |src| CxxVector::construct(
        (src),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([21, 22,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators(
            (v2.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_14,
                Constructor::construct(
                    (__tmp_14.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v2.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new((src).begin()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new((src).end()))).as_pointer()).bind_parameter_object(),
        )
    };
    assert!(({ ((*v2.borrow()).size() == 11_usize) }));
    assert!(((({ (*v2.borrow()).element((0_usize)) }).read()) == 21));
    assert!(((({ (*v2.borrow()).element((1_usize)) }).read()) == 22));
    assert!(((({ (*v2.borrow()).element((2_usize)) }).read()) == 100));
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (v2.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_15,
                Constructor::construct(
                    (__tmp_15.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v2.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (v2.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_16,
                Constructor::construct(
                    (__tmp_16.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v2.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                {
                    temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::erase(
                        (v2.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_17,
                            Constructor::construct(
                                (__tmp_17.as_pointer()),
                                ((temporary!(__tmp_18, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                                    Addition::addition(
                                        (__tmp_18.as_pointer()),
                                        (temporary!(
                                            __tmp_19 =
                                                Rc::new(RefCell::new((*v2.borrow()).begin()))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object(),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    CxxVector::pop_back((v2.as_pointer()).bind_lvalue());
    CxxVector::pop_back((v2.as_pointer()).bind_lvalue());
    assert!(({ ((*v2.borrow()).size() == 3_usize) }));
    assert!(((({ (*v2.borrow()).element((0_usize)) }).read()) == 100));
    assert!(((({ (*v2.borrow()).element((1_usize)) }).read()) == 2));
    assert!(((({ (*v2.borrow()).element((2_usize)) }).read()) == 3));
    let mut s2: usize = (*v2.borrow()).size();
    object!(mut v3, (CxxVector<i32>), |v3| CxxVector::construct(
        (v3),
        ((100_usize), (1))
    ));
    assert!(((v3).size() == 100_usize));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                assert!((((v3).element((i as usize)).read()) == 1));
            }
            i.prefix_inc();
        }
    }
    object!(mut v4, (CxxVector<Ptr<i32>>), |v4| CxxVector::construct(
        (v4),
        ((100_usize),)
    ));
    assert!(((v4).size() == 100_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (v4).size()) {
            'for_body: {
                assert!((((v4).element((i as usize)).read()).is_null()));
            }
            i.prefix_inc();
        }
    }
    object!(mut v5, (CxxVector<Ptr<i32>>), |v5| CxxVector::construct(
        (v5),
        ((100_usize),)
    ));
    assert!(((v5).size() == 100_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (v5).size()) {
            'for_body: {
                assert!((((v5).element((i as usize)).read()).is_null()));
            }
            i.prefix_inc();
        }
    }
    object!(mut v6, (CxxVector<f64>), |v6| CxxVector::construct(
        (v6),
        ((s2), (2_f64))
    ));
    assert!(((v6).size() == s2));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < s2) {
            'for_body: {
                assert!((((v6).element((i as usize)).read()) == 2_f64));
            }
            i.prefix_inc();
        }
    }
    object!(mut v7, (CxxVector<(Value<Ptr<i32>>, Value<i32>)>), |v7| {
        CxxVector::construct((v7), ((200_usize),))
    });
    assert!(((v7).size() == 200_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < 200_u32) {
            'for_body: {
                assert!(
                    ({
                        ((*(*(v7).element((i as usize)).upgrade().deref()).0.borrow()).is_null())
                            && ((*(*(v7).element((i as usize)).upgrade().deref()).1.borrow()) == 0)
                    })
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: Ptr<f64> = (v6).data();
    assert!(((p1.read()) == 2_f64));
    let mut p2: Ptr<i32> = (v3).data();
    assert!(((p2.read()) == 1));
    assert!((((v3).element((0_usize)).read()) == 1));
    assert!((((v3).element((1_usize)).read()) == 1));
    p2.write((99_f64 as i32));
    assert!(((p2.read()) == 99));
    assert!((((v3).element((0_usize)).read()) == 99));
    assert!((((v3).element((1_usize)).read()) == 1));
    p2.prefix_inc();
    p2.write(98);
    assert!((((v3).element((0_usize)).read()) == 99));
    assert!((((v3).element((1_usize)).read()) == 98));
    assert!(((v3).capacity() == 100_usize));
    assert!(((v3).size() == 100_usize));
    CxxVector::reserve((&mut v3), (200_usize));
    assert!(((v3).capacity() == 200_usize));
    assert!(((v3).size() == 100_usize));
    CxxVector::reserve((&mut v3), (50_usize));
    assert!(((v3).capacity() == 200_usize));
    assert!(((v3).size() == 100_usize));
    CxxVector::reserve((&mut v3), (200_usize));
    assert!(((v3).capacity() == 200_usize));
    assert!(((v3).size() == 100_usize));
    CxxVector::reserve((&mut v3), (201_usize));
    assert!(((v3).capacity() == 201_usize));
    assert!(((v3).size() == 100_usize));
    assert!(((({ (*v2.borrow()).back() }).read()) == 3));
    assert!((((v3).back().read()) == 1));
    assert!((((v4).back().read()).is_null()));
    assert!((((v5).back().read()).is_null()));
    assert!((((v6).back().read()) == 2_f64));
    let ref0: Ptr<f64> = (v6).back();
    ref0.write(5_f64);
    assert!((((v6).back().read()) == 5_f64));
    let mut x0: f64 = ((v6).back().read());
    assert!((x0 == 5_f64));
    x0 = 6_f64;
    assert!((((v6).back().read()) == 5_f64));
    let mut idx: i32 = 0;
    assert!((((v6).at((idx as usize)).read()) == 2_f64));
    assert!((((v6).at(((s2).wrapping_sub(1_usize))).read()) == 5_f64));
    let ref1: Ptr<f64> = (v6).at(((s2).wrapping_sub(1_usize)));
    {
        ref1.with_mut(|__v| *__v = *__v + 1.5_f64)
    };
    assert!((((v6).at(((s2).wrapping_sub(1_usize))).read()) == 6.5_f64));
    let mut x1: f64 = ((v6).at(((s2).wrapping_sub(1_usize))).read());
    assert!((x1 == 6.5_f64));
    x1 -= 1.5_f64;
    assert!((((v6).at(((s2).wrapping_sub(1_usize))).read()) == 6.5_f64));
    assert!(
        (((s1).wrapping_add(s2))
            .wrapping_add(((({ (*v2.borrow()).at((0_usize)) }).read()) as usize))
            == 103_usize)
    );
    let a: Value<S> = Rc::new(RefCell::new(S { x: 1 }));
    let pa: Value<Ptr<S>> = Rc::new(RefCell::new((a.as_pointer())));
    object!(mut v8, (CxxVector<Ptr<Ptr<S>>>), |v8| CxxVector::construct(
        (v8),
        ()
    ));
    CxxVector::push_back((&mut v8), (pa.as_pointer()));
    assert!(((((v8).element((0_usize)).read()).read()).with(|__s| __s.x) == 1));
    let ppa: Value<Ptr<Ptr<S>>> = Rc::new(RefCell::new((pa.as_pointer())));
    object!(mut v9, (CxxVector<Ptr<Ptr<Ptr<S>>>>), |v9| {
        CxxVector::construct((v9), ())
    });
    CxxVector::push_back((&mut v9), (ppa.as_pointer()));
    field!(((((v9).element((0_usize)).read()).read()).read()), x).write(2);
    assert!(({ (*a.borrow()).x } == 2));
    object!(v10, (CxxVector<i32>), |v10| CxxVector::construct(
        (v10.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(v11, (CxxVector<i32>), |v11| CxxVector::construct(
        (v11.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([4,])))).decay()),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    Swappable::swap(
        (v10.as_pointer()).bind_lvalue(),
        (v11.as_pointer()).bind_lvalue(),
    );
    assert!(
        ({
            ((((*v10.borrow()).size() == 1_usize)
                && ((({ (*v10.borrow()).element((0_usize)) }).read()) == 4))
                && ((*v11.borrow()).size() == 3_usize))
                && ((({ (*v11.borrow()).element((2_usize)) }).read()) == 3)
        })
    );
    object!(foo, Foo::constructor_1());
    CxxVector::push_back((field_ptr!(foo.as_pointer(), a)).bind_lvalue(), (5));
    CxxVector::push_back((field_ptr!(foo.as_pointer(), b)).bind_lvalue(), (6));
    CxxVector::push_back((field_ptr!(foo.as_pointer(), b)).bind_lvalue(), (7));
    Swappable::swap(
        (field_ptr!(foo.as_pointer(), a)).bind_lvalue(),
        (field_ptr!(foo.as_pointer(), b)).bind_lvalue(),
    );
    assert!(
        ({
            ((((*foo.borrow()).a).size() == 2_usize)
                && ((({ ((*foo.borrow()).a).element((1_usize)) }).read()) == 7))
                && ((({ ((*foo.borrow()).b).element((0_usize)) }).read()) == 5)
        })
    );
    ({
        exchange_1(
            LvalueRef::bind(field_ptr!(foo.as_pointer(), a)),
            LvalueRef::bind(v10.as_pointer()),
        )
    });
    assert!(
        ({
            ((((*foo.borrow()).a).size() == 1_usize)
                && ((({ ((*foo.borrow()).a).element((0_usize)) }).read()) == 4))
                && ((({ (*v10.borrow()).element((1_usize)) }).read()) == 7)
        })
    );
    object!(mut v12, (CxxVector<i32>), |v12| CxxVector::construct(
        (v12),
        ()
    ));
    let moved: Value<i32> = Rc::new(RefCell::new(5));
    CxxVector::push_back((&mut v12), ({ (*moved.borrow()) }));
    assert!(({ (((v12).element((0_usize)).read()) == 5) && ((*moved.borrow()) == 5) }));
    object!(mut v13, (CxxVector<Ptr<i32>>), |v13| CxxVector::construct(
        (v13),
        ()
    ));
    let moved_ptr: Value<Ptr<i32>> = Rc::new(RefCell::new((moved.as_pointer())));
    CxxVector::push_back((&mut v13), ({ (*moved_ptr.borrow()).clone() }));
    assert!(
        ({
            (((v13).element((0_usize)).read()) == (moved.as_pointer()))
                && ({ (*moved_ptr.borrow()).clone() } == { (moved.as_pointer()) })
        })
    );
    object!(mut v14, (CxxVector<i32>), |v14| CxxVector::construct(
        (v14),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let __rhs = (((v14).at((1_usize)).read()) + ((v14).back().read()));
    (v14).at((0_usize)).write(__rhs);
    {
        (v14).front().with_mut(|__v| *__v = *__v + 1)
    };
    assert!(((((v14).element((0_usize)).read()) == 6) && (((v14).at((2_usize)).read()) == 3)));
    object!(v15, (CxxVector<i32>), |v15| CxxVector::construct(
        (v15.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let front: Ptr<i32> = ({ (*v15.borrow()).front() });
    {
        front.with_mut(|__v| *__v = *__v + 1)
    };
    let mut vp: Ptr<CxxVector<i32>> = (v15.as_pointer());
    let __rhs = (({ (*vp.upgrade().deref()).at((0_usize)) }).read());
    ({ (*vp.upgrade().deref()).back() }).write(__rhs);
    let mut last: Ptr<i32> = ({ (*vp.upgrade().deref()).back() });
    {
        last.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        (((({ (*v15.borrow()).element((0_usize)) }).read()) == 2)
            && ((({ (*v15.borrow()).element((2_usize)) }).read()) == 3))
    );
    object!(v16, (CxxVector<i32>), |v16| CxxVector::construct(
        (v16.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5, 6, 7, 8,])))).decay()),
            8
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(mut after_v16, (CxxVector<i32>), |after_v16| {
        CxxVector::construct(
            (after_v16),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([0])))).decay()),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    let inserted: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v16.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_20,
                Constructor::construct(
                    (__tmp_20.as_pointer()),
                    ((temporary!(__tmp_21, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_21.as_pointer()),
                            (temporary!(__tmp_22 = Rc::new(RefCell::new((*v16.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (7),
        )
    }));
    {
        (Indirection::indirection((inserted.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1)
    };
    let mut nine: i32 = 9;
    let inserted_copy: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new({
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v16.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_23,
                Constructor::construct(
                    (__tmp_23.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v16.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (nine),
        )
    }));
    {
        (Indirection::indirection((inserted_copy.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ((((({ (*v16.borrow()).element((0_usize)) }).read()) == 10)
            && ((({ (*v16.borrow()).element((2_usize)) }).read()) == 8))
            && (((after_v16).element((0_usize)).read()) == 0))
    );
    {
        let ints: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
        object!(longs, (CxxVector<i64>), |longs| CxxVector::construct(
            (longs.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([10_i64, 20_i64,])))).decay()),
                2
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        ));
        let pos: Value<RandomAccessIterator<i64>> = Rc::new(RefCell::new({
            temporary!(__tmp_26: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_25: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_24: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::insert_iterators(
                (longs.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_24,
                    Constructor::construct(
                        (__tmp_24.as_pointer()),
                        ((temporary!(__tmp_25, {
                            let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                            Addition::addition(
                                (__tmp_25.as_pointer()),
                                (temporary!(
                                    __tmp_26 = Rc::new(RefCell::new((*longs.borrow()).begin()))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(ints.decay()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(ints.decay().offset((3) as isize)))).as_pointer())
                    .bind_parameter_object(),
            )
        }));
        assert!(
            ({
                ((((*longs.borrow()).size() == 5_usize)
                    && (((Indirection::indirection((pos.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read())
                        == 1_i64))
                    && ((({ (*longs.borrow()).element((3_usize)) }).read()) == 3_i64))
                    && ((({ (*longs.borrow()).element((4_usize)) }).read()) == 20_i64)
            })
        );
        object!(mut more, (CxxVector<i32>), |more| CxxVector::construct(
            (more),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))).decay()),
                2
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        ));
        {
            temporary!(__tmp_27: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::insert_iterators(
                (longs.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_27,
                    Constructor::construct(
                        (__tmp_27.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new((*longs.borrow()).end())) }).as_pointer())
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new((more).begin()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new((more).end()))).as_pointer()).bind_parameter_object(),
            )
        };
        assert!(
            ({
                ((*longs.borrow()).size() == 7_usize)
                    && ((({ (*longs.borrow()).element((6_usize)) }).read()) == 5_i64)
            })
        );
        object!(doubles, (CxxVector<f64>), |doubles| CxxVector::construct(
            (doubles.clone()),
            ()
        ));
        {
            temporary!(__tmp_28: Value<RandomAccessIterator<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::insert_iterators(
                (doubles.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_28,
                    Constructor::construct(
                        (__tmp_28.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new((*doubles.borrow()).begin())) }).as_pointer())
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(ints.decay()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(ints.decay().offset((2) as isize)))).as_pointer())
                    .bind_parameter_object(),
            )
        };
        assert!(
            ({
                ((*doubles.borrow()).size() == 2_usize)
                    && ((({ (*doubles.borrow()).element((1_usize)) }).read()) == 2_f64)
            })
        );
        object!(wrapped, (CxxVector<Wrapped>), |wrapped| {
            CxxVector::construct((wrapped.clone()), ())
        });
        {
            temporary!(__tmp_29: Value<RandomAccessIterator<Wrapped> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::insert_iterators(
                (wrapped.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_29,
                    Constructor::construct(
                        (__tmp_29.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new((*wrapped.borrow()).begin())) }).as_pointer())
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(ints.decay()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new(ints.decay().offset((3) as isize)))).as_pointer())
                    .bind_parameter_object(),
            )
        };
        assert!(
            ({
                ((*wrapped.borrow()).size() == 3_usize)
                    && (({ (*wrapped.borrow()).element((2_usize)) }).with(|__s| __s.v) == 3)
            })
        );
        object!(same, (CxxVector<i32>), |same| CxxVector::construct(
            (same.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([7,])))).decay()),
                1
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        ));
        {
            temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::insert_iterators(
                (same.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_30,
                    Constructor::construct(
                        (__tmp_30.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new((*same.borrow()).begin())) }).as_pointer())
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new((more).begin()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new((more).end()))).as_pointer()).bind_parameter_object(),
            )
        };
        assert!(
            ({
                (((*same.borrow()).size() == 3_usize)
                    && ((({ (*same.borrow()).element((0_usize)) }).read()) == 4))
                    && ((({ (*same.borrow()).element((2_usize)) }).read()) == 7)
            })
        );
    }
    return 0;
}
impl Constructor<(LvalueRef<i32>,)> for Wrapped {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<i32>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Wrapped::constructor_1(__return.clone(), (args.read()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Wrapped {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
