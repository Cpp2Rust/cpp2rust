extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn add_sizes_0(mut a: usize, mut b: usize) -> usize {
    return (a).wrapping_add(b);
}
pub fn take_ulong_1(mut x: u64) -> u64 {
    return x;
}
pub fn sub_signed_2(mut a: isize, mut b: isize) -> isize {
    return (a - b);
}
pub fn size_t_in_rules_3() {
    let s: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_usize, 2_usize])));
    Swappable::swap(
        ((s.decay().offset(0)).reinterpret_cast::<u64>()).bind_lvalue(),
        ((s.decay().offset(1)).reinterpret_cast::<u64>()).bind_lvalue(),
    );
    let a: Value<usize> = Rc::new(RefCell::new(1_usize));
    let b: Value<usize> = Rc::new(RefCell::new(2_usize));
    Swappable::swap(
        ((a.as_pointer()).reinterpret_cast::<u64>()).bind_lvalue(),
        ((b.as_pointer()).reinterpret_cast::<u64>()).bind_lvalue(),
    );
    assert!(({ ((*s.borrow())[(0) as usize] == 2_usize) && ((*a.borrow()) == 2_usize) }));
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let dst: Value<Box<[usize]>> = Rc::new(RefCell::new(
        (0..3).map(|_| 0_usize).collect::<Box<[usize]>>(),
    ));
    {
        temporary!(__tmp_0: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Ptr< u64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<Ptr<u64>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first = (temporary!(__tmp_0 = Rc::new(RefCell::new(src.decay()))))
                    .bind_parameter_object();
                let __last =
                    (temporary!(__tmp_1 = Rc::new(RefCell::new(src.decay().offset((3) as isize)))))
                        .bind_parameter_object();
                let __out = (temporary!(
                    __tmp_2 = Rc::new(RefCell::new((dst.decay()).reinterpret_cast::<u64>()))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.as_pointer().bind_lvalue_const())
                                .as_pointer(),
                            Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                        );
                        let __arg0 = __arg0.as_pointer();
                        __lhs.write(((__arg0.read()) as u64));
                    };
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor(
                    (__v.as_pointer()),
                    __out.as_pointer().bind_rvalue(),
                );
            };
        }
    };
    assert!(({ ((*dst.borrow())[(2) as usize] == 3_usize) }));
    let ar: Value<Box<[u64]>> = Rc::new(RefCell::new(Box::<[u64]>::from(([1_u64, 2_u64, 3_u64]))));
    object!(ar2, (Box<[u64]>), |ar2| {
        (ar2.clone()).write((0..3).map(|_| ZeroInitialization::zero_init()).collect());
        let __p: Ptr<u64> = (ar2.clone()).decay();
        for __i in 0..3 {
            CopyConstructible::copy_constructor(
                __p.offset(__i),
                (ar.decay()).offset(__i).bind_lvalue_const(),
            );
        }
    });
    {
        for __i in 0..3 {
            assign!(*(ar2.as_pointer()).decay().offset(__i) = *(ar.decay()).offset(__i));
        }
        (ar2.as_pointer()).bind_lvalue()
    };
    object!(ar3, (Box<[u64]>), |ar3| {
        (ar3.clone()).write((0..3).map(|_| ZeroInitialization::zero_init()).collect());
        let __p: Ptr<u64> = (ar3.clone()).decay();
        for __i in 0..3 {
            Constructor::constructor(__p.offset(__i), ((ar2.decay()).offset(__i).bind_rvalue(),));
        }
    });
    {
        for __i in 0..3 {
            assign!(*(ar3.as_pointer()).decay().offset(__i) = RvalueRef(*(ar.decay()).offset(__i)));
        }
        (ar3.as_pointer()).bind_lvalue()
    };
    assert!(
        ((((ar3.as_pointer()).decay().offset(1).bind_lvalue())
            .as_pointer()
            .read())
            == 2_u64)
    );
    let mut mx: usize = ((<u64>::MAX) as usize);
    let mut mn: usize = ((<u64>::MIN) as usize);
    assert!((mx > mn));
    let m: Value<Map<u64, (Value<u64>, Value<u64>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = std::mem::DropGuard::new(m.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        temporary!(__tmp_4: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(__tmp_4 = Rc::new(RefCell::new(1_u64))),) {
            (__tmp_3,) => {
                ({
                    (*m.borrow_mut())
                        .subscript_move((__tmp_3), || 0_u64)
                        .bind_lvalue()
                })
            }
        })
        .as_pointer()
        .write(2_u64)
    };
    let key: Value<usize> = Rc::new(RefCell::new(3_usize));
    (match ((key.as_pointer()).reinterpret_cast::<u64>(),) {
        (__tmp_5,) => {
            ({
                (*m.borrow_mut())
                    .subscript_move((__tmp_5), || 0_u64)
                    .bind_lvalue()
            })
        }
    })
    .as_pointer()
    .write(4_u64);
    {
        temporary!(__tmp_6: Value<BidirectionalIterator<(Value<u64>, Value<u64>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<BidirectionalIterator<(Value<u64>, Value<u64>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(
                    __tmp_6,
                    match ((Rc::new(RefCell::new(1_u64))).as_pointer(),) {
                        (__tmp_7,) => {
                            (__tmp_6.as_pointer()).write((m.as_pointer()).with(
                                |__m: &Map<u64, (Value<u64>, Value<u64>)>| {
                                    __m.find(&((__tmp_7).clone()))
                                },
                            ))
                        }
                    }
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_8,
                    (__tmp_8.as_pointer()).write(
                        (m.as_pointer()).with(|__m: &Map<u64, (Value<u64>, Value<u64>)>| __m.end())
                    )
                ))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_9: Value<BidirectionalIterator<(Value<u64>, Value<u64>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((*Indirection::indirection(
                (temporary!(
                    __tmp_9,
                    (__tmp_9.as_pointer()).write(
                        (m.as_pointer())
                            .with(|__m: &Map<u64, (Value<u64>, Value<u64>)>| __m.begin())
                    )
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .0
            .as_pointer()
            .bind_lvalue_const())
            .as_pointer()
            .read())
                == 1_u64)
        )
    };
    let m2: Value<Map<u64, (Value<u64>, Value<u64>)>> = Rc::new(RefCell::new(
        (m.as_pointer())
            .with_mut(|__m: &mut Map<u64, (Value<u64>, Value<u64>)>| std::mem::take(__m)),
    ));
    let _dtor_m2 = std::mem::DropGuard::new(m2.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    assert!(({ ((*m2.borrow()).len() == 2_usize) }));
    let p: Value<(Value<u64>, Value<u64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1 as u64))),
        Rc::new(RefCell::new((2 as u64))),
    )));
    assert!(
        ((({ (*p.borrow()).get_value::<0>().as_pointer().bind_lvalue() })
            .as_pointer()
            .read())
            == 1_u64)
    );
    object!(p2, ((Value<u64>, Value<u64>)), |p2| {
        temporary!(__tmp_11: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_11 = Rc::new(RefCell::new((
                Rc::new(RefCell::new((3))),
                Rc::new(RefCell::new((4)))
            )))
        ),)
        {
            (__tmp_10,) => {
                {
                    let (__return, (__arg0,)) = (
                        (p2.clone()).with(|__p| __p.0.as_pointer()),
                        ((*__tmp_10.upgrade().deref()).0.as_pointer().bind_rvalue(),),
                    );
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) as u64));
                };
                {
                    let (__return, (__arg0,)) = (
                        (p2.clone()).with(|__p| __p.1.as_pointer()),
                        ((*__tmp_10.upgrade().deref()).1.as_pointer().bind_rvalue(),),
                    );
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) as u64));
                };
            }
        }
    });
    let pi: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((5))),
        Rc::new(RefCell::new((6))),
    )));
    object!(p3, ((Value<u64>, Value<u64>)), |p3| {
        {
            let (__return, (__arg0,)) = (
                (p3.clone()).with(|__p| __p.0.as_pointer()),
                ((*pi.borrow()).0.as_pointer().bind_lvalue_const(),),
            );
            let __arg0 = __arg0.as_pointer();
            __return.write(((__arg0.read()) as u64));
        };
        {
            let (__return, (__arg0,)) = (
                (p3.clone()).with(|__p| __p.1.as_pointer()),
                ((*pi.borrow()).1.as_pointer().bind_lvalue_const(),),
            );
            let __arg0 = __arg0.as_pointer();
            __return.write(((__arg0.read()) as u64));
        };
    });
    ({
        {
            let (__first, __second) =
                (p.as_pointer()).with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
            {
                let (__lhs, __arg0) = (__first, (*pi.borrow()).0.as_pointer().bind_lvalue_const());
                let __arg0 = __arg0.as_pointer();
                __lhs.write(((__arg0.read()) as u64));
            };
            {
                let (__lhs, __arg0) = (__second, (*pi.borrow()).1.as_pointer().bind_lvalue_const());
                let __arg0 = __arg0.as_pointer();
                __lhs.write(((__arg0.read()) as u64));
            };
            (p.as_pointer()).bind_lvalue()
        }
    });
    {
        temporary!(__tmp_13: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_13 = Rc::new(RefCell::new((
                Rc::new(RefCell::new((7))),
                Rc::new(RefCell::new((8)))
            )))
        ),)
        {
            (__tmp_12,) => {
                ({
                    {
                        let (__first, __second) =
                            (p.as_pointer()).with(|__p| (__p.0.as_pointer(), __p.1.as_pointer()));
                        {
                            let (__lhs, __arg0) = (
                                __first,
                                (*__tmp_12.upgrade().deref()).0.as_pointer().bind_rvalue(),
                            );
                            let __arg0 = __arg0.as_pointer();
                            __lhs.write(((__arg0.read()) as u64));
                        };
                        {
                            let (__lhs, __arg0) = (
                                __second,
                                (*__tmp_12.upgrade().deref()).1.as_pointer().bind_rvalue(),
                            );
                            let __arg0 = __arg0.as_pointer();
                            __lhs.write(((__arg0.read()) as u64));
                        };
                        (p.as_pointer()).bind_lvalue()
                    }
                })
            }
        }
    };
    assert!(
        ((((({ (*p.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 7_u64)
            && ((({ (*p2.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 4_u64))
            && ((({ (*p3.borrow()).0.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                == 5_u64))
    );
    let ua: Value<Option<Value<Box<[u64]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..(3_usize)).map(|_| 0_u64).collect::<Box<[_]>>(),
    )))));
    let _dtor_ua = std::mem::DropGuard::new(ua.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ (*ua.borrow()).decay().offset((1_usize)).bind_lvalue() })
        .as_pointer()
        .write(4_u64);
    assert!(
        ((({ (*ua.borrow()).decay().offset((1_usize)).bind_lvalue() })
            .as_pointer()
            .read())
            == 4_u64)
    );
    let u: Value<Option<Value<u64>>> = Rc::new(RefCell::new(None));
    let _dtor_u = std::mem::DropGuard::new(u.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    (u.as_pointer()).write((Ptr::alloc((3_usize as u64))).to_owned_opt());
    let mut up: Ptr<usize> = ({ (*u.borrow()).as_pointer() }).reinterpret_cast::<usize>();
    assert!(
        (((up.read()) == 3_usize)
            && ((({ (*u.borrow()).as_pointer().bind_lvalue() })
                .as_pointer()
                .read())
                == 3_u64))
    );
    object!(v, (CxxVector<u64>), |v| Constructor::constructor(
        (v.clone()),
        ((3_usize),)
    ));
    CxxVector::resize((v.as_pointer()).bind_lvalue(), (5_usize));
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<u64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::erase(
                (v.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_14,
                    Constructor::constructor(
                        (__tmp_14.as_pointer()),
                        ((temporary!(
                            __tmp_15,
                            (__tmp_15.as_pointer())
                                .write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            ));
        }
    };
    object!(v2, (CxxVector<u64>), |v2| {
        temporary!(__tmp_16: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            DefaultConstructible::default_constructor((v2.clone()));
            let __pos: Value<RandomAccessIterator<u64>> =
                Rc::new(RefCell::new(CxxVector::end((v2.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (v2.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_16 = Rc::new(RefCell::new(src.decay())))).bind_parameter_object(),
                (temporary!(__tmp_17 = Rc::new(RefCell::new(src.decay().offset((3) as isize)))))
                    .bind_parameter_object(),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    let __arg0 = __arg0.as_pointer();
                    __return.write(((__arg0.read()) as u64));
                },
            );
        }
    });
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize)
            && (((CxxVector::element((v2.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .read())
                == 2_u64))
    );
    let k: Value<usize> = Rc::new(RefCell::new(9_usize));
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(((*k.borrow()) as u64)))).as_pointer()).bind_lvalue_const(),
    );
    ({
        {
            let __init: Value<u64> = Rc::new(RefCell::new(((*k.borrow()) as u64)));
            object!(@guard __init);
            CxxVector::emplace_back(
                (v.as_pointer()).bind_lvalue(),
                (RvalueRef::<u64>::bind(__init.as_pointer()),),
            )
            .bind_lvalue()
        }
    });
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_20 = Rc::new(RefCell::new(((*k.borrow()) as u64))));
            {
                let __it = (temporary!(
                    __tmp_18,
                    (__tmp_18.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_19,
                    (__tmp_19.as_pointer()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer(),
                            (__tmp_20.as_pointer()).clone().bind_lvalue_const(),
                        );
                        let __arg0 = __arg0.as_pointer();
                        __lhs.write((__arg0.read()));
                    };
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
            }
        })
    };
    Swappable::swap(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer())
        .bind_lvalue(),
        ((k.as_pointer()).reinterpret_cast::<u64>()).bind_lvalue(),
    );
    let mut big: usize = {
        temporary!(__tmp_22: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_22 = Rc::new(RefCell::new(((*k.borrow()) as u64))));
            ((match (
                (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                    .as_pointer(),
            ) {
                (__tmp_21,) => {
                    if LessThanComparable::is_less(
                        ((__tmp_21).clone()).clone().bind_lvalue_const(),
                        (__tmp_22.as_pointer()).clone().bind_lvalue_const(),
                    ) {
                        (__tmp_22.as_pointer()).bind_lvalue_const()
                    } else {
                        ((__tmp_21).clone()).bind_lvalue_const()
                    }
                }
            })
            .as_pointer()
            .read())
        }) as usize)
    };
    let elem: Ptr<usize> = ((CxxVector::element((v.as_pointer()).bind_lvalue(), (2_usize))
        .bind_lvalue())
    .as_pointer())
    .reinterpret_cast::<usize>();
    elem.write({ (*k.borrow()) });
    let __rhs = (((CxxVector::back((v.as_pointer()).bind_lvalue()).bind_lvalue())
        .as_pointer()
        .read()) as usize);
    (*k.borrow_mut()) = __rhs;
    {
        let mut __tmp_23 = {
            (
                Rc::new(RefCell::new(({ ((*k.borrow()) as u64) }))),
                Rc::new(RefCell::new(({ ((*k.borrow()) as u64) }))),
            )
        };
        let (__it, __inserted) = Map::emplace(
            (m2.as_pointer()).bind_lvalue().as_pointer(),
            &__tmp_23.0.as_pointer(),
            || __tmp_23,
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    {
        temporary!(__tmp_25: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<BidirectionalIterator<(Value<u64>, Value<u64>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((((*Indirection::indirection(
                (temporary!(
                    __tmp_24,
                    ({
                        temporary!(__tmp_25 = Rc::new(RefCell::new(((*k.borrow()) as u64))));
                        (__tmp_24.as_pointer()).write((m2.as_pointer()).with(
                            |__m: &Map<u64, (Value<u64>, Value<u64>)>| {
                                __m.find(&(__tmp_25.as_pointer()))
                            },
                        ))
                    })
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .1
            .as_pointer()
            .bind_lvalue_const())
            .as_pointer()
            .read()) as usize)
                == (*k.borrow()))
        )
    };
    ({
        (*m2.borrow_mut())
            .subscript(
                ((Rc::new(RefCell::new(((*k.borrow()) as u64)))).as_pointer()),
                || 0_u64,
            )
            .bind_lvalue()
    })
    .as_pointer()
    .write((big as u64));
    let mv: Ptr<usize> = (({
        (*m2.borrow_mut())
            .subscript(
                ((Rc::new(RefCell::new(((*k.borrow()) as u64)))).as_pointer()),
                || 0_u64,
            )
            .bind_lvalue()
    })
    .as_pointer())
    .reinterpret_cast::<usize>();
    mv.write(1_usize);
    let __rhs = ((*k.borrow()) as u64);
    (*ar3.borrow_mut())[0_usize] = __rhs;
    let __rhs = ({ (*ar3.borrow())[1_usize] } as usize);
    (*k.borrow_mut()) = __rhs;
    let pk: Value<(Value<u64>, Value<u64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(({ ((*k.borrow()) as u64) }))),
        Rc::new(RefCell::new(({ ((*k.borrow()) as u64) }))),
    )));
    ({ (*pk.borrow()).0.as_pointer().bind_lvalue_const() })
        .as_pointer()
        .write(((*k.borrow()) as u64));
    ({ (*u.borrow()).as_pointer().bind_lvalue() })
        .as_pointer()
        .write({ ((*k.borrow()) as u64) });
    ({ (*ua.borrow()).decay().offset((0_usize)).bind_lvalue() })
        .as_pointer()
        .write({ ((*k.borrow()) as u64) });
    object!(v3, (CxxVector<u64>), |v3| Constructor::constructor(
        (v3.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                ((*k.borrow()) as u64),
                ((*k.borrow()) as u64),
            ]))))
            .decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_27: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<u64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert(
                (v3.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_26,
                    Constructor::constructor(
                        (__tmp_26.as_pointer()),
                        ((temporary!(
                            __tmp_27,
                            (__tmp_27.as_pointer())
                                .write(CxxVector::begin((v3.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(((*k.borrow()) as u64)))).as_pointer()).bind_lvalue_const(),
            ));
        }
    };
    CxxVector::resize_value(
        (v3.as_pointer()).bind_lvalue(),
        (5_usize),
        ((Rc::new(RefCell::new(((*k.borrow()) as u64)))).as_pointer()).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_29: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(
                    __tmp_28,
                    ({
                        temporary!(__tmp_31 = Rc::new(RefCell::new(((*k.borrow()) as u64))));
                        {
                            let __it = (temporary!(
                                __tmp_29,
                                (__tmp_29.as_pointer())
                                    .write(CxxVector::begin((v3.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_30,
                                (__tmp_30.as_pointer())
                                    .write(CxxVector::end((v3.as_pointer()).bind_lvalue()))
                            ))
                            .bind_parameter_object();
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                    .as_pointer()
                                    .bind_lvalue_const(),
                                (__tmp_31.as_pointer()).clone().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            MoveConstructible::move_constructor(
                                (__tmp_28.as_pointer()),
                                __it.as_pointer().bind_rvalue(),
                            );
                        }
                    })
                ))
                .bind_lvalue_const(),
                (temporary!(
                    __tmp_32,
                    (__tmp_32.as_pointer()).write(CxxVector::end((v3.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const()
            ))
        )
    };
    assert!(
        ({
            ((CxxVector::size((v3.as_pointer()).bind_lvalue_const()) == 5_usize)
                && (big >= (*k.borrow())))
                && (((({ (*pk.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read()) as usize)
                    == (*k.borrow()))
        })
    );
    object!(ci, (RandomAccessIterator<u64>), |ci| {
        temporary!(__tmp_33: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::constructor(
            (ci.clone()),
            ((temporary!(
                __tmp_33,
                (__tmp_33.as_pointer()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
            ))
            .bind_lvalue_const(),),
        )
    });
    assert!(
        (((Indirection::indirection((ci.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == 9_u64)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: usize = (::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize);
    assert!((n == (::std::mem::size_of::<i32>() as usize).wrapping_add(4_usize)));
    let ul: Value<u64> = Rc::new(RefCell::new(10_u64));
    let mut sz: usize = 20_usize;
    let mut mixed: usize = ((sz as u64).wrapping_add((*ul.borrow())) as usize);
    assert!((mixed == 30_usize));
    assert!(({ (sz > ((*ul.borrow()) as usize)) }));
    assert!(({ (((*ul.borrow()) as usize) < sz) }));
    assert!(({ !(sz == ((*ul.borrow()) as usize)) }));
    let mut chain: usize = ((((sz as u64).wrapping_add((*ul.borrow()))).wrapping_add(5_u64))
        .wrapping_add((::std::mem::size_of::<i64>() as u64)) as usize);
    assert!(
        (chain == (((20 + 10) + 5) as usize).wrapping_add((::std::mem::size_of::<i64>() as usize)))
    );
    let mut acc: usize = 100_usize;
    acc = { ((acc as u64).wrapping_add((::std::mem::size_of::<f64>() as u64))) as usize };
    acc = { (acc).wrapping_mul(2_usize) };
    acc = { ((acc as u64).wrapping_sub((*ul.borrow()))) as usize };
    assert!(
        (acc == ((((100_usize).wrapping_add((::std::mem::size_of::<f64>() as usize))) as usize)
            .wrapping_mul(2_usize) as usize)
            .wrapping_sub(10_usize))
    );
    sz = (sz).wrapping_add(1_usize);
    assert!((sz == 21_usize));
    let mut fr: usize = ({
        add_sizes_0(
            ((::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)) as usize),
            { ((*ul.borrow()) as usize) },
        )
    });
    assert!(
        (fr == ((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize) as usize)
            .wrapping_add(10_usize))
    );
    let mut fr2: u64 = ({ take_ulong_1((sz as u64)) });
    assert!((fr2 == 21_u64));
    let mut lo: usize = (({
        temporary!(__tmp_35: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_36 = Rc::new(RefCell::new((sz as u64))));
            ((match (temporary!(
                __tmp_35 = Rc::new(RefCell::new(
                    (::std::mem::size_of::<i64>() as u64).wrapping_add((*ul.borrow()))
                ))
            ),)
            {
                (__tmp_34,) => {
                    if LessThanComparable::is_less(
                        ((__tmp_34).clone()).clone().bind_lvalue_const(),
                        (__tmp_36.as_pointer()).clone().bind_lvalue_const(),
                    ) {
                        ((__tmp_34).clone()).bind_lvalue_const()
                    } else {
                        (__tmp_36.as_pointer()).bind_lvalue_const()
                    }
                }
            })
            .as_pointer()
            .read())
        }
    }) as usize);
    let mut hi: usize = (({
        temporary!(__tmp_38: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((match (temporary!(
            __tmp_38 = Rc::new(RefCell::new(
                (::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64))
            ))
        ),)
        {
            (__tmp_37,) => {
                if LessThanComparable::is_less(
                    ((__tmp_37).clone()).clone().bind_lvalue_const(),
                    (ul.as_pointer()).clone().bind_lvalue_const(),
                ) {
                    (ul.as_pointer()).bind_lvalue_const()
                } else {
                    ((__tmp_37).clone()).bind_lvalue_const()
                }
            }
        })
        .as_pointer()
        .read())
    }) as usize);
    assert!((lo == (::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize)));
    assert!((hi == (::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize)));
    let mut bound: usize = (({
        temporary!(__tmp_40: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_41 = Rc::new(RefCell::new((sz as u64))));
            ((match (temporary!(
                __tmp_40 = Rc::new(RefCell::new((4_usize as u64)))
            ),)
            {
                (__tmp_39,) => {
                    if LessThanComparable::is_less(
                        ((__tmp_39).clone()).clone().bind_lvalue_const(),
                        (__tmp_41.as_pointer()).clone().bind_lvalue_const(),
                    ) {
                        ((__tmp_39).clone()).bind_lvalue_const()
                    } else {
                        (__tmp_41.as_pointer()).bind_lvalue_const()
                    }
                }
            })
            .as_pointer()
            .read())
        }
    }) as usize);
    assert!((bound == 4_usize));
    let mut data: [i32; 8] = [0_i32; 8];
    let mut count: usize = (::std::mem::size_of::<[i32; 8]>() as usize)
        .wrapping_div((::std::mem::size_of::<i32>() as usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < count) {
            'for_body: {
                data[(i) as usize] = (((i).wrapping_mul(2_usize)) as i32);
            }
            i.postfix_inc();
        }
    }
    let mut total: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < count) {
            'for_body: {
                total = { (total).wrapping_add((data[(i) as usize] as usize)) };
            }
            i.postfix_inc();
        }
    }
    assert!((total == 56_usize));
    let mut cond: usize = (if (sz > ((*ul.borrow()) as usize)) {
        (sz as u64).wrapping_add((::std::mem::size_of::<i32>() as u64))
    } else {
        (*ul.borrow())
    } as usize);
    assert!((cond == (21_usize).wrapping_add((::std::mem::size_of::<i32>() as usize))));
    let mut arr: [usize; 4] = [0_usize, 1_usize, 2_usize, 3_usize];
    let mut idx: usize = (if (::std::mem::size_of::<i32>() > 2_usize) {
        2
    } else {
        0
    } as usize);
    assert!((arr[(idx) as usize] == 2_usize));
    let mut s1: isize = 5_isize;
    let mut s2: isize = 12_isize;
    let mut sd: isize = ({ sub_signed_2(s1, s2) });
    assert!((sd == (-7_i32 as isize)));
    assert!((sd < 0_isize));
    let mut l: i64 = 3_i64;
    let mut sm: isize = (((s2 as i64) + l) as isize);
    assert!((sm == 15_isize));
    assert!((sm > (l as isize)));
    let mut smin: isize = {
        temporary!(__tmp_42: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_42 = Rc::new(RefCell::new((sm as i64))));
            temporary!(__tmp_43 = Rc::new(RefCell::new((sd as i64))));
            ((if LessThanComparable::is_less(
                (__tmp_42.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_43.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_42.as_pointer()).bind_lvalue_const()
            } else {
                (__tmp_43.as_pointer()).bind_lvalue_const()
            })
            .as_pointer()
            .read())
        }) as isize)
    };
    let mut smax: isize = {
        temporary!(__tmp_44: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_44 = Rc::new(RefCell::new((sd as i64))));
            temporary!(__tmp_45 = Rc::new(RefCell::new((sm as i64))));
            ((if LessThanComparable::is_less(
                (__tmp_44.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_45.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_45.as_pointer()).bind_lvalue_const()
            } else {
                (__tmp_44.as_pointer()).bind_lvalue_const()
            })
            .as_pointer()
            .read())
        }) as isize)
    };
    assert!((smin == (-7_i32 as isize)));
    assert!((smax == 15_isize));
    let mut delta: isize = ((sz as isize) - ((*ul.borrow()) as isize));
    assert!((delta == 11_isize));
    let mut a64: i64 = 100_i64;
    let mut b: isize = 30_isize;
    a64 -= (b as i64);
    assert!((a64 == 70_i64));
    a64 += (b as i64);
    assert!((a64 == 100_i64));
    let mut c: isize = (-20_i32 as isize);
    a64 -= (c as i64);
    assert!((a64 == 120_i64));
    assert!(((((n).wrapping_rem(7_usize)) as i32) == 1));
    let mut mx: usize = 5_usize;
    let mut mins: [usize; 4] = {
        temporary!(__tmp_47: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        [
            0_usize,
            (({
                temporary!(__tmp_48 = Rc::new(RefCell::new((mx as u64))));
                ((match (temporary!(__tmp_47 = Rc::new(RefCell::new(1_u64))),) {
                    (__tmp_46,) => {
                        if LessThanComparable::is_less(
                            (__tmp_48.as_pointer()).clone().bind_lvalue_const(),
                            ((__tmp_46).clone()).clone().bind_lvalue_const(),
                        ) {
                            (__tmp_48.as_pointer()).bind_lvalue_const()
                        } else {
                            ((__tmp_46).clone()).bind_lvalue_const()
                        }
                    }
                })
                .as_pointer()
                .read())
            }) as usize),
            (({
                temporary!(__tmp_51 = Rc::new(RefCell::new((mx as u64))));
                ((match (temporary!(
                    __tmp_50 = Rc::new(RefCell::new(((mx).wrapping_sub(3_usize) as u64)))
                ),)
                {
                    (__tmp_49,) => {
                        if LessThanComparable::is_less(
                            ((__tmp_49).clone()).clone().bind_lvalue_const(),
                            (__tmp_51.as_pointer()).clone().bind_lvalue_const(),
                        ) {
                            ((__tmp_49).clone()).bind_lvalue_const()
                        } else {
                            (__tmp_51.as_pointer()).bind_lvalue_const()
                        }
                    }
                })
                .as_pointer()
                .read())
            }) as usize),
            mx,
        ]
    };
    assert!((mins[(1) as usize] == 1_usize));
    assert!((mins[(2) as usize] == 2_usize));
    let pr: Value<(Value<u64>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((sz as u64))),
        Rc::new(RefCell::new((1))),
    )));
    assert!(
        ((({ (*pr.borrow()).0.as_pointer().bind_lvalue_const() })
            .as_pointer()
            .read())
            == 21_u64)
    );
    let sizes: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_usize, 2_usize, 3_usize, 4_usize,
    ])));
    let mut sizes_end: Ptr<usize> = ((sizes.decay()).to_end()).reinterpret_cast::<usize>();
    assert!((((sizes_end).clone() - sizes.decay()) as i64 == 4_i64));
    assert!((((sizes_end.offset(-((1) as isize))).read()) == 4_usize));
    let set: Value<CFdSet> = Rc::new(RefCell::new(Default::default()));
    (set.as_pointer()).with_mut(|__s| __s.zero());
    (set.as_pointer()).with_mut(|__s| __s.set((3)));
    assert!(
        (if (set.as_pointer()).with(|__s| __s.isset((3))) {
            1
        } else {
            0
        } != 0)
    );
    libcc2rs::cpp2rust_errno().write(42);
    assert!(((libcc2rs::cpp2rust_errno().read()) == 42));
    assert!((u32::from_be((u32::to_be((7_u32)))) == 7_u32));
    ({ size_t_in_rules_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
