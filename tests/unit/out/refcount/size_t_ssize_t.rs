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
    let s: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::new([1_usize, 2_usize])));
    Swappable::swap(
        ((s.decay().offset(0)).reinterpret_cast::<u64>()).bind::<LvalueRef<u64>>(),
        ((s.decay().offset(1)).reinterpret_cast::<u64>()).bind::<LvalueRef<u64>>(),
    );
    let a: Value<usize> = Rc::new(RefCell::new(1_usize));
    let b: Value<usize> = Rc::new(RefCell::new(2_usize));
    Swappable::swap(
        ((a.as_pointer()).reinterpret_cast::<u64>()).bind::<LvalueRef<u64>>(),
        ((b.as_pointer()).reinterpret_cast::<u64>()).bind::<LvalueRef<u64>>(),
    );
    assert!(({ ((*s.borrow())[(0) as usize] == 2_usize) && ((*a.borrow()) == 2_usize) }));
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
    let dst: Value<Box<[usize]>> = Rc::new(RefCell::new(
        (0..3).map(|_| 0_usize).collect::<Box<[usize]>>(),
    ));
    {
        let __first: Value<Ptr<i32>> = Rc::new(RefCell::new(src.decay()));
        let __last: Value<Ptr<i32>> = Rc::new(RefCell::new(src.decay().offset((3) as isize)));
        let mut __out = (dst.decay()).reinterpret_cast::<u64>();
        while <Ptr<i32> as NotEqualComparable>::is_not_equal(
            __first.as_pointer().bind(),
            __last.as_pointer().bind(),
        ) {
            object!(__value, u64, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.borrow().iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(__out.iter_deref(), __value.as_pointer().bind());
            __first.borrow_mut().iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(({ ((*dst.borrow())[(2) as usize] == 3_usize) }));
    let ar: Value<Box<[u64]>> = Rc::new(RefCell::new(Box::<[u64]>::from([1_u64, 2_u64, 3_u64])));
    let ar2: Value<Box<[u64]>> = Rc::new(RefCell::new(
        (0..3)
            .map(|__i| copy_constructed(ar.decay().offset(__i)))
            .collect(),
    ));
    {
        for __i in 0..3 {
            assign!(*ar2.as_pointer().decay().offset(__i) = *ar.decay().offset(__i));
        }
        ar2.as_pointer()
    };
    let ar3: Value<Box<[u64]>> = Rc::new(RefCell::new({
        let __v: Value<Box<[u64]>> = Rc::new(RefCell::new(
            (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        let __p: Ptr<u64> = __v.decay();
        for __i in 0..3 {
            Constructor::constructor(
                __p.offset(__i),
                (RvalueRef::<u64>::bind(ar2.decay().offset(__i)),),
            );
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    {
        for __i in 0..3 {
            assign!(*ar3.as_pointer().decay().offset(__i) = RvalueRef(*ar.decay().offset(__i)));
        }
        ar3.as_pointer()
    };
    assert!(((ar3.decay().offset((1) as isize).read()) == 2_u64));
    let mut mx: usize = ((<u64>::MAX) as usize);
    let mut mn: usize = ((<u64>::MIN) as usize);
    assert!((mx > mn));
    let m: Value<Map<u64, (Value<u64>, Value<u64>)>> = Rc::new(RefCell::new(Map::new()));
    match (Rc::new(RefCell::new(1_u64)).as_pointer(),) {
        (__tmp_0,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_0, |__k| cpp_move!(__k), || 0_u64) })
        }
    }
    .write(2_u64);
    let key: Value<usize> = Rc::new(RefCell::new(3_usize));
    match ((key.as_pointer()).reinterpret_cast::<u64>(),) {
        (__tmp_1,) => {
            ({ (*m.borrow_mut()).subscript_move(__tmp_1, |__k| cpp_move!(__k), || 0_u64) })
        }
    }
    .write(4_u64);
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_3: Value<u64> = Rc::new(RefCell::new(1_u64));
                m.as_pointer()
                    .with(|__m: &Map<u64, (Value<u64>, Value<u64>)>| {
                        __m.find(&__tmp_3.as_pointer())
                    })
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(
            m.as_pointer()
                .with(|__m: &Map<u64, (Value<u64>, Value<u64>)>| __m.end())
        ))
        .as_pointer(),
    ) {
        (__tmp_2, __tmp_4) => {
            NotEqualComparable::is_not_equal(
                ((__tmp_2).clone())
                    .bind::<LvalueRef<Const<BidirectionalIterator<(Value<u64>, Value<u64>)>>>>(),
                ((__tmp_4).clone())
                    .bind::<LvalueRef<Const<BidirectionalIterator<(Value<u64>, Value<u64>)>>>>(),
            )
        }
    });
    assert!(
        ((*(*m
            .as_pointer()
            .with(|__m: &Map<u64, (Value<u64>, Value<u64>)>| __m.begin())
            .iter_deref()
            .upgrade()
            .deref())
        .0
        .borrow())
            == 1_u64)
    );
    let m2: Value<Map<u64, (Value<u64>, Value<u64>)>> = Rc::new(RefCell::new(
        m.as_pointer()
            .with_mut(|__m: &mut Map<u64, (Value<u64>, Value<u64>)>| std::mem::take(__m)),
    ));
    assert!(({ ((*m2.borrow()).len() == 2_usize) }));
    let p: Value<(Value<u64>, Value<u64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1 as u64))),
        Rc::new(RefCell::new((2 as u64))),
    )));
    assert!(((({ (*p.borrow()).get_value::<0>().as_pointer() }).read()) == 1_u64));
    let p2: Value<(Value<u64>, Value<u64>)> = Rc::new(RefCell::new(
        match (Rc::new(RefCell::new((
            Rc::new(RefCell::new(3)),
            Rc::new(RefCell::new(4)),
        )))
        .as_pointer(),)
        {
            (__tmp_5,) => {
                object!(__first, u64, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<i32>::bind(
                        (*__tmp_5.upgrade().deref()).0.as_pointer()
                    ),)
                ));
                object!(__second, u64, |__this| ConstructibleFrom::construct(
                    __this,
                    (RvalueRef::<i32>::bind(
                        (*__tmp_5.upgrade().deref()).1.as_pointer()
                    ),)
                ));
                (
                    Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
                    Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
                )
            }
        },
    ));
    let pi: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(5)),
        Rc::new(RefCell::new(6)),
    )));
    let p3: Value<(Value<u64>, Value<u64>)> = Rc::new(RefCell::new({
        object!(__first, u64, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<i32>>::bind((*pi.borrow()).0.as_pointer()),)
        ));
        object!(__second, u64, |__this| ConstructibleFrom::construct(
            __this,
            (LvalueRef::<Const<i32>>::bind((*pi.borrow()).1.as_pointer()),)
        ));
        (
            Rc::new(RefCell::new(move_constructed(&__first.as_pointer()))),
            Rc::new(RefCell::new(move_constructed(&__second.as_pointer()))),
        )
    }));
    {
        object!(__first, u64, |__this| ConvertibleTo::convert(
            LvalueRef::<Const<i32>>::bind((*pi.borrow()).0.as_pointer()),
            __this
        ));
        object!(__second, u64, |__this| ConvertibleTo::convert(
            LvalueRef::<Const<i32>>::bind((*pi.borrow()).1.as_pointer()),
            __this
        ));
        MoveAssignable::move_assign((*p.borrow()).0.as_pointer(), __first.as_pointer().bind());
        MoveAssignable::move_assign((*p.borrow()).1.as_pointer(), __second.as_pointer().bind());
    };
    match (Rc::new(RefCell::new((
        Rc::new(RefCell::new(7)),
        Rc::new(RefCell::new(8)),
    )))
    .as_pointer(),)
    {
        (__tmp_6,) => {
            object!(__first, u64, |__this| ConvertibleTo::convert(
                RvalueRef::<i32>::bind((*__tmp_6.upgrade().deref()).0.as_pointer()),
                __this
            ));
            object!(__second, u64, |__this| ConvertibleTo::convert(
                RvalueRef::<i32>::bind((*__tmp_6.upgrade().deref()).1.as_pointer()),
                __this
            ));
            MoveAssignable::move_assign((*p.borrow()).0.as_pointer(), __first.as_pointer().bind());
            MoveAssignable::move_assign((*p.borrow()).1.as_pointer(), __second.as_pointer().bind());
        }
    };
    assert!(
        ({
            (((*(*p.borrow()).0.borrow()) == 7_u64) && ((*(*p2.borrow()).1.borrow()) == 4_u64))
                && ((*(*p3.borrow()).0.borrow()) == 5_u64)
        })
    );
    let mut ua: Option<Value<Box<[u64]>>> = Some(Rc::new(RefCell::new(
        (0..3_usize).map(|_| 0_u64).collect::<Box<[_]>>(),
    )));
    ua.decay().offset(1_usize).write(4_u64);
    assert!(((ua.decay().offset(1_usize).read()) == 4_u64));
    let u: Value<Option<Value<u64>>> = Rc::new(RefCell::new(None));
    u.as_pointer()
        .write(Ptr::alloc((3_usize as u64)).to_owned_opt());
    let mut up: Ptr<usize> = ({ (*u.borrow()).as_pointer() }).reinterpret_cast::<usize>();
    assert!(((up.read()) == 3_usize) && ((({ (*u.borrow()).as_pointer() }).read()) == 3_u64));
    let v: Value<CxxVector<u64, CxxStdAllocator<u64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u64 , CxxStdAllocator<u64 > >, |__this| Constructor::constructor(__this, (3_usize ,)));
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::resize(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
        5_usize,
    );
    CxxVector::erase(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
        <RandomAccessIterator<u64>>::from(CxxVector::begin(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
        )),
    );
    let v2: Value<CxxVector<u64, CxxStdAllocator<u64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u64 , CxxStdAllocator<u64 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            src.decay(),
            src.decay().offset((3) as isize),
        );
        move_constructed(&__v.as_pointer())
    }));
    assert!(
        (CxxVector::size(
            (v.as_pointer()).bind::<LvalueRef<Const<CxxVector<u64, CxxStdAllocator<u64>>>>>()
        ) == 4_usize)
            && ((CxxVector::element(
                (v2.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
                1_usize
            )
            .read())
                == 2_u64)
    );
    let k: Value<usize> = Rc::new(RefCell::new(9_usize));
    ({
        let __tmp_7: Value<u64> = Rc::new(RefCell::new(((*k.borrow()) as u64)));
        CxxVector::push_back(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
            (__tmp_7.as_pointer()).bind::<LvalueRef<Const<u64>>>(),
        )
    });
    ({
        {
            let __init: Value<u64> = Rc::new(RefCell::new(((*k.borrow()) as u64)));
            object!(@guard __init);
            CxxVector::emplace_back(
                (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
                (RvalueRef::<u64>::bind(__init.as_pointer()),),
            )
        }
    });
    {
        let __it: Value<RandomAccessIterator<u64>> = Rc::new(RefCell::new(CxxVector::begin(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
        )));
        let __last: Value<RandomAccessIterator<u64>> = Rc::new(RefCell::new(CxxVector::end(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
        )));
        while <RandomAccessIterator<u64> as NotEqualComparable>::is_not_equal(
            __it.as_pointer().bind(),
            __last.as_pointer().bind(),
        ) {
            __it.borrow()
                .iter_deref()
                .write(Clone::clone(&({ ((*k.borrow()) as u64) })));
            __it.borrow_mut().iter_inc();
        }
    };
    Swappable::swap(
        (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
            0_usize,
        ))
        .bind::<LvalueRef<u64>>(),
        ((k.as_pointer()).reinterpret_cast::<u64>()).bind::<LvalueRef<u64>>(),
    );
    let mut big: usize = (({
        let __tmp_9: Value<u64> = Rc::new(RefCell::new(((*k.borrow()) as u64)));
        (match (CxxVector::element(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
            1_usize,
        ),)
        {
            (__tmp_8,) => {
                if <u64 as LessThanComparable>::is_less(
                    (__tmp_8).clone().clone().bind(),
                    __tmp_9.as_pointer().clone().bind(),
                ) {
                    __tmp_9.as_pointer()
                } else {
                    (__tmp_8).clone()
                }
            }
        }
        .read())
    }) as usize);
    let elem: Ptr<usize> = (CxxVector::element(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
        2_usize,
    ))
    .reinterpret_cast::<usize>();
    elem.write({ (*k.borrow()) });
    let __rhs = ((CxxVector::back(
        (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
    )
    .read()) as usize);
    (*k.borrow_mut()) = __rhs;
    {
        let mut __tmp_10 = {
            (
                Rc::new(RefCell::new(({ ((*k.borrow()) as u64) }))),
                Rc::new(RefCell::new(({ ((*k.borrow()) as u64) }))),
            )
        };
        let (__it, __inserted) =
            Map::emplace(m2.as_pointer(), &__tmp_10.0.as_pointer(), || __tmp_10);
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    assert!(
        (((*(*({
            let __tmp_11: Value<u64> = Rc::new(RefCell::new(((*k.borrow()) as u64)));
            m2.as_pointer()
                .with(|__m: &Map<u64, (Value<u64>, Value<u64>)>| __m.find(&__tmp_11.as_pointer()))
        })
        .iter_deref()
        .upgrade()
        .deref())
        .1
        .borrow()) as usize)
            == (*k.borrow()))
    );
    {
        let __tmp_12: Value<u64> = Rc::new(RefCell::new(((*k.borrow()) as u64)));
        ({ (*m2.borrow_mut()).subscript(__tmp_12.as_pointer(), || 0_u64) })
    }
    .write((big as u64));
    let mv: Ptr<usize> = ({
        let __tmp_13: Value<u64> = Rc::new(RefCell::new(((*k.borrow()) as u64)));
        ({ (*m2.borrow_mut()).subscript(__tmp_13.as_pointer(), || 0_u64) })
    })
    .reinterpret_cast::<usize>();
    mv.write(1_usize);
    (*ar3.borrow_mut())[0_usize] = { ((*k.borrow()) as u64) };
    (*k.borrow_mut()) = ({ (*ar3.borrow())[1_usize] } as usize);
    let pk: Value<(Value<u64>, Value<u64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(({ ((*k.borrow()) as u64) }))),
        Rc::new(RefCell::new(({ ((*k.borrow()) as u64) }))),
    )));
    (*(*pk.borrow()).0.borrow_mut()) = ((*k.borrow()) as u64);
    ({ (*u.borrow()).as_pointer() }).write({ ((*k.borrow()) as u64) });
    ua.decay().offset(0_usize).write({ ((*k.borrow()) as u64) });
    let v3: Value<CxxVector<u64, CxxStdAllocator<u64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<u64 , CxxStdAllocator<u64 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new({ CxxInitializerList::new([ ( (*k.borrow()) as u64 ) , ( (*k.borrow()) as u64 ) , ] )  })).as_pointer()).bind::<ParameterObject<CxxInitializerList<u64 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    ({
        let __tmp_14: Value<u64> = Rc::new(RefCell::new(((*k.borrow()) as u64)));
        CxxVector::insert(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
            <RandomAccessIterator<u64>>::from(CxxVector::begin(
                (v3.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
            )),
            (__tmp_14.as_pointer()).bind::<LvalueRef<Const<u64>>>(),
        )
    });
    ({
        let __tmp_15: Value<u64> = Rc::new(RefCell::new(((*k.borrow()) as u64)));
        CxxVector::resize_value(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
            5_usize,
            (__tmp_15.as_pointer()).bind::<LvalueRef<Const<u64>>>(),
        )
    });
    assert!(match (
        Rc::new(RefCell::new(
            ({
                let __tmp_17: Value<u64> = Rc::new(RefCell::new(((*k.borrow()) as u64)));
                {
                    let __it: Value<RandomAccessIterator<u64>> =
                        Rc::new(RefCell::new(CxxVector::begin(
                            (v3.as_pointer())
                                .bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
                        )));
                    let __last: Value<RandomAccessIterator<u64>> =
                        Rc::new(RefCell::new(CxxVector::end(
                            (v3.as_pointer())
                                .bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
                        )));
                    while <RandomAccessIterator<u64> as NotEqualComparable>::is_not_equal(
                        __it.as_pointer().bind(),
                        __last.as_pointer().bind(),
                    ) && !<u64 as Cpp17EqualityComparable<u64>>::is_equal(
                        __it.borrow().iter_deref().bind(),
                        __tmp_17.as_pointer().clone().bind(),
                    ) {
                        __it.borrow_mut().iter_inc();
                    }
                    __it.borrow().clone()
                }
            })
        ))
        .as_pointer(),
        Rc::new(RefCell::new(CxxVector::end(
            (v3.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>()
        )))
        .as_pointer(),
    ) {
        (__tmp_16, __tmp_18) => {
            NotEqualComparable::is_not_equal(
                ((__tmp_16).clone()).bind::<LvalueRef<Const<RandomAccessIterator<u64>>>>(),
                ((__tmp_18).clone()).bind::<LvalueRef<Const<RandomAccessIterator<u64>>>>(),
            )
        }
    });
    assert!(
        ({
            ((CxxVector::size(
                (v3.as_pointer()).bind::<LvalueRef<Const<CxxVector<u64, CxxStdAllocator<u64>>>>>(),
            ) == 5_usize)
                && (big >= (*k.borrow())))
                && (((*(*pk.borrow()).1.borrow()) as usize) == (*k.borrow()))
        })
    );
    let ci: Value<RandomAccessIterator<u64>> = Rc::new(RefCell::new(
        <RandomAccessIterator<u64>>::from(CxxVector::begin(
            (v.as_pointer()).bind::<LvalueRef<CxxVector<u64, CxxStdAllocator<u64>>>>(),
        )),
    ));
    assert!(((({ (*ci.borrow()).iter_deref() }).read()) == 9_u64));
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
        let __tmp_19: Value<u64> = Rc::new(RefCell::new(
            (::std::mem::size_of::<i64>() as u64).wrapping_add((*ul.borrow())),
        ));
        let __tmp_20: Value<u64> = Rc::new(RefCell::new((sz as u64)));
        (if <u64 as LessThanComparable>::is_less(
            __tmp_19.as_pointer().clone().bind(),
            __tmp_20.as_pointer().clone().bind(),
        ) {
            __tmp_19.as_pointer()
        } else {
            __tmp_20.as_pointer()
        }
        .read())
    }) as usize);
    let mut hi: usize = (({
        let __tmp_21: Value<u64> = Rc::new(RefCell::new(
            (::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64)),
        ));
        (if <u64 as LessThanComparable>::is_less(
            __tmp_21.as_pointer().clone().bind(),
            ul.as_pointer().clone().bind(),
        ) {
            ul.as_pointer()
        } else {
            __tmp_21.as_pointer()
        }
        .read())
    }) as usize);
    assert!((lo == (::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize)));
    assert!((hi == (::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize)));
    let mut bound: usize = (({
        let __tmp_22: Value<u64> = Rc::new(RefCell::new((4_usize as u64)));
        let __tmp_23: Value<u64> = Rc::new(RefCell::new((sz as u64)));
        (if <u64 as LessThanComparable>::is_less(
            __tmp_22.as_pointer().clone().bind(),
            __tmp_23.as_pointer().clone().bind(),
        ) {
            __tmp_22.as_pointer()
        } else {
            __tmp_23.as_pointer()
        }
        .read())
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
    let mut smin: isize = (({
        let __tmp_24: Value<i64> = Rc::new(RefCell::new((sm as i64)));
        let __tmp_25: Value<i64> = Rc::new(RefCell::new((sd as i64)));
        (if <i64 as LessThanComparable>::is_less(
            __tmp_24.as_pointer().clone().bind(),
            __tmp_25.as_pointer().clone().bind(),
        ) {
            __tmp_24.as_pointer()
        } else {
            __tmp_25.as_pointer()
        }
        .read())
    }) as isize);
    let mut smax: isize = (({
        let __tmp_26: Value<i64> = Rc::new(RefCell::new((sd as i64)));
        let __tmp_27: Value<i64> = Rc::new(RefCell::new((sm as i64)));
        (if <i64 as LessThanComparable>::is_less(
            __tmp_26.as_pointer().clone().bind(),
            __tmp_27.as_pointer().clone().bind(),
        ) {
            __tmp_27.as_pointer()
        } else {
            __tmp_26.as_pointer()
        }
        .read())
    }) as isize);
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
    let mut mins: [usize; 4] = [
        0_usize,
        (({
            let __tmp_28: Value<u64> = Rc::new(RefCell::new((mx as u64)));
            let __tmp_29: Value<u64> = Rc::new(RefCell::new(1_u64));
            (if <u64 as LessThanComparable>::is_less(
                __tmp_28.as_pointer().clone().bind(),
                __tmp_29.as_pointer().clone().bind(),
            ) {
                __tmp_28.as_pointer()
            } else {
                __tmp_29.as_pointer()
            }
            .read())
        }) as usize),
        (({
            let __tmp_30: Value<u64> = Rc::new(RefCell::new(((mx).wrapping_sub(3_usize) as u64)));
            let __tmp_31: Value<u64> = Rc::new(RefCell::new((mx as u64)));
            (if <u64 as LessThanComparable>::is_less(
                __tmp_30.as_pointer().clone().bind(),
                __tmp_31.as_pointer().clone().bind(),
            ) {
                __tmp_30.as_pointer()
            } else {
                __tmp_31.as_pointer()
            }
            .read())
        }) as usize),
        mx,
    ];
    assert!((mins[(1) as usize] == 1_usize));
    assert!((mins[(2) as usize] == 2_usize));
    let pr: Value<(Value<u64>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((sz as u64))),
        Rc::new(RefCell::new(1)),
    )));
    assert!(({ ((*(*pr.borrow()).0.borrow()) == 21_u64) }));
    let sizes: Value<Box<[usize]>> =
        Rc::new(RefCell::new(Box::new([1_usize, 2_usize, 3_usize, 4_usize])));
    let mut sizes_end: Ptr<usize> = (sizes.decay().to_end()).reinterpret_cast::<usize>();
    assert!((((sizes_end).clone() - sizes.decay()) as i64 == 4_i64));
    assert!((((sizes_end.offset(-((1) as isize))).read()) == 4_usize));
    let set: Value<CFdSet> = Rc::new(RefCell::new(Default::default()));
    (set.as_pointer()).with_mut(|__s| __s.zero());
    (set.as_pointer()).with_mut(|__s| __s.set(3));
    assert!(
        (if (set.as_pointer()).with(|__s| __s.isset(3)) {
            1
        } else {
            0
        } != 0)
    );
    libcc2rs::cpp2rust_errno().write(42);
    assert!(((libcc2rs::cpp2rust_errno().read()) == 42));
    assert!((u32::from_be(u32::to_be(7_u32)) == 7_u32));
    ({ size_t_in_rules_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
