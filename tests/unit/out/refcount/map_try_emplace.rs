extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static calls_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static made_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copies_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_3: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(CppRecord, Destructible, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, LvalueRef<Const<Item >>)]
#[constructor(constructor_4, RvalueRef<Item >)]
#[byte_size(4)]
pub struct Item {
    #[offset(0)]
    pub value: i32,
}
impl Item {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        PrefixIncrement::prefix_increment((made_1.with(|v| v.as_pointer())).bind_lvalue());
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<Item>>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        PrefixIncrement::prefix_increment((copies_2.with(|v| v.as_pointer())).bind_lvalue());
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<Item>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        PrefixIncrement::prefix_increment((moves_3.with(|v| v.as_pointer())).bind_lvalue());
        field!(other, value).write(-1_i32);
    }
}
impl Default for Item {
    fn default() -> Self {
        { Item { value: 0 } }
    }
}
pub fn argument_4(item: Ptr<Item>) -> Ptr<Item> {
    PrefixIncrement::prefix_increment((calls_0.with(|v| v.as_pointer())).bind_lvalue());
    return (item).clone();
}
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<i32 >, i32 )]
#[byte_size(4)]
pub struct RefItem {
    #[offset(0)]
    pub value: i32,
}
impl RefItem {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = counter.as_pointer();
        field!(this, value).write({
            {
                counter.with_mut(|__v| *__v = *__v + amount)
            };
            (counter.read())
        });
        PrefixIncrement::prefix_increment((made_1.with(|v| v.as_pointer())).bind_lvalue());
    }
}
impl Default for RefItem {
    fn default() -> Self {
        { RefItem { value: 0 } }
    }
}
pub fn reference_5(counter: Ptr<i32>) -> Ptr<i32> {
    PrefixIncrement::prefix_increment((calls_0.with(|v| v.as_pointer())).bind_lvalue());
    return (counter).clone();
}
thread_local!(
    pub static global_map_6: Value<Map<i32, (Value<i32>, Value<i32>)>> =
        Rc::new(RefCell::new(Map::new()));
);
thread_local!(
    pub static global_key_7: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static global_counter_8: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static seed_9: Value<i32> = Rc::new(RefCell::new({
        ({
            (*global_map_6.with(Value::clone).borrow_mut())
                .subscript(global_key_7.with(|v| v.as_pointer()), || 0_i32)
        })
        .write(10);
        0
    }));
);
thread_local!(
    pub static global_hit_10: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (PrefixIncrement::prefix_increment(
            (global_counter_8.with(|v| v.as_pointer())).bind_lvalue(),
        )
        .as_pointer(),)
        {
            (__tmp_0,) => {
                let (__it, __inserted) = Map::emplace(
                    global_map_6.with(|v| v.as_pointer()),
                    &global_key_7.with(|v| v.as_pointer()),
                    || {
                        (
                            Rc::new(RefCell::new(copy_constructed(
                                global_key_7.with(|v| v.as_pointer()).clone(),
                            ))),
                            Rc::new(RefCell::new((__tmp_0.read()))),
                        )
                    },
                );
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ok: bool = ((global_counter_8.with(|rc| *rc.borrow()) == 1)
        && (!(*(*global_hit_10.with(Value::clone).borrow()).1.borrow())))
        && ((*(*Indirection::indirection(
            ({ (*global_hit_10.with(Value::clone).borrow()).0.as_pointer() }).bind_lvalue_const(),
        )
        .as_pointer()
        .upgrade()
        .deref())
        .1
        .borrow())
            == 10);
    let rows: Value<i32> = Rc::new(RefCell::new(0));
    {
        let subset: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*subset.borrow()) < 8) {
            'for_body: {
                {
                    let key: Value<i32> = Rc::new(RefCell::new(0));
                    'loop_: while ((*key.borrow()) < 3) {
                        'for_body: {
                            {
                                let initial: Value<i32> = Rc::new(RefCell::new(0));
                                'loop_: while ((*initial.borrow()) < 3) {
                                    'for_body: {
                                        {
                                            let post: Value<i32> = Rc::new(RefCell::new(0));
                                            'loop_: while ((*post.borrow()) < 2) {
                                                'for_body: {
                                                    let m: Value<
                                                        Map<i32, (Value<i32>, Value<i32>)>,
                                                    > = Rc::new(RefCell::new(Map::new()));
                                                    let size: Value<i32> = Rc::new(RefCell::new(0));
                                                    {
                                                        let k: Value<i32> =
                                                            Rc::new(RefCell::new(0));
                                                        'loop_: while ((*k.borrow()) < 3) {
                                                            'for_body: {
                                                                if (((*subset.borrow())
                                                                    & (1 << (*k.borrow())))
                                                                    != 0)
                                                                {
                                                                    let __rhs =
                                                                        (10 + (*k.borrow()));
                                                                    ({
                                                                        (*m.borrow_mut()).subscript(
                                                                            k.as_pointer(),
                                                                            || 0_i32,
                                                                        )
                                                                    })
                                                                    .write(__rhs);
                                                                    PrefixIncrement::prefix_increment((size .as_pointer() ).bind_lvalue()) ;
                                                                }
                                                            }
                                                            PrefixIncrement::prefix_increment(
                                                                (k.as_pointer()).bind_lvalue(),
                                                            );
                                                        }
                                                    }
                                                    let counter: Value<i32> =
                                                        Rc::new(RefCell::new((*initial.borrow())));
                                                    let result: Value<(
                                                        Value<
                                                            BidirectionalIterator<(
                                                                Value<i32>,
                                                                Value<i32>,
                                                            )>,
                                                        >,
                                                        Value<bool>,
                                                    )> = Rc::new(RefCell::new({
                                                        let __tmp_2: Value<i32>;
                                                        if ((*post.borrow()) != 0) {
                                                            match ({
                                                                __tmp_2 = Rc::new(RefCell::new({
                                                                    let __v: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                                                    PostfixIncrement::postfix_increment(Ptr::clone(&__v.as_pointer()), (counter .as_pointer() ).bind_lvalue());
                                                                    Rc::try_unwrap(__v)
                                                                        .ok()
                                                                        .unwrap()
                                                                        .into_inner()
                                                                }));
                                                                __tmp_2.as_pointer()
                                                            },)
                                                            {
                                                                (__tmp_1,) => {
                                                                    let (__it, __inserted) =
                                                                        Map::emplace(
                                                                            m.as_pointer(),
                                                                            &key.as_pointer(),
                                                                            || {
                                                                                ( Rc::new(RefCell::new(copy_constructed(key .as_pointer() .clone()))), Rc::new(RefCell::new((__tmp_1.read()) )), )
                                                                            },
                                                                        );
                                                                    (
                                                                        Rc::new(RefCell::new(__it)),
                                                                        Rc::new(RefCell::new(
                                                                            __inserted,
                                                                        )),
                                                                    )
                                                                }
                                                            }
                                                        } else {
                                                            match (
                                                                PrefixIncrement::prefix_increment(
                                                                    (counter.as_pointer())
                                                                        .bind_lvalue(),
                                                                )
                                                                .as_pointer(),
                                                            ) {
                                                                (__tmp_3,) => {
                                                                    let (__it, __inserted) =
                                                                        Map::emplace(
                                                                            m.as_pointer(),
                                                                            &key.as_pointer(),
                                                                            || {
                                                                                ( Rc::new(RefCell::new(copy_constructed(key .as_pointer() .clone()))), Rc::new(RefCell::new((__tmp_3.read()) )), )
                                                                            },
                                                                        );
                                                                    (
                                                                        Rc::new(RefCell::new(__it)),
                                                                        Rc::new(RefCell::new(
                                                                            __inserted,
                                                                        )),
                                                                    )
                                                                }
                                                            }
                                                        }
                                                    }));
                                                    let mut hit: bool = (((*subset.borrow())
                                                        & (1 << (*key.borrow())))
                                                        != 0);
                                                    ok = {
                                                        ((ok as i32)
                                                            & (((*counter.borrow())
                                                                == ((*initial.borrow()) + 1))
                                                                as i32))
                                                            != 0
                                                    };
                                                    ok = {
                                                        ((ok as i32)
                                                            & ((((*(*result.borrow()).1.borrow())
                                                                as i32)
                                                                == (!(hit) as i32))
                                                                as i32))
                                                            != 0
                                                    };
                                                    let mut found : bool = match (Rc::new(RefCell::new(m .as_pointer() .with(|__m: &Map<i32 , (Value<i32 >, Value<i32 >)>| __m.find(&key .as_pointer() )) )).as_pointer(),) { (__tmp_4,) => { Cpp17EqualityComparable::is_equal((({ (*result.borrow()) .0 .as_pointer()  })).bind_lvalue_const(), ((__tmp_4 ).clone()).bind_lvalue_const()) } } ;
                                                    ok = { ((ok as i32) & (found as i32)) != 0 };
                                                    ok = {
                                                        ((ok as i32)
                                                            & (((*(*Indirection::indirection(
                                                                ({
                                                                    (*result.borrow())
                                                                        .0
                                                                        .as_pointer()
                                                                })
                                                                .bind_lvalue_const(),
                                                            )
                                                            .as_pointer()
                                                            .upgrade()
                                                            .deref())
                                                            .0
                                                            .borrow())
                                                                == (*key.borrow()))
                                                                as i32))
                                                            != 0
                                                    };
                                                    ok = {
                                                        ((ok as i32)
                                                            & (((*(*Indirection::indirection(
                                                                ({
                                                                    (*result.borrow())
                                                                        .0
                                                                        .as_pointer()
                                                                })
                                                                .bind_lvalue_const(),
                                                            )
                                                            .as_pointer()
                                                            .upgrade()
                                                            .deref())
                                                            .1
                                                            .borrow())
                                                                == (if hit {
                                                                    (10 + (*key.borrow()))
                                                                } else {
                                                                    ((*initial.borrow())
                                                                        + (!((*post.borrow()) != 0)
                                                                            as i32))
                                                                }))
                                                                as i32))
                                                            != 0
                                                    };
                                                    ok = {
                                                        ((ok as i32)
                                                            & (((*m.borrow()).len()
                                                                == (((*size.borrow())
                                                                    + (!(hit) as i32))
                                                                    as usize))
                                                                as i32))
                                                            != 0
                                                    };
                                                    PrefixIncrement::prefix_increment(
                                                        (rows.as_pointer()).bind_lvalue(),
                                                    );
                                                }
                                                PrefixIncrement::prefix_increment(
                                                    (post.as_pointer()).bind_lvalue(),
                                                );
                                            }
                                        }
                                    }
                                    PrefixIncrement::prefix_increment(
                                        (initial.as_pointer()).bind_lvalue(),
                                    );
                                }
                            }
                        }
                        PrefixIncrement::prefix_increment((key.as_pointer()).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((subset.as_pointer()).bind_lvalue());
        }
    }
    let items: Value<Map<i32, (Value<i32>, Value<Item>)>> = Rc::new(RefCell::new(Map::new()));
    let key: Value<i32> = Rc::new(RefCell::new(0));
    {
        let (__it, __inserted) = Map::emplace(items.as_pointer(), &key.as_pointer(), || {
            (
                Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                Rc::new(RefCell::new({
                    let __v: Value<Item> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Item::constructor_2(__v.as_pointer(), 10);
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })),
            )
        });
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    object!(source, Item::constructor_2(20));
    made_1.with(|rc| {
        *rc.borrow_mut() = {
            copies_2.with(|rc| {
                *rc.borrow_mut() = {
                    moves_3.with(|rc| *rc.borrow_mut() = 0);
                    moves_3.with(|rc| *rc.borrow())
                }
            });
            copies_2.with(|rc| *rc.borrow())
        }
    });
    let hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (({ argument_4(source.as_pointer()) }),) {
            (__tmp_5,) => {
                let (__it, __inserted) =
                    Map::emplace(items.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new({
                                let __v: Value<Item> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Item::constructor_3(
                                    __v.as_pointer(),
                                    LvalueRef::bind((__tmp_5).clone()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 1) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((!(*(*hit.borrow()).1.borrow()))
                && (Indirection::indirection(
                    ({ (*hit.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| (*__s.1.borrow()).value)
                    == 10)) as i32))
            != 0
    };
    let move_hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (({ argument_4(source.as_pointer()) }),) {
            (__tmp_6,) => {
                let (__it, __inserted) =
                    Map::emplace(items.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new({
                                let __v: Value<Item> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Item::constructor_4(
                                    __v.as_pointer(),
                                    RvalueRef::bind((__tmp_6).clone()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 2) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((!(*(*move_hit.borrow()).1.borrow())) && ({ (*source.borrow()).value } == 20))
                as i32))
            != 0
    };
    PrefixIncrement::prefix_increment((key.as_pointer()).bind_lvalue());
    let copied: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (({ argument_4(source.as_pointer()) }),) {
            (__tmp_7,) => {
                let (__it, __inserted) =
                    Map::emplace(items.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new({
                                let __v: Value<Item> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Item::constructor_3(
                                    __v.as_pointer(),
                                    LvalueRef::bind((__tmp_7).clone()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 3) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 1))
                && (moves_3.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((*(*copied.borrow()).1.borrow())
                && (Indirection::indirection(
                    ({ (*copied.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| (*__s.1.borrow()).value)
                    == 20)) as i32))
            != 0
    };
    PrefixIncrement::prefix_increment((key.as_pointer()).bind_lvalue());
    let moved: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (({ argument_4(source.as_pointer()) }),) {
            (__tmp_8,) => {
                let (__it, __inserted) =
                    Map::emplace(items.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new({
                                let __v: Value<Item> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Item::constructor_4(
                                    __v.as_pointer(),
                                    RvalueRef::bind((__tmp_8).clone()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 4) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 1))
                && (moves_3.with(|rc| *rc.borrow()) == 1)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((((*(*moved.borrow()).1.borrow())
                && (Indirection::indirection(
                    ({ (*moved.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| (*__s.1.borrow()).value)
                    == 20))
                && ({ (*source.borrow()).value } == -1_i32)) as i32))
            != 0
    };
    let refs: Value<Map<i32, (Value<i32>, Value<RefItem>)>> = Rc::new(RefCell::new(Map::new()));
    (*key.borrow_mut()) = 0;
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    {
        let (__it, __inserted) = Map::emplace(refs.as_pointer(), &key.as_pointer(), || {
            (
                Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                Rc::new(RefCell::new({
                    let __v: Value<RefItem> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    RefItem::constructor_2(
                        __v.as_pointer(),
                        LvalueRef::bind(counter.as_pointer()),
                        5,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })),
            )
        });
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    made_1.with(|rc| *rc.borrow_mut() = 0);
    let ref_hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<RefItem>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (({ reference_5(counter.as_pointer()) }),) {
            (__tmp_9,) => {
                let (__it, __inserted) = Map::emplace(refs.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<RefItem> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            RefItem::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_9).clone()),
                                2,
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 5) && ((*counter.borrow()) == 5))
                && (made_1.with(|rc| *rc.borrow()) == 0))
                && (!(*(*ref_hit.borrow()).1.borrow()))) as i32))
            != 0
    };
    PrefixIncrement::prefix_increment((key.as_pointer()).bind_lvalue());
    let ref_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<RefItem>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new(
        match (({ reference_5(counter.as_pointer()) }),) {
            (__tmp_10,) => {
                let (__it, __inserted) = Map::emplace(refs.as_pointer(), &key.as_pointer(), || {
                    (
                        Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                        Rc::new(RefCell::new({
                            let __v: Value<RefItem> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            RefItem::constructor_2(
                                __v.as_pointer(),
                                LvalueRef::bind((__tmp_10).clone()),
                                2,
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        })),
                    )
                });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        },
    ));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 6) && ((*counter.borrow()) == 7))
                && (made_1.with(|rc| *rc.borrow()) == 1))
                && (*(*ref_new.borrow()).1.borrow())) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((Indirection::indirection(
                ({ (*ref_hit.borrow()).0.as_pointer() }).bind_lvalue_const(),
            )
            .as_pointer()
            .with(|__s| (*__s.1.borrow()).value)
                == 5)
                && (Indirection::indirection(
                    ({ (*ref_new.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| (*__s.1.borrow()).value)
                    == 7)) as i32))
            != 0
    };
    (*key.borrow_mut()) = 0;
    made_1.with(|rc| {
        *rc.borrow_mut() = {
            copies_2.with(|rc| {
                *rc.borrow_mut() = {
                    moves_3.with(|rc| *rc.borrow_mut() = 0);
                    moves_3.with(|rc| *rc.borrow())
                }
            });
            copies_2.with(|rc| *rc.borrow())
        }
    });
    let temporary_hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __tmp_12: Value<Item> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            Item::constructor_2(__tmp_12.as_pointer(), 30);
            __tmp_12.as_pointer()
        },)
        {
            (__tmp_11,) => {
                let (__it, __inserted) =
                    Map::emplace(items.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new({
                                let __v: Value<Item> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Item::constructor_4(
                                    __v.as_pointer(),
                                    RvalueRef::bind((__tmp_11).clone()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    ok = {
        ((ok as i32)
            & (((((made_1.with(|rc| *rc.borrow()) == 1)
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 0))
                && (!(*(*temporary_hit.borrow()).1.borrow()))) as i32))
            != 0
    };
    PrefixIncrement::prefix_increment((key.as_pointer()).bind_lvalue());
    PrefixIncrement::prefix_increment((key.as_pointer()).bind_lvalue());
    PrefixIncrement::prefix_increment((key.as_pointer()).bind_lvalue());
    let temporary_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __tmp_14: Value<Item> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            Item::constructor_2(__tmp_14.as_pointer(), 40);
            __tmp_14.as_pointer()
        },)
        {
            (__tmp_13,) => {
                let (__it, __inserted) =
                    Map::emplace(items.as_pointer(), &key.as_pointer(), || {
                        (
                            Rc::new(RefCell::new(copy_constructed(key.as_pointer().clone()))),
                            Rc::new(RefCell::new({
                                let __v: Value<Item> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                Item::constructor_4(
                                    __v.as_pointer(),
                                    RvalueRef::bind((__tmp_13).clone()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            })),
                        )
                    });
                (
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                )
            }
        }
    }));
    ok = {
        ((ok as i32)
            & (((((made_1.with(|rc| *rc.borrow()) == 2)
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 1))
                && (*(*temporary_new.borrow()).1.borrow())) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((Indirection::indirection(
                ({ (*temporary_new.borrow()).0.as_pointer() }).bind_lvalue_const(),
            )
            .as_pointer()
            .with(|__s| (*__s.1.borrow()).value)
                == 40) as i32))
            != 0
    };
    printf!(
        b"%d %d %d %d %d\n",
        (*rows.borrow()),
        calls_0.with(|rc| *rc.borrow()),
        made_1.with(|rc| *rc.borrow()),
        copies_2.with(|rc| *rc.borrow()),
        moves_3.with(|rc| *rc.borrow())
    );
    return if ok { 0 } else { 1 };
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_0.with(|_| ());
    let _ = made_1.with(|_| ());
    let _ = copies_2.with(|_| ());
    let _ = moves_3.with(|_| ());
    let _ = global_map_6.with(|_| ());
    let _ = global_key_7.with(|_| ());
    let _ = global_counter_8.with(|_| ());
    let _ = seed_9.with(|_| ());
    let _ = global_hit_10.with(|_| ());
}
