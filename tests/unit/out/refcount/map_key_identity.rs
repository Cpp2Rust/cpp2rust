extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static default_constructions_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Key {
    #[offset(0)]
    pub order: i32,
    #[offset(4)]
    pub identity: i32,
}
impl Cpp17EqualityComparable for Key {
    type EqualResult = bool;
    fn equal(__lhs: LvalueRef<Const<Key>>, __rhs: LvalueRef<Const<Key>>) -> Self::EqualResult {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_1((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Key {
    type Result = bool;
    fn less(__lhs: LvalueRef<Const<Key>>, __rhs: LvalueRef<Const<Key>>) -> Self::Result {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_2((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_lt_2(a: Ptr<Key>, b: Ptr<Key>) -> bool {
    return ({ a.with(|__s| __s.order) } < { b.with(|__s| __s.order) });
}
pub fn operator_eq_1(a: Ptr<Key>, b: Ptr<Key>) -> bool {
    return ({ a.with(|__s| __s.identity) } == { b.with(|__s| __s.identity) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Mapped {
    #[offset(0)]
    pub value: i32,
}
impl Mapped {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(0);
        (*default_constructions_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Default for Mapped {
    fn default() -> Self {
        {
            {
                let __v: Value<Mapped> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Mapped::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ok: bool = true;
    let distinct_a: Value<Key> = Rc::new(RefCell::new(Key {
        order: 1,
        identity: 7,
    }));
    let distinct_b: Value<Key> = Rc::new(RefCell::new(Key {
        order: 2,
        identity: 7,
    }));
    ok = {
        ((ok as i32) & ((operator_eq_1(distinct_a.as_pointer(), distinct_b.as_pointer())) as i32))
            != 0
    };
    let distinct: Value<Map<Key, (Value<Key>, Value<Mapped>)>> = Rc::new(RefCell::new(Map::new()));
    let a: Ptr<Mapped> =
        ({ (*distinct.borrow_mut()).subscript(distinct_a.as_pointer(), || <Mapped>::default()) });
    field!(a, value).write(11);
    let a_it: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> =
        Rc::new(RefCell::new(distinct.as_pointer().with(
            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&distinct_a.as_pointer()),
        )));
    let mut a_value: Ptr<Mapped> = ((*({ (*a_it.borrow()).iter_deref() }).upgrade().deref())
        .1
        .as_pointer());
    ok = { ((ok as i32) & ((default_constructions_0.with(|rc| *rc.borrow()) == 1) as i32)) != 0 };
    let b: Ptr<Mapped> =
        ({ (*distinct.borrow_mut()).subscript(distinct_b.as_pointer(), || <Mapped>::default()) });
    field!(b, value).write(22);
    let b_it: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> =
        Rc::new(RefCell::new(distinct.as_pointer().with(
            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&distinct_b.as_pointer()),
        )));
    ok = { ((ok as i32) & ((default_constructions_0.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    ok = { ((ok as i32) & (((*distinct.borrow()).len() == 2_usize) as i32)) != 0 };
    ok = { ((ok as i32) & (({ (a).clone() } != { (b).clone() }) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & (((a.with(|__s| __s.value) == 11) && (b.with(|__s| __s.value) == 22)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((match (Rc::new(RefCell::new(distinct.as_pointer().with(
                |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&distinct_a.as_pointer()),
            )))
            .as_pointer(),)
            {
                (__tmp_0,) => ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                    LvalueRef::<Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>>::bind(
                        a_it.as_pointer(),
                    ),
                    LvalueRef::<Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>>::bind(
                        (__tmp_0).clone(),
                    ),
                )),
            }) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((match (Rc::new(RefCell::new(distinct.as_pointer().with(
                |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&distinct_b.as_pointer()),
            )))
            .as_pointer(),)
            {
                (__tmp_1,) => ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                    LvalueRef::<Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>>::bind(
                        b_it.as_pointer(),
                    ),
                    LvalueRef::<Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>>::bind(
                        (__tmp_1).clone(),
                    ),
                )),
            }) as i32))
            != 0
    };
    ok = {
        ( ( ok as i32 ) & ( ( ( match (Rc::new(RefCell::new(distinct .as_pointer() .with(|__m: &Map<Key , (Value<Key >, Value<Mapped >)>| __m.end()) )).as_pointer(),) { (__tmp_2,) => { ConvertibleTo::<bool>::convert_value(WeaklyEqualityComparableWith::not_equal( LvalueRef::<Const<BidirectionalIterator<(Value<Key >, Value<Mapped >) > >>::bind(b_it .as_pointer() ), LvalueRef::<Const<BidirectionalIterator<(Value<Key >, Value<Mapped >) > >>::bind((__tmp_2 ).clone()), )) } } ) ) as i32 ) ) != 0
    };
    ok = {
        ((ok as i32)
            & (({
                ((*({ (*a_it.borrow()).iter_deref() }).upgrade().deref())
                    .1
                    .as_pointer())
            } == { (a_value).clone() }) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((({ (*a_it.borrow()).iter_deref() }).with(|__s| (*__s.1.borrow()).value) == 11)
                as i32))
            != 0
    };
    ok = {
        ((ok as i32) & ((operator_eq_1(distinct_a.as_pointer(), distinct_b.as_pointer())) as i32))
            != 0
    };
    let mut distinct_count: usize = 0_usize;
    'loop_: for entry in IterRange::new(
        distinct
            .as_pointer()
            .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.begin()),
        distinct
            .as_pointer()
            .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.end()),
    ) {
        let entry: Ptr<(Value<Key>, Value<Mapped>)> = entry.iter_deref();
        if (distinct_count == 0_usize) {
            ok = {
                ((ok as i32)
                    & ((({ (*(*entry.upgrade().deref()).0.borrow()).order } == 1)
                        && ({ (*(*entry.upgrade().deref()).1.borrow()).value } == 11))
                        as i32))
                    != 0
            };
        } else if (distinct_count == 1_usize) {
            ok = {
                ((ok as i32)
                    & ((({ (*(*entry.upgrade().deref()).0.borrow()).order } == 2)
                        && ({ (*(*entry.upgrade().deref()).1.borrow()).value } == 22))
                        as i32))
                    != 0
            };
        }
        distinct_count.prefix_inc();
    }
    ok = { ((ok as i32) & ((distinct_count == 2_usize) as i32)) != 0 };
    let equivalent_a: Value<Key> = Rc::new(RefCell::new(Key {
        order: 3,
        identity: 8,
    }));
    let equivalent_b: Value<Key> = Rc::new(RefCell::new(Key {
        order: 3,
        identity: 9,
    }));
    ok = {
        ((ok as i32)
            & (!({ operator_eq_1(equivalent_a.as_pointer(), equivalent_b.as_pointer()) }) as i32))
            != 0
    };
    let equivalent: Value<Map<Key, (Value<Key>, Value<Mapped>)>> =
        Rc::new(RefCell::new(Map::new()));
    let mut before_equivalent: i32 = default_constructions_0.with(|rc| *rc.borrow());
    let first: Ptr<Mapped> = ({
        (*equivalent.borrow_mut()).subscript(equivalent_a.as_pointer(), || <Mapped>::default())
    });
    field!(first, value).write(31);
    let first_it: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> =
        Rc::new(RefCell::new(equivalent.as_pointer().with(
            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&equivalent_a.as_pointer()),
        )));
    let mut first_value: Ptr<Mapped> =
        ((*({ (*first_it.borrow()).iter_deref() }).upgrade().deref())
            .1
            .as_pointer());
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_equivalent + 1)) as i32))
            != 0
    };
    let second: Ptr<Mapped> = ({
        (*equivalent.borrow_mut()).subscript(equivalent_b.as_pointer(), || <Mapped>::default())
    });
    let mut reused: bool =
        (default_constructions_0.with(|rc| *rc.borrow()) == (before_equivalent + 1));
    ok = { ((ok as i32) & (reused as i32)) != 0 };
    ok = { ((ok as i32) & (((*equivalent.borrow()).len() == 1_usize) as i32)) != 0 };
    if reused {
        ok =
            {
                ((ok as i32)
                    & ((match (Rc::new(RefCell::new(
                        equivalent
                            .as_pointer()
                            .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.end()),
                    ))
                    .as_pointer(),)
                    {
                        (__tmp_3,) => ConvertibleTo::<bool>::convert_value(
                            WeaklyEqualityComparableWith::not_equal(
                                LvalueRef::<
                                    Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>,
                                >::bind(first_it.as_pointer()),
                                LvalueRef::<
                                    Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>,
                                >::bind((__tmp_3).clone()),
                            ),
                        ),
                    }) as i32))
                    != 0
            };
        ok = { ((ok as i32) & (({ (first).clone() } == { (second).clone() }) as i32)) != 0 };
        ok =
            {
                ((ok as i32)
                    & ((match (Rc::new(RefCell::new(equivalent.as_pointer().with(
                        |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| {
                            __m.find(&equivalent_a.as_pointer())
                        },
                    )))
                    .as_pointer(),)
                    {
                        (__tmp_4,) => {
                            ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                                LvalueRef::<
                                    Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>,
                                >::bind(first_it.as_pointer()),
                                LvalueRef::<
                                    Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>,
                                >::bind((__tmp_4).clone()),
                            ))
                        }
                    }) as i32))
                    != 0
            };
        ok =
            {
                ((ok as i32)
                    & ((match (Rc::new(RefCell::new(equivalent.as_pointer().with(
                        |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| {
                            __m.find(&equivalent_b.as_pointer())
                        },
                    )))
                    .as_pointer(),)
                    {
                        (__tmp_5,) => {
                            ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                                LvalueRef::<
                                    Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>,
                                >::bind(first_it.as_pointer()),
                                LvalueRef::<
                                    Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>,
                                >::bind((__tmp_5).clone()),
                            ))
                        }
                    }) as i32))
                    != 0
            };
        ok = {
            ((ok as i32)
                & (({
                    ((*({ (*first_it.borrow()).iter_deref() }).upgrade().deref())
                        .1
                        .as_pointer())
                } == { (first_value).clone() }) as i32))
                != 0
        };
        ok = {
            ((ok as i32)
                & (((({ (*first_it.borrow()).iter_deref() }).with(|__s| (*__s.1.borrow()).value)
                    == 31)
                    && (second.with(|__s| __s.value) == 31)) as i32))
                != 0
        };
        let mut equivalent_count: usize = 0_usize;
        'loop_: for entry in IterRange::new(
            equivalent
                .as_pointer()
                .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.begin()),
            equivalent
                .as_pointer()
                .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.end()),
        ) {
            let entry: Ptr<(Value<Key>, Value<Mapped>)> = entry.iter_deref();
            ok = {
                ((ok as i32)
                    & ((({ (*(*entry.upgrade().deref()).0.borrow()).order } == 3)
                        && ({ (*(*entry.upgrade().deref()).1.borrow()).value } == 31))
                        as i32))
                    != 0
            };
            equivalent_count.prefix_inc();
        }
        ok = { ((ok as i32) & ((equivalent_count == 1_usize) as i32)) != 0 };
    }
    ok = {
        ((ok as i32)
            & (!({ operator_eq_1(equivalent_a.as_pointer(), equivalent_b.as_pointer()) }) as i32))
            != 0
    };
    let later_key: Value<Key> = Rc::new(RefCell::new(Key {
        order: 4,
        identity: 10,
    }));
    let later: Ptr<Mapped> =
        ({ (*equivalent.borrow_mut()).subscript(later_key.as_pointer(), || <Mapped>::default()) });
    field!(later, value).write(41);
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_equivalent + 2)) as i32))
            != 0
    };
    ok = { ((ok as i32) & (((*equivalent.borrow()).len() == 2_usize) as i32)) != 0 };
    if reused {
        ok =
            {
                ((ok as i32)
                    & ((match (Rc::new(RefCell::new(equivalent.as_pointer().with(
                        |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| {
                            __m.find(&equivalent_a.as_pointer())
                        },
                    )))
                    .as_pointer(),)
                    {
                        (__tmp_6,) => {
                            ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                                LvalueRef::<
                                    Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>,
                                >::bind(first_it.as_pointer()),
                                LvalueRef::<
                                    Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>,
                                >::bind((__tmp_6).clone()),
                            ))
                        }
                    }) as i32))
                    != 0
            };
        ok = {
            ((ok as i32)
                & (({
                    ((*({ (*first_it.borrow()).iter_deref() }).upgrade().deref())
                        .1
                        .as_pointer())
                } == { (first_value).clone() }) as i32))
                != 0
        };
        ok = {
            ((ok as i32)
                & ((({ (*first_it.borrow()).iter_deref() }).with(|__s| (*__s.1.borrow()).value)
                    == 31) as i32))
                != 0
        };
    }
    let matching_a: Value<Key> = Rc::new(RefCell::new(Key {
        order: 5,
        identity: 5,
    }));
    let matching_b: Value<Key> = Rc::new(RefCell::new(Key {
        order: 5,
        identity: 5,
    }));
    let matching_c: Value<Key> = Rc::new(RefCell::new(Key {
        order: 6,
        identity: 6,
    }));
    let mut before_matching: i32 = default_constructions_0.with(|rc| *rc.borrow());
    let matching: Value<Map<Key, (Value<Key>, Value<Mapped>)>> = Rc::new(RefCell::new(Map::new()));
    let matched: Ptr<Mapped> =
        ({ (*matching.borrow_mut()).subscript(matching_a.as_pointer(), || <Mapped>::default()) });
    field!(matched, value).write(51);
    let matched_it: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> =
        Rc::new(RefCell::new(matching.as_pointer().with(
            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&matching_a.as_pointer()),
        )));
    let mut matched_value: Ptr<Mapped> =
        ((*({ (*matched_it.borrow()).iter_deref() }).upgrade().deref())
            .1
            .as_pointer());
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_matching + 1)) as i32))
            != 0
    };
    let matched_again: Ptr<Mapped> =
        ({ (*matching.borrow_mut()).subscript(matching_b.as_pointer(), || <Mapped>::default()) });
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_matching + 1)) as i32))
            != 0
    };
    ok = { ((ok as i32) & (((*matching.borrow()).len() == 1_usize) as i32)) != 0 };
    ok = { ((ok as i32) & (({ (matched).clone() } == { (matched_again).clone() }) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & ((match (Rc::new(RefCell::new(matching.as_pointer().with(
                |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&matching_b.as_pointer()),
            )))
            .as_pointer(),)
            {
                (__tmp_7,) => ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                    LvalueRef::<Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>>::bind(
                        matched_it.as_pointer(),
                    ),
                    LvalueRef::<Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>>::bind(
                        (__tmp_7).clone(),
                    ),
                )),
            }) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (({
                ((*({ (*matched_it.borrow()).iter_deref() }).upgrade().deref())
                    .1
                    .as_pointer())
            } == { (matched_value).clone() }) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((({ (*matched_it.borrow()).iter_deref() }).with(|__s| (*__s.1.borrow()).value) == 51)
                as i32))
            != 0
    };
    let other: Ptr<Mapped> =
        ({ (*matching.borrow_mut()).subscript(matching_c.as_pointer(), || <Mapped>::default()) });
    field!(other, value).write(61);
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_matching + 2)) as i32))
            != 0
    };
    ok = { ((ok as i32) & (((*matching.borrow()).len() == 2_usize) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & ((match (Rc::new(RefCell::new(matching.as_pointer().with(
                |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&matching_a.as_pointer()),
            )))
            .as_pointer(),)
            {
                (__tmp_8,) => ConvertibleTo::<bool>::convert_value(Cpp17EqualityComparable::equal(
                    LvalueRef::<Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>>::bind(
                        matched_it.as_pointer(),
                    ),
                    LvalueRef::<Const<BidirectionalIterator<(Value<Key>, Value<Mapped>)>>>::bind(
                        (__tmp_8).clone(),
                    ),
                )),
            }) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (({
                ((*({ (*matched_it.borrow()).iter_deref() }).upgrade().deref())
                    .1
                    .as_pointer())
            } == { (matched_value).clone() }) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((({ (*matched_it.borrow()).iter_deref() }).with(|__s| (*__s.1.borrow()).value) == 51)
                as i32))
            != 0
    };
    return if ok { 0 } else { 1 };
}
pub fn __cpp2rust_init_globals() {
    let _ = default_constructions_0.with(|_| ());
}
