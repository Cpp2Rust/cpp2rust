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
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Constructors)]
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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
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
        let __static: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new({
            let __v: Value<Map<i32, (Value<i32>, Value<i32>)>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(Map::new());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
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
        .write(10);
        0
    }));
);
thread_local!(
    pub static global_hit_10: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __v: Value<(
            Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
            Value<bool>,
        )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            let __tmp_1 = global_counter_8.with(|v| v.as_pointer());
            __tmp_1.with_mut(|__v| {
                __v.prefix_inc();
            });
            __tmp_1
        },)
        {
            (__tmp_0,) => {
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
                            Rc::new(RefCell::new((__tmp_0.read()))),
                        )
                    },
                );
                (__v.as_pointer()).write((
                    Rc::new(RefCell::new(__it)),
                    Rc::new(RefCell::new(__inserted)),
                ))
            }
        };
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ok: bool = {
        temporary!(__tmp_2: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((global_counter_8.with(|rc| *rc.borrow()) == 1)
            && (!(*(*global_hit_10.with(Value::clone).borrow()).1.borrow())))
            && ((*(*(temporary!(
                __tmp_2,
                (__tmp_2.as_pointer()).write(
                    Indirection::indirection(
                        ({ (*global_hit_10.with(Value::clone).borrow()).0.as_pointer() })
                            .bind_lvalue_const()
                    )
                    .as_pointer()
                )
            )
            .read())
            .upgrade()
            .deref())
            .1
            .borrow())
                == 10)
    };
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
                                                    object!(
                                                        m,
                                                        (Map<i32, (Value<i32>, Value<i32>)>),
                                                        |m| (m.clone()).write(Map::new())
                                                    );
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
                                                                    .write(__rhs);
                                                                    size.prefix_inc();
                                                                }
                                                            }
                                                            (*k.borrow_mut()).prefix_inc();
                                                        }
                                                    }
                                                    let counter: Value<i32> =
                                                        Rc::new(RefCell::new(initial));
                                                    object!(
                                                        result,
                                                        (
                                                            (
                                                                Value<
                                                                    BidirectionalIterator<(
                                                                        Value<i32>,
                                                                        Value<i32>
                                                                    )>,
                                                                >,
                                                                Value<bool>
                                                            )
                                                        ),
                                                        |result| {
                                                            temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                            if (post != 0) {
                                                                match (temporary!(
                                                                    __tmp_4 =
                                                                        Rc::new(RefCell::new(
                                                                            (*counter.borrow_mut())
                                                                                .postfix_inc()
                                                                        ))
                                                                ),)
                                                                {
                                                                    (__tmp_3,) => {
                                                                        let (__it, __inserted) =
                                                                            Map::emplace(
                                                                                (m.as_pointer())
                                                                                    .bind_lvalue()
                                                                                    .as_pointer(),
                                                                                &(key.as_pointer()),
                                                                                || {
                                                                                    ( Rc::new(RefCell::new(copy_constructed((key .as_pointer() ).clone()))), Rc::new(RefCell::new((__tmp_3.read()) )), )
                                                                                },
                                                                            );
                                                                        (result.clone()).write((
                                                                            Rc::new(RefCell::new(
                                                                                __it,
                                                                            )),
                                                                            Rc::new(RefCell::new(
                                                                                __inserted,
                                                                            )),
                                                                        ))
                                                                    }
                                                                };
                                                            } else {
                                                                match ({
                                                                    let __tmp_6 =
                                                                        counter.as_pointer();
                                                                    __tmp_6.with_mut(|__v| {
                                                                        __v.prefix_inc();
                                                                    });
                                                                    __tmp_6
                                                                },)
                                                                {
                                                                    (__tmp_5,) => {
                                                                        let (__it, __inserted) =
                                                                            Map::emplace(
                                                                                (m.as_pointer())
                                                                                    .bind_lvalue()
                                                                                    .as_pointer(),
                                                                                &(key.as_pointer()),
                                                                                || {
                                                                                    ( Rc::new(RefCell::new(copy_constructed((key .as_pointer() ).clone()))), Rc::new(RefCell::new((__tmp_5.read()) )), )
                                                                                },
                                                                            );
                                                                        (result.clone()).write((
                                                                            Rc::new(RefCell::new(
                                                                                __it,
                                                                            )),
                                                                            Rc::new(RefCell::new(
                                                                                __inserted,
                                                                            )),
                                                                        ))
                                                                    }
                                                                };
                                                            }
                                                        }
                                                    );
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
                                                            & ((((*(*result.borrow()).1.borrow())
                                                                as i32)
                                                                == (!(hit) as i32))
                                                                as i32))
                                                            != 0
                                                    };
                                                    let mut found: bool = {
                                                        temporary!(__tmp_7: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                        Cpp17EqualityComparable::is_equal(({ ((*result.borrow()) ).0 .as_pointer()  }).bind_lvalue_const(), (temporary!(__tmp_7, (__tmp_7.as_pointer()).write((m .as_pointer() ).with(|__m: &Map<i32 , (Value<i32 >, Value<i32 >)>| __m.find(&(key .as_pointer() )))) )).bind_lvalue_const())
                                                    };
                                                    ok = { ((ok as i32) & (found as i32)) != 0 };
                                                    {
                                                        temporary!(__tmp_8: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                        ok = {
                                                            ((ok as i32)
                                                                & (((*(*(temporary!(
                                                                    __tmp_8,
                                                                    (__tmp_8.as_pointer()).write(
                                                                        Indirection::indirection(
                                                                            ({
                                                                                (*result.borrow())
                                                                                    .0
                                                                                    .as_pointer()
                                                                            })
                                                                            .bind_lvalue_const()
                                                                        )
                                                                        .as_pointer()
                                                                    )
                                                                )
                                                                .read())
                                                                .upgrade()
                                                                .deref())
                                                                .0
                                                                .borrow())
                                                                    == (*key.borrow()))
                                                                    as i32))
                                                                != 0
                                                        }
                                                    };
                                                    {
                                                        temporary!(__tmp_9: Value<Ptr< (Value<i32>, Value<i32>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                        ok = {
                                                            ((ok as i32)
                                                                & (((*(*(temporary!(
                                                                    __tmp_9,
                                                                    (__tmp_9.as_pointer()).write(
                                                                        Indirection::indirection(
                                                                            ({
                                                                                (*result.borrow())
                                                                                    .0
                                                                                    .as_pointer()
                                                                            })
                                                                            .bind_lvalue_const()
                                                                        )
                                                                        .as_pointer()
                                                                    )
                                                                )
                                                                .read())
                                                                .upgrade()
                                                                .deref())
                                                                .1
                                                                .borrow())
                                                                    == (if hit {
                                                                        (10 + (*key.borrow()))
                                                                    } else {
                                                                        (initial
                                                                            + (!(post != 0) as i32))
                                                                    }))
                                                                    as i32))
                                                                != 0
                                                        }
                                                    };
                                                    {
                                                        temporary!(__tmp_10: Value<usize > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                        ok = {
                                                            ((ok as i32)
                                                                & (((temporary!(
                                                                    __tmp_10,
                                                                    (__tmp_10.as_pointer())
                                                                        .write((*m.borrow()).len())
                                                                )
                                                                .read())
                                                                    == ((size + (!(hit) as i32))
                                                                        as usize))
                                                                    as i32))
                                                                != 0
                                                        }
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
    object!(items, (Map<i32, (Value<i32>, Value<Item>)>), |items| {
        (items.clone()).write(Map::new())
    });
    let key: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (temporary!(__tmp_12 = Rc::new(RefCell::new(10))),) {
                (__tmp_11,) => {
                    let (__it, __inserted) = Map::emplace(
                        (items.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_2(__v.as_pointer(), (__tmp_11.read()));
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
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
    object!(
        hit,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>
            )
        ),
        |hit| match (({ argument_4(LvalueRef::bind(source.as_pointer()),) }).as_pointer(),) {
            (__tmp_13,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (items.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_3(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_13).clone()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (hit.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 1) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    {
        temporary!(__tmp_14: Value<Ptr< (Value<i32>, Value<Item>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((!(*(*hit.borrow()).1.borrow()))
                    && ((temporary!(
                        __tmp_14,
                        (__tmp_14.as_pointer()).write(
                            Indirection::indirection(
                                ({ (*hit.borrow()).0.as_pointer() }).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| (*(__s).1.borrow()).value)
                        == 10)) as i32))
                != 0
        }
    };
    object!(
        move_hit,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>
            )
        ),
        |move_hit| match (({ argument_4(LvalueRef::bind(source.as_pointer()),) }).as_pointer(),) {
            (__tmp_15,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (items.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_4(
                                        __v.as_pointer(),
                                        RvalueRef::bind((__tmp_15).clone()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (move_hit.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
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
    (*key.borrow_mut()).prefix_inc();
    object!(
        copied,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>
            )
        ),
        |copied| match (({ argument_4(LvalueRef::bind(source.as_pointer()),) }).as_pointer(),) {
            (__tmp_16,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (items.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_3(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_16).clone()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (copied.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 3) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 1))
                && (moves_3.with(|rc| *rc.borrow()) == 0)) as i32))
            != 0
    };
    {
        temporary!(__tmp_17: Value<Ptr< (Value<i32>, Value<Item>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((*(*copied.borrow()).1.borrow())
                    && ((temporary!(
                        __tmp_17,
                        (__tmp_17.as_pointer()).write(
                            Indirection::indirection(
                                ({ (*copied.borrow()).0.as_pointer() }).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| (*(__s).1.borrow()).value)
                        == 20)) as i32))
                != 0
        }
    };
    (*key.borrow_mut()).prefix_inc();
    object!(
        moved,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>
            )
        ),
        |moved| match (({ argument_4(LvalueRef::bind(source.as_pointer()),) }).as_pointer(),) {
            (__tmp_18,) => {
                {
                    let (__it, __inserted) = Map::emplace(
                        (items.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_4(
                                        __v.as_pointer(),
                                        RvalueRef::bind((__tmp_18).clone()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (moved.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 4) && (made_1.with(|rc| *rc.borrow()) == 0))
                && (copies_2.with(|rc| *rc.borrow()) == 1))
                && (moves_3.with(|rc| *rc.borrow()) == 1)) as i32))
            != 0
    };
    {
        temporary!(__tmp_19: Value<Ptr< (Value<i32>, Value<Item>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & ((((*(*moved.borrow()).1.borrow())
                    && ((temporary!(
                        __tmp_19,
                        (__tmp_19.as_pointer()).write(
                            Indirection::indirection(
                                ({ (*moved.borrow()).0.as_pointer() }).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| (*(__s).1.borrow()).value)
                        == 20))
                    && ({ (*source.borrow()).value } == -1_i32)) as i32))
                != 0
        }
    };
    object!(refs, (Map<i32, (Value<i32>, Value<RefItem>)>), |refs| {
        (refs.clone()).write(Map::new())
    });
    (*key.borrow_mut()) = 0;
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<RefItem>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            match (temporary!(__tmp_21 = Rc::new(RefCell::new(5))),) {
                (__tmp_20,) => {
                    let (__it, __inserted) = Map::emplace(
                        (refs.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<RefItem> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    RefItem::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind(counter.as_pointer()),
                                        (__tmp_20.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (__v.as_pointer()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            };
        }
    };
    made_1.with(|rc| *rc.borrow_mut() = 0);
    object!(
        ref_hit,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<RefItem>)>>,
                Value<bool>
            )
        ),
        |ref_hit| {
            temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                ({ reference_5(LvalueRef::bind(counter.as_pointer())) }).as_pointer(),
                temporary!(__tmp_24 = Rc::new(RefCell::new(2))),
            ) {
                (__tmp_22, __tmp_23) => {
                    let (__it, __inserted) = Map::emplace(
                        (refs.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<RefItem> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    RefItem::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_22).clone()),
                                        (__tmp_23.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (ref_hit.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 5) && ((*counter.borrow()) == 5))
                && (made_1.with(|rc| *rc.borrow()) == 0))
                && (!(*(*ref_hit.borrow()).1.borrow()))) as i32))
            != 0
    };
    (*key.borrow_mut()).prefix_inc();
    object!(
        ref_new,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<RefItem>)>>,
                Value<bool>
            )
        ),
        |ref_new| {
            temporary!(__tmp_27: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                ({ reference_5(LvalueRef::bind(counter.as_pointer())) }).as_pointer(),
                temporary!(__tmp_27 = Rc::new(RefCell::new(2))),
            ) {
                (__tmp_25, __tmp_26) => {
                    let (__it, __inserted) = Map::emplace(
                        (refs.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<RefItem> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    RefItem::constructor_2(
                                        __v.as_pointer(),
                                        LvalueRef::bind((__tmp_25).clone()),
                                        (__tmp_26.read()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (ref_new.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    ok = {
        ((ok as i32)
            & (((((calls_0.with(|rc| *rc.borrow()) == 6) && ((*counter.borrow()) == 7))
                && (made_1.with(|rc| *rc.borrow()) == 1))
                && (*(*ref_new.borrow()).1.borrow())) as i32))
            != 0
    };
    {
        temporary!(__tmp_28: Value<Ptr< (Value<i32>, Value<RefItem>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<Ptr< (Value<i32>, Value<RefItem>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & ((((temporary!(
                    __tmp_28,
                    (__tmp_28.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*ref_hit.borrow()).0.as_pointer() }).bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .with(|__s| (*(__s).1.borrow()).value)
                    == 5)
                    && ((temporary!(
                        __tmp_29,
                        (__tmp_29.as_pointer()).write(
                            Indirection::indirection(
                                ({ (*ref_new.borrow()).0.as_pointer() }).bind_lvalue_const()
                            )
                            .as_pointer()
                        )
                    )
                    .read())
                    .with(|__s| (*(__s).1.borrow()).value)
                        == 7)) as i32))
                != 0
        }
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
    object!(
        temporary_hit,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>
            )
        ),
        |temporary_hit| {
            temporary!(__tmp_31: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_31,
                Item::constructor_2(__tmp_31.as_pointer(), 30)
            ),)
            {
                (__tmp_30,) => {
                    let (__it, __inserted) = Map::emplace(
                        (items.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_4(
                                        __v.as_pointer(),
                                        RvalueRef::bind((__tmp_30).clone()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (temporary_hit.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    ok = {
        ((ok as i32)
            & (((((made_1.with(|rc| *rc.borrow()) == 1)
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 0))
                && (!(*(*temporary_hit.borrow()).1.borrow()))) as i32))
            != 0
    };
    (*key.borrow_mut()).prefix_inc();
    (*key.borrow_mut()).prefix_inc();
    (*key.borrow_mut()).prefix_inc();
    object!(
        temporary_new,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                Value<bool>
            )
        ),
        |temporary_new| {
            temporary!(__tmp_33: Value<Item > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_33,
                Item::constructor_2(__tmp_33.as_pointer(), 40)
            ),)
            {
                (__tmp_32,) => {
                    let (__it, __inserted) = Map::emplace(
                        (items.as_pointer()).bind_lvalue().as_pointer(),
                        &(key.as_pointer()),
                        || {
                            (
                                Rc::new(RefCell::new(copy_constructed((key.as_pointer()).clone()))),
                                Rc::new(RefCell::new({
                                    let __v: Value<Item> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    Item::constructor_4(
                                        __v.as_pointer(),
                                        RvalueRef::bind((__tmp_32).clone()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                })),
                            )
                        },
                    );
                    (temporary_new.clone()).write((
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    ))
                }
            }
        }
    );
    ok = {
        ((ok as i32)
            & (((((made_1.with(|rc| *rc.borrow()) == 2)
                && (copies_2.with(|rc| *rc.borrow()) == 0))
                && (moves_3.with(|rc| *rc.borrow()) == 1))
                && (*(*temporary_new.borrow()).1.borrow())) as i32))
            != 0
    };
    {
        temporary!(__tmp_34: Value<Ptr< (Value<i32>, Value<Item>) > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ok = {
            ((ok as i32)
                & (((temporary!(
                    __tmp_34,
                    (__tmp_34.as_pointer()).write(
                        Indirection::indirection(
                            ({ (*temporary_new.borrow()).0.as_pointer() }).bind_lvalue_const()
                        )
                        .as_pointer()
                    )
                )
                .read())
                .with(|__s| (*(__s).1.borrow()).value)
                    == 40) as i32))
                != 0
        }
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
