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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Key {
    #[offset(0)]
    pub order: i32,
    #[offset(4)]
    pub identity: i32,
}
operators!(
    Key,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_1(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            operator_lt_2(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn operator_lt_2(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.order) } < { b.with(|__s| __s.order) });
}
pub fn operator_eq_1(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.identity) } == { b.with(|__s| __s.identity) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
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
        ((ok as i32)
            & (({
                operator_eq_1(
                    LvalueRef::bind(distinct_a.as_pointer()),
                    LvalueRef::bind(distinct_b.as_pointer()),
                )
            }) as i32))
            != 0
    };
    object!(
        distinct,
        (Map<Key, (Value<Key>, Value<Mapped>)>),
        |distinct| (distinct.clone()).write(Map::new())
    );
    let a: Ptr<Mapped> = ({
        (*distinct.borrow_mut()).subscript((distinct_a.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    });
    field!(a, value).write(11);
    object!(
        a_it,
        (BidirectionalIterator<(Value<Key>, Value<Mapped>)>),
        |a_it| (a_it.clone()).write((distinct.as_pointer()).with(
            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&(distinct_a.as_pointer()))
        ))
    );
    let mut a_value: Ptr<Mapped> = {
        temporary!(__tmp_0: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((*(temporary!(
            __tmp_0,
            (__tmp_0.as_pointer()).write(
                Indirection::indirection((a_it.as_pointer()).bind_lvalue_const()).as_pointer()
            )
        )
        .read())
        .upgrade()
        .deref())
        .1
        .as_pointer())
    };
    ok = { ((ok as i32) & ((default_constructions_0.with(|rc| *rc.borrow()) == 1) as i32)) != 0 };
    let b: Ptr<Mapped> = ({
        (*distinct.borrow_mut()).subscript((distinct_b.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    });
    field!(b, value).write(22);
    object!(
        b_it,
        (BidirectionalIterator<(Value<Key>, Value<Mapped>)>),
        |b_it| (b_it.clone()).write((distinct.as_pointer()).with(
            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&(distinct_b.as_pointer()))
        ))
    );
    ok = { ((ok as i32) & ((default_constructions_0.with(|rc| *rc.borrow()) == 2) as i32)) != 0 };
    {
        temporary!(__tmp_1: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((temporary!(
                    __tmp_1,
                    (__tmp_1.as_pointer()).write((*distinct.borrow()).len())
                )
                .read())
                    == 2_usize) as i32))
                != 0
        }
    };
    ok = { ((ok as i32) & (({ (a).clone() } != { (b).clone() }) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & (((a.with(|__s| __s.value) == 11) && (b.with(|__s| __s.value) == 22)) as i32))
            != 0
    };
    {
        temporary!(__tmp_2: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (a_it.as_pointer()).bind_lvalue_const(),
                    (temporary!(
                        __tmp_2,
                        (__tmp_2.as_pointer()).write((distinct.as_pointer()).with(
                            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| {
                                __m.find(&(distinct_a.as_pointer()))
                            }
                        ))
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        }
    };
    {
        temporary!(__tmp_3: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (b_it.as_pointer()).bind_lvalue_const(),
                    (temporary!(
                        __tmp_3,
                        (__tmp_3.as_pointer()).write((distinct.as_pointer()).with(
                            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| {
                                __m.find(&(distinct_b.as_pointer()))
                            }
                        ))
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        }
    };
    {
        temporary!(__tmp_4: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & ((NotEqualComparable::is_not_equal(
                    (b_it.as_pointer()).bind_lvalue_const(),
                    (temporary!(
                        __tmp_4,
                        (__tmp_4.as_pointer()).write(
                            (distinct.as_pointer())
                                .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.end())
                        )
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        }
    };
    {
        temporary!(__tmp_5: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (({
                    ((*(temporary!(
                        __tmp_5,
                        (__tmp_5.as_pointer()).write(
                            Indirection::indirection((a_it.as_pointer()).bind_lvalue_const())
                                .as_pointer()
                        )
                    )
                    .read())
                    .upgrade()
                    .deref())
                    .1
                    .as_pointer())
                } == { (a_value).clone() }) as i32))
                != 0
        }
    };
    {
        temporary!(__tmp_6: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((temporary!(
                    __tmp_6,
                    (__tmp_6.as_pointer()).write(
                        Indirection::indirection((a_it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .with(|__s| (*(__s).1.borrow()).value)
                    == 11) as i32))
                != 0
        }
    };
    ok = {
        ((ok as i32)
            & (({
                operator_eq_1(
                    LvalueRef::bind(distinct_a.as_pointer()),
                    LvalueRef::bind(distinct_b.as_pointer()),
                )
            }) as i32))
            != 0
    };
    let mut distinct_count: usize = 0_usize;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<Key>, Value<Mapped>)>),
            |__begin1| (__begin1.clone()).write(
                (distinct.as_pointer())
                    .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<Key>, Value<Mapped>)>),
            |__end1| (__end1.clone()).write(
                (distinct.as_pointer())
                    .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let entry: Ptr<(Value<Key>, Value<Mapped>)> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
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
            & (!({
                operator_eq_1(
                    LvalueRef::bind(equivalent_a.as_pointer()),
                    LvalueRef::bind(equivalent_b.as_pointer()),
                )
            }) as i32))
            != 0
    };
    object!(
        equivalent,
        (Map<Key, (Value<Key>, Value<Mapped>)>),
        |equivalent| (equivalent.clone()).write(Map::new())
    );
    let mut before_equivalent: i32 = default_constructions_0.with(|rc| *rc.borrow());
    let first: Ptr<Mapped> = ({
        (*equivalent.borrow_mut()).subscript((equivalent_a.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    });
    field!(first, value).write(31);
    object!(
        first_it,
        (BidirectionalIterator<(Value<Key>, Value<Mapped>)>),
        |first_it| (first_it.clone()).write((equivalent.as_pointer()).with(
            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&(equivalent_a.as_pointer()))
        ))
    );
    let mut first_value: Ptr<Mapped> = {
        temporary!(__tmp_7: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((*(temporary!(
            __tmp_7,
            (__tmp_7.as_pointer()).write(
                Indirection::indirection((first_it.as_pointer()).bind_lvalue_const()).as_pointer()
            )
        )
        .read())
        .upgrade()
        .deref())
        .1
        .as_pointer())
    };
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_equivalent + 1)) as i32))
            != 0
    };
    let second: Ptr<Mapped> = ({
        (*equivalent.borrow_mut()).subscript((equivalent_b.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    });
    let mut reused: bool =
        (default_constructions_0.with(|rc| *rc.borrow()) == (before_equivalent + 1));
    ok = { ((ok as i32) & (reused as i32)) != 0 };
    {
        temporary!(__tmp_8: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((temporary!(
                    __tmp_8,
                    (__tmp_8.as_pointer()).write((*equivalent.borrow()).len())
                )
                .read())
                    == 1_usize) as i32))
                != 0
        }
    };
    if reused {
        {
            temporary!(__tmp_9: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ok = {
                ((ok as i32)
                    & ((NotEqualComparable::is_not_equal(
                        (first_it.as_pointer()).bind_lvalue_const(),
                        (temporary!(
                            __tmp_9,
                            (__tmp_9.as_pointer()).write(
                                (equivalent.as_pointer())
                                    .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.end())
                            )
                        ))
                        .bind_lvalue_const(),
                    )) as i32))
                    != 0
            }
        };
        ok = { ((ok as i32) & (({ (first).clone() } == { (second).clone() }) as i32)) != 0 };
        {
            temporary!(__tmp_10: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ok = {
                ((ok as i32)
                    & ((Cpp17EqualityComparable::is_equal(
                        (first_it.as_pointer()).bind_lvalue_const(),
                        (temporary!(
                            __tmp_10,
                            (__tmp_10.as_pointer()).write((equivalent.as_pointer()).with(
                                |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| {
                                    __m.find(&(equivalent_a.as_pointer()))
                                }
                            ))
                        ))
                        .bind_lvalue_const(),
                    )) as i32))
                    != 0
            }
        };
        {
            temporary!(__tmp_11: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ok = {
                ((ok as i32)
                    & ((Cpp17EqualityComparable::is_equal(
                        (first_it.as_pointer()).bind_lvalue_const(),
                        (temporary!(
                            __tmp_11,
                            (__tmp_11.as_pointer()).write((equivalent.as_pointer()).with(
                                |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| {
                                    __m.find(&(equivalent_b.as_pointer()))
                                }
                            ))
                        ))
                        .bind_lvalue_const(),
                    )) as i32))
                    != 0
            }
        };
        {
            temporary!(__tmp_12: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ok = {
                ((ok as i32)
                    & (({
                        ((*(temporary!(
                            __tmp_12,
                            (__tmp_12.as_pointer()).write(
                                Indirection::indirection(
                                    (first_it.as_pointer()).bind_lvalue_const()
                                )
                                .as_pointer()
                            )
                        )
                        .read())
                        .upgrade()
                        .deref())
                        .1
                        .as_pointer())
                    } == { (first_value).clone() }) as i32))
                    != 0
            }
        };
        {
            temporary!(__tmp_13: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ok = {
                ((ok as i32)
                    & ((((temporary!(
                        __tmp_13,
                        (__tmp_13.as_pointer()).write(
                            Indirection::indirection((first_it.as_pointer()).bind_lvalue_const())
                                .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| (*(__s).1.borrow()).value)
                        == 31)
                        && (second.with(|__s| __s.value) == 31)) as i32))
                    != 0
            }
        };
        let mut equivalent_count: usize = 0_usize;
        {
            object!(
                __begin2,
                (BidirectionalIterator<(Value<Key>, Value<Mapped>)>),
                |__begin2| (__begin2.clone()).write(
                    (equivalent.as_pointer())
                        .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.begin())
                )
            );
            object!(
                __end2,
                (BidirectionalIterator<(Value<Key>, Value<Mapped>)>),
                |__end2| (__end2.clone()).write(
                    (equivalent.as_pointer())
                        .with(|__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.end())
                )
            );
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let entry: Ptr<(Value<Key>, Value<Mapped>)> =
                    Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                        .as_pointer();
                ok = {
                    ((ok as i32)
                        & ((({ (*(*entry.upgrade().deref()).0.borrow()).order } == 3)
                            && ({ (*(*entry.upgrade().deref()).1.borrow()).value } == 31))
                            as i32))
                        != 0
                };
                equivalent_count.prefix_inc();
            }
        }
        ok = { ((ok as i32) & ((equivalent_count == 1_usize) as i32)) != 0 };
    }
    ok = {
        ((ok as i32)
            & (!({
                operator_eq_1(
                    LvalueRef::bind(equivalent_a.as_pointer()),
                    LvalueRef::bind(equivalent_b.as_pointer()),
                )
            }) as i32))
            != 0
    };
    let later_key: Value<Key> = Rc::new(RefCell::new(Key {
        order: 4,
        identity: 10,
    }));
    let later: Ptr<Mapped> = ({
        (*equivalent.borrow_mut())
            .subscript((later_key.as_pointer()), || <Mapped>::default_constructed())
    });
    field!(later, value).write(41);
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_equivalent + 2)) as i32))
            != 0
    };
    {
        temporary!(__tmp_14: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((temporary!(
                    __tmp_14,
                    (__tmp_14.as_pointer()).write((*equivalent.borrow()).len())
                )
                .read())
                    == 2_usize) as i32))
                != 0
        }
    };
    if reused {
        {
            temporary!(__tmp_15: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ok = {
                ((ok as i32)
                    & ((Cpp17EqualityComparable::is_equal(
                        (first_it.as_pointer()).bind_lvalue_const(),
                        (temporary!(
                            __tmp_15,
                            (__tmp_15.as_pointer()).write((equivalent.as_pointer()).with(
                                |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| {
                                    __m.find(&(equivalent_a.as_pointer()))
                                }
                            ))
                        ))
                        .bind_lvalue_const(),
                    )) as i32))
                    != 0
            }
        };
        {
            temporary!(__tmp_16: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ok = {
                ((ok as i32)
                    & (({
                        ((*(temporary!(
                            __tmp_16,
                            (__tmp_16.as_pointer()).write(
                                Indirection::indirection(
                                    (first_it.as_pointer()).bind_lvalue_const()
                                )
                                .as_pointer()
                            )
                        )
                        .read())
                        .upgrade()
                        .deref())
                        .1
                        .as_pointer())
                    } == { (first_value).clone() }) as i32))
                    != 0
            }
        };
        {
            temporary!(__tmp_17: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ok = {
                ((ok as i32)
                    & (((temporary!(
                        __tmp_17,
                        (__tmp_17.as_pointer()).write(
                            Indirection::indirection((first_it.as_pointer()).bind_lvalue_const())
                                .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| (*(__s).1.borrow()).value)
                        == 31) as i32))
                    != 0
            }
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
    object!(
        matching,
        (Map<Key, (Value<Key>, Value<Mapped>)>),
        |matching| (matching.clone()).write(Map::new())
    );
    let matched: Ptr<Mapped> = ({
        (*matching.borrow_mut()).subscript((matching_a.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    });
    field!(matched, value).write(51);
    object!(
        matched_it,
        (BidirectionalIterator<(Value<Key>, Value<Mapped>)>),
        |matched_it| (matched_it.clone()).write((matching.as_pointer()).with(
            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| __m.find(&(matching_a.as_pointer()))
        ))
    );
    let mut matched_value: Ptr<Mapped> = {
        temporary!(__tmp_18: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((*(temporary!(
            __tmp_18,
            (__tmp_18.as_pointer()).write(
                Indirection::indirection((matched_it.as_pointer()).bind_lvalue_const())
                    .as_pointer()
            )
        )
        .read())
        .upgrade()
        .deref())
        .1
        .as_pointer())
    };
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_matching + 1)) as i32))
            != 0
    };
    let matched_again: Ptr<Mapped> = ({
        (*matching.borrow_mut()).subscript((matching_b.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    });
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_matching + 1)) as i32))
            != 0
    };
    {
        temporary!(__tmp_19: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((temporary!(
                    __tmp_19,
                    (__tmp_19.as_pointer()).write((*matching.borrow()).len())
                )
                .read())
                    == 1_usize) as i32))
                != 0
        }
    };
    ok = { ((ok as i32) & (({ (matched).clone() } == { (matched_again).clone() }) as i32)) != 0 };
    {
        temporary!(__tmp_20: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (matched_it.as_pointer()).bind_lvalue_const(),
                    (temporary!(
                        __tmp_20,
                        (__tmp_20.as_pointer()).write((matching.as_pointer()).with(
                            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| {
                                __m.find(&(matching_b.as_pointer()))
                            }
                        ))
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        }
    };
    {
        temporary!(__tmp_21: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (({
                    ((*(temporary!(
                        __tmp_21,
                        (__tmp_21.as_pointer()).write(
                            Indirection::indirection((matched_it.as_pointer()).bind_lvalue_const())
                                .as_pointer()
                        )
                    )
                    .read())
                    .upgrade()
                    .deref())
                    .1
                    .as_pointer())
                } == { (matched_value).clone() }) as i32))
                != 0
        }
    };
    {
        temporary!(__tmp_22: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((temporary!(
                    __tmp_22,
                    (__tmp_22.as_pointer()).write(
                        Indirection::indirection((matched_it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .with(|__s| (*(__s).1.borrow()).value)
                    == 51) as i32))
                != 0
        }
    };
    let other: Ptr<Mapped> = ({
        (*matching.borrow_mut()).subscript((matching_c.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    });
    field!(other, value).write(61);
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_matching + 2)) as i32))
            != 0
    };
    {
        temporary!(__tmp_23: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((temporary!(
                    __tmp_23,
                    (__tmp_23.as_pointer()).write((*matching.borrow()).len())
                )
                .read())
                    == 2_usize) as i32))
                != 0
        }
    };
    {
        temporary!(__tmp_24: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (matched_it.as_pointer()).bind_lvalue_const(),
                    (temporary!(
                        __tmp_24,
                        (__tmp_24.as_pointer()).write((matching.as_pointer()).with(
                            |__m: &Map<Key, (Value<Key>, Value<Mapped>)>| {
                                __m.find(&(matching_a.as_pointer()))
                            }
                        ))
                    ))
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        }
    };
    {
        temporary!(__tmp_25: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (({
                    ((*(temporary!(
                        __tmp_25,
                        (__tmp_25.as_pointer()).write(
                            Indirection::indirection((matched_it.as_pointer()).bind_lvalue_const())
                                .as_pointer()
                        )
                    )
                    .read())
                    .upgrade()
                    .deref())
                    .1
                    .as_pointer())
                } == { (matched_value).clone() }) as i32))
                != 0
        }
    };
    {
        temporary!(__tmp_26: Value<Ptr< (Value<Key>, Value<Mapped>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((temporary!(
                    __tmp_26,
                    (__tmp_26.as_pointer()).write(
                        Indirection::indirection((matched_it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                    )
                )
                .read())
                .with(|__s| (*(__s).1.borrow()).value)
                    == 51) as i32))
                != 0
        }
    };
    return if ok { 0 } else { 1 };
}
pub fn __cpp2rust_init_globals() {
    let _ = default_constructions_0.with(|_| ());
}
