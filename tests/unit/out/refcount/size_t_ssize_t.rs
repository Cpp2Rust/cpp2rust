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
    swap(
        ((s.decay().offset(0)).reinterpret_cast::<u64>()).bind_lvalue(),
        ((s.decay().offset(1)).reinterpret_cast::<u64>()).bind_lvalue(),
    );
    let mut a: usize = 1_usize;
    let mut b: usize = 2_usize;
    swap((&mut a), (&mut b));
    assert!(({ ((*s.borrow())[(0) as usize] == 2_usize) && (a == 2_usize) }));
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
                    <u64 as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.as_pointer().bind_lvalue_const()),
                        Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                Constructor::construct((__v.as_pointer()), (__out.as_pointer().bind_rvalue(),));
            };
        }
    };
    assert!(({ ((*dst.borrow())[(2) as usize] == 3_usize) }));
    let ar: Value<Box<[u64]>> = Rc::new(RefCell::new(Box::<[u64]>::from(([1_u64, 2_u64, 3_u64]))));
    object!(ar2, (Box<[u64]>), |ar2| {
        (ar2.clone()).write((0..3).map(|_| ZeroInitialization::zero_init()).collect());
        let __p: Ptr<u64> = (ar2.clone()).decay();
        for __i in 0..3 {
            Constructor::construct(
                __p.offset(__i),
                ((ar.decay()).offset(__i).bind_lvalue_const(),),
            );
        }
    });
    {
        for __i in 0..3 {
            assign!(*(ar2.as_pointer()).decay().offset(__i) = *(ar.decay()).offset(__i));
        }
        (ar2.as_pointer())
    };
    object!(ar3, (Box<[u64]>), |ar3| {
        (ar3.clone()).write((0..3).map(|_| ZeroInitialization::zero_init()).collect());
        let __p: Ptr<u64> = (ar3.clone()).decay();
        for __i in 0..3 {
            Constructor::construct(__p.offset(__i), ((ar2.decay()).offset(__i).bind_rvalue(),));
        }
    });
    {
        for __i in 0..3 {
            assign!(*(ar3.as_pointer()).decay().offset(__i) = RvalueRef(*(ar.decay()).offset(__i)));
        }
        (ar3.as_pointer())
    };
    assert!(((ar3.decay().offset((1) as isize).read()) == 2_u64));
    let mut mx: usize = ((<u64>::MAX) as usize);
    let mut mn: usize = ((<u64>::MIN) as usize);
    assert!((mx > mn));
    let m: Value<Map<u64, (Value<u64>, Value<u64>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    {
        temporary!(__tmp_4: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_4 = Rc::new(RefCell::new(1_u64))),) {
            (__tmp_3,) => ({ (*m.borrow_mut()).subscript_move((__tmp_3), || 0_u64) }),
        }
        .write(2_u64)
    };
    let key: Value<usize> = Rc::new(RefCell::new(3_usize));
    match ((key.as_pointer()).reinterpret_cast::<u64>(),) {
        (__tmp_5,) => ({ (*m.borrow_mut()).subscript_move((__tmp_5), || 0_u64) }),
    }
    .write(4_u64);
    assert!(
        (NotEqualComparable::is_not_equal(
            ((Rc::new(RefCell::new(Map::find((m.as_pointer()), (1_u64))))).as_pointer())
                .bind_lvalue_const(),
            ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer()).bind_lvalue_const()
        ))
    );
    {
        temporary!(__tmp_6: Value<BidirectionalIterator<(Value<u64>, Value<u64>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*(*Indirection::indirection(
                (temporary!(__tmp_6 = Rc::new(RefCell::new(Map::begin((m.as_pointer()))))))
                    .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .0
            .borrow())
                == 1_u64)
        )
    };
    let m2: Value<Map<u64, (Value<u64>, Value<u64>)>> =
        Rc::new(RefCell::new((m.as_pointer()).with_mut(std::mem::take)));
    let _dtor_m2 = DestroyGuard::new(&m2);
    assert!(({ ((*m2.borrow()).len() == 2_usize) }));
    let p: Value<(Value<u64>, Value<u64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1 as u64))),
        Rc::new(RefCell::new((2 as u64))),
    )));
    assert!(((({ (*p.borrow()).get_value::<0>().as_pointer() }).read()) == 1_u64));
    object!(p2, ((Value<u64>, Value<u64>)), |p2| Constructor::construct(
        (p2.clone()),
        (((Rc::new(RefCell::new((
            Rc::new(RefCell::new((3))),
            Rc::new(RefCell::new((4)))
        ))))
        .as_pointer())
        .bind_rvalue(),)
    ));
    let pi: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((5))),
        Rc::new(RefCell::new((6))),
    )));
    object!(p3, ((Value<u64>, Value<u64>)), |p3| Constructor::construct(
        (p3.clone()),
        ((pi.as_pointer()).bind_lvalue_const(),)
    ));
    AssignableFrom::assign_from(
        (p.as_pointer()).bind_lvalue(),
        (pi.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
    AssignableFrom::assign_from(
        (p.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new((
            Rc::new(RefCell::new((7))),
            Rc::new(RefCell::new((8))),
        ))))
        .as_pointer())
        .bind_rvalue(),
    )
    .as_pointer();
    assert!(
        ({
            (((*(*p.borrow()).0.borrow()) == 7_u64) && ((*(*p2.borrow()).1.borrow()) == 4_u64))
                && ((*(*p3.borrow()).0.borrow()) == 5_u64)
        })
    );
    let ua: Value<Option<Value<Box<[u64]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..(3_usize)).map(|_| 0_u64).collect::<Box<[_]>>(),
    )))));
    let _dtor_ua = DestroyGuard::new(&ua);
    (ua.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[u64]>>>| __p.decay())
        .offset((1_usize))
        .write(4_u64);
    assert!(
        (((ua.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[u64]>>>| __p.decay())
            .offset((1_usize))
            .read())
            == 4_u64)
    );
    let u: Value<Option<Value<u64>>> = Rc::new(RefCell::new(None));
    let _dtor_u = DestroyGuard::new(&u);
    (u.as_pointer()).write((Ptr::alloc((3_usize as u64))).to_owned_opt());
    let mut up: Ptr<usize> = ({ (*u.borrow()).as_pointer() }).reinterpret_cast::<usize>();
    assert!((((up.read()) == 3_usize) && ((({ (*u.borrow()).as_pointer() }).read()) == 3_u64)));
    object!(v, (CxxVector<u64>), |v| CxxVector::construct(
        (v.clone()),
        ((3_usize),)
    ));
    CxxVector::resize((v.as_pointer()).bind_lvalue(), (5_usize));
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_7,
                Constructor::construct(
                    (__tmp_7.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    object!(mut v2, (CxxVector<u64>), |v2| CxxVector::construct_range(
        (v2),
        ((Rc::new(RefCell::new(src.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(src.decay().offset((3) as isize)))).as_pointer())
            .bind_parameter_object(),
        ()
    ));
    assert!(({ ((*v.borrow()).size() == 4_usize) && (((v2).element((1_usize)).read()) == 2_u64) }));
    let k: Value<usize> = Rc::new(RefCell::new(9_usize));
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), ({ ((*k.borrow()) as u64) }));
    CxxVector::emplace_back((v.as_pointer()).bind_lvalue(), { ((*k.borrow()) as u64) });
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(__tmp_8 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_9 = Rc::new(RefCell::new((*v.borrow()).end()))))
                .bind_parameter_object();
            let __value = <u64>::reference_from(({ ((*k.borrow()) as u64) }));
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                <u64 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    __value.clone(),
                );
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
        }
    };
    swap(
        ({ (*v.borrow()).element((0_usize)) }).bind_lvalue(),
        ((k.as_pointer()).reinterpret_cast::<u64>()).bind_lvalue(),
    );
    let mut big: usize = ((libcc2rs::max(
        (({ (*v.borrow()).element((1_usize)) }).read()),
        ({ ((*k.borrow()) as u64) }),
    )) as usize);
    let elem: Ptr<usize> = ({ (*v.borrow()).element((2_usize)) }).reinterpret_cast::<usize>();
    elem.write({ (*k.borrow()) });
    let __rhs = ((({ (*v.borrow()).back() }).read()) as usize);
    (*k.borrow_mut()) = __rhs;
    {
        let __entry = map_emplace_constructed::<
            (Value<u64>, Value<u64>),
            CxxAllocator<(Value<u64>, Value<u64>)>,
            _,
            _,
        >((
            <LvalueRef<u64>>::bind((k.as_pointer()).reinterpret_cast::<u64>()),
            <LvalueRef<u64>>::bind((k.as_pointer()).reinterpret_cast::<u64>()),
        ));
        let (__it, __inserted) = Map::emplace(
            (m2.as_pointer()).bind_lvalue().as_pointer(),
            &__entry.0.as_pointer().into(),
            || __entry,
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    {
        temporary!(__tmp_10: Value<BidirectionalIterator<(Value<u64>, Value<u64>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((*(*Indirection::indirection(
                (temporary!(
                    __tmp_10 = Rc::new(RefCell::new(Map::find(
                        (m2.as_pointer()),
                        ({ ((*k.borrow()) as u64) })
                    )))
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .1
            .borrow()) as usize)
                == (*k.borrow()))
        )
    };
    ({ (*m2.borrow_mut()).subscript(({ ((*k.borrow()) as u64) }), || 0_u64) }).write((big as u64));
    let mv: Ptr<usize> = ({ (*m2.borrow_mut()).subscript(({ ((*k.borrow()) as u64) }), || 0_u64) })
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
    (ua.as_pointer())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[u64]>>>| __p.decay())
        .offset((0_usize))
        .write({ ((*k.borrow()) as u64) });
    object!(v3, (CxxVector<u64>), |v3| CxxVector::construct(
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
        temporary!(__tmp_11: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v3.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_11,
                Constructor::construct(
                    (__tmp_11.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v3.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ({ ((*k.borrow()) as u64) }),
        )
    };
    CxxVector::resize_value(
        (v3.as_pointer()).bind_lvalue(),
        (5_usize),
        ({ ((*k.borrow()) as u64) }),
    );
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (NotEqualComparable::is_not_equal(
                (temporary!(__tmp_12, {
                    let __it =
                        (temporary!(__tmp_13 = Rc::new(RefCell::new((*v3.borrow()).begin()))))
                            .bind_parameter_object();
                    let __last =
                        (temporary!(__tmp_14 = Rc::new(RefCell::new((*v3.borrow()).end()))))
                            .bind_parameter_object();
                    let __value = <u64>::reference_from(({ ((*k.borrow()) as u64) }));
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        __value.clone(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_12.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                (({ Rc::new(RefCell::new((*v3.borrow()).end())) }).as_pointer())
                    .bind_lvalue_const()
            ))
        )
    };
    assert!(
        ({
            (((*v3.borrow()).size() == 5_usize) && (big >= (*k.borrow())))
                && (((*(*pk.borrow()).1.borrow()) as usize) == (*k.borrow()))
        })
    );
    object!(
        ci,
        (RandomAccessIterator<u64>),
        |ci| Constructor::construct(
            (ci.clone()),
            (
                (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                    .bind_lvalue_const(),
            )
        )
    );
    assert!(
        (((Indirection::indirection((ci.as_pointer()).bind_lvalue_const()))
            .const_cast()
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
    let mut ul: u64 = 10_u64;
    let mut sz: usize = 20_usize;
    let mut mixed: usize = ((sz as u64).wrapping_add(ul) as usize);
    assert!((mixed == 30_usize));
    assert!((sz > (ul as usize)));
    assert!(((ul as usize) < sz));
    assert!((!(sz == (ul as usize))));
    let mut chain: usize = ((((sz as u64).wrapping_add(ul)).wrapping_add(5_u64))
        .wrapping_add((::std::mem::size_of::<i64>() as u64)) as usize);
    assert!(
        (chain == (((20 + 10) + 5) as usize).wrapping_add((::std::mem::size_of::<i64>() as usize)))
    );
    let mut acc: usize = 100_usize;
    acc = { ((acc as u64).wrapping_add((::std::mem::size_of::<f64>() as u64))) as usize };
    acc = { (acc).wrapping_mul(2_usize) };
    acc = { ((acc as u64).wrapping_sub(ul)) as usize };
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
            (ul as usize),
        )
    });
    assert!(
        (fr == ((::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize) as usize)
            .wrapping_add(10_usize))
    );
    let mut fr2: u64 = ({ take_ulong_1((sz as u64)) });
    assert!((fr2 == 21_u64));
    let mut lo: usize = ((libcc2rs::min(
        (sz as u64),
        ((::std::mem::size_of::<i64>() as u64).wrapping_add(ul)),
    )) as usize);
    let mut hi: usize = ((libcc2rs::max(
        ((::std::mem::size_of::<i32>() as u64).wrapping_add((sz as u64))),
        (ul),
    )) as usize);
    assert!((lo == (::std::mem::size_of::<i64>() as usize).wrapping_add(10_usize)));
    assert!((hi == (::std::mem::size_of::<i32>() as usize).wrapping_add(21_usize)));
    let mut bound: usize = ((libcc2rs::min((sz as u64), (4_usize as u64))) as usize);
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
    let mut cond: usize = (if (sz > (ul as usize)) {
        (sz as u64).wrapping_add((::std::mem::size_of::<i32>() as u64))
    } else {
        ul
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
    let mut smin: isize = ((libcc2rs::min((sd as i64), (sm as i64))) as isize);
    let mut smax: isize = ((libcc2rs::max((sd as i64), (sm as i64))) as isize);
    assert!((smin == (-7_i32 as isize)));
    assert!((smax == 15_isize));
    let mut delta: isize = ((sz as isize) - (ul as isize));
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
        ((libcc2rs::min((1_u64), (mx as u64))) as usize),
        ((libcc2rs::min((mx as u64), ((mx).wrapping_sub(3_usize) as u64))) as usize),
        mx,
    ];
    assert!((mins[(1) as usize] == 1_usize));
    assert!((mins[(2) as usize] == 2_usize));
    let pr: Value<(Value<u64>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((sz as u64))),
        Rc::new(RefCell::new((1))),
    )));
    assert!(({ ((*(*pr.borrow()).0.borrow()) == 21_u64) }));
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
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<u64>, Value<u64>)>,
        (LvalueRef<u64>, LvalueRef<u64>),
        OrphanRuleMarker,
    > for (Value<u64>, Value<u64>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<u64>, Value<u64>)>>,
        p: Ptr<(Value<u64>, Value<u64>)>,
        __args: (LvalueRef<u64>, LvalueRef<u64>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<u64>, Value<u64>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new((args_2.read()))),
                Rc::new(RefCell::new((args_3.read()))),
            ));
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
