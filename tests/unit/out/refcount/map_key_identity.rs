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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Key {
    #[offset(0)]
    pub order: i32,
    #[offset(4)]
    pub identity: i32,
}
pub fn operator_lt_1(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.order) } < { b.with(|__s| __s.order) });
}
pub fn operator_eq_2(a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.identity) } == { b.with(|__s| __s.identity) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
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
            & ((operator_eq_2(
                LvalueRef::bind(distinct_a.as_pointer()),
                LvalueRef::bind(distinct_b.as_pointer()),
            )) as i32))
            != 0
    };
    let distinct: Value<Map<Key, (Value<Key>, Value<Mapped>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_distinct = DestroyGuard::new(&distinct);
    let a: Ptr<Mapped> = ({
        (*distinct.borrow_mut()).subscript((distinct_a.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    })
    .as_pointer();
    field!(a, value).write(11);
    let a_it: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> = Rc::new(RefCell::new(
        Map::find((distinct.as_pointer()), &(distinct_a.as_pointer())),
    ));
    let mut a_value: Ptr<Mapped> = (({
        (*Indirection::indirection((a_it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref())
        .1
        .as_pointer()
        .bind_lvalue_const()
    })
    .as_pointer());
    ok = { ((ok as i32) & ((default_constructions_0.with(|rc| *rc.borrow()) == 1) as i32)) != 0 };
    let b: Ptr<Mapped> = ({
        (*distinct.borrow_mut()).subscript((distinct_b.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    })
    .as_pointer();
    field!(b, value).write(22);
    let b_it: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> = Rc::new(RefCell::new(
        Map::find((distinct.as_pointer()), &(distinct_b.as_pointer())),
    ));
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
            & ((Cpp17EqualityComparable::is_equal(
                (a_it.as_pointer()).bind_lvalue_const(),
                ((Rc::new(RefCell::new(Map::find(
                    (distinct.as_pointer()),
                    &(distinct_a.as_pointer()),
                ))))
                .as_pointer())
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (b_it.as_pointer()).bind_lvalue_const(),
                ((Rc::new(RefCell::new(Map::find(
                    (distinct.as_pointer()),
                    &(distinct_b.as_pointer()),
                ))))
                .as_pointer())
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((NotEqualComparable::is_not_equal(
                (b_it.as_pointer()).bind_lvalue_const(),
                ((Rc::new(RefCell::new(Map::end((distinct.as_pointer()))))).as_pointer())
                    .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (({
                (({
                    (*Indirection::indirection((a_it.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .1
                    .as_pointer()
                    .bind_lvalue_const()
                })
                .as_pointer())
            } == { (a_value).clone() }) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((Indirection::indirection((a_it.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .with(|__s| {
                    (*((__s).1.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .value
                })
                == 11) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((operator_eq_2(
                LvalueRef::bind(distinct_a.as_pointer()),
                LvalueRef::bind(distinct_b.as_pointer()),
            )) as i32))
            != 0
    };
    let mut distinct_count: usize = 0_usize;
    {
        let __begin1: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> =
            Rc::new(RefCell::new(Map::begin((distinct.as_pointer()))));
        let __end1: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> =
            Rc::new(RefCell::new(Map::end((distinct.as_pointer()))));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let entry: Ptr<(Value<Key>, Value<Mapped>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            if (distinct_count == 0_usize) {
                ok = {
                    ((ok as i32)
                        & (((({
                            (*entry.upgrade().deref())
                                .0
                                .as_pointer()
                                .bind_lvalue_const()
                        })
                        .as_pointer()
                        .with(|__s| __s.order)
                            == 1)
                            && (({
                                (*entry.upgrade().deref())
                                    .1
                                    .as_pointer()
                                    .bind_lvalue_const()
                            })
                            .as_pointer()
                            .with(|__s| __s.value)
                                == 11)) as i32))
                        != 0
                };
            } else if (distinct_count == 1_usize) {
                ok = {
                    ((ok as i32)
                        & (((({
                            (*entry.upgrade().deref())
                                .0
                                .as_pointer()
                                .bind_lvalue_const()
                        })
                        .as_pointer()
                        .with(|__s| __s.order)
                            == 2)
                            && (({
                                (*entry.upgrade().deref())
                                    .1
                                    .as_pointer()
                                    .bind_lvalue_const()
                            })
                            .as_pointer()
                            .with(|__s| __s.value)
                                == 22)) as i32))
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
                operator_eq_2(
                    LvalueRef::bind(equivalent_a.as_pointer()),
                    LvalueRef::bind(equivalent_b.as_pointer()),
                )
            }) as i32))
            != 0
    };
    let equivalent: Value<Map<Key, (Value<Key>, Value<Mapped>)>> =
        Rc::new(RefCell::new(Map::new()));
    let _dtor_equivalent = DestroyGuard::new(&equivalent);
    let mut before_equivalent: i32 = default_constructions_0.with(|rc| *rc.borrow());
    let first: Ptr<Mapped> = ({
        (*equivalent.borrow_mut()).subscript((equivalent_a.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    })
    .as_pointer();
    field!(first, value).write(31);
    let first_it: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> =
        Rc::new(RefCell::new(Map::find(
            (equivalent.as_pointer()),
            &(equivalent_a.as_pointer()),
        )));
    let mut first_value: Ptr<Mapped> = (({
        (*Indirection::indirection((first_it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref())
        .1
        .as_pointer()
        .bind_lvalue_const()
    })
    .as_pointer());
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_equivalent + 1)) as i32))
            != 0
    };
    let second: Ptr<Mapped> = ({
        (*equivalent.borrow_mut()).subscript((equivalent_b.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    })
    .as_pointer();
    let mut reused: bool =
        (default_constructions_0.with(|rc| *rc.borrow()) == (before_equivalent + 1));
    ok = { ((ok as i32) & (reused as i32)) != 0 };
    ok = { ((ok as i32) & (((*equivalent.borrow()).len() == 1_usize) as i32)) != 0 };
    if reused {
        ok = {
            ((ok as i32)
                & ((NotEqualComparable::is_not_equal(
                    (first_it.as_pointer()).bind_lvalue_const(),
                    ((Rc::new(RefCell::new(Map::end((equivalent.as_pointer()))))).as_pointer())
                        .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        ok = { ((ok as i32) & (({ (first).clone() } == { (second).clone() }) as i32)) != 0 };
        ok = {
            ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (first_it.as_pointer()).bind_lvalue_const(),
                    ((Rc::new(RefCell::new(Map::find(
                        (equivalent.as_pointer()),
                        &(equivalent_a.as_pointer()),
                    ))))
                    .as_pointer())
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        ok = {
            ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (first_it.as_pointer()).bind_lvalue_const(),
                    ((Rc::new(RefCell::new(Map::find(
                        (equivalent.as_pointer()),
                        &(equivalent_b.as_pointer()),
                    ))))
                    .as_pointer())
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        ok = {
            ((ok as i32)
                & (({
                    (({
                        (*Indirection::indirection((first_it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .1
                        .as_pointer()
                        .bind_lvalue_const()
                    })
                    .as_pointer())
                } == { (first_value).clone() }) as i32))
                != 0
        };
        ok = {
            ((ok as i32)
                & (((Indirection::indirection((first_it.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .with(|__s| {
                        (*((__s).1.as_pointer().bind_lvalue_const())
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .value
                    })
                    == 31)
                    && (second.with(|__s| __s.value) == 31)) as i32))
                != 0
        };
        let mut equivalent_count: usize = 0_usize;
        {
            let __begin2: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> =
                Rc::new(RefCell::new(Map::begin((equivalent.as_pointer()))));
            let __end2: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> =
                Rc::new(RefCell::new(Map::end((equivalent.as_pointer()))));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let entry: Ptr<(Value<Key>, Value<Mapped>)> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                ok = {
                    ((ok as i32)
                        & (((({
                            (*entry.upgrade().deref())
                                .0
                                .as_pointer()
                                .bind_lvalue_const()
                        })
                        .as_pointer()
                        .with(|__s| __s.order)
                            == 3)
                            && (({
                                (*entry.upgrade().deref())
                                    .1
                                    .as_pointer()
                                    .bind_lvalue_const()
                            })
                            .as_pointer()
                            .with(|__s| __s.value)
                                == 31)) as i32))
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
                operator_eq_2(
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
    })
    .as_pointer();
    field!(later, value).write(41);
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_equivalent + 2)) as i32))
            != 0
    };
    ok = { ((ok as i32) & (((*equivalent.borrow()).len() == 2_usize) as i32)) != 0 };
    if reused {
        ok = {
            ((ok as i32)
                & ((Cpp17EqualityComparable::is_equal(
                    (first_it.as_pointer()).bind_lvalue_const(),
                    ((Rc::new(RefCell::new(Map::find(
                        (equivalent.as_pointer()),
                        &(equivalent_a.as_pointer()),
                    ))))
                    .as_pointer())
                    .bind_lvalue_const(),
                )) as i32))
                != 0
        };
        ok = {
            ((ok as i32)
                & (({
                    (({
                        (*Indirection::indirection((first_it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .1
                        .as_pointer()
                        .bind_lvalue_const()
                    })
                    .as_pointer())
                } == { (first_value).clone() }) as i32))
                != 0
        };
        ok = {
            ((ok as i32)
                & ((Indirection::indirection((first_it.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .with(|__s| {
                        (*((__s).1.as_pointer().bind_lvalue_const())
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .value
                    })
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
    let _dtor_matching = DestroyGuard::new(&matching);
    let matched: Ptr<Mapped> = ({
        (*matching.borrow_mut()).subscript((matching_a.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    })
    .as_pointer();
    field!(matched, value).write(51);
    let matched_it: Value<BidirectionalIterator<(Value<Key>, Value<Mapped>)>> =
        Rc::new(RefCell::new(Map::find(
            (matching.as_pointer()),
            &(matching_a.as_pointer()),
        )));
    let mut matched_value: Ptr<Mapped> = (({
        (*Indirection::indirection((matched_it.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref())
        .1
        .as_pointer()
        .bind_lvalue_const()
    })
    .as_pointer());
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_matching + 1)) as i32))
            != 0
    };
    let matched_again: Ptr<Mapped> = ({
        (*matching.borrow_mut()).subscript((matching_b.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    })
    .as_pointer();
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_matching + 1)) as i32))
            != 0
    };
    ok = { ((ok as i32) & (((*matching.borrow()).len() == 1_usize) as i32)) != 0 };
    ok = { ((ok as i32) & (({ (matched).clone() } == { (matched_again).clone() }) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (matched_it.as_pointer()).bind_lvalue_const(),
                ((Rc::new(RefCell::new(Map::find(
                    (matching.as_pointer()),
                    &(matching_b.as_pointer()),
                ))))
                .as_pointer())
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (({
                (({
                    (*Indirection::indirection((matched_it.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .1
                    .as_pointer()
                    .bind_lvalue_const()
                })
                .as_pointer())
            } == { (matched_value).clone() }) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((Indirection::indirection((matched_it.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .with(|__s| {
                    (*((__s).1.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .value
                })
                == 51) as i32))
            != 0
    };
    let other: Ptr<Mapped> = ({
        (*matching.borrow_mut()).subscript((matching_c.as_pointer()), || {
            <Mapped>::default_constructed()
        })
    })
    .as_pointer();
    field!(other, value).write(61);
    ok = {
        ((ok as i32)
            & ((default_constructions_0.with(|rc| *rc.borrow()) == (before_matching + 2)) as i32))
            != 0
    };
    ok = { ((ok as i32) & (((*matching.borrow()).len() == 2_usize) as i32)) != 0 };
    ok = {
        ((ok as i32)
            & ((Cpp17EqualityComparable::is_equal(
                (matched_it.as_pointer()).bind_lvalue_const(),
                ((Rc::new(RefCell::new(Map::find(
                    (matching.as_pointer()),
                    &(matching_a.as_pointer()),
                ))))
                .as_pointer())
                .bind_lvalue_const(),
            )) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (({
                (({
                    (*Indirection::indirection((matched_it.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .1
                    .as_pointer()
                    .bind_lvalue_const()
                })
                .as_pointer())
            } == { (matched_value).clone() }) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((Indirection::indirection((matched_it.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .with(|__s| {
                    (*((__s).1.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .value
                })
                == 51) as i32))
            != 0
    };
    return if ok { 0 } else { 1 };
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Key {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ operator_lt_1(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Key {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for Mapped {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        Mapped::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Key {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = default_constructions_0.with(|_| ());
}
