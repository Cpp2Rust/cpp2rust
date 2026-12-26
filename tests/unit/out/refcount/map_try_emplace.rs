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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
        (*made_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<Item>>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        (*copies_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<Item>) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        (*moves_3.with(Value::clone).borrow_mut()).prefix_inc();
        field!(other, value).write(-1_i32);
    }
}
impl Default for Item {
    fn default() -> Self {
        { Item { value: 0 } }
    }
}
pub fn argument_4(item: LvalueRef<Item>) -> LvalueRef<Item> {
    let item = item.as_pointer();
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((item).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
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
        (*made_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Default for RefItem {
    fn default() -> Self {
        { RefItem { value: 0 } }
    }
}
pub fn reference_5(counter: LvalueRef<i32>) -> LvalueRef<i32> {
    let counter = counter.as_pointer();
    (*calls_0.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((counter).clone());
}
thread_local!(
    pub static global_map_6: Value<Map<i32, (Value<i32>, Value<i32>)>> = {
        let __static: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_map_6.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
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
                .subscript((global_key_7.with(|v| v.as_pointer())), || 0_i32)
        })
        .as_pointer()
        .write(10);
        0
    }));
);
thread_local!(
    pub static global_hit_10: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = { (*(*global_counter_8.with(Value::clone).borrow_mut()).prefix_inc()) };
        let (__it, __inserted) = Map::emplace(
            (global_map_6.with(|v| v.as_pointer()))
                .bind_lvalue()
                .as_pointer(),
            &(global_key_7.with(|v| v.as_pointer())),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed(
                        (global_key_7.with(|v| v.as_pointer())).clone(),
                    ))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        i32,
                        CxxAllocator<(Value<i32>, Value<i32>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ok: bool = ((global_counter_8.with(|rc| *rc.borrow()) == 1)
        && (!(({
            (*global_hit_10.with(Value::clone).borrow())
                .1
                .as_pointer()
                .bind_lvalue_const()
        })
        .as_pointer()
        .read())))
        && ((({
            (*Indirection::indirection(
                (({
                    (*global_hit_10.with(Value::clone).borrow())
                        .0
                        .as_pointer()
                        .bind_lvalue_const()
                })
                .as_pointer())
                .bind_lvalue_const(),
            )
            .as_pointer()
            .upgrade()
            .deref())
            .1
            .as_pointer()
            .bind_lvalue_const()
        })
        .as_pointer()
        .read())
            == 10);
    let mut rows: i32 = 0;
    {
        let mut subset: i32 = 0;
        'loop_: while (subset < 8) {
            'for_body: {
                {
                    let key: Value<i32> = Rc::new(RefCell::new(0));
                    'loop_: while ((*key.borrow()) < 3) {
                        'for_body: {
                            {
                                let mut initial: i32 = 0;
                                'loop_: while (initial < 3) {
                                    'for_body: {
                                        {
                                            let mut post: i32 = 0;
                                            'loop_: while (post < 2) {
                                                'for_body: {
                                                    let m: Value<
                                                        Map<i32, (Value<i32>, Value<i32>)>,
                                                    > = Rc::new(RefCell::new(Map::new()));
                                                    let _dtor_m = DestroyGuard::new(&m);
                                                    let mut size: i32 = 0;
                                                    {
                                                        let k: Value<i32> =
                                                            Rc::new(RefCell::new(0));
                                                        'loop_: while ((*k.borrow()) < 3) {
                                                            'for_body: {
                                                                if ((subset & (1 << (*k.borrow())))
                                                                    != 0)
                                                                {
                                                                    let __rhs =
                                                                        (10 + (*k.borrow()));
                                                                    ({
                                                                        (*m.borrow_mut()).subscript(
                                                                            (k.as_pointer()),
                                                                            || 0_i32,
                                                                        )
                                                                    })
                                                                    .as_pointer()
                                                                    .write(__rhs);
                                                                    size.prefix_inc();
                                                                }
                                                            }
                                                            (*k.borrow_mut()).prefix_inc();
                                                        }
                                                    }
                                                    let counter: Value<i32> =
                                                        Rc::new(RefCell::new(initial));
                                                    let result: Value<(
                                                        Value<
                                                            BidirectionalIterator<(
                                                                Value<i32>,
                                                                Value<i32>,
                                                            )>,
                                                        >,
                                                        Value<bool>,
                                                    )> = Rc::new(RefCell::new(if (post != 0) {
                                                        {
                                                            let __args = {
                                                                (*counter.borrow_mut())
                                                                    .postfix_inc()
                                                            };
                                                            let (__it, __inserted) = Map::emplace(
                                                                (m.as_pointer())
                                                                    .bind_lvalue()
                                                                    .as_pointer(),
                                                                &(key.as_pointer()),
                                                                || {
                                                                    (
                                                                        Rc::new(RefCell::new(
                                                                            copy_constructed(
                                                                                (key.as_pointer())
                                                                                    .clone(),
                                                                            ),
                                                                        )),
                                                                        Rc::new(RefCell::new(
                                                                            map_emplace_constructed::<
                                                                                i32,
                                                                                CxxAllocator<(
                                                                                    Value<i32>,
                                                                                    Value<i32>,
                                                                                )>,
                                                                                _,
                                                                                _,
                                                                            >(
                                                                                __args
                                                                            ),
                                                                        )),
                                                                    )
                                                                },
                                                            );
                                                            (
                                                                Rc::new(RefCell::new(__it)),
                                                                Rc::new(RefCell::new(__inserted)),
                                                            )
                                                        }
                                                    } else {
                                                        {
                                                            let __args = {
                                                                (*(*counter.borrow_mut())
                                                                    .prefix_inc())
                                                            };
                                                            let (__it, __inserted) = Map::emplace(
                                                                (m.as_pointer())
                                                                    .bind_lvalue()
                                                                    .as_pointer(),
                                                                &(key.as_pointer()),
                                                                || {
                                                                    (
                                                                        Rc::new(RefCell::new(
                                                                            copy_constructed(
                                                                                (key.as_pointer())
                                                                                    .clone(),
                                                                            ),
                                                                        )),
                                                                        Rc::new(RefCell::new(
                                                                            map_emplace_constructed::<
                                                                                i32,
                                                                                CxxAllocator<(
                                                                                    Value<i32>,
                                                                                    Value<i32>,
                                                                                )>,
                                                                                _,
                                                                                _,
                                                                            >(
                                                                                __args
                                                                            ),
                                                                        )),
                                                                    )
                                                                },
                                                            );
                                                            (
                                                                Rc::new(RefCell::new(__it)),
                                                                Rc::new(RefCell::new(__inserted)),
                                                            )
                                                        }
                                                    }));
                                                    let mut hit: bool =
                                                        ((subset & (1 << (*key.borrow()))) != 0);
                                                    ok = {
                                                        ((ok as i32)
                                                            & (((*counter.borrow())
                                                                == (initial + 1))
                                                                as i32))
                                                            != 0
                                                    };
                                                    ok = {
                                                        ((ok as i32)
                                                            & ((((({
                                                                (*result.borrow())
                                                                    .1
                                                                    .as_pointer()
                                                                    .bind_lvalue_const()
                                                            })
                                                            .as_pointer()
                                                            .read())
                                                                as i32)
                                                                == (!(hit) as i32))
                                                                as i32))
                                                            != 0
                                                    };
                                                    let mut found: bool =
                                                        Cpp17EqualityComparable::is_equal(
                                                            (({
                                                                (*result.borrow())
                                                                    .0
                                                                    .as_pointer()
                                                                    .bind_lvalue_const()
                                                            })
                                                            .as_pointer())
                                                            .bind_lvalue_const(),
                                                            ((Rc::new(RefCell::new(Map::find(
                                                                (m.as_pointer()),
                                                                &(key.as_pointer()),
                                                            ))))
                                                            .as_pointer())
                                                            .bind_lvalue_const(),
                                                        );
                                                    ok = { ((ok as i32) & (found as i32)) != 0 };
                                                    ok = {
                                                        ((ok as i32)
                                                            & (((({
                                                                (*Indirection::indirection(
                                                                    (({
                                                                        (*result.borrow())
                                                                            .0
                                                                            .as_pointer()
                                                                            .bind_lvalue_const()
                                                                    })
                                                                    .as_pointer())
                                                                    .bind_lvalue_const(),
                                                                )
                                                                .as_pointer()
                                                                .upgrade()
                                                                .deref())
                                                                .0
                                                                .as_pointer()
                                                                .bind_lvalue_const()
                                                            })
                                                            .as_pointer()
                                                            .read())
                                                                == (*key.borrow()))
                                                                as i32))
                                                            != 0
                                                    };
                                                    ok = {
                                                        ((ok as i32)
                                                            & (((({
                                                                (*Indirection::indirection(
                                                                    (({
                                                                        (*result.borrow())
                                                                            .0
                                                                            .as_pointer()
                                                                            .bind_lvalue_const()
                                                                    })
                                                                    .as_pointer())
                                                                    .bind_lvalue_const(),
                                                                )
                                                                .as_pointer()
                                                                .upgrade()
                                                                .deref())
                                                                .1
                                                                .as_pointer()
                                                                .bind_lvalue_const()
                                                            })
                                                            .as_pointer()
                                                            .read())
                                                                == (if hit {
                                                                    (10 + (*key.borrow()))
                                                                } else {
                                                                    (initial
                                                                        + (!(post != 0) as i32))
                                                                }))
                                                                as i32))
                                                            != 0
                                                    };
                                                    ok = {
                                                        ((ok as i32)
                                                            & (((*m.borrow()).len()
                                                                == ((size + (!(hit) as i32))
                                                                    as usize))
                                                                as i32))
                                                            != 0
                                                    };
                                                    rows.prefix_inc();
                                                }
                                                post.prefix_inc();
                                            }
                                        }
                                    }
                                    initial.prefix_inc();
                                }
                            }
                        }
                        (*key.borrow_mut()).prefix_inc();
                    }
                }
            }
            subset.prefix_inc();
        }
    }
    let items: Value<Map<i32, (Value<i32>, Value<Item>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_items = DestroyGuard::new(&items);
    let key: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (<RvalueRef<i32>>::bind(temporary!(
                __tmp_0 = Rc::new(RefCell::new(10))
            )),);
            let (__it, __inserted) = Map::emplace(
                (items.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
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
    )> = Rc::new(RefCell::new({
        let __args = (<LvalueRef<Item>>::bind(
            ({ argument_4(LvalueRef::bind(source.as_pointer())) }).as_pointer(),
        ),);
        let (__it, __inserted) = Map::emplace(
            (items.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        Item,
                        CxxAllocator<(Value<i32>, Value<Item>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 1) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((!(({ (*hit.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read()))
                && (Indirection::indirection(
                    (({ (*hit.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                        .bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| {
                    (*((__s).1.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .value
                }) == 10)) as i32))
            != 0
    };
    let move_hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = (<RvalueRef<Item>>::bind(
            ({ argument_4(LvalueRef::bind(source.as_pointer())) }).as_pointer(),
        ),);
        let (__it, __inserted) = Map::emplace(
            (items.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        Item,
                        CxxAllocator<(Value<i32>, Value<Item>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 2) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((!(({ (*move_hit.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read()))
                && ({ (*source.borrow()).value } == 20)) as i32))
            != 0
    };
    (*key.borrow_mut()).prefix_inc();
    let copied: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = (<LvalueRef<Item>>::bind(
            ({ argument_4(LvalueRef::bind(source.as_pointer())) }).as_pointer(),
        ),);
        let (__it, __inserted) = Map::emplace(
            (items.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        Item,
                        CxxAllocator<(Value<i32>, Value<Item>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 3) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 1))
                && (moves_3.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((({ (*copied.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                && (Indirection::indirection(
                    (({ (*copied.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                        .bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| {
                    (*((__s).1.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .value
                }) == 20)) as i32))
            != 0
    };
    (*key.borrow_mut()).prefix_inc();
    let moved: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = (<RvalueRef<Item>>::bind(
            ({ argument_4(LvalueRef::bind(source.as_pointer())) }).as_pointer(),
        ),);
        let (__it, __inserted) = Map::emplace(
            (items.as_pointer()).bind_lvalue().as_pointer(),
            &(key.as_pointer()),
            || {
                (
                    Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                    Rc::new(RefCell::new(map_emplace_constructed::<
                        Item,
                        CxxAllocator<(Value<i32>, Value<Item>)>,
                        _,
                        _,
                    >(__args))),
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 4) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 1))
                && (moves_3.with(|rc| *rc.borrow()) == 1)) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((((({ (*moved.borrow()).1.as_pointer().bind_lvalue_const() })
                .as_pointer()
                .read())
                && (Indirection::indirection(
                    (({ (*moved.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                        .bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| {
                    (*((__s).1.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .value
                }) == 20))
                && ({ (*source.borrow()).value } == -1_i32)) as i32))
            != 0
    };
    let refs: Value<Map<i32, (Value<i32>, Value<RefItem>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_refs = DestroyGuard::new(&refs);
    (*key.borrow_mut()) = 0;
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(counter.as_pointer()),
                <RvalueRef<i32>>::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(5)))),
            );
            let (__it, __inserted) = Map::emplace(
                (refs.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            RefItem,
                            CxxAllocator<(Value<i32>, Value<RefItem>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    made_1.with(|rc| *rc.borrow_mut() = 0);
    let ref_hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<RefItem>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    ({ reference_5(LvalueRef::bind(counter.as_pointer())) }).as_pointer(),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(2)))),
            );
            let (__it, __inserted) = Map::emplace(
                (refs.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            RefItem,
                            CxxAllocator<(Value<i32>, Value<RefItem>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 5) && ((*counter.borrow()) == 5))
                && (made_1.with(|rc| *rc.borrow()) == 0))
                && (!(({ (*ref_hit.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read()))) as i32))
            != 0
    };
    (*key.borrow_mut()).prefix_inc();
    let ref_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<RefItem>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    ({ reference_5(LvalueRef::bind(counter.as_pointer())) }).as_pointer(),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(2)))),
            );
            let (__it, __inserted) = Map::emplace(
                (refs.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            RefItem,
                            CxxAllocator<(Value<i32>, Value<RefItem>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 6) && ((*counter.borrow()) == 7))
                && (made_1.with(|rc| *rc.borrow()) == 1))
                && (({ (*ref_new.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read())) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & (((Indirection::indirection(
                (({ (*ref_hit.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                    .bind_lvalue_const(),
            )
            .as_pointer()
            .with(|__s| {
                (*((__s).1.as_pointer().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .value
            }) == 5)
                && (Indirection::indirection(
                    (({ (*ref_new.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                        .bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| {
                    (*((__s).1.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .value
                }) == 7)) as i32))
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
        temporary!(__tmp_4: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (<RvalueRef<Item>>::bind(temporary!(
                __tmp_4,
                Item::constructor_2(__tmp_4.as_pointer(), 30)
            )),);
            let (__it, __inserted) = Map::emplace(
                (items.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    ok = {
        ((ok as i32)
            & (((((made_1.with(|rc| *rc.borrow()) == 1)
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 0))
                && (!(({ (*temporary_hit.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read()))) as i32))
            != 0
    };
    (*key.borrow_mut()).prefix_inc();
    (*key.borrow_mut()).prefix_inc();
    (*key.borrow_mut()).prefix_inc();
    let temporary_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_5: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (<RvalueRef<Item>>::bind(temporary!(
                __tmp_5,
                Item::constructor_2(__tmp_5.as_pointer(), 40)
            )),);
            let (__it, __inserted) = Map::emplace(
                (items.as_pointer()).bind_lvalue().as_pointer(),
                &(key.as_pointer()),
                || {
                    (
                        Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                        Rc::new(RefCell::new(map_emplace_constructed::<
                            Item,
                            CxxAllocator<(Value<i32>, Value<Item>)>,
                            _,
                            _,
                        >(__args))),
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    ok = {
        ((ok as i32)
            & (((((made_1.with(|rc| *rc.borrow()) == 2)
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 1))
                && (({ (*temporary_new.borrow()).1.as_pointer().bind_lvalue_const() })
                    .as_pointer()
                    .read())) as i32))
            != 0
    };
    ok = {
        ((ok as i32)
            & ((Indirection::indirection(
                (({ (*temporary_new.borrow()).0.as_pointer().bind_lvalue_const() }).as_pointer())
                    .bind_lvalue_const(),
            )
            .as_pointer()
            .with(|__s| {
                (*((__s).1.as_pointer().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
                .value
            }) == 40) as i32))
            != 0
    };
    printf!(
        b"%d %d %d %d %d\n",
        rows,
        calls_0.with(|rc| *rc.borrow()),
        made_1.with(|rc| *rc.borrow()),
        copies_2.with(|rc| *rc.borrow()),
        moves_3.with(|rc| *rc.borrow())
    );
    return if ok { 0 } else { 1 };
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (RvalueRef<i32>,),
        OrphanRuleMarker,
    > for Item
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Item::constructor_2(__p.clone(), (args.read()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (LvalueRef<Self>,),
        OrphanRuleMarker,
    > for Item
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (LvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Item::constructor_3(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (RvalueRef<Self>,),
        OrphanRuleMarker,
    > for Item
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (RvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Item::constructor_4(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for RefItem
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            RefItem::constructor_2(
                __p.clone(),
                LvalueRef::bind((args_2).clone()),
                (args_3.read()),
            );
            __p
        });
    }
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
